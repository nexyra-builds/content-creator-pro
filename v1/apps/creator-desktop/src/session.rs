//! CC-08, CC-30, CC-32, CC-33, CC-50, CC-84. SQLite projects and legacy media lists.
//! Opening either document never authorizes reading its referenced files.
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Arc};

/// CC-45. The UI hands off a constant-time immutable snapshot on Save.
/// Serialization and storage stay on the blocking executor.
type Assets = Arc<Vec<Asset>>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Asset {
    pub path: PathBuf,
    pub format: String,
    pub duration_ms: u64,
    pub width: u32,
    pub height: u32,
    #[serde(skip)]
    pub inspected: bool,
    /// CC-33. Identity of the explicitly inspected bytes, never read from a list.
    #[serde(skip)]
    pub identity: Option<([u8; 32], u64)>,
    /// CC-35. Preserve the source ID independently of its current path.
    #[serde(skip)]
    pub source_id: Option<[u8; 32]>,
    #[serde(skip)]
    pub sampled_sha256: Option<[u8; 32]>,
    /// CC-35. A stat result is status information, never a read grant.
    #[serde(skip)]
    pub unavailable: Option<&'static str>,
}
impl Asset {
    pub fn name(&self) -> String {
        self.path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .chars()
            .filter(|v| !v.is_control())
            .collect()
    }
}
#[derive(Debug, Clone, Default)]
pub struct Session {
    pub file: Option<PathBuf>,
    /// CC-32 / CC-33. Only the current project and revision can accept edits.
    pub project: Option<(u128, u64)>,
    pub maintenance_pending: bool,
    /// CC-34. A one-time reopening status, never a grant to read media.
    pub job_notice: Option<&'static str>,
    /// CC-50. Open never inherits permission from a different project.
    pub approved: Arc<std::collections::BTreeMap<PathBuf, ([u8; 32], u64)>>,
    pub items: Assets,
    pub selected: Option<usize>,
    pub dirty: bool,
}
#[derive(Serialize, Deserialize)]
struct List {
    schema: String,
    items: Assets,
}
const FORMAT: &str = "nexyra/ccp-media-list/1";

/// CC-35. Detached, revision-bound candidate rows shown before any reassignment.
#[derive(Clone, Debug)]
pub struct RelinkFile {
    pub path: PathBuf,
    pub sha256: [u8; 32],
    pub bytes: u64,
    pub sampled_sha256: [u8; 32],
    pub metadata: Option<(String, u64, u32, u32)>,
    pub verified: bool,
}
#[derive(Clone, Debug)]
pub struct RelinkSource {
    pub id: [u8; 32],
    pub original: PathBuf,
    pub state: &'static str,
    pub candidates: Vec<RelinkFile>,
    pub selected: Option<usize>,
    pub notices: Vec<String>,
}
#[derive(Clone, Debug)]
pub struct RelinkPreview {
    pub project: (u128, u64),
    pub sources: Vec<RelinkSource>,
}
/// CC-36. Retain only the explicit portable-open inputs while dependencies
/// are resolved. The current editor session remains separate and untouched.
#[derive(Clone, Debug)]
pub struct PortableReview {
    pub bundle: (PathBuf, [u8; 32], u64),
    pub destination: PathBuf,
    pub originals: Vec<(PathBuf, [u8; 32], u64)>,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug)]
pub enum Change {
    Imported(Asset),
    Reopened(Session),
    Saved(Session),
    Edited(Session, &'static str),
    RelinkPreview(Arc<RelinkPreview>),
    PortableCreated(PathBuf, bool),
    PortableNeeds(Arc<PortableReview>),
    DependencyIssues(Arc<Vec<String>>),
    Cancelled,
}
pub type Reply = Result<Change, String>;

/// CC-08, CC-84. Local permission comes from the picker or an explicit drop.
/// Probe in a separate process, then commit in one update only on success.
pub fn inspect(path: PathBuf) -> Reply {
    let info = creator_probe::inspect(&path)?;
    Ok(Change::Imported(Asset {
        path,
        format: info.format,
        duration_ms: info.duration_ms,
        width: info.width,
        height: info.height,
        inspected: true,
        identity: None,
        source_id: None,
        sampled_sha256: None,
        unavailable: None,
    }))
}
/// CC-50. Decode the entire staged document before replacing the current list.
fn read_list(path: PathBuf) -> Reply {
    // CC-50.03–05. Bind Save only to an actual project file. Do not open
    // through a symlink that a later atomic replacement would overwrite.
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("ccplist"))
        || !path.symlink_metadata().is_ok_and(|m| m.is_file())
    {
        return Err("Choose a regular .ccplist project file.".into());
    }
    let file =
        std::fs::File::open(&path).map_err(|_| "Cannot open this list. Check file permissions.")?;
    let draft: List = serde_json::from_reader(std::io::BufReader::new(file))
        .map_err(|_| "This file is not a readable Content Creator Pro media list.")?;
    if draft.schema != FORMAT
        || draft.items.iter().any(|a| {
            a.path.as_os_str().is_empty() || a.duration_ms == 0 || (a.width == 0) != (a.height == 0)
        })
    {
        return Err("Unsupported or incomplete media list. Your current list is unchanged.".into());
    }
    Ok(Change::Reopened(Session {
        file: Some(path),
        items: draft.items,
        ..Session::default()
    }))
}
/// CC-32 / CC-50. Publish a synced sibling temporary file. Avoid truncating a
/// previous draft on failure. This is not a journal or the production store.
fn save_list(path: PathBuf, mut session: Session) -> Reply {
    let items = &session.items;
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("ccplist"))
    {
        return Err("Use a .ccplist filename to avoid overwriting a media file.".into());
    }
    if items.iter().any(|a| a.path == path) {
        return Err("Choose a separate file for the media list.".into());
    }
    // CC-50.03–05. Saving an active file may only extend the project we
    // opened. Imports append to the list. Refuse a missing, replaced or
    // divergent list rather than overwriting other work on the same path.
    {
        let Change::Reopened(existing) = read_list(path.clone())? else {
            return Err("Unable to verify the open project.".into());
        };
        let existing = existing.items;
        if existing.len() > items.len()
            || existing.iter().zip(items.iter()).any(|(old, current)| {
                old.path != current.path
                    || old.format != current.format
                    || old.duration_ms != current.duration_ms
                    || old.width != current.width
                    || old.height != current.height
            })
        {
            return Err("This project changed on disk. Its contents were preserved.".into());
        }
    }
    let mut file = tempfile::NamedTempFile::new_in(path.parent().ok_or("Invalid directory.")?)
        .map_err(|_| "Cannot create a temporary file here.")?;
    use std::io::Write;
    {
        let mut writer = std::io::BufWriter::new(&mut file);
        serde_json::to_writer_pretty(
            &mut writer,
            &List {
                schema: FORMAT.into(),
                items: items.clone(),
            },
        )
        .map_err(|_| "Cannot write the media list. Check the destination and file names.")?;
        writer
            .flush()
            .map_err(|_| "Could not complete saving the media list.")?;
    }
    file.as_file()
        .sync_all()
        .map_err(|_| "The write failed. Check free space.")?;
    file.persist(&path)
        .map_err(|_| "Cannot update the media list. Check permissions and retry.")?;
    session.dirty = false;
    Ok(Change::Saved(session))
}
pub enum Job {
    Import(Option<PathBuf>, Session),
    New,
    Open,
    Save(Session),
    Undo(Session),
    Redo(Session),
    /// CC-35. Preview first; only an explicit Apply writes the project.
    Locate(Session, usize),
    RelinkFolder(Session),
    ApplyRelink(Session, Arc<RelinkPreview>),
    /// CC-36. An empty selection is a project snapshot with external originals.
    Consolidate(Session, Vec<[u8; 32]>),
    ResolvePortable(Arc<PortableReview>),
}
/// CC-32 / CC-33 / CC-34 / CC-35 / CC-36 / CC-50 / CC-54. The native dialog runs asynchronously.
/// Hashing, snapshot recovery and commits stay off the window thread.
pub async fn handle(job: Job, context: Arc<creator_contracts::TaskContext>) -> Reply {
    use creator_contracts::{Failure, TaskContext, domain::*};
    use creator_storage::cc_032::save_transactional_snapshot;
    use sha2::{Digest as _, Sha256};
    use std::{
        hash::{BuildHasher, RandomState},
        io::{Read, Seek, SeekFrom},
        sync::atomic::Ordering,
    };

    let f = rfd::AsyncFileDialog::new();
    let pick = |h: rfd::FileHandle| h.path().to_owned();
    let target = match &job {
        Job::Import(Some(path), _) => Some(path.clone()),
        Job::Import(None, _) => f
            .add_filter("Media", &["mp4", "mov", "m4a", "wav"])
            .pick_file()
            .await
            .map(pick),
        Job::Open => f
            .set_title("Open Project")
            .add_filter("Content Creator Pro", &["ccp", "ccplist", "ccpbundle"])
            .pick_file()
            .await
            .map(pick),
        Job::Save(active) if active.file.is_some() => active.file.clone(),
        Job::Undo(active) | Job::Redo(active) => active.file.clone(),
        Job::Locate(_, _) => f.set_title("Locate Original").pick_file().await.map(pick),
        Job::RelinkFolder(_) => f.set_title("Relink Folder").pick_folder().await.map(pick),
        Job::ApplyRelink(active, _) => active.file.clone(),
        Job::Consolidate(_, _) => f
            .set_title("Save Portable Project")
            .set_file_name("Project.ccpbundle")
            .add_filter("Portable project", &["ccpbundle"])
            .save_file()
            .await
            .map(pick),
        Job::ResolvePortable(review) => Some(review.bundle.0.clone()),
        Job::Save(_) | Job::New => f
            .set_title("Save New Project")
            .set_file_name("Untitled.ccp")
            .add_filter("Content Creator Pro project", &["ccp"])
            .save_file()
            .await
            .map(pick),
    };
    let Some(mut path) = target else {
        return Ok(Change::Cancelled);
    };

    // CC-36. Pick a fresh project destination before staging the portable
    // document. Cancelling either picker leaves the live project untouched.
    let portable_destination = if matches!(job, Job::Open)
        && path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("ccpbundle"))
    {
        let Some(destination) = rfd::AsyncFileDialog::new()
            .set_title("Reopen Portable Project As")
            .set_file_name("Restored.ccp")
            .add_filter("Content Creator Pro project", &["ccp"])
            .save_file()
            .await
            .map(pick)
        else {
            return Ok(Change::Cancelled);
        };
        Some(destination)
    } else if let Job::ResolvePortable(review) = &job {
        Some(review.destination.clone())
    } else {
        None
    };
    let supplied_originals = if matches!(job, Job::ResolvePortable(_)) {
        let Some(files) = rfd::AsyncFileDialog::new()
            .set_title("Choose Required Originals")
            .pick_files()
            .await
        else {
            return Ok(Change::Cancelled);
        };
        files.into_iter().map(pick).collect::<Vec<_>>()
    } else {
        Vec::new()
    };

    tokio::task::spawn_blocking(move || {
        let ctx = context.as_ref();
        let check = || {
            if ctx.cancelled.load(Ordering::Acquire) {
                Err("Project action cancelled.".to_owned())
            } else {
                Ok(())
            }
        };
        check()?;
        let mut active = match &job {
            Job::Import(_, s) | Job::Save(s) | Job::Undo(s) | Job::Redo(s)
            | Job::Locate(s, _) | Job::RelinkFolder(s) | Job::ApplyRelink(s, _)
            | Job::Consolidate(s, _) => s.clone(),
            Job::Open | Job::New | Job::ResolvePortable(_) => Session::default(),
        };
        // CC-33 / CC-50. Read only an explicit picker or drop and the
        // authorized sources of an unsaved workspace, never stored paths.
        let verified_source = |path: &Path, previous: Option<&Asset>| -> Result<Asset, String> {
            check()?;
            if previous.is_some_and(|a| !a.inspected || a.identity.is_none() || a.path != path) {
                return Err("Select this original before creating a project.".into());
            }
            let unreadable = "Cannot read the selected media. Check the original and retry.";
            let mut file = std::fs::File::open(path).map_err(|_| unreadable)?;
            let before = file.metadata().map_err(|_| unreadable)?;
            if !before.is_file() || before.len() == 0 {
                return Err(unreadable.into());
            }
            let mut asset = match previous {
                Some(a) => a.clone(),
                None => {
                    let Change::Imported(a) = inspect(path.to_owned())? else {
                        return Err(unreadable.into());
                    };
                    a
                }
            };
            let mut hash = Sha256::new();
            let mut block = vec![0; 256 * 1024];
            let mut remaining = before.len();
            while remaining != 0 {
                check()?;
                let n = remaining.min(block.len() as u64) as usize;
                file.read_exact(&mut block[..n]).map_err(|_| unreadable)?;
                hash.update(&block[..n]);
                remaining -= n as u64;
            }
            // CC-35.03. Persist the same bounded sample fingerprint used by
            // relinking. Old documents without it retain full-digest checks.
            let window = before.len().min(65_536);
            let mut offsets = [0, (before.len() - window) / 2, before.len() - window].to_vec();
            offsets.sort_unstable();
            offsets.dedup();
            let mut sample = Sha256::new();
            sample.update(b"ccp-media-samples/1\0");
            sample.update(before.len().to_le_bytes());
            for offset in offsets {
                check()?;
                file.seek(SeekFrom::Start(offset)).map_err(|_| unreadable)?;
                file.read_exact(&mut block[..window as usize]).map_err(|_| unreadable)?;
                sample.update(offset.to_le_bytes());
                sample.update(window.to_le_bytes());
                sample.update(&block[..window as usize]);
            }
            let after = path.metadata().map_err(|_| unreadable)?;
            if after.len() != before.len() || after.modified().ok() != before.modified().ok() {
                return Err("Media changed during import. Select it again.".into());
            }
            let identity = (hash.finalize().into(), before.len());
            if asset.identity.is_some_and(|stored| stored != identity) {
                return Err(
                    "An imported source changed. Import that file again before saving.".into(),
                );
            }
            asset.identity = Some(identity);
            asset.source_id = Some(asset.source_id.unwrap_or(identity.0));
            asset.sampled_sha256 = Some(sample.finalize().into());
            asset.unavailable = None;
            Ok(asset)
        };

        // CC-36. Read only the bundle and originals explicitly chosen for
        // this open. Validate stable bytes before handing the grants to storage.
        let hash_file = |path: &Path| -> Result<FileRecord, String> {
            check()?;
            let fail = "A selected file is missing, inaccessible or changed. Choose it again.";
            let before = path.symlink_metadata().map_err(|_| fail)?;
            if !before.is_file() || before.len() == 0 {
                return Err(fail.into());
            }
            let mut file = std::fs::File::open(path).map_err(|_| fail)?;
            let stable = |other: &std::fs::Metadata| {
                if !other.is_file() || other.len() != before.len()
                    || other.modified().ok() != before.modified().ok()
                {
                    return false;
                }
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    if other.dev() != before.dev() || other.ino() != before.ino()
                        || other.ctime() != before.ctime() || other.ctime_nsec() != before.ctime_nsec()
                    {
                        return false;
                    }
                }
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if (other.file_attributes() | before.file_attributes()) & 0x400 != 0
                        || other.creation_time() != before.creation_time()
                    {
                        return false;
                    }
                }
                true
            };
            if !stable(&file.metadata().map_err(|_| fail)?) {
                return Err(fail.into());
            }
            let mut hash = Sha256::new();
            let mut buffer = [0u8; 65_536];
            let mut remaining = before.len();
            while remaining > 0 {
                check()?;
                let count = remaining.min(buffer.len() as u64) as usize;
                file.read_exact(&mut buffer[..count]).map_err(|_| fail)?;
                hash.update(&buffer[..count]);
                remaining -= count as u64;
            }
            if !stable(&file.metadata().map_err(|_| fail)?)
                || !stable(&path.symlink_metadata().map_err(|_| fail)?)
            {
                return Err(fail.into());
            }
            Ok(FileRecord { path: path.to_owned(), sha256: hash.finalize().into(), bytes: before.len() })
        };
        let mut portable_update = None;
        if let Some(mut destination) = portable_destination {
            if destination.extension().is_none() {
                destination.set_extension("ccp");
            }
            if !destination.extension().is_some_and(|e| e.eq_ignore_ascii_case("ccp")) {
                return Err("Choose an unused .ccp name for the restored project.".into());
            }
            let bundle = if let Job::ResolvePortable(review) = &job {
                FileRecord { path: review.bundle.0.clone(), sha256: review.bundle.1, bytes: review.bundle.2 }
            } else {
                hash_file(&path)?
            };
            let mut originals = if let Job::ResolvePortable(review) = &job {
                review.originals.iter().map(|(path, sha256, bytes)| FileRecord {
                    path: path.clone(), sha256: *sha256, bytes: *bytes
                }).collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            let mut chosen = Vec::with_capacity(supplied_originals.len());
            for original in supplied_originals {
                check()?;
                chosen.push(hash_file(&original)?);
            }
            // CC-36.06. A new explicit selection resolves an earlier
            // ambiguous identity. Preserve duplicates within this new batch
            // so storage can still require the user to choose one location.
            originals.retain(|old| !chosen.iter().any(|new| new.path == old.path
                || (new.bytes == old.bytes && new.sha256 == old.sha256)));
            originals.extend(chosen);
            let result = creator_storage::cc_036::consolidate_portable_project(
                ctx,
                PortableCommand::Open { bundle: &bundle, originals: &originals },
                &destination,
            ).map_err(|failure| match failure {
                Failure::Cancelled(_) => "Portable open cancelled.",
                Failure::Invalid(_) => "This bundle is corrupt, unsafe, or the destination is already in use. The active project was kept.",
                _ => "Could not reopen the portable project. Check the selected files, destination and free space.",
            })?;
            match result {
                PortableResult::NeedsDependencies(issues) => return Ok(Change::PortableNeeds(Arc::new(PortableReview {
                    bundle: (bundle.path, bundle.sha256, bundle.bytes),
                    destination,
                    originals: originals.into_iter().map(|file| (file.path, file.sha256, file.bytes)).collect(),
                    issues,
                }))),
                PortableResult::Ready { file, project: Some(mut update), maintenance_pending } => {
                    path = file.path;
                    // These files were just verified and materialized under
                    // the explicit portable-open grant, not read from a path list.
                    active.approved = Arc::new(update.project.media.iter().map(|source| (
                        source.original.path.clone(), (source.original.sha256, source.original.bytes)
                    )).collect());
                    update.maintenance_pending |= maintenance_pending;
                    portable_update = Some(update);
                }
                PortableResult::Ready { project: None, .. } => return Err("Portable project was not reopened.".into()),
            }
        }
        // CC-35.02, .04–06. Preview and commit are distinct commands. Both
        // bind to the same durable revision and perform every read off the UI.
        let mut relinked = Vec::new();
        if matches!(job, Job::Locate(..) | Job::RelinkFolder(_) | Job::ApplyRelink(..) | Job::Consolidate(..)) {
            let store = active.file.as_ref().ok_or("Save a named project before relinking or consolidating.")?;
            let project_key = active.project.ok_or("Use a .ccp project for relinking and portable snapshots.")?;
            let current = save_transactional_snapshot(ctx, ProjectCommand::Open, store)
                .map_err(|_| "The project changed or is unavailable. Reopen it before continuing.")?;
            let project = current.project;
            if matches!(job, Job::Consolidate(..)) {
                if path.extension().is_none() {
                    path.set_extension("ccpbundle");
                }
                if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("ccpbundle")) {
                    return Err("Use a .ccpbundle filename for a portable project.".into());
                }
                let Job::Consolidate(_, ids) = &job else {
                    return Err("No portable selection was supplied.".into());
                };
                let selected = ids.iter().copied().map(SourceId).collect::<Vec<_>>();
                return match creator_storage::cc_036::consolidate_portable_project(
                    ctx, PortableCommand::Create { snapshot: &project, selected: &selected }, &path,
                ) {
                    Ok(PortableResult::Ready { file, maintenance_pending, .. }) => Ok(Change::PortableCreated(file.path, maintenance_pending)),
                    Ok(PortableResult::NeedsDependencies(issues)) => Ok(Change::DependencyIssues(Arc::new(issues))),
                    Err(Failure::Cancelled(_)) => Ok(Change::Cancelled),
                    Err(Failure::Invalid(_)) => Err("A source changed, a dependency is invalid, or the destination exists. Nothing was overwritten.".into()),
                    Err(_) => Err("Could not create the portable project. Check originals, permissions and free space.".into()),
                };
            }
            if let Job::ApplyRelink(_, preview) = &job {
                if project_key != preview.project {
                    return Err("The project changed since this preview. Search again before applying.".into());
                }
                for item in &preview.sources {
                    let Some(index) = item.selected else { continue };
                    check()?;
                    let candidate = item.candidates.get(index).ok_or("Invalid relink selection.")?;
                    let original = project.media.iter().find(|media| media.id.0 == item.id)
                        .ok_or("The source is no longer in the project.")?;
                    if original.original.path != item.original {
                        return Err("The original reference changed. Search again before applying.".into());
                    }
                    let candidate = RelinkCandidate {
                        original_id: original.id,
                        file: FileRecord { path: candidate.path.clone(), sha256: candidate.sha256, bytes: candidate.bytes },
                        metadata: candidate.metadata.as_ref().map(|(format, duration_ms, width, height)| MediaMetadata {
                            format: format.clone(), duration_ms: *duration_ms, width: *width, height: *height,
                        }),
                        sampled_sha256: candidate.sampled_sha256,
                        verified: candidate.verified,
                    };
                    let report = creator_storage::cc_035::relink_by_digest(ctx, original, RelinkAction::Verify(&candidate))
                        .map_err(|error| match error {
                            Failure::Cancelled(_) => "Relink cancelled.",
                            _ => "A selected original changed or became inaccessible. Search again; no edit was committed.",
                        })?;
                    let replacement = report.replacement.ok_or_else(|| {
                        if report.notices.is_empty() {
                            "A selected original could not be verified. No edit was committed.".to_owned()
                        } else {
                            report.notices.join("\n")
                        }
                    })?;
                    Arc::make_mut(&mut active.approved).insert(
                        replacement.original.path.clone(),
                        (replacement.original.sha256, replacement.original.bytes),
                    );
                    relinked.push(replacement);
                }
                if relinked.is_empty() {
                    return Err("Choose at least one verified candidate before applying.".into());
                }
                path = store.clone();
            } else {
                let selected = if let Job::Locate(_, index) = &job {
                    Some(active.items.get(*index).and_then(|asset| asset.source_id)
                        .ok_or("Select a project source to locate.")?)
                } else {
                    None
                };
                let mut sources = Vec::new();
                for original in &project.media {
                    if selected.is_some_and(|id| original.id.0 != id) {
                        continue;
                    }
                    check()?;
                    let action = if matches!(job, Job::Locate(..)) { RelinkAction::Locate(&path) } else { RelinkAction::Folder(&path) };
                    let report = creator_storage::cc_035::relink_by_digest(ctx, original, action)
                        .map_err(|error| match error {
                            Failure::Cancelled(_) => "Relink search cancelled.",
                            _ => "Could not search this location. Check the drive and permissions.",
                        })?;
                    let state = match report.state {
                        RelinkState::Ready => "Original available",
                        RelinkState::Missing => "Original missing",
                        RelinkState::Changed => "Content changed",
                        RelinkState::Inaccessible => "File inaccessible",
                        RelinkState::Ambiguous => "Multiple matches — choose one",
                        RelinkState::Matched => "Verified match",
                    };
                    let candidates = report.candidates.into_iter().map(|candidate| RelinkFile {
                        path: candidate.file.path,
                        sha256: candidate.file.sha256,
                        bytes: candidate.file.bytes,
                        sampled_sha256: candidate.sampled_sha256,
                        metadata: candidate.metadata.map(|m| (m.format, m.duration_ms, m.width, m.height)),
                        verified: candidate.verified,
                    }).collect::<Vec<_>>();
                    let selection = if candidates.len() == 1 && candidates[0].verified
                        && matches!(report.state, RelinkState::Matched)
                    { Some(0) } else { None };
                    sources.push(RelinkSource {
                        id: original.id.0, original: original.original.path.clone(), state,
                        candidates, selected: selection, notices: report.notices,
                    });
                }
                if sources.is_empty() {
                    return Err("There are no project sources to relink.".into());
                }
                return Ok(Change::RelinkPreview(Arc::new(RelinkPreview { project: project_key, sources })));
            }
        }

        let mut imported = None;
        if matches!(job, Job::Import(..)) {
            if active.file.is_some() && active.project.is_none() {
                // CC-50.03 / CC-52.04 / CC-84.06. Only an explicit reimport
                // grants a legacy entry playback access. Stored paths do not.
                return verified_source(&path, None).map(Change::Imported);
            }
            let asset = verified_source(&path, None)?;
            let identity = asset
                .identity
                .ok_or("Could not verify the selected source.")?;
            if active
                .items
                .iter()
                .any(|a| a.identity == Some(identity) && a.path != path)
            {
                return Err(
                    "Already imported from a different path. The original was kept.".into(),
                );
            }
            let Some(store) = active.file.clone() else {
                return Ok(Change::Imported(asset));
            };
            Arc::make_mut(&mut active.approved).insert(path, identity);
            imported = Some(asset);
            path = store;
        }

        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("ccplist"))
        {
            return match job {
                Job::Open => read_list(path),
                Job::Save(_) if active.file.is_some() && active.project.is_none() => {
                    save_list(path, active)
                }
                _ => Err("Choose a new .ccp project file.".into()),
            };
        }
        let creating = matches!(job, Job::Save(_) | Job::New) && active.file.is_none();
        if creating && path.extension().is_none() {
            path.set_extension("ccp");
        }
        if !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("ccp"))
        {
            return Err("Choose a .ccp project file.".into());
        }
        // The writer repeats this check under its lock and publishes
        // without overwriting even if another process wins the race.
        if creating
            && path
                .try_exists()
                .map_err(|_| "Cannot inspect this destination.")?
        {
            return Err("A project already exists here. Choose a new name.".into());
        }
        let source = |a: &Asset| -> Result<MediaSource, String> {
            let (sha256, bytes) = a.identity.ok_or("Import this source before saving it.")?;
            Ok(MediaSource {
                id: SourceId(a.source_id.unwrap_or(sha256)),
                original: FileRecord {
                    path: a.path.clone(),
                    sha256,
                    bytes,
                },
                // The container probe does not claim a track inventory.
                streams: Vec::new(),
                metadata: Some(MediaMetadata {
                    format: a.format.clone(),
                    duration_ms: a.duration_ms,
                    width: a.width,
                    height: a.height,
                }),
                sampled_sha256: a.sampled_sha256,
            })
        };
        let result = if let Some(update) = portable_update {
            Ok(update)
        } else if creating {
            // CC-32 / CC-50. Use independent identities even for empty projects.
            let seed = RandomState::new();
            let high = seed.hash_one((&path, 0_u8));
            let low = seed.hash_one((&path, 1_u8));
            let project_id = ((u128::from(high) << 64) | u128::from(low)).to_string();
            let media = active
                .items
                .iter()
                .map(|a| source(&verified_source(&a.path, Some(a))?))
                .collect::<Result<Vec<_>, _>>()?;
            let initial = ProjectSnapshot {
                project_id,
                revision: Revision(0),
                settings: ProjectSettings {
                    intent: Default::default(),
                    timeline_rate: Rate {
                        numerator: NonZeroU32::new(60).unwrap(),
                        denominator: NonZeroU32::MIN,
                    },
                    audio_rate: NonZeroU32::new(48_000).unwrap(),
                    layouts: Vec::new(),
                },
                media,
                clips: Vec::new(),
                attachments: Vec::new(),
                maps: Vec::new(),
                graphics: Vec::new(),
                audio: Vec::new(),
                dependencies: Vec::new(),
                dependency_versions: Vec::new(),
            };
            save_transactional_snapshot(&ctx, ProjectCommand::Create(&initial), &path)
        } else if matches!(job, Job::Open | Job::Save(_)) {
            // Named project commands commit immediately. Recheck the durable
            // head on explicit Save without reconstructing it from UI fields.
            save_transactional_snapshot(&ctx, ProjectCommand::Open, &path)
        } else {
            let expected = Revision(ctx.revision.ok_or("Open the project before editing.")?);
            let plan;
            let action = match &job {
                Job::Undo(_) => EditAction::Undo,
                Job::Redo(_) => EditAction::Redo,
                Job::ApplyRelink(..) => EditAction::Relink(&relinked),
                Job::Import(..) => {
                    plan = EditPlan {
                        expected,
                        media: vec![source(imported.as_ref().ok_or("No media selected.")?)?],
                        removed: Vec::new(),
                        upsert: Vec::new(),
                        links: Vec::new(),
                        overlays: Vec::new(),
                        audio: Vec::new(),
                        warnings: Vec::new(),
                    };
                    EditAction::Apply(&plan)
                }
                _ => return Err("No project edit selected.".into()),
            };
            let request = EditRequest {
                expected,
                action,
                scope: &Selection::WholeVideo,
                locked: &[],
                audio_locked: false,
                retention: HistoryRetention::KeepAll,
            };
            save_transactional_snapshot(&ctx, ProjectCommand::Edit(&request), &path)
        };
        let update = result.map_err(|error| match error {
            Failure::Unavailable("CC-33") if matches!(job, Job::Undo(_) | Job::Redo(_)) => {
                "There are no more edits in this direction."
            }
            Failure::Invalid(_) if creating => "Choose an unused .ccp name on a local drive.",
            Failure::Invalid(_) => {
                "The project changed or is invalid. Reopen a valid project to continue."
            }
            Failure::Cancelled(_) => "Project action cancelled.",
            _ => "Project unavailable. Check file permissions and free space, then retry.",
        })?;
        let project = update.project;
        let id = project
            .project_id
            .parse::<u128>()
            .map_err(|_| "Unsupported project identity.")?;
        if id.to_string() != project.project_id {
            return Err("Unsupported project identity.".into());
        }
        active.project = Some((id, project.revision.0));
        // CC-34.03–04. Only inspect job metadata here. Reclaiming an
        // expired attempt requires the source grant from a fresh import.
        // Failure to read the queue must not hide a valid document.
        if matches!(job, Job::Open | Job::ResolvePortable(_)) {
            let owner = TaskContext {
                project: Some(id),
                revision: Some(project.revision.0),
                ..TaskContext::default()
            };
            active.job_notice = match creator_storage::cc_034::recover_expired_jobs(
                &owner,
                &path,
                std::time::SystemTime::now(),
                JobAction::Inspect,
            ) {
                Ok(jobs)
                    if jobs.iter().any(|j| {
                        j.handle.revision == project.revision
                            && j.scope == "analysis:whole-source"
                            && matches!(
                                j.state,
                                JobState::Queued | JobState::Running | JobState::Failed
                            )
                    }) =>
                {
                    Some("Unfinished analysis. Import the original again to retry.")
                }
                Ok(_) => None,
                Err(_) => Some("Project opened. Reopen to retry reading background jobs."),
            };
        }
        active.file = Some(path);
        active.dirty = false;
        active.maintenance_pending = update.maintenance_pending;
        if matches!(job, Job::Save(_)) {
            if creating {
                active.approved = Arc::new(
                    active
                        .items
                        .iter()
                        .filter_map(|a| a.identity.map(|identity| (a.path.clone(), identity)))
                        .collect(),
                );
            }
            return Ok(Change::Saved(active));
        }
        // CC-50.06. Rebuild the view from the committed head only. An
        // imported path must match both the authorized path and digest.
        let selected = imported
            .as_ref()
            .or_else(|| active.selected.and_then(|i| active.items.get(i)));
        let mut items = Vec::with_capacity(project.media.len());
        let mut selection = None;
        // CC-35.06. A cancellation arriving after the transaction committed
        // cannot hide its new head from the editor. Inspect only local status
        // while constructing the already committed response.
        let status_context = TaskContext {
            project: Some(id),
            revision: Some(project.revision.0),
            ..TaskContext::default()
        };
        for media in project.media {
            // CC-35.01. Missing status never removes the saved reference and
            // does not grant the UI permission to inspect the file's contents.
            let unavailable = match creator_storage::cc_035::relink_by_digest(&status_context, &media, RelinkAction::Inspect) {
                Ok(report) => match report.state {
                    RelinkState::Ready | RelinkState::Matched => None,
                    RelinkState::Missing => Some("Missing original"),
                    RelinkState::Changed => Some("Original changed"),
                    RelinkState::Inaccessible => Some("Original inaccessible"),
                    RelinkState::Ambiguous => Some("Original needs review"),
                },
                Err(_) => Some("Original unavailable"),
            };
            let original = media.original;
            let identity = (original.sha256, original.bytes);
            let inspected = active.approved.get(&original.path) == Some(&identity);
            if selected.is_some_and(|a| a.source_id == Some(media.id.0)
                || (a.path == original.path && a.identity == Some(identity))) {
                selection = Some(items.len());
            }
            let metadata = media.metadata;
            items.push(Asset {
                path: original.path,
                inspected,
                identity: Some(identity),
                source_id: Some(media.id.0),
                sampled_sha256: media.sampled_sha256,
                unavailable,
                width: metadata.as_ref().map_or(0, |m| m.width),
                height: metadata.as_ref().map_or(0, |m| m.height),
                duration_ms: metadata.as_ref().map_or(0, |m| m.duration_ms),
                format: metadata.map_or_else(String::new, |m| m.format),
            });
        }
        // CC-50.06. Opening a document never selects an arbitrary source.
        // A successful history change may keep the previous selection.
        active.selected = if matches!(job, Job::Open | Job::New | Job::ResolvePortable(_)) {
            None
        } else {
            selection.or_else(|| items.len().checked_sub(1))
        };
        active.items = Arc::new(items);
        match job {
            Job::Open | Job::New | Job::ResolvePortable(_) => Ok(Change::Reopened(active)),
            Job::Undo(_) => Ok(Change::Edited(active, "Edit undone")),
            Job::Redo(_) => Ok(Change::Edited(active, "Edit restored")),
            Job::ApplyRelink(..) => Ok(Change::Edited(active, "Originals relinked. Undo restores the previous references.")),
            _ => Ok(Change::Edited(active, "Project saved")),
        }
    })
    .await
    .map_err(|_| "Project operation interrupted. Reopen to verify the last commit.".to_owned())?
}
