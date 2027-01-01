//! CC-32.04–06 / CC-36.01–06 / CC-50.03–06. Independent project versions.
//! Complete packets and their metadata publish together; the mutable working
//! packet is never a retention target. All entry points run off the UI thread.

use super::{Recovery, Session};
use creator_contracts::{domain::*, Failure, TaskContext};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{atomic::Ordering, Arc},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Version {
    pub sequence: u64,
    pub operation: String,
    pub created_unix: i64,
    pub created_at: String,
    pub project: (u128, u64),
    pub state_digest: [u8; 32],
    pub packet_identity: ([u8; 32], u64),
    #[serde(skip)]
    pub packet: PathBuf,
    #[serde(skip)]
    pub display: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    schema: u8,
    version: Version,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Counter {
    schema: u8,
    next: u64,
}

pub(super) struct Restore {
    pub current: Session,
    pub selected: Version,
    // Retention cannot remove the selected packet until opening has finished.
    pub _lease: File,
}

pub(super) fn access(path: &Path) -> Result<Option<(Version, Arc<File>)>, String> {
    let settings = creator_resources::Settings::path()?;
    let configured = settings.parent().ok_or("No application data directory is configured.")?.join("project-history");
    let root = match configured.canonicalize() {
        Ok(root) => root,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("Cannot inspect project history storage.".into()),
    };
    let Ok(relative) = path.strip_prefix(&root) else { return Ok(None) };
    let parts = relative.components().collect::<Vec<_>>();
    if parts.len() != 3 || parts[2].as_os_str() != "project.ccpro" { return Ok(None); }
    let Some(project) = parts[0].as_os_str().to_str().and_then(|value| value.parse::<u128>().ok()) else { return Ok(None) };
    let Some(sequence) = parts[1].as_os_str().to_str().and_then(|value| value.strip_prefix("v1.0."))
        .and_then(|value| value.parse::<u64>().ok()) else { return Ok(None) };
    let (directory, _lock) = directory(project)?;
    let folder = directory.join(format!("v1.0.{sequence}"));
    if folder.join("project.ccpro") != path || !folder.symlink_metadata().is_ok_and(|metadata| metadata.is_dir()) {
        return Err("The historical project path is invalid.".into());
    }
    let record: Record = decode(&folder.join("version.json"))?;
    if record.schema != 1 || record.version.project.0 != project || record.version.sequence != sequence {
        return Err("The historical project identity is invalid.".into());
    }
    let lease = regular(&folder.join("version.lock"), true)?;
    lease.try_lock_shared().map_err(|_| "The historical version is currently being removed. Refresh version history.")?;
    let mut version = record.version;
    version.packet = path.to_path_buf();
    Ok(Some((version, Arc::new(lease))))
}

fn check(ctx: &TaskContext) -> Result<(), String> {
    if ctx.cancelled.load(Ordering::Acquire) {
        Err("Project version operation cancelled.".into())
    } else { Ok(()) }
}

fn regular(path: &Path, write: bool) -> Result<File, String> {
    let named = path.symlink_metadata().map_err(|_| "A version file is missing or inaccessible.")?;
    if !named.is_file() { return Err("A version path is not a regular file.".into()); }
    let mut options = OpenOptions::new();
    options.read(true).write(write);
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
    let file = options.open(path).map_err(|_| "Cannot open the project version file.")?;
    let opened = file.metadata().map_err(|_| "Cannot inspect the project version file.")?;
    if !opened.is_file() || opened.len() != named.len() { return Err("A version file changed while opening.".into()); }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if named.nlink() != 1 || opened.nlink() != 1
            || named.dev() != opened.dev() || named.ino() != opened.ino()
        { return Err("A version file is linked or changed while opening.".into()); }
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if (named.file_attributes() | opened.file_attributes()) & 0x400 != 0
            || named.creation_time() != opened.creation_time()
        { return Err("Redirected version files cannot be used.".into()); }
    }
    Ok(file)
}

fn decode<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let file = regular(path, false)?;
    if file.metadata().map_err(|_| "Cannot read version metadata.")?.len() > 65_536 {
        return Err("Version metadata is too large.".into());
    }
    let mut bytes = Vec::new();
    file.take(65_537).read_to_end(&mut bytes).map_err(|_| "Cannot read version metadata.")?;
    if bytes.len() > 65_536 { return Err("Version metadata is too large.".into()); }
    serde_json::from_slice(&bytes).map_err(|_| "Version metadata is invalid.".into())
}

fn write<T: Serialize>(directory: &Path, name: &str, value: &T) -> Result<(), String> {
    let path = directory.join(name);
    if let Ok(metadata) = path.symlink_metadata() {
        if !metadata.is_file() { return Err("The metadata destination is not a regular file.".into()); }
    }
    let mut staged = tempfile::NamedTempFile::new_in(directory)
        .map_err(|_| "Cannot stage project version metadata.")?;
    serde_json::to_writer(&mut staged, value).map_err(|_| "Cannot encode version metadata.")?;
    staged.flush().map_err(|_| "Cannot finish version metadata.")?;
    staged.as_file().sync_all().map_err(|_| "Cannot sync version metadata.")?;
    staged.persist(path).map_err(|_| "Cannot publish version metadata.")?;
    sync(directory)
}

fn sync(directory: &Path) -> Result<(), String> {
    #[cfg(unix)]
    File::open(directory).and_then(|file| file.sync_all())
        .map_err(|_| "Could not sync the version directory.")?;
    #[cfg(not(unix))]
    let _ = directory;
    Ok(())
}

fn directory(project: u128) -> Result<(PathBuf, File), String> {
    let settings = creator_resources::Settings::path()?;
    let directory = settings.parent().ok_or("No application data directory is configured.")?
        .join("project-history").join(project.to_string());
    let mut folders = fs::DirBuilder::new();
    folders.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        folders.mode(0o700);
    }
    folders.create(&directory).map_err(|_| "Cannot create project history storage.")?;
    let metadata = directory.symlink_metadata().map_err(|_| "Cannot inspect project history storage.")?;
    if !metadata.is_dir() { return Err("Project history storage must be a regular directory.".into()); }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 { return Err("Project history storage must not redirect.".into()); }
    }
    let directory = directory.canonicalize().map_err(|_| "Cannot access project history storage.")?;
    let owner = tempfile::NamedTempFile::new_in(&directory).map_err(|_| "Cannot access project history storage.")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if metadata.uid() != owner.as_file().metadata().map_err(|_| "Cannot inspect history ownership.")?.uid()
            || metadata.mode() & 0o077 != 0
        { return Err("Project history must be private and owned by this user.".into()); }
    }
    drop(owner);
    let path = directory.join("history.lock");
    let lock = match OpenOptions::new().read(true).write(true).create_new(true).open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => regular(&path, true)?,
        Err(_) => return Err("Cannot reserve project history storage.".into()),
    };
    if lock.metadata().map_err(|_| "Cannot inspect the history lock.")?.len() != 0 {
        return Err("The project history lock is invalid.".into());
    }
    lock.try_lock().map_err(|_| "Another project history operation is running. Retry when it finishes.")?;
    Ok((directory, lock))
}

/// The caller holds history.lock: no live producer owns these private stages.
fn clean_staging(ctx: &TaskContext, directory: &Path) -> Result<(), String> {
    for entry in fs::read_dir(directory).map_err(|_| "Cannot inspect interrupted versions.")? {
        check(ctx)?;
        let entry = entry.map_err(|_| "Cannot inspect an interrupted version.")?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(".pending-version-") || name.starts_with(".state-") || name.starts_with(".retired-version-") {
            let metadata = entry.path().symlink_metadata().map_err(|_| "Cannot inspect an interrupted snapshot.")?;
            if !metadata.is_dir() { continue; }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if metadata.file_attributes() & 0x400 != 0 { continue; }
            }
            if name.starts_with(".retired-version-") { sync(directory)?; }
            fs::remove_dir_all(entry.path()).map_err(|_| "Cannot clean an interrupted snapshot.")?;
        }
    }
    Ok(())
}

fn catalog(ctx: &TaskContext, directory: &Path, project: u128) -> Result<Vec<Version>, String> {
    let mut versions = Vec::new();
    for entry in fs::read_dir(directory).map_err(|_| "Cannot read project version history.")? {
        check(ctx)?;
        let entry = entry.map_err(|_| "Cannot read a project history entry.")?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let Some(number) = name.strip_prefix("v1.0.") else { continue };
        let Ok(sequence) = number.parse::<u64>() else { continue };
        if sequence == 0 || name != format!("v1.0.{sequence}") { continue; }
        let metadata = entry.path().symlink_metadata().map_err(|_| "Cannot inspect a project version.")?;
        if !metadata.is_dir() { return Err("A historical version directory is unsafe.".into()); }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes() & 0x400 != 0 { return Err("A version directory redirects outside history storage.".into()); }
        }
        let record: Record = decode(&entry.path().join("version.json"))?;
        let mut version = record.version;
        if record.schema != 1 || version.sequence != sequence || version.project.0 != project
            || version.created_unix < 0 || version.operation.is_empty()
            || version.operation.len() > 96
            || !version.operation.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        { return Err("Historical version metadata does not match its project.".into()); }
        version.packet = entry.path().join("project.ccpro");
        let file = regular(&version.packet, false)?;
        if file.metadata().map_err(|_| "Cannot inspect the historical packet.")?.len() != version.packet_identity.1 {
            return Err("A historical project packet is incomplete. Existing versions were kept.".into());
        }
        let created = chrono::DateTime::from_timestamp(version.created_unix, 0)
            .ok_or("Historical version timestamp is invalid.")?;
        if version.created_at != created.to_rfc3339_opts(chrono::SecondsFormat::Secs, true) {
            return Err("The historical creation date and timestamp disagree.".into());
        }
        let timestamp = created.with_timezone(&chrono::Local).format("%m/%d at %-I:%M %p").to_string();
        version.display = format!("{}_v1.0.{} — {timestamp}", version.operation, version.sequence);
        versions.push(version);
    }
    versions.sort_by(|a, b| b.sequence.cmp(&a.sequence));
    Ok(versions)
}

fn fingerprint(
    ctx: &TaskContext,
    project: &ProjectSnapshot,
    directory: &Path,
    document_digest: Option<[u8; 32]>,
    cached: &mut Option<([u8; 32], [u8; 32])>,
) -> Result<[u8; 32], String> {
    check(ctx)?;
    // CC-32.03 / .05. The key comes from the live document that CC-32 just
    // validated under its serialized writer. Equal revision numbers do not
    // establish equal states after a restore/branch. No media grant is cached.
    if let Some((key, digest)) = *cached {
        if document_digest == Some(key) { return Ok(digest); }
    }
    *cached = None;
    // Reuse the canonical CC-32 encoder instead of depending on temporary
    // extraction paths, SQLite container bytes, or revision numbers alone.
    // Restoring then editing can legitimately branch from an older revision.
    let mut portable = creator_core::cc_030::snapshot_project_v2(ctx, project, &project.settings)
        .map_err(|_| "Cannot validate the project state for history.")?;
    for source in &mut portable.media {
        let digest = source.original.sha256.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        source.original.path = PathBuf::from(format!("media/{digest}"));
        for stream in &mut source.streams { stream.device = None; }
    }
    for dependency in &mut portable.dependencies {
        let parts = dependency.logical_path.components().map(|part| match part {
            std::path::Component::Normal(name) => name.to_str().ok_or("A dependency path is not portable Unicode."),
            _ => Err("A dependency path must be relative and traversal-free."),
        }).collect::<Result<Vec<_>, _>>()?;
        dependency.file.path = PathBuf::from(format!("dependencies/{}", parts.join("/")));
    }
    let staged = tempfile::Builder::new().prefix(".state-").tempdir_in(directory)
        .map_err(|_| "Cannot stage the project state identity.")?;
    let store = staged.path().join("state.ccp");
    let update = creator_storage::cc_032::save_transactional_snapshot(ctx, ProjectCommand::Create(&portable), &store)
        .map_err(|_| "Cannot encode the project state identity.")?;
    if update.maintenance_pending { return Err("The project identity backup is incomplete.".into()); }
    let digest = update.document_digest.ok_or("The project state digest is unavailable.")?;
    check(ctx)?;
    if let Some(key) = document_digest { *cached = Some((key, digest)); }
    Ok(digest)
}

/// Retry deferred cleanup only against already published complete versions.
/// The caller holds the catalog lock; shared access leases still win.
fn retain_versions(directory: &Path, versions: &[Version], document: Option<&Path>) -> Result<bool, String> {
    let mut pending = false;
    let mut retained = versions.len();
    for version in versions.iter().rev() {
        if retained <= 12 { break; }
        if document == Some(version.packet.as_path()) { continue; }
        let folder = version.packet.parent().ok_or("Invalid version directory.")?;
        let Ok(lease) = regular(&folder.join("version.lock"), true) else { continue };
        if lease.try_lock().is_err() { continue; }
        // Hide the old version atomically before deleting its files. A crash
        // during deletion leaves only an ignored, recoverable tombstone;
        // catalog-visible versions are always complete directories.
        let retired = directory.join(format!(".retired-version-{}", version.sequence));
        if retired.symlink_metadata().is_ok() || fs::rename(folder, &retired).is_err() {
            pending = true;
            continue;
        }
        retained -= 1;
        if sync(directory).is_err() || fs::remove_dir_all(retired).is_err() {
            pending = true;
        }
    }
    Ok(pending)
}

pub(super) fn refresh(ctx: &TaskContext, mut active: Session,
    opened: Option<(&ProjectSnapshot, Option<[u8; 32]>)>) -> Result<Session, String> {
    let Some((project, _)) = active.project else {
        active.versions = Arc::new(Vec::new());
        active.active_version = None;
        active.history_fingerprint = None;
        return Ok(active);
    };
    let (directory, _lock) = directory(project)?;
    if opened.is_none() { clean_staging(ctx, &directory)?; }
    let mut versions = catalog(ctx, &directory, project)?;
    if opened.is_none() && versions.len() > 12 {
        active.maintenance_pending |= retain_versions(&directory, &versions, active.document.as_deref())?;
        versions = catalog(ctx, &directory, project)?;
    }
    let state = match (opened, active.file.as_ref()) {
        _ if !versions.iter().any(|v| Some(v.project) == active.project) => None,
        (Some((snapshot, digest)), _) => Some(fingerprint(ctx, snapshot, &directory,
            digest, &mut active.history_fingerprint)?),
        (None, Some(store)) => {
            let update = creator_storage::cc_032::save_transactional_snapshot(ctx, ProjectCommand::Open, store)
                .map_err(|_| "Cannot reconcile project version history with the current state.")?;
            Some(fingerprint(ctx, &update.project, &directory,
                update.document_digest, &mut active.history_fingerprint)?)
        }
        (None, None) => None,
    };
    if !versions.iter().any(|v| Some(v.sequence) == active.active_version && Some(v.project) == active.project && Some(v.state_digest) == state) {
        active.active_version = versions.iter().find(|v| Some(v.project) == active.project && Some(v.state_digest) == state).map(|v| v.sequence);
    }
    active.versions = Arc::new(versions.into_iter().take(12).collect());
    active.versions_loaded = Some(std::time::Instant::now());
    Ok(active)
}

pub(super) fn snapshot(ctx: &TaskContext, mut active: Session, operation: &str) -> Result<Session, String> {
    check(ctx)?;
    let project_key = active.project.ok_or("Initialize the project before creating a version.")?;
    let store = active.file.as_ref().ok_or("The live project store is unavailable.")?;
    let update = creator_storage::cc_032::save_transactional_snapshot(ctx, ProjectCommand::Open, store)
        .map_err(|_| "Cannot read a consistent project state for versioning.")?;
    let document_digest = update.document_digest;
    let project = update.project;
    if project.project_id != project_key.0.to_string() || project.revision.0 != project_key.1 {
        return Err("The project changed before its snapshot. The previous versions were kept.".into());
    }
    let (directory, _lock) = directory(project_key.0)?;
    clean_staging(ctx, &directory)?;
    let mut versions = catalog(ctx, &directory, project_key.0)?;
    let identity = fingerprint(ctx, &project, &directory,
        document_digest, &mut active.history_fingerprint)?;
    if versions.first().is_some_and(|version| version.project == project_key && version.state_digest == identity) {
        if versions.len() > 12 {
            active.maintenance_pending |= retain_versions(&directory, &versions, active.document.as_deref())?;
            versions = catalog(ctx, &directory, project_key.0)?;
        }
        if !versions.iter().any(|version| Some(version.sequence) == active.active_version && version.state_digest == identity) {
            active.active_version = versions.first().map(|version| version.sequence);
        }
        active.versions = Arc::new(versions.into_iter().take(12).collect());
        return Ok(active);
    }
    for file in project.media.iter().map(|media| &media.original)
        .chain(project.dependencies.iter().map(|dependency| &dependency.file))
    {
        if active.approved.get(&file.path) != Some(&(file.sha256, file.bytes)) {
            return Err("Reauthorize every required original before creating an independent project version.".into());
        }
    }
    let floor = versions.first().map_or(Ok(1), |v| v.sequence.checked_add(1).ok_or("Project version numbers are exhausted."))?;
    let next_path = directory.join("counter.json");
    let sequence = match next_path.symlink_metadata() {
        Ok(_) => {
            let counter: Counter = decode(&next_path)?;
            if counter.schema != 1 || counter.next == 0 { return Err("Project version numbering is invalid.".into()); }
            floor.max(counter.next)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => floor,
        Err(_) => return Err("Cannot read project version numbering.".into()),
    };
    let next = sequence.checked_add(1).ok_or("Project version numbers are exhausted.")?;
    let mut builder = tempfile::Builder::new();
    builder.prefix(".pending-version-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    let staged = builder.tempdir_in(&directory).map_err(|_| "Cannot stage a historical project packet.")?;
    let selected = project.media.iter().map(|media| media.id).collect::<Vec<_>>();
    let result = creator_storage::cc_036::consolidate_portable_project(
        ctx, PortableCommand::Create { snapshot: &project, selected: &selected }, &staged.path().join("project.ccpro"),
    ).map_err(|failure| match failure {
        Failure::Cancelled(_) => "Historical snapshot cancelled. Existing versions were kept.",
        _ => "Could not create a complete historical snapshot. Check originals and free space.",
    })?;
    let packet = match result {
        PortableResult::Ready { file, .. } => file,
        PortableResult::NeedsDependencies(issues) => return Err(format!("Project version needs its dependencies: {}", issues.join("; "))),
    };
    let db = rusqlite::Connection::open_with_flags(&packet.path,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NOFOLLOW)
        .map_err(|_| "Cannot inspect the validated version state.")?;
    db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON;").map_err(|_| "Cannot inspect the validated version state.")?;
    let digest: Vec<u8> = db.query_row("SELECT document_digest FROM bundle_info WHERE singleton=1", [], |row| row.get(0))
        .map_err(|_| "Cannot identify the validated version state.")?;
    let state_digest: [u8; 32] = digest.try_into().map_err(|_| "The version state digest is invalid.")?;
    if state_digest != identity { return Err("The historical packet does not match the current project state.".into()); }
    db.close().map_err(|_| "Cannot close the validated version packet.")?;
    let mut slug = String::new();
    for byte in operation.bytes().take(256) {
        if byte.is_ascii_alphanumeric() { slug.push(char::from(byte.to_ascii_lowercase())); }
        else if !slug.is_empty() && !slug.ends_with('-') { slug.push('-'); }
        if slug.len() >= 96 { break; }
    }
    let operation = slug.trim_matches('-');
    let operation = if operation.is_empty() { "project-update" } else { operation };
    let created_unix = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH)
        .map_err(|_| "The system clock is before the supported versioning epoch.")?.as_secs())
        .map_err(|_| "The system timestamp is unsupported.")?;
    let version = Version {
        sequence, operation: operation.into(), created_unix, project: project_key,
        created_at: chrono::DateTime::from_timestamp(created_unix, 0)
            .ok_or("The version timestamp is unsupported.")?.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        state_digest, packet_identity: (packet.sha256, packet.bytes), packet: PathBuf::new(), display: String::new(),
    };
    write(staged.path(), "version.json", &Record { schema: 1, version })?;
    let lease = OpenOptions::new().read(true).write(true).create_new(true).open(staged.path().join("version.lock"))
        .map_err(|_| "Cannot create the version access lease.")?;
    lease.sync_all().map_err(|_| "Cannot sync the version access lease.")?;
    drop(lease);
    sync(staged.path())?;
    let current = creator_storage::cc_032::save_transactional_snapshot(ctx, ProjectCommand::Open, store)
        .map_err(|_| "The project changed while its version was staged.")?.project;
    if current.project_id != project.project_id || current.revision != project.revision {
        return Err("The project changed while its version was staged. Previous versions were kept.".into());
    }
    let published = directory.join(format!("v1.0.{sequence}"));
    if published.symlink_metadata().is_ok() { return Err("The version destination is already in use.".into()); }
    check(ctx)?;
    fs::rename(staged.path(), &published).map_err(|_| "Cannot publish the completed historical version.")?;
    let _ = staged.keep();
    // Publication is complete even if a later directory flush or counter
    // update needs retry. The catalog reconciles committed directories.
    active.maintenance_pending |= sync(&directory).is_err()
        || write(&directory, "counter.json", &Counter { schema: 1, next }).is_err();
    active.history_access = None;
    versions = catalog(&TaskContext::default(), &directory, project_key.0)?;
    active.maintenance_pending |= retain_versions(&directory, &versions, active.document.as_deref())?;
    let mut versions = catalog(&TaskContext::default(), &directory, project_key.0)?;
    active.active_version = Some(sequence);
    versions.truncate(12);
    active.versions = Arc::new(versions);
    Ok(active)
}

pub(super) fn prepare_restore(ctx: &TaskContext, active: Session, selected: Version) -> Result<Restore, String> {
    let project = active.project.ok_or("Open a project before restoring a version.")?.0;
    let (directory, lock) = directory(project)?;
    let versions = catalog(ctx, &directory, project)?;
    let selected = versions.into_iter().find(|version| version.sequence == selected.sequence
        && version.packet_identity == selected.packet_identity && version.state_digest == selected.state_digest)
        .ok_or("This historical version changed or is no longer retained. Refresh the menu.")?;
    let lease = regular(&selected.packet.parent().ok_or("Invalid historical version path.")?.join("version.lock"), true)?;
    lease.try_lock_shared().map_err(|_| "This historical version is being updated. Retry shortly.")?;
    drop(lock);
    // Preserve current edits independently; this never overwrites the working
    // packet or the selected version. Its lease excludes it from retention.
    let current = snapshot(ctx, active, "before-version-restore")?;
    let preserved = current.versions.iter().find(|version| Some(version.sequence) == current.active_version)
        .ok_or("The current working state was not preserved. Restoration was cancelled.")?;
    verify_packet(ctx, preserved)?;
    verify_packet(ctx, &selected)?;
    Ok(Restore { current, selected, _lease: lease })
}

fn verify_packet(ctx: &TaskContext, selected: &Version) -> Result<(), String> {
    check(ctx)?;
    let mut file = regular(&selected.packet, false)?;
    if file.metadata().map_err(|_| "Cannot inspect the historical packet.")?.len() != selected.packet_identity.1 {
        return Err("The historical packet changed. Your current work was kept.".into());
    }
    let mut remaining = selected.packet_identity.1;
    let mut buffer = [0u8; 65_536];
    let mut hash = Sha256::new();
    while remaining != 0 {
        check(ctx)?;
        let count = remaining.min(buffer.len() as u64) as usize;
        file.read_exact(&mut buffer[..count]).map_err(|_| "The selected version packet is incomplete.")?;
        hash.update(&buffer[..count]);
        remaining -= count as u64;
    }
    if hash.finalize()[..] != selected.packet_identity.0 {
        return Err("The selected historical packet is corrupt. Your current work was preserved.".into());
    }
    Ok(())
}

pub(super) fn finish_restore(ctx: &TaskContext, mut restored: Session, preservation: &Restore) -> Result<Session, String> {
    let project = restored.project.ok_or("The selected version did not open a project.")?;
    if project != preservation.selected.project {
        return Err("The opened historical version has a different project state. Your current work was kept.".into());
    }
    let workspace = restored.workspace.as_ref().ok_or("The restored project workspace is unavailable.")?;
    let current = creator_storage::cc_032::save_transactional_snapshot(ctx, ProjectCommand::Open,
        restored.file.as_ref().ok_or("The restored live store is unavailable.")?)
        .map_err(|_| "The restored project could not be verified. Your previous work was kept.")?;
    restored.history_fingerprint = None;
    if fingerprint(ctx, &current.project, workspace.path(),
        current.document_digest, &mut restored.history_fingerprint)? != preservation.selected.state_digest {
        return Err("The restored project state differs from the selected version. Your previous work was kept.".into());
    }
    restored.grants = preservation.current.grants.clone();
    restored.document = preservation.current.document.clone();
    restored.packet_identity = preservation.current.packet_identity;
    restored.versions = preservation.current.versions.clone();
    restored.active_version = Some(preservation.selected.sequence);
    restored.dirty = true;
    restored.job_notice = Some("Historical version restored. Your previous working state remains in version history.");
    if let (Some(workspace), Some(document), Some((sha256, bytes))) = (
        restored.workspace.as_ref(), restored.document.as_ref(), restored.packet_identity,
    ) {
        let recovery = Recovery {
            schema: 1, document: document.clone(), sha256, bytes,
            project: project.0.to_string(), restored_revision: Some(project.1),
            active_version: restored.active_version,
        };
        write(workspace.path(), "recovery.json", &recovery)?;
    }
    Ok(restored)
}
