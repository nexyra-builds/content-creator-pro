//! CC-36 · Create and reopen portable project bundles
//! Assignment: planning/tickets/CC-36.md
//! Prerequisites: CC-32, CC-35

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-36 · Create and reopen portable project bundles
///
/// Consolidate the current revision and allowed assets into a relocatable project using transactionally consistent backing data.
///
/// A collaborator can reopen the project offline on another platform, retaining timing, effects, media identity and credits.
///
/// # Implementation checklist
/// - [ ] `CC-36.01` Offer snapshot and consolidation of selected originals with relative references.
/// - [ ] `CC-36.02` Bundle subtitles, source graphics, allowed fonts, animation sources, credits and dependency versions.
/// - [ ] `CC-36.03` Capture a consistent database backup and hash manifest.
/// - [ ] `CC-36.04` Exclude credentials, host-specific paths and regenerated caches.
/// - [ ] `CC-36.05` Reject traversal, unsafe symlinks and corrupt contents.
/// - [ ] `CC-36.06` Report missing or unlicensed dependencies before switching projects.
///
/// # Required behavior and failure handling
/// Transfer Linux to Windows to macOS and compare edits, links and export. Attempt import with a path escape and broken hash. Confirm no extraction outside the destination and no live-project replacement.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn consolidate_portable_project(
    ctx: &TaskContext,
    command: PortableCommand<'_>,
    destination: &Path,
) -> Result<PortableResult, Failure> {
    use rusqlite::{Connection, OpenFlags, TransactionBehavior, params};
    use sha2::{Digest as _, Sha256};
    use std::{
        collections::{BTreeMap, BTreeSet},
        fs,
        io::{Read, Write},
        path::Component,
        sync::atomic::Ordering,
    };

    const INVALID: Failure = Failure::Invalid("CC-36");
    const IO: Failure = Failure::Unavailable("CC-36");
    const CANCELLED: Failure = Failure::Cancelled("CC-36");
    const BLOCK: usize = 64 * 1024;
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(CANCELLED)
        } else {
            Ok(())
        }
    };
    let storage = |e| match e {
        Failure::Cancelled(_) => CANCELLED,
        Failure::Invalid(_) => INVALID,
        _ => IO,
    };
    let sql = |e| match e {
        rusqlite::Error::QueryReturnedNoRows | rusqlite::Error::InvalidColumnType(..) => INVALID,
        _ => IO,
    };
    check()?;

    // CC-36.04–05. Refuse links at every filesystem boundary. Stored names
    // are never treated as OS paths until the whole manifest is validated.
    let inspect = |path: &Path, directory: bool| -> Result<fs::Metadata, Failure> {
        if path.as_os_str().is_empty() || path.components().any(|part| part == Component::ParentDir)
        {
            return Err(INVALID);
        }
        let mut leaf = None;
        for part in path
            .ancestors()
            .filter(|p| !p.as_os_str().is_empty())
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
        {
            check()?;
            let meta = part.symlink_metadata().map_err(|_| IO)?;
            if meta.is_symlink()
                || (if part == path && !directory {
                    !meta.is_file()
                } else {
                    !meta.is_dir()
                })
            {
                return Err(INVALID);
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if meta.file_attributes() & 0x400 != 0 {
                    return Err(INVALID);
                }
            }
            leaf = Some(meta);
        }
        leaf.ok_or(INVALID)
    };
    let portable_path = |path: &Path| -> Result<String, Failure> {
        let text = path.to_str().ok_or(INVALID)?;
        if text.is_empty()
            || text.contains(['\\', ':', '<', '>', '"', '|', '?', '*'])
            || text.chars().any(char::is_control)
            || path.is_absolute()
            || path
                .components()
                .any(|p| !matches!(p, Component::Normal(_)))
        {
            return Err(INVALID);
        }
        for part in text.split('/') {
            let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
            if part.is_empty()
                || part == "."
                || part == ".."
                || part.ends_with(['.', ' '])
                || matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
                || ((stem.starts_with("COM") || stem.starts_with("LPT"))
                    && stem.len() == 4
                    && stem.as_bytes()[3].is_ascii_digit())
            {
                return Err(INVALID);
            }
        }
        Ok(text.to_owned())
    };
    let hex = |hash: Digest| -> String { hash.iter().map(|v| format!("{v:02x}")).collect() };
    let name = destination.file_name().ok_or(INVALID)?;
    portable_path(Path::new(name))?;
    let dir = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let directory = inspect(dir, true)?;
    let parent = dir.canonicalize().map_err(|_| IO)?;
    let target = parent.join(name);
    let vacant = || -> Result<(), Failure> {
        let current = inspect(dir, true)?;
        if dir.canonicalize().map_err(|_| IO)? != parent {
            return Err(INVALID);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if directory.dev() != current.dev() || directory.ino() != current.ino() {
                return Err(INVALID);
            }
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if directory.creation_time() != current.creation_time() {
                return Err(INVALID);
            }
        }
        for suffix in ["", "-journal", "-wal", "-shm", ".writer"] {
            let mut path = target.as_os_str().to_owned();
            path.push(suffix);
            match fs::symlink_metadata(path) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(_) => return Err(IO),
                Ok(_) => return Err(INVALID),
            }
        }
        Ok(())
    };
    vacant()?;
    let mut builder = tempfile::Builder::new();
    builder.prefix(".cc-36-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    let private = builder.tempdir_in(&parent).map_err(|_| IO)?;
    let flags = OpenFlags::SQLITE_OPEN_NOFOLLOW | OpenFlags::SQLITE_OPEN_PRIVATE_CACHE;

    // CC-36.03, .05. Pin and stream an authorized input, checking the
    // same open file and directory entry both before and after the read.
    let stream_file = |record: &FileRecord,
                       consume: &mut dyn FnMut(&[u8]) -> Result<(), Failure>|
     -> Result<(), Failure> {
        check()?;
        let before = inspect(&record.path, false)?;
        let stable = |meta: fs::Metadata| -> Result<(), Failure> {
            if !meta.is_file()
                || meta.len() != record.bytes
                || meta.modified().ok() != before.modified().ok()
            {
                return Err(INVALID);
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if meta.dev() != before.dev()
                    || meta.ino() != before.ino()
                    || meta.ctime() != before.ctime()
                    || meta.ctime_nsec() != before.ctime_nsec()
                {
                    return Err(INVALID);
                }
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if meta.file_attributes() & 0x400 != 0
                    || meta.creation_time() != before.creation_time()
                {
                    return Err(INVALID);
                }
            }
            Ok(())
        };
        stable(before.clone())?;
        let mut options = fs::OpenOptions::new();
        options.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.custom_flags(0x0020_0000); // FILE_FLAG_OPEN_REPARSE_POINT
        }
        let mut file = options.open(&record.path).map_err(|_| IO)?;
        stable(file.metadata().map_err(|_| IO)?)?;
        let mut hash = Sha256::new();
        let mut remaining = record.bytes;
        let mut buffer = [0u8; BLOCK];
        while remaining != 0 {
            check()?;
            let n = remaining.min(BLOCK as u64) as usize;
            file.read_exact(&mut buffer[..n]).map_err(|_| IO)?;
            hash.update(&buffer[..n]);
            consume(&buffer[..n])?;
            remaining -= n as u64;
        }
        stable(file.metadata().map_err(|_| IO)?)?;
        stable(inspect(&record.path, false)?)?;
        if hash.finalize()[..] != record.sha256 {
            return Err(INVALID);
        }
        check()
    };
    let file_record = |path: &Path, stage: Option<&mut fs::File>| -> Result<Option<FileRecord>, Failure> {
        check()?;
        let before = inspect(path, false)?;
        // CC-36.03 / .05. Hash the pinned output once. The old second
        // full read only repeated this digest; retain its handle/path
        // stability checks without rereading an entire media packet.
        let stable = |meta: fs::Metadata| -> Result<(), Failure> {
            if !meta.is_file()
                || meta.len() != before.len()
                || meta.modified().ok() != before.modified().ok()
            {
                return Err(INVALID);
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if meta.dev() != before.dev()
                    || meta.ino() != before.ino()
                    || meta.ctime() != before.ctime()
                    || meta.ctime_nsec() != before.ctime_nsec()
                {
                    return Err(INVALID);
                }
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if meta.file_attributes() & 0x400 != 0
                    || meta.creation_time() != before.creation_time()
                {
                    return Err(INVALID);
                }
            }
            Ok(())
        };
        let mut options = fs::OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.custom_flags(0x0020_0000);
        }
        let mut file = options.open(path).map_err(|_| IO)?;
        stable(file.metadata().map_err(|_| IO)?)?;
        if let Some(copy) = stage {
            // Limit each copy for cancellation, allowing kernel-assisted
            // transfer where available. Hash the sealed private image below.
            let mut remaining = before.len();
            while remaining > 0 {
                check()?;
                let n = remaining.min(8 << 20);
                if std::io::copy(&mut Read::by_ref(&mut file).take(n), copy)
                    .map_err(|_| IO)? != n
                {
                    return Err(INVALID);
                }
                remaining -= n;
            }
            stable(file.metadata().map_err(|_| IO)?)?;
            stable(inspect(path, false)?)?;
            return Ok(None);
        }
        let mut hash = Sha256::new();
        let mut buffer = [0u8; BLOCK];
        let mut remaining = before.len();
        while remaining > 0 {
            check()?;
            let n = remaining.min(BLOCK as u64) as usize;
            file.read_exact(&mut buffer[..n]).map_err(|_| IO)?;
            hash.update(&buffer[..n]);
            remaining -= n as u64;
        }
        stable(file.metadata().map_err(|_| IO)?)?;
        stable(inspect(path, false)?)?;
        check()?;
        Ok(Some(FileRecord {
            path: path.to_path_buf(),
            sha256: hash.finalize().into(),
            bytes: before.len(),
        }))
    };

    // CC-36.02, .04, .06. Credits and pins are document data, never
    // executable instructions. Reject private/credential-bearing source
    // locations instead of serializing local user paths or URL secrets.
    let dependencies = |model: &ProjectSnapshot| -> Result<Vec<String>, Failure> {
        let mut issues = Vec::new();
        let mut names = BTreeSet::new();
        for item in &model.dependencies {
            check()?;
            let name = portable_path(&item.logical_path)?;
            if !names.insert(name.to_lowercase())
                || item.credit.work != item.file.sha256
                || item.version.as_ref().is_some_and(|v| v.trim().is_empty())
            {
                return Err(INVALID);
            }
            if !item.redistributable || item.credit.license.trim().is_empty() {
                issues.push(format!("Redistribution permission is missing: {name}"));
            }
            let source = item.credit.source.trim();
            if !source.is_empty() {
                let address = source
                    .strip_prefix("https://")
                    .or_else(|| source.strip_prefix("http://"))
                    .ok_or(INVALID)?;
                let host = address.split('/').next().ok_or(INVALID)?;
                if host.is_empty()
                    || source.contains(['@', '?', '#', '\\'])
                    || source.chars().any(char::is_control)
                {
                    return Err(INVALID);
                }
            }
        }
        let mut versions = BTreeSet::new();
        for pin in &model.dependency_versions {
            check()?;
            if pin.name.trim().is_empty()
                || pin.version.trim().is_empty()
                || !versions.insert(pin.name.to_lowercase())
                || pin.name.contains(['/', '\\', ':'])
                || pin.version.contains(['/', '\\', ':'])
                || pin.name.chars().any(char::is_control)
                || pin.version.chars().any(char::is_control)
            {
                return Err(INVALID);
            }
        }
        for layout in &model.settings.layouts {
            if matches!(layout.style.background, Background::Wallpaper(_)) {
                issues.push(
                    "A wallpaper requires a source asset and redistribution permission.".into(),
                );
            }
        }
        Ok(issues)
    };

    // All generated keys are relative and platform independent. Keep
    // authored dependency filenames and directories so imports in a
    // multi-file animation continue to resolve after relocation.
    type Manifest = BTreeMap<String, (u64, Digest, bool)>;
    let inventory = |model: &ProjectSnapshot| -> Result<BTreeMap<String, (u64, Digest)>, Failure> {
        let mut expected = BTreeMap::new();
        let mut names = BTreeSet::new();
        for media in &model.media {
            check()?;
            let key = format!("media/{}", hex(media.original.sha256));
            if portable_path(&media.original.path)? != key
                || media.original.bytes == 0
                || media.streams.iter().any(|s| s.device.is_some())
                || expected
                    .insert(key, (media.original.bytes, media.original.sha256))
                    .is_some_and(|prior| prior != (media.original.bytes, media.original.sha256))
            {
                return Err(INVALID);
            }
        }
        for item in &model.dependencies {
            check()?;
            let key = format!("dependencies/{}", portable_path(&item.logical_path)?);
            if portable_path(&item.file.path)? != key
                || !names.insert(key.to_lowercase())
                || expected
                    .insert(key, (item.file.bytes, item.file.sha256))
                    .is_some()
            {
                return Err(INVALID);
            }
        }
        // File/directory collisions must fail before extraction, including
        // case-insensitive filesystems and arbitrary authored source trees.
        let folded: BTreeSet<String> = expected.keys().map(|k| k.to_lowercase()).collect();
        for key in &folded {
            let mut ancestor = Path::new(key).parent();
            while let Some(path) = ancestor {
                if folded.contains(path.to_str().ok_or(INVALID)?) {
                    return Err(INVALID);
                }
                ancestor = path.parent();
            }
        }
        Ok(expected)
    };

    let integrity = |db: &Connection| -> Result<(), Failure> {
        check()?;
        let health: String = db
            .query_row("PRAGMA integrity_check(1)", [], |r| r.get(0))
            .map_err(sql)?;
        let broken: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_foreign_key_check)",
                [],
                |r| r.get(0),
            )
            .map_err(sql)?;
        if health != "ok" || broken {
            return Err(INVALID);
        }
        // An imported file can omit a foreign-key declaration. Check
        // reachability explicitly rather than trusting its table DDL.
        let orphaned: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM bundle_blocks b LEFT JOIN bundle_manifest m ON m.path=b.path WHERE m.path IS NULL)",
            [], |r| r.get(0)).map_err(sql)?;
        if orphaned {
            return Err(INVALID);
        }
        check()
    };

    // CC-36.03, .05. Read only our declared tables and bounded blobs.
    // A foreign schema is never installed into the reopened project.
    let read_bundle = |path: &Path,
                       scratch: &Path,
                       extracting: bool|
     -> Result<(ProjectSnapshot, Manifest), Failure> {
        check()?;
        let db = Connection::open_with_flags(path, flags | OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(sql)?;
        db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON; PRAGMA mmap_size=2147483648;")
            .map_err(sql)?;
        let mode: String = db
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))
            .map_err(sql)?;
        let app: i32 = db
            .query_row("PRAGMA application_id", [], |r| r.get(0))
            .map_err(sql)?;
        let schema: i32 = db
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(sql)?;
        if !mode.eq_ignore_ascii_case("delete")
            || app != i32::from_be_bytes(*b"CCP2")
            || schema != 2
        {
            return Err(INVALID);
        }
        let required: BTreeSet<&str> = [
            "projects",
            "revisions",
            "journal",
            "bundle_info",
            "bundle_manifest",
            "bundle_blocks",
        ]
        .into_iter()
        .collect();
        let mut actual = BTreeSet::new();
        {
            let mut statement = db
                .prepare("SELECT type,name,tbl_name,sql FROM sqlite_schema")
                .map_err(sql)?;
            let mut rows = statement.query([]).map_err(sql)?;
            while let Some(row) = rows.next().map_err(sql)? {
                check()?;
                let kind: String = row.get(0).map_err(sql)?;
                let name: String = row.get(1).map_err(sql)?;
                let owner: String = row.get(2).map_err(sql)?;
                let declaration: Option<String> = row.get(3).map_err(sql)?;
                let expected = match name.as_str() {
                    "projects" => {
                        "CREATE TABLE projects(singleton INTEGER PRIMARY KEY CHECK(singleton=1),project_id TEXT NOT NULL UNIQUE,head TEXT NOT NULL,FOREIGN KEY(project_id,head) REFERENCES revisions(project_id,revision)) STRICT"
                    }
                    "revisions" => {
                        "CREATE TABLE revisions(project_id TEXT NOT NULL,revision TEXT NOT NULL,digest BLOB NOT NULL CHECK(length(digest)=32),document TEXT NOT NULL CHECK(json_valid(document)),PRIMARY KEY(project_id,revision)) STRICT"
                    }
                    "journal" => {
                        "CREATE TABLE journal(entry INTEGER PRIMARY KEY,project_id TEXT NOT NULL,revision TEXT NOT NULL,previous_revision TEXT,UNIQUE(project_id,revision),FOREIGN KEY(project_id,revision) REFERENCES revisions(project_id,revision),FOREIGN KEY(project_id,previous_revision) REFERENCES revisions(project_id,revision)) STRICT"
                    }
                    "bundle_info" => {
                        "CREATE TABLE bundle_info(singleton INTEGER PRIMARY KEY CHECK(singleton=1),version INTEGER NOT NULL CHECK(version=1),document_digest BLOB NOT NULL CHECK(length(document_digest)=32)) STRICT"
                    }
                    "bundle_manifest" => {
                        "CREATE TABLE bundle_manifest(path TEXT PRIMARY KEY,bytes TEXT NOT NULL,sha256 BLOB NOT NULL CHECK(length(sha256)=32),embedded INTEGER NOT NULL CHECK(embedded IN (0,1))) STRICT"
                    }
                    "bundle_blocks" => {
                        "CREATE TABLE bundle_blocks(path TEXT NOT NULL REFERENCES bundle_manifest(path),ordinal INTEGER NOT NULL CHECK(ordinal>=0),payload BLOB NOT NULL CHECK(length(payload)>0 AND length(payload)<=65536),PRIMARY KEY(path,ordinal)) STRICT, WITHOUT ROWID"
                    }
                    _ => "",
                };
                let normalize = |text: &str| -> String {
                    text.chars()
                        .filter(|c| !c.is_ascii_whitespace())
                        .flat_map(char::to_lowercase)
                        .collect()
                };
                // Reject altered CHECK expressions, generated columns,
                // collations, virtual tables and foreign schema objects
                // before any data or integrity query evaluates them.
                if kind == "table"
                    && !expected.is_empty()
                    && owner == name
                    && declaration
                        .as_deref()
                        .is_some_and(|s| normalize(s) == normalize(expected))
                {
                    actual.insert(name);
                } else if kind != "index"
                    || !name.starts_with("sqlite_autoindex_")
                    || !required.contains(owner.as_str())
                    || declaration.is_some()
                {
                    return Err(INVALID);
                }
            }
        }
        if actual.iter().map(String::as_str).collect::<BTreeSet<_>>() != required {
            return Err(INVALID);
        }
        if !extracting {
            integrity(&db)?;
        }
        let counts: (i64,i64,i64,i64) = db.query_row("SELECT (SELECT count(*) FROM projects),(SELECT count(*) FROM revisions),(SELECT count(*) FROM journal),(SELECT count(*) FROM bundle_info)", [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).map_err(sql)?;
        if counts != (1, 1, 1, 1) {
            return Err(INVALID);
        }
        let (project, revision, document, digest, version, tied): (String,String,String,Vec<u8>,i64,Vec<u8>) = db.query_row(
            "SELECT p.project_id,p.head,r.document,r.digest,b.version,b.document_digest FROM projects p JOIN revisions r ON r.project_id=p.project_id AND r.revision=p.head JOIN journal j ON j.project_id=p.project_id AND j.revision=p.head JOIN bundle_info b ON b.singleton=1 WHERE p.singleton=1 AND j.previous_revision IS NULL",
            [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))).map_err(sql)?;
        let hash: Digest = Sha256::digest(document.as_bytes()).into();
        if version != 1
            || digest.as_slice() != hash
            || tied.as_slice() != hash
            || ctx.project.is_some_and(|id| id.to_string() != project)
            || ctx.revision.is_some_and(|r| r.to_string() != revision)
        {
            return Err(INVALID);
        }
        // Copy data into a known schema before invoking the existing v2
        // decoder. No SQL statement from an imported schema executes here.
        let mut clean = Connection::open_with_flags(
            scratch,
            flags | OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
        )
        .map_err(sql)?;
        clean
            .execute_batch(
                "PRAGMA trusted_schema=OFF; PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;",
            )
            .map_err(sql)?;
        let tx = clean
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        tx.pragma_update(None, "application_id", i32::from_be_bytes(*b"CCP2"))
            .map_err(sql)?;
        tx.pragma_update(None, "user_version", 2i32).map_err(sql)?;
        tx.execute_batch("CREATE TABLE revisions(project_id TEXT NOT NULL,revision TEXT NOT NULL,digest BLOB NOT NULL CHECK(length(digest)=32),document TEXT NOT NULL CHECK(json_valid(document)),PRIMARY KEY(project_id,revision)) STRICT;
            CREATE TABLE projects(singleton INTEGER PRIMARY KEY CHECK(singleton=1),project_id TEXT NOT NULL UNIQUE,head TEXT NOT NULL,FOREIGN KEY(project_id,head) REFERENCES revisions(project_id,revision)) STRICT;
            CREATE TABLE journal(entry INTEGER PRIMARY KEY,project_id TEXT NOT NULL,revision TEXT NOT NULL,previous_revision TEXT,UNIQUE(project_id,revision),FOREIGN KEY(project_id,revision) REFERENCES revisions(project_id,revision),FOREIGN KEY(project_id,previous_revision) REFERENCES revisions(project_id,revision)) STRICT;").map_err(sql)?;
        tx.execute(
            "INSERT INTO revisions VALUES(?1,?2,?3,?4)",
            params![project, revision, &hash[..], document],
        )
        .map_err(sql)?;
        tx.execute(
            "INSERT INTO projects VALUES(1,?1,?2)",
            params![project, revision],
        )
        .map_err(sql)?;
        tx.execute(
            "INSERT INTO journal VALUES(1,?1,?2,NULL)",
            params![project, revision],
        )
        .map_err(sql)?;
        tx.commit().map_err(sql)?;
        // The reconstructed file is our own live validation store. CC-32
        // intentionally rejects standalone DELETE-mode backups as projects.
        let live_mode: String = clean
            .query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))
            .map_err(sql)?;
        if !live_mode.eq_ignore_ascii_case("wal") {
            return Err(IO);
        }
        clean.close().map_err(|_| IO)?;
        check()?;
        let restored =
            super::cc_032::save_transactional_snapshot(ctx, ProjectCommand::Open, scratch)
                .map_err(storage)?;
        let model = restored.project;
        let expected = inventory(&model)?;
        let licensed = dependencies(&model)?.is_empty();
        let mut manifest = BTreeMap::new();
        {
            let mut statement = db
                .prepare("SELECT path,bytes,sha256,embedded FROM bundle_manifest ORDER BY path")
                .map_err(sql)?;
            let mut rows = statement.query([]).map_err(sql)?;
            while let Some(row) = rows.next().map_err(sql)? {
                check()?;
                let path: String = row.get(0).map_err(sql)?;
                let size: String = row.get(1).map_err(sql)?;
                let sha: Vec<u8> = row.get(2).map_err(sql)?;
                let included: i64 = row.get(3).map_err(sql)?;
                let bytes: u64 = size.parse().map_err(|_| INVALID)?;
                let digest: Digest = sha.try_into().map_err(|_| INVALID)?;
                if portable_path(Path::new(&path))? != path
                    || bytes.to_string() != size
                    || !matches!(included, 0 | 1)
                    || expected.get(&path) != Some(&(bytes, digest))
                    || manifest
                        .insert(path, (bytes, digest, included == 1))
                        .is_some()
                {
                    return Err(INVALID);
                }
            }
        }
        if manifest.len() != expected.len() {
            return Err(INVALID);
        }
        // CC-36.03–06. A complete document proceeds straight to private
        // extraction below. That pass already validates every block's
        // ordinal and length, then hashes the flushed file once. Keep
        // the standalone pass for creation and dependency review, where
        // extraction may never run.
        if extracting && licensed && manifest.values().all(|(_, _, included)| *included) {
            db.close().map_err(|_| IO)?;
            return Ok((model, manifest));
        }
        let mut blocks = db.prepare("SELECT ordinal,length(payload),substr(payload,1,65536) FROM bundle_blocks WHERE path=?1 ORDER BY ordinal").map_err(sql)?;
        for (path, (bytes, digest, included)) in &manifest {
            check()?;
            let mut rows = blocks.query([path]).map_err(sql)?;
            let mut remaining = *bytes;
            let mut hash = Sha256::new();
            let mut ordinal = 0i64;
            while let Some(row) = rows.next().map_err(sql)? {
                check()?;
                let length: i64 = row.get(1).map_err(sql)?;
                let block = row
                    .get_ref(2)
                    .map_err(sql)?
                    .as_blob()
                    .map_err(|_| INVALID)?;
                if !included
                    || row.get::<_, i64>(0).map_err(sql)? != ordinal
                    || length <= 0
                    || length > BLOCK as i64
                    || block.len() as i64 != length
                {
                    return Err(INVALID);
                }
                remaining = remaining.checked_sub(length as u64).ok_or(INVALID)?;
                hash.update(block);
                ordinal = ordinal.checked_add(1).ok_or(INVALID)?;
            }
            if *included && (remaining != 0 || hash.finalize()[..] != *digest) {
                return Err(INVALID);
            }
        }
        drop(blocks);
        db.close().map_err(|_| IO)?;
        Ok((model, manifest))
    };

    match command {
        PortableCommand::Create { snapshot, selected } => {
            // CC-36.01–04. Snapshot the exact immutable revision, then
            // replace machine locations with independently checked keys.
            let mut model =
                creator_core::cc_030::snapshot_project_v2(ctx, snapshot, &snapshot.settings)
                    .map_err(storage)?;
            if ctx
                .project
                .is_some_and(|id| id.to_string() != model.project_id)
            {
                return Err(INVALID);
            }
            let mut issues = dependencies(&model)?;
            let selection: BTreeSet<Digest> = selected.iter().map(|id| id.0).collect();
            let identities: BTreeSet<Digest> = model.media.iter().map(|s| s.id.0).collect();
            if selection.len() != selected.len() || !selection.is_subset(&identities) {
                return Err(INVALID);
            }
            let mut manifest = Manifest::new();
            let mut sources = Vec::new();
            for media in &mut model.media {
                check()?;
                let key = format!("media/{}", hex(media.original.sha256));
                let embedded = selection.contains(&media.id.0);
                let identity = (media.original.bytes, media.original.sha256, embedded);
                match manifest.get_mut(&key) {
                    Some(prior) if (prior.0, prior.1) == (identity.0, identity.1) => {
                        prior.2 |= embedded
                    }
                    Some(_) => return Err(INVALID),
                    None => {
                        manifest.insert(key.clone(), identity);
                    }
                }
                if embedded {
                    match inspect(&media.original.path, false) {
                        Ok(_) => (),
                        Err(error @ Failure::Cancelled(_)) => return Err(error),
                        Err(_) => issues.push(format!(
                            "Original is missing or inaccessible: {}",
                            hex(media.id.0)
                        )),
                    }
                    sources.push((key.clone(), media.original.clone()));
                }
                media.original.path = PathBuf::from(key);
                for stream in &mut media.streams {
                    stream.device = None;
                }
            }
            for item in &mut model.dependencies {
                check()?;
                let key = format!("dependencies/{}", portable_path(&item.logical_path)?);
                match inspect(&item.file.path, false) {
                    Ok(_) => (),
                    Err(error @ Failure::Cancelled(_)) => return Err(error),
                    Err(_) => issues.push(format!(
                        "Dependency is missing or inaccessible: {}",
                        item.logical_path.display()
                    )),
                }
                if manifest
                    .insert(key.clone(), (item.file.bytes, item.file.sha256, true))
                    .is_some()
                {
                    return Err(INVALID);
                }
                sources.push((key.clone(), item.file.clone()));
                item.file.path = PathBuf::from(key);
            }
            inventory(&model)?;
            if !issues.is_empty() {
                return Ok(PortableResult::NeedsDependencies(issues));
            }
            let local = private.path().join("project.sqlite");
            let saved = super::cc_032::save_transactional_snapshot(
                ctx,
                ProjectCommand::Create(&model),
                &local,
            )
            .map_err(storage)?;
            if saved.maintenance_pending {
                return Err(IO);
            }
            let revision = saved.receipt.revision.0.to_string();
            drop(saved);
            // The existing store obtains this image with SQLite's backup
            // API. It contains the committed revision, not a live WAL copy.
            let image = tempfile::TempPath::try_from_path(
                private
                    .path()
                    .join(format!("project.sqlite.r{revision}.snapshot")),
            )
            .map_err(|_| IO)?;
            let mut db =
                Connection::open_with_flags(&image, flags | OpenFlags::SQLITE_OPEN_READ_WRITE)
                    .map_err(sql)?;
            db.execute_batch(
                "PRAGMA trusted_schema=OFF; PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;",
            )
            .map_err(sql)?;
            let document: Vec<u8> = db
                .query_row(
                    "SELECT digest FROM revisions WHERE project_id=?1 AND revision=?2",
                    params![model.project_id, revision],
                    |r| r.get(0),
                )
                .map_err(sql)?;
            let tx = db
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(sql)?;
            tx.execute_batch("CREATE TABLE bundle_info(singleton INTEGER PRIMARY KEY CHECK(singleton=1),version INTEGER NOT NULL CHECK(version=1),document_digest BLOB NOT NULL CHECK(length(document_digest)=32)) STRICT;
                CREATE TABLE bundle_manifest(path TEXT PRIMARY KEY,bytes TEXT NOT NULL,sha256 BLOB NOT NULL CHECK(length(sha256)=32),embedded INTEGER NOT NULL CHECK(embedded IN (0,1))) STRICT;
                CREATE TABLE bundle_blocks(path TEXT NOT NULL REFERENCES bundle_manifest(path),ordinal INTEGER NOT NULL CHECK(ordinal>=0),payload BLOB NOT NULL CHECK(length(payload)>0 AND length(payload)<=65536),PRIMARY KEY(path,ordinal)) STRICT, WITHOUT ROWID;").map_err(sql)?;
            tx.execute("INSERT INTO bundle_info VALUES(1,1,?1)", [&document])
                .map_err(sql)?;
            {
                let mut add = tx
                    .prepare("INSERT INTO bundle_manifest VALUES(?1,?2,?3,?4)")
                    .map_err(sql)?;
                for (path, (bytes, digest, embedded)) in &manifest {
                    check()?;
                    add.execute(params![path, bytes.to_string(), &digest[..], *embedded])
                        .map_err(sql)?;
                }
                let mut write = tx
                    .prepare("INSERT INTO bundle_blocks VALUES(?1,?2,?3)")
                    .map_err(sql)?;
                let mut stored = BTreeSet::new();
                for (key, source) in &sources {
                    check()?;
                    // Equal digests share media blocks, while every granted
                    // input is still fully verified before publication.
                    let first = stored.insert(key.clone());
                    let mut ordinal = 0i64;
                    stream_file(source, &mut |block| {
                        if first {
                            write.execute(params![key, ordinal, block]).map_err(sql)?;
                        }
                        ordinal = ordinal.checked_add(1).ok_or(INVALID)?;
                        Ok(())
                    })?;
                }
            }
            check()?;
            tx.commit().map_err(sql)?;
            db.close().map_err(|_| IO)?;
            // Reopen and verify every declaration and byte before the
            // immutable file becomes visible to a collaborator.
            read_bundle(&image, &private.path().join("verified.ccp"), false)?;
            fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&image)
                .and_then(|f| f.sync_all())
                .map_err(|_| IO)?;
            let mut record = file_record(&image, None)?.ok_or(IO)?;
            vacant()?;
            check()?;
            image.persist_noclobber(&target).map_err(|_| IO)?;
            record.path = target;
            let mut maintenance_pending = false;
            #[cfg(unix)]
            if fs::File::open(&parent).and_then(|d| d.sync_all()).is_err() {
                maintenance_pending = true;
            }
            Ok(PortableResult::Ready {
                file: record,
                project: None,
                maintenance_pending,
            })
        }
        opening => {
            // CC-36.03–06. Pin a complete private copy first. All later
            // validation reads this copy; an external change cannot race
            // the manifest inspection or replace verified media blocks.
            let image = private.path().join("input.ccpbundle");
            let mut copy = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&image)
                .map_err(|_| IO)?;
            let threads = match &opening {
                PortableCommand::OpenDocument { threads, .. } => *threads,
                _ => 1,
            };
            std::thread::scope(|workers| -> Result<PortableResult, Failure> {
                let mut hashing = None;
                let originals = match opening {
                    PortableCommand::Open { bundle, originals } => {
                        stream_file(bundle, &mut |block| copy.write_all(block).map_err(|_| IO))?;
                        originals
                    }
                    PortableCommand::OpenDocument { path, identity, .. } => {
                        file_record(path, Some(&mut copy))?;
                        let packet = &image;
                        let mut digest = move || -> Result<(), Failure> {
                            let mut record = file_record(packet, None)?.ok_or(IO)?;
                            record.path = path.to_path_buf();
                            *identity = Some(record);
                            Ok(())
                        };
                        if threads >= 2 {
                            hashing = Some(std::thread::Builder::new()
                                .spawn_scoped(workers, digest).map_err(|_| IO)?);
                        } else {
                            digest()?;
                        }
                        &[][..]
                    }
                    PortableCommand::Create { .. } => unreachable!(),
                };
                // The disposable input never becomes a durable document.
                drop(copy);
                let (mut model, manifest) = read_bundle(&image, &private.path().join("validated.ccp"), true)?;
                let validate = || {
                    let db = Connection::open_with_flags(&image, flags | OpenFlags::SQLITE_OPEN_READ_ONLY)
                        .map_err(sql)?;
                    db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON; PRAGMA mmap_size=2147483648;")
                        .map_err(sql)?;
                    integrity(&db)
                };
                let validation = if threads >= 4 {
                    Some(std::thread::Builder::new().spawn_scoped(workers, validate).map_err(|_| IO)?)
                } else {
                    validate()?;
                    None
                };
                let finish_validation = move || -> Result<(), Failure> {
                    for worker in [hashing, validation].into_iter().flatten() {
                        worker.join().map_err(|_| IO)??;
                    }
                    check()
                };
                let mut issues = dependencies(&model)?;
                let mut external = BTreeMap::new();
                for (key, (bytes, digest, included)) in &manifest {
                    check()?;
                    if *included {
                        continue;
                    }
                    if !key.starts_with("media/") {
                        issues.push(format!("Required dependency is not included: {key}"));
                        continue;
                    }
                    let mut candidates = BTreeMap::new();
                    for original in originals
                        .iter()
                        .filter(|r| r.bytes == *bytes && r.sha256 == *digest)
                    {
                        check()?;
                        stream_file(original, &mut |_| Ok(()))?;
                        candidates.insert(original.path.canonicalize().map_err(|_| IO)?, original);
                    }
                    match candidates.len() {
                        0 => issues.push(format!(
                            "Locate original SHA-256 {} ({} bytes).",
                            hex(*digest),
                            bytes
                        )),
                        1 => {
                            external.insert(key.clone(), *candidates.values().next().ok_or(INVALID)?);
                        }
                        _ => issues.push(format!(
                            "More than one supplied path matches original {}. Choose one.",
                            hex(*digest)
                        )),
                    }
                }
                if !issues.is_empty() {
                    finish_validation()?;
                    return Ok(PortableResult::NeedsDependencies(issues));
                }
                // Fresh private ownership means no untrusted pre-existing path
                // is traversed. Keep its name stable in the local project and
                // retain it only after successful no-clobber publication.
                let mut asset_builder = tempfile::Builder::new();
                asset_builder.prefix("ccp-assets-");
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    asset_builder.permissions(fs::Permissions::from_mode(0o700));
                }
                let assets = asset_builder.tempdir_in(&parent).map_err(|_| IO)?;
                // CC-36. Each batch owns its SQLite reader. Start large files
                // first and let idle lanes steal smaller batches. Reserve two
                // slots for packet validation and one verifier per active lane.
                let extract = |batch: &[(&String, &(u64, Digest, bool))]| -> Result<(), Failure> {
                    let db = Connection::open_with_flags(&image, flags | OpenFlags::SQLITE_OPEN_READ_ONLY)
                        .map_err(sql)?;
                    db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON; PRAGMA mmap_size=2147483648;")
                        .map_err(sql)?;
                    // Verify the growing private output through a second handle.
                    // Only completed offsets cross the bounded queue. This also
                    // pipelines projects dominated by a single large video.
                    std::thread::scope(|scope| -> Result<(), Failure> {
                        let mut read = db.prepare("SELECT ordinal,length(payload),substr(payload,1,65536) FROM bundle_blocks WHERE path=?1 ORDER BY ordinal").map_err(sql)?;
                        for &(key, (bytes, digest, included)) in batch {
                            check()?;
                            // inventory() already checked traversal, cross-platform
                            // aliases, duplicate names and file/directory conflicts.
                            let path = assets.path().join(key);
                            let folder = path.parent().ok_or(INVALID)?;
                            fs::create_dir_all(folder).map_err(|_| IO)?;
                            inspect(folder, true)?;
                            let mut file = fs::OpenOptions::new()
                                .write(true)
                                .create_new(true)
                                .open(&path)
                                .map_err(|_| IO)?;
                            let (written, completed) = std::sync::mpsc::sync_channel::<u64>(512);
                            let mut reported = 0;
                            let worker = if threads >= 3 && *included && *bytes >= 1024 * 1024 {
                                let mut reader = fs::File::open(&path).map_err(|_| IO)?;
                                Some(std::thread::Builder::new().spawn_scoped(scope, move || -> Result<(), Failure> {
                                    let mut hash = Sha256::new();
                                    let mut buffer = [0u8; BLOCK];
                                    let mut count = 0;
                                    for end in completed {
                                        while count < end {
                                            check()?;
                                            let n = (end - count).min(BLOCK as u64) as usize;
                                            reader.read_exact(&mut buffer[..n]).map_err(|_| IO)?;
                                            hash.update(&buffer[..n]);
                                            count += n as u64;
                                        }
                                    }
                                    if count != *bytes || hash.finalize()[..] != *digest {
                                        return Err(INVALID);
                                    }
                                    Ok(())
                                }).map_err(|_| IO)?)
                            } else {
                                None
                            };
                            if *included {
                                let mut rows = read.query([key]).map_err(sql)?;
                                let mut ordinal = 0i64;
                                let mut remaining = *bytes;
                                while let Some(row) = rows.next().map_err(sql)? {
                                    check()?;
                                    let len: i64 = row.get(1).map_err(sql)?;
                                    let block = row
                                        .get_ref(2)
                                        .map_err(sql)?
                                        .as_blob()
                                        .map_err(|_| INVALID)?;
                                    if row.get::<_, i64>(0).map_err(sql)? != ordinal
                                        || len <= 0
                                        || len > BLOCK as i64
                                        || len != block.len() as i64
                                    {
                                        return Err(INVALID);
                                    }
                                    remaining = remaining.checked_sub(len as u64).ok_or(INVALID)?;
                                    ordinal = ordinal.checked_add(1).ok_or(INVALID)?;
                                    file.write_all(block).map_err(|_| IO)?;
                                    let end = *bytes - remaining;
                                    if worker.is_some() && (end - reported >= 1024 * 1024 || remaining == 0) {
                                        written.send(end).map_err(|_| check().err().unwrap_or(IO))?;
                                        reported = end;
                                    }
                                }
                                if remaining != 0 {
                                    return Err(INVALID);
                                }
                            } else {
                                stream_file(external.get(key).ok_or(INVALID)?, &mut |block| {
                                    file.write_all(block).map_err(|_| IO)
                                })?;
                            }
                            drop(written);
                            check()?;
                            file.sync_all().map_err(|_| IO)?;
                            if let Some(worker) = worker {
                                worker.join().map_err(|_| IO)??;
                                let pinned = file.metadata().map_err(|_| IO)?;
                                let actual = inspect(&path, false)?;
                                if actual.len() != *bytes || pinned.len() != *bytes
                                    || actual.modified().ok() != pinned.modified().ok()
                                {
                                    return Err(INVALID);
                                }
                                #[cfg(unix)]
                                {
                                    use std::os::unix::fs::MetadataExt;
                                    if pinned.dev() != actual.dev() || pinned.ino() != actual.ino() {
                                        return Err(INVALID);
                                    }
                                }
                                #[cfg(windows)]
                                {
                                    use std::os::windows::fs::MetadataExt;
                                    if actual.file_attributes() & 0x400 != 0 || pinned.creation_time() != actual.creation_time() {
                                        return Err(INVALID);
                                    }
                                }
                            } else {
                                drop(file);
                                stream_file(&FileRecord { path, sha256: *digest, bytes: *bytes }, &mut |_| Ok(()))?;
                            }
                        }
                        check()
                    })?;
                    db.close().map_err(|_| IO)
                };
                let mut entries: Vec<_> = manifest.iter().collect();
                let lanes = (threads.saturating_sub(2) / 2).clamp(1, 4).min(entries.len());
                if lanes > 1
                    && let Ok(pool) = rayon::ThreadPoolBuilder::new().num_threads(lanes).build()
                {
                    use rayon::prelude::*;
                    entries.sort_unstable_by_key(|(_, (size, _, _))| std::cmp::Reverse(*size));
                    let batch_size = entries.len().div_ceil(lanes * 4);
                    pool.install(|| entries.par_chunks(batch_size).try_for_each(extract))?;
                } else {
                    extract(&entries)?;
                }
                finish_validation()?;
                for media in &mut model.media {
                    media.original.path = assets.path().join(&media.original.path);
                }
                for item in &mut model.dependencies {
                    item.file.path = assets.path().join(&item.file.path);
                }
                let local = private.path().join("reopened.ccp");
                // CC-82.06. A portable file still has a single verified head.
                // Recreate its last timeline transaction in private staging so
                // Undo and Redo use exactly the regular validated command path.
                let mut update = if let Some(previous) = model.settings.intent.timeline_inverse.take() {
                    let revision = model.revision;
                    let mut current = model.settings.clone();
                    model.revision = Revision(revision.0.checked_sub(1).ok_or(INVALID)?);
                    // File → Open has no inherited project owner. Bind the
                    // internal edit to the validated packet's own identity.
                    let owner = model.project_id.parse::<u128>().map_err(|_| INVALID)?;
                    let prior = TaskContext { project: Some(owner), revision: Some(model.revision.0),
                        ..TaskContext::default() };
                    let i = &mut model.settings.intent;
                    if let Some((book,layout,style,placements))=&previous.composition {
                        i.layouts_v1=book.clone();
                        i.frame_recipe=layout.frame.clone();
                        i.poses=layout.poses.clone();
                        i.focus=layout.focus.clone();
                        i.caption_style=style.clone();
                        i.scene_placements=placements.clone();
                    }
                    i.connections=previous.connections.clone();
                    i.chapters=previous.chapters.clone();
                    i.buses=previous.buses.clone();
                    i.shots=previous.shots.clone();
                    i.splices = previous.splices.clone();
                    i.captions = previous.captions.clone();
                    i.effects = previous.effects.clone();
                    i.automation = previous.automation.clone();
                    i.audio_rows = previous.audio_rows;
                    i.track_types = previous.track_types.clone();
                    i.transitions = previous.transitions.clone();
                    i.acoustic = previous.acoustic.clone();
                    i.layer_labels = previous.layer_labels.clone();
                    let seed = super::cc_032::save_transactional_snapshot(
                        &prior, ProjectCommand::Create(&model), &local).map_err(storage)?;
                    if seed.maintenance_pending { return Err(IO); }
                    check()?;
                    let edit = EditRequest { expected: model.revision, action: EditAction::Settings(&current),
                        scope: &Selection::WholeVideo, locked: &[], audio_locked: false,
                        retention: HistoryRetention::KeepAll };
                    let replay = super::cc_032::save_transactional_snapshot(
                        &prior, ProjectCommand::Edit(&edit), &local).map_err(storage)?;
                    current.intent.timeline_inverse = Some(previous);
                    if replay.project.revision != revision || replay.project.settings != current {
                        return Err(INVALID);
                    }
                    replay
                } else {
                    super::cc_032::save_transactional_snapshot(ctx, ProjectCommand::Create(&model), &local)
                        .map_err(storage)?
                };
                if update.maintenance_pending {
                    return Err(IO);
                }
                // CC-32 has checkpointed and closed this new live store before
                // returning. Preserve its WAL header so normal Open can recover
                // it; the separate DELETE-mode backup is not a writable project.
                let published = tempfile::TempPath::try_from_path(&local).map_err(|_| IO)?;
                for suffix in ["-wal", "-shm", "-journal"] {
                    let mut sidecar = local.as_os_str().to_owned();
                    sidecar.push(suffix);
                    match fs::symlink_metadata(sidecar) {
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
                        _ => return Err(INVALID),
                    }
                }
                fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(&published)
                    .and_then(|file| file.sync_all())
                    .map_err(|_| IO)?;
                let mut record = file_record(&published, None)?.ok_or(IO)?;
                // Flush files and nested directories before the project can
                // reference them. No active project or old target is modified.
                #[cfg(unix)]
                {
                    let mut directories = BTreeSet::new();
                    for key in manifest.keys() {
                        let full = assets.path().join(key);
                        let mut ancestor = full.parent();
                        while let Some(path) = ancestor {
                            if !path.starts_with(assets.path()) {
                                break;
                            }
                            directories.insert(path.to_path_buf());
                            ancestor = path.parent();
                        }
                    }
                    for folder in directories.iter().rev() {
                        fs::File::open(folder)
                            .and_then(|d| d.sync_all())
                            .map_err(|_| IO)?;
                    }
                    fs::File::open(assets.path())
                        .and_then(|d| d.sync_all())
                        .map_err(|_| IO)?;
                }
                vacant()?;
                check()?;
                published.persist_noclobber(&target).map_err(|_| IO)?;
                let _owned_assets = assets.keep();
                record.path = target.clone();
                // CC-32.03–06 / CC-34.01 / CC-36.05. Publication moves only
                // the database; its staging-name writer lease and backup do not
                // follow it. Establish the final live-store identity before
                // callers inspect or submit durable jobs. This is committed
                // follow-up work: late cancellation must not report the already
                // published project as rejected or leave its queue uninitialized.
                let committed = TaskContext {
                    project: ctx.project,
                    revision: Some(update.project.revision.0),
                    ..TaskContext::default()
                };
                match super::cc_032::save_transactional_snapshot(
                    &committed,
                    ProjectCommand::Open,
                    &record.path,
                ) {
                    Ok(live) if live.document_digest == update.document_digest
                        && live.project.project_id == update.project.project_id =>
                    {
                        update.maintenance_pending |= live.maintenance_pending;
                    }
                    _ => update.maintenance_pending = true,
                }
                // Once published, report a durability follow-up as pending
                // maintenance; never pretend a committed project was rejected.
                #[cfg(unix)]
                if fs::File::open(&parent).and_then(|d| d.sync_all()).is_err() {
                    update.maintenance_pending = true;
                }
                Ok(PortableResult::Ready {
                    file: record,
                    maintenance_pending: update.maintenance_pending,
                    project: Some(update),
                })
            })
        }
    }
}
