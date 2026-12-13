//! CC-31 · Migrate v1 projects without altering the originals
//! Assignment: planning/tickets/CC-31.md
//! Prerequisites: CC-30

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-31 · Migrate v1 projects without altering the originals
///
/// Import legacy floating times and incomplete browser-owned settings into a separate, validated v2 copy.
///
/// People can open old projects, see uncertain settings and retain manually typed captions.
///
/// # Implementation checklist
/// - [ ] `CC-31.01` Read existing v1 fixtures without writing to their path.
/// - [ ] `CC-31.02` Convert times with documented assumptions.
/// - [ ] `CC-31.03` Ask once before adopting uncertain legacy browser defaults.
/// - [ ] `CC-31.04` Retain manual cues and flag partial untimed cuts for alignment or correction.
/// - [ ] `CC-31.05` Validate the new document before adopting it.
/// - [ ] `CC-31.06` Leave the open project intact on cancellation or failure.
///
/// # Required behavior and failure handling
/// Load an old project with an empty word list, make a partial sentence cut and inspect its reconciliation warning. Cancel another migration and compare original hashes.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn migrate_legacy_copy(
    ctx: &TaskContext,
    original: &FileRecord,
    destination: &Path,
) -> Result<ProjectSnapshot, Failure> {
    use rusqlite::{Connection, OpenFlags, params};
    use serde_json::{Value, json};
    use sha2::{Digest as _, Sha256};
    use std::{collections::BTreeSet, fs, io::Read, sync::atomic::Ordering};

    const INVALID: Failure = Failure::Invalid("CC-31");
    const UNAVAILABLE: Failure = Failure::Unavailable("CC-31");
    const EPSILON: f64 = 0.000_001; // v1 Project::validate tolerance in seconds.
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-31"))
        } else {
            Ok(())
        }
    };
    check()?;

    // CC-31.01, .06. Only read the requested project. The v1 model permits
    // offline originals. A sourcePath in JSON never grants access to a file.
    let name = destination.file_name().ok_or(INVALID)?;
    let directory = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .canonicalize()
        .map_err(|_| UNAVAILABLE)?;
    let destination = directory.join(name);
    let vacant = || {
        for suffix in ["", "-journal", "-wal", "-shm"] {
            let mut file = name.to_os_string();
            file.push(suffix);
            match fs::symlink_metadata(directory.join(file)) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Ok(_) => return Err(INVALID),
                Err(_) => return Err(UNAVAILABLE),
            }
        }
        Ok(())
    };
    vacant()?;
    let meta = fs::symlink_metadata(&original.path).map_err(|_| UNAVAILABLE)?;
    if !meta.is_file() || meta.len() != original.bytes || original.bytes == 0 {
        return Err(INVALID);
    }
    let mut source = fs::File::open(&original.path).map_err(|_| UNAVAILABLE)?;
    if !source
        .metadata()
        .is_ok_and(|m| m.is_file() && m.len() == original.bytes)
    {
        return Err(INVALID);
    }
    let mut bytes = Vec::new();
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        check()?;
        let n = source.read(&mut buffer).map_err(|_| UNAVAILABLE)?;
        if n == 0 {
            break;
        }
        if (bytes.len() as u64)
            .checked_add(n as u64)
            .is_none_or(|len| len > original.bytes)
        {
            return Err(INVALID);
        }
        bytes.try_reserve(n).map_err(|_| UNAVAILABLE)?;
        bytes.extend_from_slice(&buffer[..n]);
        hasher.update(&buffer[..n]);
    }
    let digest: [u8; 32] = hasher.finalize().into();
    let source_bytes = i64::try_from(original.bytes).map_err(|_| INVALID)?;
    if bytes.len() as u64 != original.bytes || digest != original.sha256 {
        return Err(INVALID);
    }
    let project: Value = serde_json::from_slice(&bytes).map_err(|_| INVALID)?;
    if !project["name"].is_string()
        || project
            .get("schemaVersion")
            .is_some_and(|v| v.as_u64() != Some(1))
        || project.get("id").is_some_and(|v| !v.is_string())
    {
        return Err(INVALID);
    }

    // CC-31.02. Match the legacy exporter’s nine fractional decimal places.
    // Parse the formatted decimal as integer nanoseconds so an overflowing
    // float-to-integer cast can never saturate into a valid edit position.
    let ticks = |seconds: f64| -> Result<i64, Failure> {
        if !seconds.is_finite() || seconds < 0.0 {
            return Err(INVALID);
        }
        format!("{seconds:.9}")
            .replace('.', "")
            .parse()
            .map_err(|_| INVALID)
    };
    let interval = |start: f64, end: f64| {
        let (a, b) = (ticks(start)?, ticks(end)?);
        if b <= a {
            return Err(INVALID);
        }
        Ok([a, b])
    };
    let number = |item: &Value, key: &str, default: Option<f64>| {
        let v = match item.get(key) {
            Some(value) => value.as_f64(),
            None => default,
        };
        v.filter(|v| v.is_finite() && *v >= 0.0).ok_or(INVALID)
    };
    let mut ids = BTreeSet::new();
    let mut primary = Vec::new();
    let mut timing = serde_json::Map::new();
    let mut unaligned = Vec::new();
    for kind in ["clips", "audio", "overlays", "captions"] {
        let items: &[Value] = match project.get(kind) {
            Some(Value::Array(items)) => items,
            None => &[],
            _ => return Err(INVALID),
        };
        let mut records = Vec::with_capacity(items.len());
        for (index, item) in items.iter().enumerate() {
            check()?;
            // V1 auto-assigns missing IDs at load. Keep missing IDs distinct
            // by array and ordinal in the review, never by caption text.
            if let Some(id) = item.get("id") {
                let id = id.as_str().filter(|s| !s.is_empty()).ok_or(INVALID)?;
                if !ids.insert(id) {
                    return Err(INVALID);
                }
            }
            let start = number(item, "start", None)?;
            if matches!(kind, "clips" | "audio") {
                if !item["name"].is_string()
                    || item["sourcePath"].as_str().is_none_or(str::is_empty)
                {
                    return Err(INVALID);
                }
                let from = number(item, "sourceIn", None)?;
                let to = number(item, "sourceOut", None)?;
                let speed = number(item, "speed", Some(1.0))?;
                if speed == 0.0 {
                    return Err(INVALID);
                }
                let end = start + (to - from) / speed;
                let mut record = json!({
                    "source": interval(from, to)?,
                    "sequence": interval(start, end)?
                });
                if !item["sourceDuration"].is_null() {
                    let duration = number(item, "sourceDuration", None)?;
                    if duration <= 0.0 || to > duration + EPSILON {
                        return Err(INVALID);
                    }
                    record["sourceDuration"] = json!(ticks(duration)?);
                }
                if kind == "clips" {
                    number(item, "volume", Some(1.0))?;
                    if item.get("hasAudio").is_some_and(|v| !v.is_boolean()) {
                        return Err(INVALID);
                    }
                    primary.push((start, end));
                } else {
                    number(item, "volume", Some(0.25))?;
                    if item
                        .get("role")
                        .is_some_and(|r| !matches!(r.as_str(), Some("voice" | "music" | "effect")))
                    {
                        return Err(INVALID);
                    }
                    record["fadeIn"] = json!(ticks(number(item, "fadeIn", Some(0.0))?)?);
                    record["fadeOut"] = json!(ticks(number(item, "fadeOut", Some(0.0))?)?);
                }
                records.push(record);
                continue;
            }
            if !item["text"].is_string() {
                return Err(INVALID);
            }
            let end = number(item, "end", None)?;
            let mut record = json!({"sequence":interval(start,end)?});
            if kind == "overlays" {
                if number(item, "x", None)? > 1.0
                    || number(item, "y", None)? > 1.0
                    || number(item, "fontSize", Some(48.0))? == 0.0
                {
                    return Err(INVALID);
                }
                if let Some(value) = item.get("color") {
                    let hex = value
                        .as_str()
                        .and_then(|s| s.strip_prefix('#'))
                        .ok_or(INVALID)?;
                    if hex.len() != 6 || !hex.bytes().all(|c| c.is_ascii_hexdigit()) {
                        return Err(INVALID);
                    }
                }
                for key in ["enter", "exit"] {
                    if item.get(key).is_some_and(|a| {
                        !matches!(
                            a.as_str(),
                            Some(
                                "none"
                                    | "fade"
                                    | "pop"
                                    | "slideLeft"
                                    | "slideRight"
                                    | "slideUp"
                                    | "slideDown"
                            )
                        )
                    }) {
                        return Err(INVALID);
                    }
                }
                record["transitionSeconds"] =
                    json!(ticks(number(item, "transitionSeconds", Some(0.4))?)?);
            } else {
                // CC-31.04. A v1 file records no cut history. Keep all text
                // byte-for-byte and flag untimed cues for alignment if cut.
                let words: &[Value] = match item.get("words") {
                    Some(Value::Array(words)) => words,
                    None => &[],
                    _ => return Err(INVALID),
                };
                if words.is_empty() {
                    unaligned.push(index);
                }
                let mut previous = start;
                let mut ranges = Vec::with_capacity(words.len());
                for word in words {
                    check()?;
                    let left = number(word, "start", None)?;
                    let right = number(word, "end", None)?;
                    if !word["text"].is_string()
                        || left + EPSILON < start
                        || left + EPSILON < previous
                        || right > end + EPSILON
                    {
                        return Err(INVALID);
                    }
                    ranges.push(interval(left, right)?);
                    previous = right;
                }
                record["words"] = json!(ranges);
            }
            records.push(record);
        }
        timing.insert(kind.to_owned(), Value::Array(records));
    }
    primary.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    if primary
        .windows(2)
        .any(|pair| pair[0].1 > pair[1].0 + EPSILON)
    {
        return Err(INVALID);
    }
    let times = Value::Object(timing).to_string();
    let reconciliation = json!({
        "untimedCaptionIndices": unaligned,
        "onPartialCut": "Align to source audio or request manual correction. Preserve text until reviewed."
    }).to_string();
    check()?;

    // CC-31.03–06. Stage a review in isolation. Preserve the verified
    // original and timing by array ordinal. Leave user_version at zero:
    // this is never eligible for adoption as a saved v2 project.
    let mut staging = tempfile::Builder::new();
    staging.prefix(".cc-31-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        staging.permissions(fs::Permissions::from_mode(0o700));
    }
    let private = staging.tempdir_in(&directory).map_err(|_| UNAVAILABLE)?;
    let file = tempfile::NamedTempFile::new_in(private.path()).map_err(|_| UNAVAILABLE)?;
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW;
    let mut db = Connection::open_with_flags(file.path(), flags).map_err(|_| UNAVAILABLE)?;
    let mode: String = db
        .query_row("PRAGMA journal_mode=DELETE", [], |r| r.get(0))
        .map_err(|_| UNAVAILABLE)?;
    if !mode.eq_ignore_ascii_case("delete") {
        return Err(UNAVAILABLE);
    }
    db.execute_batch("PRAGMA synchronous=FULL; PRAGMA trusted_schema=OFF;")
        .map_err(|_| UNAVAILABLE)?;
    // serde_json::Value alone would silently keep the last duplicate key.
    let duplicate: bool = db
        .query_row(
            "SELECT EXISTS(
                SELECT 1 FROM json_tree(CAST(?1 AS TEXT))
                WHERE typeof(key)='text' GROUP BY parent,key HAVING count(*)>1
            )",
            [&bytes],
            |r| r.get(0),
        )
        .map_err(|_| INVALID)?;
    if duplicate {
        return Err(INVALID);
    }
    check()?;
    let tx = db.transaction().map_err(|_| UNAVAILABLE)?;
    tx.execute_batch(
        "CREATE TABLE migration_review (
            source_sha256 BLOB NOT NULL CHECK(length(source_sha256)=32),
            source_bytes INTEGER NOT NULL CHECK(source_bytes=length(source_json)),
            source_json BLOB NOT NULL, timing_ns TEXT NOT NULL,
            conversion_assumptions TEXT NOT NULL,
            preferences_pending INTEGER NOT NULL CHECK(preferences_pending=1),
            reconciliation TEXT NOT NULL
        ) STRICT;",
    )
    .map_err(|_| UNAVAILABLE)?;
    let assumptions = "V1 seconds rounded to nine decimal places as in the legacy exporter. \
        Intervals are half-open. Confirm browser-only export settings before adoption.";
    tx.execute(
        "INSERT INTO migration_review VALUES(?1,?2,?3,?4,?5,1,?6)",
        params![
            &digest[..],
            source_bytes,
            &bytes,
            &times,
            assumptions,
            &reconciliation
        ],
    )
    .map_err(|_| UNAVAILABLE)?;
    check()?;
    tx.commit().map_err(|_| UNAVAILABLE)?;
    db.close().map_err(|_| UNAVAILABLE)?;
    let db = Connection::open_with_flags(
        file.path(),
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )
    .map_err(|_| UNAVAILABLE)?;
    let integrity: String = db
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .map_err(|_| UNAVAILABLE)?;
    let valid: bool = db
        .query_row(
            "SELECT source_sha256=?1 AND source_bytes=?2 AND source_json=?3
             AND timing_ns=?4 AND conversion_assumptions=?5 AND preferences_pending=1
             AND reconciliation=?6 FROM migration_review",
            params![
                &digest[..],
                source_bytes,
                &bytes,
                &times,
                assumptions,
                &reconciliation
            ],
            |r| r.get(0),
        )
        .map_err(|_| UNAVAILABLE)?;
    if integrity != "ok" || !valid {
        return Err(INVALID);
    }
    db.close().map_err(|_| UNAVAILABLE)?;
    file.as_file().sync_all().map_err(|_| UNAVAILABLE)?;
    vacant()?;
    check()?;
    file.persist_noclobber(&destination).map_err(|e| {
        if e.error.kind() == std::io::ErrorKind::AlreadyExists {
            INVALID
        } else {
            UNAVAILABLE
        }
    })?;
    // The review has been published. This signature has no UI confirmation
    // input or caption track, so it cannot authorize a lossy replacement.
    Err(Failure::Pending("CC-31"))
}
