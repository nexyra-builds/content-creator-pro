//! CC-35 · Relink missing originals by verified identity
//! Assignment: planning/tickets/CC-35.md
//! Prerequisites: CC-30, CC-33

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-35 · Relink missing originals by verified identity
///
/// Resolve moved media by content instead of relying on platform paths and names.
///
/// Users can locate a file or reconnect a folder without replacing edits with lookalike footage.
///
/// # Implementation checklist
/// - [ ] `CC-35.01` Detect missing assets while keeping original references.
/// - [ ] `CC-35.02` Offer Locate and Relink folder with candidate previews.
/// - [ ] `CC-35.03` Narrow by length, stream metadata and sampled hash.
/// - [ ] `CC-35.04` Verify full digests off the UI thread before automatic reassignment.
/// - [ ] `CC-35.05` Report ambiguous, changed or inaccessible files.
/// - [ ] `CC-35.06` Commit successful reassignment with undo.
///
/// # Required behavior and failure handling
/// Move the project onto another OS beside a different clip with the same name. Verify only the matching digest relinks, and unplug the drive mid-search without losing edits.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn relink_by_digest(
    ctx: &TaskContext,
    original: &MediaSource,
    action: RelinkAction<'_>,
) -> Result<RelinkReport, Failure> {
    use sha2::{Digest as _, Sha256};
    use std::{
        collections::BTreeSet,
        fs,
        io::{Read, Seek, SeekFrom},
        sync::atomic::Ordering,
    };

    const INVALID: Failure = Failure::Invalid("CC-35");
    const IO: Failure = Failure::Unavailable("CC-35");
    const CANCELLED: Failure = Failure::Cancelled("CC-35");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(CANCELLED)
        } else {
            Ok(())
        }
    };
    check()?;
    let expected = &original.original;
    if expected.bytes == 0 || expected.path.as_os_str().is_empty() {
        return Err(INVALID);
    }
    let display = |path: &Path| {
        path.to_string_lossy()
            .chars()
            .filter(|c| !c.is_control())
            .collect::<String>()
    };

    // CC-35.01. Opening a project is not permission to read its saved paths.
    // The presence check uses metadata only and never rewrites the reference.
    // Ready means present with the expected length; Locate and Verify provide
    // the independent full-content check on explicitly selected media.
    if matches!(action, RelinkAction::Inspect) {
        let (state, notice) = match fs::symlink_metadata(&expected.path) {
            Ok(meta) if meta.is_file() && meta.len() == expected.bytes => {
                (RelinkState::Ready, None)
            }
            Ok(_) => (
                RelinkState::Changed,
                Some("The saved location no longer contains the expected original."),
            ),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (
                RelinkState::Missing,
                Some("The original is missing. Locate it or reconnect its folder."),
            ),
            Err(_) => (
                RelinkState::Inaccessible,
                Some("The original cannot be inspected. Reconnect the drive or check access."),
            ),
        };
        check()?;
        return Ok(RelinkReport {
            state,
            candidates: Vec::new(),
            replacement: None,
            notices: notice.into_iter().map(str::to_owned).collect(),
        });
    }

    // CC-35.03–05. All content reads belong on the caller's blocking executor.
    // Compare handle and path identities around every probe/hash so an unplug,
    // replacement or modification never supplies a successful candidate.
    let stable = |a: &fs::Metadata, b: &fs::Metadata| {
        if !a.is_file()
            || !b.is_file()
            || a.len() != expected.bytes
            || b.len() != expected.bytes
            || a.modified().ok() != b.modified().ok()
        {
            return false;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if a.dev() != b.dev()
                || a.ino() != b.ino()
                || a.ctime() != b.ctime()
                || a.ctime_nsec() != b.ctime_nsec()
            {
                return false;
            }
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if (a.file_attributes() | b.file_attributes()) & 0x400 != 0
                || a.creation_time() != b.creation_time()
            {
                return false;
            }
        }
        true
    };
    let mut buffer = [0u8; 64 * 1024];
    let mut verify = |path: &Path,
                      boundary: Option<&Path>|
     -> Result<RelinkCandidate, (Failure, &'static str)> {
        check().map_err(|e| (e, "The search was cancelled."))?;
        let before = fs::symlink_metadata(path)
            .map_err(|_| (IO, "The candidate is missing or inaccessible."))?;
        if !before.is_file() || before.len() != expected.bytes {
            return Err((
                INVALID,
                "The candidate has a different length or is not a regular file.",
            ));
        }
        let canonical = path
            .canonicalize()
            .map_err(|_| (IO, "The candidate location is inaccessible."))?;
        let within_grant = || -> Result<(), (Failure, &'static str)> {
            if let Some(root) = boundary {
                if !canonical.starts_with(root) {
                    return Err((INVALID, "The candidate is outside the selected folder."));
                }
                for parent in path.ancestors().take_while(|p| *p != root) {
                    let meta = fs::symlink_metadata(parent)
                        .map_err(|_| (IO, "The selected folder became unavailable."))?;
                    if meta.is_symlink() {
                        return Err((INVALID, "A linked path cannot be searched automatically."));
                    }
                    #[cfg(windows)]
                    {
                        use std::os::windows::fs::MetadataExt;
                        if meta.file_attributes() & 0x400 != 0 {
                            return Err((
                                INVALID,
                                "A linked path cannot be searched automatically.",
                            ));
                        }
                    }
                }
                let meta = fs::symlink_metadata(root)
                    .map_err(|_| (IO, "The selected folder became unavailable."))?;
                if !meta.is_dir() || meta.is_symlink() {
                    return Err((INVALID, "The selected folder changed during the search."));
                }
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if meta.file_attributes() & 0x400 != 0 {
                        return Err((INVALID, "The selected folder changed during the search."));
                    }
                }
            }
            Ok(())
        };
        within_grant()?;
        let mut options = fs::OpenOptions::new();
        options.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.custom_flags(0x0020_0000); // FILE_FLAG_OPEN_REPARSE_POINT
        }
        let mut file = options
            .open(path)
            .map_err(|_| (IO, "The candidate cannot be opened."))?;
        let unchanged = |file: &fs::File| -> Result<(), (Failure, &'static str)> {
            within_grant()?;
            if !stable(
                &before,
                &file
                    .metadata()
                    .map_err(|_| (IO, "The candidate drive is unavailable."))?,
            ) || !stable(
                &before,
                &fs::symlink_metadata(path)
                    .map_err(|_| (IO, "The candidate location became unavailable."))?,
            ) || canonical
                != path
                    .canonicalize()
                    .map_err(|_| (IO, "The candidate location became unavailable."))?
            {
                return Err((INVALID, "The candidate changed during verification."));
            }
            Ok(())
        };
        unchanged(&file)?;

        // Use the existing isolated container probe for the available stream
        // dimensions and duration. Full byte identity below also proves all
        // stream indexes, codecs and clocks when the old project has no probe.
        let metadata = if original.metadata.is_some()
            || original.streams.iter().any(|s| s.geometry.is_some())
        {
            let info = creator_probe::inspect(path).map_err(|_| {
                (
                    IO,
                    "The candidate's stream metadata could not be inspected.",
                )
            })?;
            check().map_err(|e| (e, "The search was cancelled."))?;
            let metadata = MediaMetadata {
                format: info.format,
                duration_ms: info.duration_ms,
                width: info.width,
                height: info.height,
            };
            if original
                .metadata
                .as_ref()
                .is_some_and(|stored| *stored != metadata)
            {
                return Err((
                    INVALID,
                    "The candidate's stream metadata differs from the original.",
                ));
            }
            let geometry: Vec<_> = original
                .streams
                .iter()
                .filter_map(|s| s.geometry.as_ref())
                .collect();
            if !geometry.is_empty()
                && !geometry.iter().any(|r| {
                    f64::from(r.width) == f64::from(metadata.width)
                        && f64::from(r.height) == f64::from(metadata.height)
                })
            {
                return Err((
                    INVALID,
                    "The candidate's picture dimensions differ from the original.",
                ));
            }
            unchanged(&file)?;
            Some(metadata)
        } else {
            None
        };

        // CC-35.03. The versioned sampled fingerprint is identical to import:
        // length, then deduplicated first/middle/last 64 KiB windows, each
        // prefixed by its offset and length. Never treat it as full identity.
        let window = expected.bytes.min(buffer.len() as u64);
        let last = expected.bytes - window;
        let mut sampled = Sha256::new();
        sampled.update(b"ccp-media-samples/1\0");
        sampled.update(expected.bytes.to_le_bytes());
        let mut prior = None;
        for offset in [0, last / 2, last] {
            if prior == Some(offset) {
                continue;
            }
            prior = Some(offset);
            check().map_err(|e| (e, "The search was cancelled."))?;
            file.seek(SeekFrom::Start(offset))
                .map_err(|_| (IO, "The candidate could not be read."))?;
            file.read_exact(&mut buffer[..window as usize])
                .map_err(|_| (IO, "The candidate could not be read completely."))?;
            sampled.update(offset.to_le_bytes());
            sampled.update(window.to_le_bytes());
            sampled.update(&buffer[..window as usize]);
        }
        let sampled_sha256: Digest = sampled.finalize().into();
        if original
            .sampled_sha256
            .is_some_and(|known| known != sampled_sha256)
        {
            return Err((
                INVALID,
                "The candidate's sampled fingerprint differs from the original.",
            ));
        }
        unchanged(&file)?;

        // CC-35.04. Only actual full hashes enter FileRecord. A cached hash,
        // a same-name file or a matching sampled window cannot authorize a
        // reassignment. The buffer remains bounded independently of file size.
        file.seek(SeekFrom::Start(0))
            .map_err(|_| (IO, "The candidate could not be read."))?;
        let mut remaining = expected.bytes;
        let mut hash = Sha256::new();
        while remaining != 0 {
            check().map_err(|e| (e, "The search was cancelled."))?;
            let take = remaining.min(buffer.len() as u64) as usize;
            let n = match file.read(&mut buffer[..take]) {
                Ok(0) => return Err((INVALID, "The candidate was truncated during verification.")),
                Ok(n) => n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => {
                    return Err((
                        IO,
                        "The candidate drive became unavailable during verification.",
                    ));
                }
            };
            hash.update(&buffer[..n]);
            remaining -= n as u64;
        }
        let sha256: Digest = hash.finalize().into();
        if sha256 != expected.sha256 {
            return Err((
                INVALID,
                "The candidate's full digest differs from the original.",
            ));
        }
        unchanged(&file)?;
        check().map_err(|e| (e, "The search was cancelled."))?;
        Ok(RelinkCandidate {
            original_id: original.id,
            file: FileRecord {
                path: canonical,
                sha256,
                bytes: expected.bytes,
            },
            metadata,
            sampled_sha256,
            verified: true,
        })
    };

    // CC-35.02, .04–06. A preview is never permission to commit stale bytes.
    // Re-read the selected candidate, then return an independent replacement
    // for CC-33's revision-checked, undoable command. Failures retain all edits.
    if let RelinkAction::Verify(candidate) = action {
        if !candidate.verified
            || candidate.original_id != original.id
            || candidate.file.bytes != expected.bytes
            || candidate.file.sha256 != expected.sha256
        {
            return Err(INVALID);
        }
        let verified = match verify(&candidate.file.path, None) {
            Ok(v) => v,
            Err((Failure::Cancelled(_), _)) => return Err(CANCELLED),
            Err((failure, notice)) => {
                return Ok(RelinkReport {
                    state: if matches!(failure, Failure::Invalid(_)) {
                        RelinkState::Changed
                    } else {
                        RelinkState::Inaccessible
                    },
                    candidates: Vec::new(),
                    replacement: None,
                    notices: vec![format!("{}: {notice}", display(&candidate.file.path))],
                });
            }
        };
        if verified.file != candidate.file
            || verified.sampled_sha256 != candidate.sampled_sha256
            || verified.metadata != candidate.metadata
        {
            return Ok(RelinkReport {
                state: RelinkState::Changed,
                candidates: Vec::new(),
                replacement: None,
                notices: vec![
                    "The preview is no longer current. Search again before relinking.".into(),
                ],
            });
        }
        check()?;
        let mut replacement = original.clone();
        replacement.original = verified.file.clone();
        replacement.sampled_sha256 = Some(verified.sampled_sha256);
        return Ok(RelinkReport {
            state: RelinkState::Matched,
            candidates: vec![verified],
            replacement: Some(replacement),
            notices: Vec::new(),
        });
    }

    let mut candidates = Vec::new();
    let mut notices = Vec::new();
    let mut changed = 0u64;
    let mut inaccessible = 0u64;
    let mut skipped_links = 0u64;
    let mut seen = BTreeSet::new();
    let mut inspect_candidate = |path: &Path, folder: Option<&Path>| -> Result<(), Failure> {
        check()?;
        // Size is the cheap first filter in large folders. Different lengths
        // are expected there and do not create one warning per unrelated file.
        if folder.is_some() {
            match fs::symlink_metadata(path) {
                Ok(meta) if meta.is_file() && meta.len() != expected.bytes => return Ok(()),
                Ok(meta) if !meta.is_file() => {
                    skipped_links = skipped_links.saturating_add(1);
                    return Ok(());
                }
                Ok(_) => (),
                Err(_) => {
                    inaccessible = inaccessible.saturating_add(1);
                    if notices.len() < 32 {
                        notices.push(format!(
                            "{}: The candidate cannot be inspected.",
                            display(path)
                        ));
                    }
                    return Ok(());
                }
            }
        }
        match verify(path, folder) {
            Ok(candidate) if seen.insert(candidate.file.path.clone()) => {
                candidates.try_reserve(1).map_err(|_| IO)?;
                candidates.push(candidate);
            }
            Ok(_) => (),
            Err((Failure::Cancelled(_), _)) => return Err(CANCELLED),
            Err((failure, notice)) => {
                if matches!(failure, Failure::Invalid(_)) {
                    changed = changed.saturating_add(1);
                } else {
                    inaccessible = inaccessible.saturating_add(1);
                }
                // Bound display diagnostics, not the number of files searched.
                // Totals below still report every changed or inaccessible path.
                if notices.len() < 32 {
                    notices.push(format!("{}: {notice}", display(path)));
                }
            }
        }
        Ok(())
    };

    let mut discovery_unavailable = 0u64;
    let mut discovery_links = 0u64;
    let mut discovery_notices = Vec::new();
    match action {
        RelinkAction::Locate(path) => inspect_candidate(path, None)?,
        RelinkAction::Folder(path) => {
            // CC-35.02, .05. Traverse only the explicitly selected tree.
            // An iterator stack bounds discovery memory by directory depth;
            // links and other special entries never escape the selected root.
            let meta = fs::symlink_metadata(path).map_err(|_| IO)?;
            if !meta.is_dir() || meta.is_symlink() {
                return Err(INVALID);
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if meta.file_attributes() & 0x400 != 0 {
                    return Err(INVALID);
                }
            }
            let root = path.canonicalize().map_err(|_| IO)?;
            let mut directories = vec![(root.clone(), fs::read_dir(&root).map_err(|_| IO)?)];
            // A bind mount may revisit a directory without a symbolic link.
            // Visit each physical Unix directory once to avoid recursive loops.
            #[cfg(unix)]
            let mut visited = {
                use std::os::unix::fs::MetadataExt;
                BTreeSet::from([(meta.dev(), meta.ino())])
            };
            while let Some((directory, entries)) = directories.last_mut() {
                check()?;
                let entry = match entries.next() {
                    Some(Ok(entry)) => entry,
                    Some(Err(_)) => {
                        // A detached drive must terminate this iterator instead
                        // of being mistaken for a successful empty directory.
                        discovery_unavailable = discovery_unavailable.saturating_add(1);
                        if discovery_notices.len() < 32 {
                            discovery_notices.push(format!(
                                "{}: The directory became unavailable during the search.",
                                display(directory)
                            ));
                        }
                        directories.pop();
                        continue;
                    }
                    None => {
                        directories.pop();
                        continue;
                    }
                };
                let path = entry.path();
                let kind = match entry.file_type() {
                    Ok(kind) => kind,
                    Err(_) => {
                        discovery_unavailable = discovery_unavailable.saturating_add(1);
                        continue;
                    }
                };
                if kind.is_symlink() || (!kind.is_file() && !kind.is_dir()) {
                    discovery_links = discovery_links.saturating_add(1);
                    continue;
                }
                let canonical = match path.canonicalize() {
                    Ok(p) if p.starts_with(&root) => p,
                    Ok(_) => {
                        discovery_links = discovery_links.saturating_add(1);
                        continue;
                    }
                    Err(_) => {
                        discovery_unavailable = discovery_unavailable.saturating_add(1);
                        continue;
                    }
                };
                // Recheck the entry rather than trusting an earlier directory
                // type after a concurrent rename or symbolic-link substitution.
                let meta = match fs::symlink_metadata(&path) {
                    Ok(meta) if !meta.is_symlink() => meta,
                    Ok(_) => {
                        discovery_links = discovery_links.saturating_add(1);
                        continue;
                    }
                    Err(_) => {
                        discovery_unavailable = discovery_unavailable.saturating_add(1);
                        continue;
                    }
                };
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if meta.file_attributes() & 0x400 != 0 {
                        discovery_links = discovery_links.saturating_add(1);
                        continue;
                    }
                }
                if meta.is_dir() {
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::MetadataExt;
                        if !visited.insert((meta.dev(), meta.ino())) {
                            continue;
                        }
                    }
                    match fs::read_dir(&path) {
                        Ok(entries) => directories.push((canonical, entries)),
                        Err(_) => {
                            discovery_unavailable = discovery_unavailable.saturating_add(1);
                            if discovery_notices.len() < 32 {
                                discovery_notices.push(format!(
                                    "{}: The directory cannot be searched.",
                                    display(&path)
                                ));
                            }
                        }
                    }
                } else if meta.is_file() {
                    inspect_candidate(&path, Some(&root))?;
                }
            }
        }
        RelinkAction::Inspect | RelinkAction::Verify(_) => return Err(INVALID),
    }
    drop(inspect_candidate);
    inaccessible = inaccessible.saturating_add(discovery_unavailable);
    skipped_links = skipped_links.saturating_add(discovery_links);
    notices.extend(
        discovery_notices
            .into_iter()
            .take(32usize.saturating_sub(notices.len())),
    );
    check()?;
    candidates.sort_by(|a, b| a.file.path.cmp(&b.file.path));
    if changed != 0 {
        notices.push(format!(
            "{changed} candidate(s) differed from the original."
        ));
    }
    if inaccessible != 0 {
        notices.push(format!(
            "{inaccessible} path(s) could not be verified. Reconnect the drive or check access."
        ));
    }
    if skipped_links != 0 {
        notices.push(format!(
            "{skipped_links} symbolic link(s) or special file(s) were skipped."
        ));
    }
    let state = match candidates.len() {
        0 if inaccessible != 0 => RelinkState::Inaccessible,
        0 if changed != 0 => RelinkState::Changed,
        0 => RelinkState::Missing,
        1 => RelinkState::Matched,
        _ => {
            notices.push(
                "Multiple locations have the verified content. Choose the intended original."
                    .into(),
            );
            RelinkState::Ambiguous
        }
    };
    if candidates.is_empty() {
        notices.push(
            "No verified replacement was selected. The existing reference and edits are unchanged."
                .into(),
        );
    }
    Ok(RelinkReport {
        state,
        candidates,
        replacement: None,
        notices,
    })
}
