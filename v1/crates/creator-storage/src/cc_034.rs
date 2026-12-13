//! CC-34 · Persist worker jobs and recover expired leases
//! Assignment: planning/tickets/CC-34.md
//! Prerequisites: CC-32, CC-33

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-34 · Persist worker jobs and recover expired leases
///
/// Replace session-only job state with restartable work records for analysis, proxies and delivery.
///
/// Closing the app or losing a worker leaves valid work recoverable and prevents stale output from replacing fresh edits.
///
/// # Implementation checklist
/// - [ ] `CC-34.01` Persist IDs, input and configuration digests, revision, scope, lease, attempt, state and temporary path.
/// - [ ] `CC-34.02` Claim jobs atomically and renew with heartbeats.
/// - [ ] `CC-34.03` Expose progress, cancellation and retry.
/// - [ ] `CC-34.04` Revalidate expired leases and resume verified independent chunks only.
/// - [ ] `CC-34.05` Restart indivisible encodes in fresh staging.
/// - [ ] `CC-34.06` Check project revision before committing and retain stale results for review.
///
/// # Required behavior and failure handling
/// Kill an export mid-file and an analysis job mid-chunk. Reopen and resume safely, reject a late duplicate result and preserve the previous destination bytes and queued siblings.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn recover_expired_jobs(
    ctx: &TaskContext,
    store: &Path,
    now: SystemTime,
    action: JobAction<'_>,
) -> Result<Vec<DurableJob>, Failure> {
    use rusqlite::{Connection, OpenFlags, TransactionBehavior, params};
    use sha2::{Digest as _, Sha256};
    use std::{fs, io::Read, sync::atomic::Ordering, time::UNIX_EPOCH};

    const INVALID: Failure = Failure::Invalid("CC-34");
    const IO: Failure = Failure::Unavailable("CC-34");
    let spec = match action {
        JobAction::Submit(s)
        | JobAction::CancelQueued(s)
        | JobAction::Heartbeat { spec: s, .. }
        | JobAction::Complete { spec: s, .. }
        | JobAction::Claim { spec: s, .. }
        | JobAction::Retry { spec: s, .. } => Some(s),
        _ => None,
    };
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire)
            || (!matches!(action, JobAction::CancelQueued(_))
                && spec.is_some_and(|s| (s.cancelled)()))
        {
            Err(Failure::Cancelled("CC-34"))
        } else {
            Ok(())
        }
    };
    check()?;
    let started = std::time::Instant::now();
    let clock = || now.checked_add(started.elapsed()).ok_or(INVALID);
    let deadline = |at: SystemTime| -> Result<(i64, u32), Failure> {
        let delta = at.duration_since(UNIX_EPOCH).map_err(|_| INVALID)?;
        Ok((
            i64::try_from(delta.as_secs()).map_err(|_| INVALID)?,
            delta.subsec_nanos(),
        ))
    };
    let requested = ctx.job.map(|id| id.to_string());
    if !matches!(action, JobAction::Inspect)
        && (requested.is_none() || ctx.project.is_none() || ctx.revision.is_none())
    {
        return Err(INVALID);
    }
    let sql = |_: rusqlite::Error| IO;
    let counter = |value: &str| {
        value
            .parse::<u64>()
            .ok()
            .filter(|n| n.to_string() == value)
            .ok_or(INVALID)
    };

    // CC-34.01. Open only an existing CC-32 store. Share its writer lock
    // and never initialize a project, migrate a foreign file or enable WAL
    // on a standalone backup during recovery.
    let parent = store
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .canonicalize()
        .map_err(|_| IO)?;
    let file_name = store.file_name().ok_or(INVALID)?;
    let path = parent.join(file_name);
    let regular = |file: &Path, required: bool| -> Result<(), Failure> {
        match fs::symlink_metadata(file) {
            Ok(meta) if meta.is_file() => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    if meta.nlink() != 1 || meta.dev() != parent.metadata().map_err(|_| IO)?.dev() {
                        return Err(INVALID);
                    }
                }
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if meta.file_attributes() & 0x400 != 0 {
                        return Err(INVALID);
                    }
                }
                Ok(())
            }
            Ok(_) => Err(INVALID),
            Err(e) if !required && e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(IO),
        }
    };
    regular(&path, true)?;
    let mut lock_name = file_name.to_os_string();
    lock_name.push(".writer");
    let lock_path = parent.join(lock_name);
    regular(&lock_path, true)?;
    let writer = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&lock_path)
        .map_err(|_| IO)?;
    let active = match action {
        JobAction::Heartbeat { lease, .. }
        | JobAction::Checkpoint { lease, .. }
        | JobAction::Complete { lease, .. }
        | JobAction::Cancel(lease)
        | JobAction::Fail(lease) => Some(lease),
        _ => None,
    };
    // CC-34.02. A concurrent snapshot can briefly own the project writer.
    // Wait on the blocking executor only, never beyond the worker's lease.
    let acquire = || -> Result<(), Failure> {
        let until = match (active, spec) {
            (Some(lease), _) => lease.expires,
            (_, Some(s)) => clock()?.checked_add(s.lease_duration).ok_or(INVALID)?,
            _ => clock()?,
        };
        loop {
            check()?;
            match writer.try_lock() {
                Ok(()) => return Ok(()),
                Err(fs::TryLockError::WouldBlock) => {
                    let remaining = until.duration_since(clock()?).map_err(|_| IO)?;
                    std::thread::sleep(remaining.min(Duration::from_millis(20)));
                }
                Err(fs::TryLockError::Error(_)) => return Err(IO),
            }
        }
    };
    acquire()?;
    if writer.metadata().map_err(|_| IO)?.len() != 0 {
        return Err(INVALID);
    }
    let mut reserved = vec![path.clone(), lock_path.clone()];
    for suffix in ["-wal", "-shm", "-journal"] {
        let mut name = file_name.to_os_string();
        name.push(suffix);
        let sidecar = parent.join(name);
        regular(&sidecar, false)?;
        reserved.push(sidecar);
    }

    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
        | OpenFlags::SQLITE_OPEN_NOFOLLOW
        | OpenFlags::SQLITE_OPEN_PRIVATE_CACHE;
    let mut db = Connection::open_with_flags(&path, flags).map_err(sql)?;
    db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;")
        .map_err(sql)?;
    let app: i32 = db
        .query_row("PRAGMA application_id", [], |r| r.get(0))
        .map_err(sql)?;
    let version: i32 = db
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(sql)?;
    let journal: String = db
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .map_err(sql)?;
    if app != i32::from_be_bytes(*b"CCP2") || version != 2 || !journal.eq_ignore_ascii_case("wal") {
        return Err(INVALID);
    }

    // CC-34.06. Repeat this check after any unlocked file work. Check
    // the actual journal tail and not just the denormalized head pointer.
    let current = |db: &Connection| -> Result<(String, u64), Failure> {
        let redirected: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='trigger'
              AND lower(tbl_name) IN ('jobs','job_chunks','job_outputs'))",
                [],
                |r| r.get(0),
            )
            .map_err(sql)?;
        if redirected {
            return Err(INVALID);
        }
        let (project, head, digest, document): (String, String, Vec<u8>, String) = db
            .query_row(
                "SELECT p.project_id,p.head,r.digest,r.document FROM projects p
             JOIN revisions r ON r.project_id=p.project_id AND r.revision=p.head
             JOIN journal j ON j.project_id=p.project_id AND j.revision=p.head
             WHERE p.singleton=1 AND json_extract(r.document,'$.schema_version')=2
               AND json_extract(r.document,'$.project_id')=p.project_id
               AND json_extract(r.document,'$.revision')=p.head
               AND j.entry=(SELECT max(entry) FROM journal WHERE project_id=p.project_id)
               AND j.previous_revision IS (SELECT revision FROM journal
                 WHERE project_id=p.project_id AND entry<j.entry ORDER BY entry DESC LIMIT 1)",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .map_err(sql)?;
        if project.trim().is_empty()
            || digest.as_slice() != &Sha256::digest(document.as_bytes())[..]
            || ctx.project.is_some_and(|id| id.to_string() != project)
        {
            return Err(INVALID);
        }
        Ok((project, counter(&head)?))
    };
    let mut tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(sql)?;
    let (project, mut revision) = current(&tx)?;
    if matches!(action, JobAction::Inspect) {
        if ctx.revision.is_some_and(|r| r != revision) {
            return Err(INVALID);
        }
        let present: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='jobs')",
                [],
                |r| r.get(0),
            )
            .map_err(sql)?;
        if !present {
            return Ok(Vec::new());
        }
    }
    if matches!(
        action,
        JobAction::Submit(_) | JobAction::Claim { .. } | JobAction::Retry { .. }
    ) && ctx.revision != Some(revision)
    {
        return Err(INVALID);
    }
    check()?;

    // CC-34.01–03. Scope and both hashes belong to the frozen request.
    // Heartbeats have separate expiry and progress fields. A lease interval
    // must come from the persisted job, never from a desktop timeout.
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS jobs(
            project_id TEXT NOT NULL, job_id TEXT NOT NULL CHECK(length(trim(job_id))>0),
            revision TEXT NOT NULL, scope TEXT NOT NULL CHECK(length(trim(scope))>0),
            input_digest BLOB NOT NULL CHECK(length(input_digest)=32),
            config_digest BLOB NOT NULL CHECK(length(config_digest)=32),
            state TEXT NOT NULL CHECK(state IN ('queued','running','cancelled','failed','stale','completed')),
            attempt TEXT NOT NULL DEFAULT '0', generation TEXT NOT NULL DEFAULT '0',
            lease_owner TEXT, lease_duration_ns INTEGER, expires_sec INTEGER, expires_ns INTEGER,
            progress_bytes TEXT NOT NULL DEFAULT '0', temp_path TEXT,
            indivisible INTEGER NOT NULL CHECK(indivisible IN (0,1)),
            PRIMARY KEY(project_id,job_id),
            FOREIGN KEY(project_id,revision) REFERENCES revisions(project_id,revision),
            CHECK(state!='running' OR (
              lease_owner IS NOT NULL AND length(trim(lease_owner))>0
              AND lease_duration_ns IS NOT NULL AND lease_duration_ns>0
              AND expires_sec IS NOT NULL AND expires_ns IS NOT NULL AND expires_ns BETWEEN 0 AND 999999999
              AND temp_path IS NOT NULL AND length(temp_path)>0))
        ) STRICT;
        CREATE INDEX IF NOT EXISTS jobs_expiry ON jobs(project_id,state,expires_sec,expires_ns);
        CREATE TABLE IF NOT EXISTS job_chunks(
            project_id TEXT NOT NULL, job_id TEXT NOT NULL, ordinal INTEGER NOT NULL CHECK(ordinal>=0),
            revision TEXT NOT NULL, scope TEXT NOT NULL,
            input_digest BLOB NOT NULL CHECK(length(input_digest)=32),
            config_digest BLOB NOT NULL CHECK(length(config_digest)=32),
            independent INTEGER NOT NULL CHECK(independent IN (0,1)),
            chunk_path TEXT NOT NULL, bytes INTEGER NOT NULL CHECK(bytes>0),
            sha256 BLOB NOT NULL CHECK(length(sha256)=32), verified_generation TEXT,
            PRIMARY KEY(project_id,job_id,ordinal),
            FOREIGN KEY(project_id,job_id) REFERENCES jobs(project_id,job_id)
        ) STRICT;
        CREATE TABLE IF NOT EXISTS job_outputs(
            project_id TEXT NOT NULL, job_id TEXT NOT NULL, generation TEXT NOT NULL,
            path TEXT NOT NULL, bytes TEXT NOT NULL, sha256 BLOB NOT NULL CHECK(length(sha256)=32),
            PRIMARY KEY(project_id,job_id,generation),
            FOREIGN KEY(project_id,job_id) REFERENCES jobs(project_id,job_id)
        ) STRICT;"
    ).map_err(sql)?;

    // CC-34.01–03. Idempotent submission never resets an existing attempt.
    // Reusing the same ID with a different immutable request is an error.
    if let Some(s) = spec {
        let ns = i64::try_from(s.lease_duration.as_nanos()).map_err(|_| INVALID)?;
        if ns == 0
            || s.scope.trim().is_empty()
            || s.scope.contains('\0')
            || s.input.bytes == 0
            || s.input.path.as_os_str().is_empty()
        {
            return Err(INVALID);
        }
        if matches!(action, JobAction::Submit(_)) {
            tx.execute(
                "INSERT INTO jobs(project_id,job_id,revision,scope,input_digest,config_digest,
                  state,lease_duration_ns,indivisible)
                 VALUES(?1,?2,?3,?4,?5,?6,'queued',?7,?8)
                 ON CONFLICT(project_id,job_id) DO NOTHING",
                params![
                    project,
                    requested,
                    revision.to_string(),
                    s.scope,
                    &s.input.sha256[..],
                    &s.config_digest[..],
                    ns,
                    s.indivisible
                ],
            )
            .map_err(sql)?;
        }
    }

    let read = |db: &Connection, id: &str| -> Result<(DurableJob, u64, Duration), Failure> {
        let mut stmt = db
            .prepare(
                "SELECT j.revision,j.scope,j.input_digest,j.config_digest,j.indivisible,
                j.state,j.generation,j.attempt,j.lease_owner,j.lease_duration_ns,
                j.expires_sec,j.expires_ns,j.temp_path,j.progress_bytes,o.path,o.bytes,o.sha256
             FROM jobs j LEFT JOIN job_outputs o ON o.project_id=j.project_id
                AND o.job_id=j.job_id AND o.generation=j.generation
             WHERE j.project_id=?1 AND j.job_id=?2",
            )
            .map_err(sql)?;
        let mut rows = stmt.query(params![project, id]).map_err(sql)?;
        let row = rows.next().map_err(sql)?.ok_or(INVALID)?;
        let string = |i: usize| row.get::<_, String>(i).map_err(sql);
        let number = |i| counter(&string(i)?);
        let digest = |i: usize| -> Result<Digest, Failure> {
            row.get::<_, Vec<u8>>(i)
                .map_err(sql)?
                .try_into()
                .map_err(|_| INVALID)
        };
        let handle = JobHandle {
            project_id: project.clone(),
            job_id: id.to_owned(),
            revision: Revision(number(0)?),
        };
        let state = match string(5)?.as_str() {
            "queued" => JobState::Queued,
            "running" => JobState::Running,
            "completed" => JobState::Completed,
            "stale" => JobState::Stale,
            "cancelled" => JobState::Cancelled,
            "failed" => JobState::Failed,
            _ => return Err(INVALID),
        };
        let generation = number(6)?;
        let duration = Duration::from_nanos(
            u64::try_from(row.get::<_, i64>(9).map_err(sql)?).map_err(|_| INVALID)?,
        );
        let staging = row
            .get::<_, Option<String>>(12)
            .map_err(sql)?
            .map(|p| parent.join(p));
        let lease = if state == JobState::Running {
            let seconds =
                u64::try_from(row.get::<_, i64>(10).map_err(sql)?).map_err(|_| INVALID)?;
            let nanos = row.get::<_, u32>(11).map_err(sql)?;
            let owner = string(8)?;
            if nanos >= 1_000_000_000
                || owner.trim().is_empty()
                || staging.is_none()
                || duration.is_zero()
            {
                return Err(INVALID);
            }
            let expires = UNIX_EPOCH
                .checked_add(Duration::new(seconds, nanos))
                .ok_or(INVALID)?;
            Some(Lease {
                job: handle.clone(),
                owner,
                generation,
                expires,
            })
        } else {
            None
        };
        let result = if let Some(file) = row.get::<_, Option<String>>(14).map_err(sql)? {
            let path = parent.join(file);
            if staging.as_ref() != Some(&path)
                || !matches!(state, JobState::Completed | JobState::Stale)
            {
                return Err(INVALID);
            }
            Some(FileRecord {
                path,
                bytes: number(15)?,
                sha256: digest(16)?,
            })
        } else {
            None
        };
        Ok((
            DurableJob {
                handle,
                state,
                scope: string(1)?,
                input_digest: digest(2)?,
                config_digest: digest(3)?,
                indivisible: row.get(4).map_err(sql)?,
                attempt: number(7)?,
                lease,
                staging,
                progress_bytes: number(13)?,
                chunks: Vec::new(),
                result,
            },
            generation,
            duration,
        ))
    };

    // Inspection exposes progress and stale results but cannot grant a
    // worker permission to use the lease, source or staging path.
    if matches!(action, JobAction::Inspect) {
        let (seconds, nanos) = deadline(clock()?)?;
        tx.execute(
            "UPDATE jobs SET state='stale' WHERE project_id=?1 AND revision<>?2
               AND (?3 IS NULL OR job_id=?3) AND (state IN ('queued','completed')
               OR (state='running' AND (expires_sec,expires_ns)<=(?4,?5)))",
            params![project, revision.to_string(), requested, seconds, nanos],
        )
        .map_err(sql)?;
        let mut jobs = Vec::new();
        {
            let mut stmt = tx
                .prepare(
                    "SELECT job_id FROM jobs WHERE project_id=?1 AND (?2 IS NULL OR job_id=?2)
                    ORDER BY job_id",
                )
                .map_err(sql)?;
            let mut rows = stmt.query(params![project, requested]).map_err(sql)?;
            while let Some(row) = rows.next().map_err(sql)? {
                check()?;
                let (mut item, ..) = read(&tx, &row.get::<_, String>(0).map_err(sql)?)?;
                item.lease = None;
                item.staging = None;
                jobs.push(item);
            }
        }
        check()?;
        tx.commit().map_err(sql)?;
        return Ok(jobs);
    }

    let id = requested.as_deref().ok_or(INVALID)?;
    let (mut job, generation, duration) = read(&tx, id)?;
    let expected = job.handle.revision.0;
    if ctx.revision != Some(expected)
        || spec.is_some_and(|s| {
            s.scope != job.scope
                || s.input.sha256 != job.input_digest
                || s.config_digest != job.config_digest
                || s.lease_duration != duration
                || s.indivisible != job.indivisible
        })
    {
        return Err(INVALID);
    }
    let owns = |row: &DurableJob, after_scan: bool| -> Result<(), Failure> {
        if let Some(lease) = active {
            let current = row.lease.as_ref().ok_or(INVALID)?;
            // The same attempt may renew while a large checkpoint or
            // finished encode is being hashed. Never follow a new attempt.
            if lease.job != row.handle
                || lease.owner != current.owner
                || lease.generation != current.generation
                || lease.expires > current.expires
                || (!after_scan && lease.expires != current.expires)
                || current.expires <= clock()?
            {
                return Err(INVALID);
            }
        }
        Ok(())
    };
    owns(&job, false)?;
    let claimant = match action {
        JobAction::Claim { owner, staging, .. } | JobAction::Retry { owner, staging, .. } => {
            if owner.trim().is_empty() || owner.contains('\0') || duration.is_zero() {
                return Err(INVALID);
            }
            match (action, job.state) {
                (JobAction::Claim { .. }, JobState::Queued | JobState::Completed) => {}
                (JobAction::Claim { .. }, JobState::Running) => {
                    if job.lease.as_ref().ok_or(INVALID)?.expires > clock()? {
                        return Err(IO);
                    }
                }
                (
                    JobAction::Retry { .. },
                    JobState::Cancelled | JobState::Failed | JobState::Completed,
                ) => {}
                _ => return Err(INVALID),
            }
            let root = staging.canonicalize().map_err(|_| IO)?;
            if !root.is_dir() {
                return Err(INVALID);
            }
            Some((owner, root))
        }
        _ => None,
    };
    let mut stage = None;
    let mut verified = Vec::new();
    let mut reusable = false;
    let mut observed = Vec::new();
    if claimant.is_some()
        || matches!(
            action,
            JobAction::Complete { .. } | JobAction::Checkpoint { .. }
        )
    {
        // CC-34.04. Read immutable manifests before dropping the writer.
        // A filename in a database by itself is never a filesystem grant.
        let mut units = Vec::new();
        if let Some((_, root)) = &claimant
            && !job.indivisible
            && job.staging.as_ref().and_then(|p| p.parent()) == Some(root.as_path())
        {
            let mut stmt = tx
                .prepare(
                    "SELECT c.ordinal,c.chunk_path,c.bytes,c.sha256 FROM job_chunks c
                 JOIN jobs j USING(project_id,job_id)
                 WHERE c.project_id=?1 AND c.job_id=?2 AND c.independent=1
                   AND c.revision=j.revision AND c.scope=j.scope
                   AND c.input_digest=j.input_digest AND c.config_digest=j.config_digest
                 ORDER BY c.ordinal",
                )
                .map_err(sql)?;
            let mut rows = stmt.query(params![project, id]).map_err(sql)?;
            let mut paths = std::collections::BTreeSet::new();
            while let Some(row) = rows.next().map_err(sql)? {
                check()?;
                let leaf: String = row.get(1).map_err(sql)?;
                if !leaf.starts_with(".cc-34-")
                    || leaf.contains(['/', '\\', ':', '\0'])
                    || !paths.insert(leaf.clone())
                    || job.staging.as_ref() == Some(&root.join(&leaf))
                {
                    continue;
                }
                let ordinal =
                    u64::try_from(row.get::<_, i64>(0).map_err(sql)?).map_err(|_| INVALID)?;
                let record = FileRecord {
                    path: root.join(leaf),
                    bytes: u64::try_from(row.get::<_, i64>(2).map_err(sql)?)
                        .map_err(|_| INVALID)?,
                    sha256: row
                        .get::<_, Vec<u8>>(3)
                        .map_err(sql)?
                        .try_into()
                        .map_err(|_| INVALID)?,
                };
                units.push((ordinal, record));
            }
        }
        check()?;
        tx.commit().map_err(sql)?;
        writer.unlock().map_err(|_| IO)?;

        // Recheck both the open handle and the directory entry to detect
        // in-place changes or replacement while streaming the file.
        let unchanged = |before: &fs::Metadata, after: &fs::Metadata| {
            if !after.is_file()
                || before.len() != after.len()
                || before.modified().ok() != after.modified().ok()
            {
                return false;
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if before.dev() != after.dev()
                    || before.ino() != after.ino()
                    || before.ctime() != after.ctime()
                    || before.ctime_nsec() != after.ctime_nsec()
                {
                    return false;
                }
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if (before.file_attributes() | after.file_attributes()) & 0x400 != 0
                    || before.creation_time() != after.creation_time()
                {
                    return false;
                }
            }
            true
        };
        let safe_staging = |file: &Path, root: &Path| {
            file.parent() == Some(root)
                && file.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                    n.starts_with(".cc-34-") && !n.contains(['/', '\\', ':', '\0'])
                })
                && !reserved.iter().any(|p| p == file)
        };
        let mut buffer = [0u8; 64 * 1024];
        let mut scan = |record: &FileRecord,
                        root: Option<&Path>,
                        sync: bool|
         -> Result<Option<fs::Metadata>, Failure> {
            check()?;
            if record.bytes == 0 || root.is_some_and(|r| !safe_staging(&record.path, r)) {
                return Ok(None);
            }
            let Ok(named) = record.path.symlink_metadata() else {
                return Ok(None);
            };
            if !named.is_file() || named.len() != record.bytes {
                return Ok(None);
            }
            #[cfg(unix)]
            if root.is_some() {
                use std::os::unix::fs::MetadataExt;
                if named.nlink() != 1 {
                    return Ok(None);
                }
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if named.file_attributes() & 0x400 != 0 {
                    return Ok(None);
                }
            }
            let Ok(mut stream) = fs::OpenOptions::new()
                .read(true)
                .write(sync)
                .open(&record.path)
            else {
                return Ok(None);
            };
            if !unchanged(&named, &stream.metadata().map_err(|_| IO)?) {
                return Ok(None);
            }
            if sync {
                stream.sync_all().map_err(|_| IO)?;
            }
            let mut hash = Sha256::new();
            let mut remaining = record.bytes;
            while remaining > 0 {
                check()?;
                let take = remaining.min(buffer.len() as u64) as usize;
                if stream.read_exact(&mut buffer[..take]).is_err() {
                    return Ok(None);
                }
                hash.update(&buffer[..take]);
                remaining -= take as u64;
            }
            let Ok(after) = record.path.symlink_metadata() else {
                return Ok(None);
            };
            if !unchanged(&named, &after) || hash.finalize()[..] != record.sha256 {
                return Ok(None);
            }
            Ok(Some(after))
        };
        if let Some((_, root)) = &claimant {
            let source = &spec.ok_or(INVALID)?.input;
            let confirmed = scan(source, None, false)?.ok_or(INVALID)?;
            observed.push((source.path.clone(), confirmed));
            if matches!(action, JobAction::Claim { .. })
                && job.state == JobState::Completed
                && let Some(record) = &job.result
                && let Some(meta) = scan(record, Some(root), false)?
            {
                observed.push((record.path.clone(), meta));
                reusable = true;
            }
            if !reusable {
                for (ordinal, record) in units {
                    if let Some(meta) = scan(&record, Some(root), false)? {
                        verified.push((ordinal, record, meta));
                    }
                }
                // CC-34.05. Never resume an encode by appending to an old
                // output. Allocate a fresh attempt on the caller's volume.
                let next = tempfile::Builder::new()
                    .prefix(".cc-34-")
                    .tempfile_in(root)
                    .map_err(|_| IO)?;
                next.as_file().sync_all().map_err(|_| IO)?;
                let meta = next.as_file().metadata().map_err(|_| IO)?;
                let file = next.into_temp_path();
                observed.push((file.to_path_buf(), meta));
                stage = Some(file);
                #[cfg(unix)]
                fs::File::open(root)
                    .and_then(|f| f.sync_all())
                    .map_err(|_| IO)?;
            }
        } else {
            let dest = job.staging.as_ref().ok_or(INVALID)?;
            let root = dest.parent().ok_or(INVALID)?;
            let record = match action {
                JobAction::Complete { output, .. } if output.path == *dest => output,
                JobAction::Checkpoint { chunk, .. } if !job.indivisible && chunk.path != *dest => {
                    chunk
                }
                _ => return Err(INVALID),
            };
            let confirmed = scan(record, Some(root), true)?.ok_or(INVALID)?;
            observed.push((record.path.clone(), confirmed));
            #[cfg(unix)]
            fs::File::open(root)
                .and_then(|f| f.sync_all())
                .map_err(|_| IO)?;
        }

        // CC-34.02, .06. A competing claim, cancellation or revision
        // change during unlocked I/O cannot grant stale ownership.
        check()?;
        acquire()?;
        regular(&path, true)?;
        regular(&lock_path, true)?;
        tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        let (p, head) = current(&tx)?;
        if p != project || (claimant.is_some() && head != expected) {
            return Err(INVALID);
        }
        revision = head;
        let (latest, epoch, window) = read(&tx, id)?;
        let stamp = |v: &DurableJob| {
            v.lease
                .as_ref()
                .map(|l| (l.generation, l.owner.clone(), l.expires))
        };
        if generation != epoch
            || duration != window
            || job.handle != latest.handle
            || job.attempt != latest.attempt
            || job.state != latest.state
            || (claimant.is_some() && stamp(&job) != stamp(&latest))
            || job.input_digest != latest.input_digest
            || job.config_digest != latest.config_digest
            || job.scope != latest.scope
            || job.indivisible != latest.indivisible
            || job.staging != latest.staging
            || job.result != latest.result
        {
            return Err(INVALID);
        }
        job = latest;
        owns(&job, true)?;
        for (file, meta) in observed {
            if !unchanged(&meta, &file.symlink_metadata().map_err(|_| IO)?) {
                return Err(INVALID);
            }
        }
        verified.retain(|(_, record, meta)| {
            record
                .path
                .symlink_metadata()
                .is_ok_and(|m| unchanged(meta, &m))
        });
    }
    let epoch = generation.to_string();
    let mut chunks = Vec::new();
    let mut worker_reply = false;
    match action {
        JobAction::Submit(_) => {}
        JobAction::Claim { .. } if reusable => {}
        JobAction::Claim { .. } | JobAction::Retry { .. } => {
            let (owner, _) = claimant.ok_or(INVALID)?;
            let next = stage.as_ref().ok_or(INVALID)?;
            let name = next.to_str().ok_or(INVALID)?;
            let fresh = generation.checked_add(1).ok_or(INVALID)?.to_string();
            let attempt = job.attempt.checked_add(1).ok_or(INVALID)?.to_string();
            tx.execute(
                "UPDATE job_chunks SET verified_generation=NULL WHERE project_id=?1 AND job_id=?2",
                params![project, id],
            )
            .map_err(sql)?;
            let mut progress = 0u64;
            for (ordinal, record, _) in verified {
                check()?;
                let leaf = record
                    .path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .ok_or(INVALID)?;
                let matched = tx.execute(
                    "UPDATE job_chunks SET verified_generation=?1 WHERE project_id=?2 AND job_id=?3
                       AND ordinal=?4 AND independent=1 AND chunk_path=?5 AND bytes=?6 AND sha256=?7
                       AND revision=?8 AND scope=?9 AND input_digest=?10 AND config_digest=?11",
                    params![
                        fresh, project, id, i64::try_from(ordinal).map_err(|_| INVALID)?,
                        leaf, i64::try_from(record.bytes).map_err(|_| INVALID)?,
                        &record.sha256[..], expected.to_string(), job.scope,
                        &job.input_digest[..], &job.config_digest[..]
                    ],
                ).map_err(sql)?;
                if matched == 1 {
                    progress = progress.checked_add(record.bytes).ok_or(INVALID)?;
                    chunks.push((ordinal, record));
                }
            }
            let start = clock()?;
            let (sec, ns) = deadline(start.checked_add(duration).ok_or(INVALID)?)?;
            let (at, sub) = deadline(start)?;
            let modified = tx
                .execute(
                    "UPDATE jobs SET state='running',lease_owner=?1,generation=?2,attempt=?3,
                      expires_sec=?4,expires_ns=?5,temp_path=?6,progress_bytes=?7
                 WHERE project_id=?8 AND job_id=?9 AND revision=?10 AND generation=?11
                   AND (state<>'running' OR (expires_sec,expires_ns)<=(?12,?13))",
                    params![
                        owner,
                        fresh,
                        attempt,
                        sec,
                        ns,
                        name,
                        progress.to_string(),
                        project,
                        id,
                        expected.to_string(),
                        epoch,
                        at,
                        sub
                    ],
                )
                .map_err(sql)?;
            if modified != 1 {
                return Err(INVALID);
            }
            worker_reply = true;
        }
        JobAction::CancelQueued(_) => {
            if tx
                .execute(
                    "UPDATE jobs SET state='cancelled' WHERE project_id=?1 AND job_id=?2
                  AND state='queued' AND generation=?3",
                    params![project, id, epoch],
                )
                .map_err(sql)?
                != 1
            {
                return Err(INVALID);
            }
        }
        JobAction::Heartbeat { progress_bytes, .. } => {
            if progress_bytes < job.progress_bytes {
                return Err(INVALID);
            }
            let prior = job.lease.as_ref().ok_or(INVALID)?.expires;
            let expires = clock()?.checked_add(duration).ok_or(INVALID)?.max(prior);
            let (sec, ns) = deadline(expires)?;
            if tx
                .execute(
                    "UPDATE jobs SET expires_sec=?1,expires_ns=?2,progress_bytes=?3
                 WHERE project_id=?4 AND job_id=?5 AND generation=?6 AND state='running'",
                    params![sec, ns, progress_bytes.to_string(), project, id, epoch],
                )
                .map_err(sql)?
                != 1
            {
                return Err(INVALID);
            }
            worker_reply = true;
        }
        JobAction::Checkpoint { ordinal, chunk, .. } => {
            let ordinal = i64::try_from(ordinal).map_err(|_| INVALID)?;
            let bytes = i64::try_from(chunk.bytes).map_err(|_| INVALID)?;
            // One independently reusable unit per ordinal. A worker may
            // replace an invalid unit, never count the same path twice.
            let leaf = chunk
                .path
                .file_name()
                .and_then(|v| v.to_str())
                .ok_or(INVALID)?;
            let conflict: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM job_chunks WHERE project_id=?1 AND job_id=?2
                 AND ordinal<>?3 AND chunk_path=?4)",
                    params![project, id, ordinal, leaf],
                    |r| r.get(0),
                )
                .map_err(sql)?;
            if conflict || expected != revision {
                return Err(INVALID);
            }
            tx.execute(
                "INSERT INTO job_chunks(project_id,job_id,ordinal,revision,scope,input_digest,
                     config_digest,independent,chunk_path,bytes,sha256,verified_generation)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,1,?8,?9,?10,?11)
                 ON CONFLICT(project_id,job_id,ordinal) DO UPDATE SET
                     revision=excluded.revision,scope=excluded.scope,input_digest=excluded.input_digest,
                     config_digest=excluded.config_digest,independent=1,chunk_path=excluded.chunk_path,
                     bytes=excluded.bytes,sha256=excluded.sha256,verified_generation=excluded.verified_generation",
                params![
                    project, id, ordinal, expected.to_string(), job.scope,
                    &job.input_digest[..], &job.config_digest[..],
                    leaf, bytes, &chunk.sha256[..], epoch
                ],
            ).map_err(sql)?;
            worker_reply = true;
        }
        JobAction::Complete { .. } | JobAction::Cancel(_) | JobAction::Fail(_) => {
            // CC-34.06. Keep the result reference for review. No final
            // destination is touched by the queue, including on failure.
            let mut progress = job.progress_bytes;
            let state = match action {
                JobAction::Complete {
                    output,
                    progress_bytes,
                    ..
                } => {
                    progress = progress_bytes.max(progress);
                    let name = output.path.to_str().ok_or(INVALID)?;
                    tx.execute(
                        "INSERT INTO job_outputs(project_id,job_id,generation,path,bytes,sha256)
                         VALUES(?1,?2,?3,?4,?5,?6)",
                        params![
                            project,
                            id,
                            epoch,
                            name,
                            output.bytes.to_string(),
                            &output.sha256[..]
                        ],
                    )
                    .map_err(sql)?;
                    if expected == revision {
                        "completed"
                    } else {
                        "stale"
                    }
                }
                JobAction::Cancel(_) => "cancelled",
                _ => "failed",
            };
            if tx
                .execute(
                    "UPDATE jobs SET state=?1,progress_bytes=?2
                 WHERE project_id=?3 AND job_id=?4 AND generation=?5 AND state='running'",
                    params![state, progress.to_string(), project, id, epoch],
                )
                .map_err(sql)?
                != 1
            {
                return Err(INVALID);
            }
        }
        JobAction::Inspect => return Err(INVALID),
    }
    let (mut result, ..) = read(&tx, id)?;
    if !worker_reply {
        result.lease = None;
        result.staging = None;
    }
    result.chunks = chunks;
    // The write lock is held up to this commit. An old worker cannot
    // complete against a new owner's generation, even on clock expiry.
    check()?;
    owns(&job, true)?;
    tx.commit().map_err(sql)?;
    if let Some(mut file) = stage {
        file.disable_cleanup(true);
    }
    Ok(vec![result])
}
