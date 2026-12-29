//! CC-148 · Install and roll back pinned scene runtime packs
//! Assignment: planning/tickets/CC-148.md
//! Prerequisites: CC-34, CC-146

use creator_contracts::{
    Failure, TaskContext,
    domain::{Digest, PackAction},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::{
    io::Read,
    sync::{LazyLock, atomic::Ordering},
};

/// CC-148. Catalog metadata and its independently trusted digest come from the
/// host, never from a model. The image is opaque to the authoring process.
/// The deferred opener supplies managed, offline or existing runtime bytes.
pub struct RuntimePack<'a> {
    /// References in the catalog carry IDs, collection, title and SHA-256.
    /// Keep large document bodies separate from the runtime lookup path.
    pub references: &'a std::collections::BTreeMap<String, String>,
    pub manifest: &'a Value,
    pub trusted_manifest_sha256: Digest,
    /// CC-176. Only the host may provide a locally reviewed proposal ID.
    /// The host must authorize this exact pack via progress before opening it.
    pub approved_dependency_proposal: Option<&'a str>,
    pub open: Box<dyn FnOnce() -> std::io::Result<Box<dyn Read + 'a>> + 'a>,
}
pub static CONTRACTS: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../planning/specifications/MANIM_TOOLS.json"
    ))
    .expect("embedded tool manifest")
});
pub(crate) static INVENTORY: LazyLock<Result<jsonschema::Validator, String>> =
    LazyLock::new(|| {
        let schema = &CONTRACTS["tools"][3]["outputSchema"];
        let mut data = schema["oneOf"][0]["properties"]["data"].clone();
        data["$defs"] = schema["$defs"].clone();
        jsonschema::draft202012::options()
            .build(&data)
            .map_err(|e| e.to_string())
    });
pub static RECORD: LazyLock<Result<jsonschema::Validator, String>> = LazyLock::new(|| {
    let schema = &CONTRACTS["tools"][0]["outputSchema"];
    let mut data = schema["$defs"]["runtime_record"].clone();
    data["$defs"] = schema["$defs"].clone();
    jsonschema::draft202012::options()
        .build(&data)
        .map_err(|e| e.to_string())
});

/// CC-148 · Install and roll back pinned scene runtime packs
///
/// Separate authoring dependencies from the core desktop install and from provider credentials.
///
/// Each qualified OS and architecture can use a managed pack, verified offline pack or tested existing runtime.
///
/// # Implementation checklist
/// - [ ] `CC-148.01` Resolve exact engine versions, fonts, TeX needs, plugins and lock hashes.
/// - [ ] `CC-148.02` Present size and installation progress before download.
/// - [ ] `CC-148.03` Verify provenance, integrity and platform compatibility.
/// - [ ] `CC-148.04` Create a new pin on upgrade and keep referenced old pins.
/// - [ ] `CC-148.05` Allow simple diagrams without full TeX.
/// - [ ] `CC-148.06` Reclaim failed staging without changing active projects.
///
/// # Required behavior and failure handling
/// Break an offline pack checksum, interrupt an upgrade and reopen the original scene with its existing pin. Test each architecture.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// Run on the runtime worker. The first progress event precedes opening the
/// source and lets the host decline the download. Only a commit switches pins.
pub fn manage_scene_runtime(
    ctx: &TaskContext,
    registry: &mut Connection,
    action: PackAction,
    package: RuntimePack<'_>,
    mut progress: impl FnMut(u64, u64) -> bool,
) -> Result<Value, Failure> {
    let sql = |_| Failure::Unavailable("Could not stage runtime. Check storage and retry.");
    let invalid = Failure::Invalid("Invalid runtime catalog or dependency manifest");
    let m = package.manifest;
    let catalog = m.to_string();
    let record = &m["runtime"];
    let pin = &record["pin"];
    let id = pin["runtime_pin_id"].as_str().ok_or(invalid.clone())?;
    let engine = pin["engine"].as_str().ok_or(invalid.clone())?;
    let size = m["bytes"]
        .as_u64()
        .filter(|n| *n > 0 && *n <= i64::MAX as u64)
        .ok_or(invalid.clone())?;
    let sha = |bytes: &[u8]| format!("{:x}", Sha256::digest(bytes));
    let lock = m["lock"].as_str().ok_or(invalid.clone())?;
    if record["capabilities"]["isolated_execution_available"] == true
        && record["capabilities"]["isolation_profile_id"]
            .as_str()
            .is_none()
    {
        return Err(invalid);
    }
    let repository = match engine {
        "manimgl" => "https://github.com/3b1b/manim",
        "manim_community" => "https://github.com/ManimCommunity/manim",
        _ => return Err(invalid),
    };
    if <[u8; 32]>::from(Sha256::digest(&catalog)) != package.trusted_manifest_sha256
        || !RECORD.as_ref().is_ok_and(|schema| schema.is_valid(record))
        || record["availability"] != "available"
        || pin["source_repository"] != repository
        || pin["dependency_lock_sha256"] != sha(lock.as_bytes())
        || ["package_version", "python_version", "adapter_version"]
            .iter()
            .any(|k| {
                pin[k].as_str().is_none_or(|v| {
                    matches!(
                        v.trim().to_lowercase().as_str(),
                        "" | "latest" | "main" | "master" | "stable" | "*"
                    )
                })
            })
        || m["os"] != std::env::consts::OS
        || m["arch"] != std::env::consts::ARCH
        || ["notices", "recipe", "source"]
            .iter()
            .any(|k| m[k].as_str().is_none_or(|s| s.trim().is_empty()))
    {
        return Err(invalid);
    }
    let dependencies: Value = serde_json::from_str(lock).map_err(|_| invalid.clone())?;
    for key in ["fonts", "plugins"] {
        let deps = dependencies[key].as_object().ok_or(invalid.clone())?;
        if deps.iter().any(|(name, d)| {
            name.trim().is_empty()
                || d.as_str()
                    .is_none_or(|s| s.len() != 64 || !s.bytes().all(|b| b.is_ascii_hexdigit()))
        }) {
            return Err(invalid);
        }
    }
    // CC-176. Optional catalog and lock maps live inside the trusted pack.
    // Dependency artifacts are part of that verified image. No package URLs
    // or unpinned selectors are passed on to a resolver or shell.
    for map in [
        dependencies.get("dependencies"),
        m.get("dependency_catalog"),
    ]
    .into_iter()
    .flatten()
    {
        for (key, item) in map.as_object().ok_or(invalid.clone())? {
            let (kind, name) = key.split_once(':').ok_or(invalid.clone())?;
            let version = item["version"].as_str().ok_or(invalid.clone())?;
            let source = item["source"].as_str().ok_or(invalid.clone())?;
            let sha = item["artifact_sha256"].as_str().ok_or(invalid.clone())?;
            if !matches!(kind, "python_package" | "system_capability")
                || !name
                    .as_bytes()
                    .first()
                    .is_some_and(u8::is_ascii_alphanumeric)
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
                || name.ends_with('-')
                || name.contains("--")
                || version
                    .split('.')
                    .any(|part| part.is_empty() || part.eq_ignore_ascii_case("x"))
                || !version.as_bytes().first().is_some_and(u8::is_ascii_digit)
                || !version
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._+-!".contains(&b))
                || source.is_empty()
                || !source
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                || sha.len() != 64
                || !sha.bytes().all(|b| b.is_ascii_hexdigit())
            {
                return Err(invalid);
            }
        }
    }
    if !dependencies["tex"].is_boolean() || m.get("references").is_none_or(|v| !v.is_array()) {
        return Err(invalid);
    }
    if matches!(action, PackAction::Remove) {
        return Err(Failure::Unavailable("Cannot remove a retained runtime pin"));
    }
    let cancelled = || ctx.cancelled.load(Ordering::Acquire);
    if cancelled() || !progress(0, size) || cancelled() {
        return Err(Failure::Cancelled("CC-148"));
    }
    let tx = registry
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(sql)?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS scene_runtime_v1(pin TEXT PRIMARY KEY,engine TEXT NOT NULL,record TEXT NOT NULL,lock TEXT NOT NULL,manifest TEXT NOT NULL,bytes INTEGER NOT NULL);
 CREATE TABLE IF NOT EXISTS scene_default_v1(engine TEXT PRIMARY KEY,pin TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS scene_image_v1(pin TEXT NOT NULL,part INTEGER NOT NULL,bytes BLOB NOT NULL,PRIMARY KEY(pin,part)) WITHOUT ROWID;
 CREATE TABLE IF NOT EXISTS scene_reference_v1(pin TEXT NOT NULL,id TEXT NOT NULL,kind TEXT NOT NULL,title TEXT NOT NULL,body TEXT NOT NULL,digest TEXT NOT NULL,PRIMARY KEY(pin,id)) WITHOUT ROWID;").map_err(sql)?;
    let stored: Option<String> = tx
        .query_row(
            "SELECT manifest FROM scene_runtime_v1 WHERE pin=?1",
            [id],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql)?;
    if let Some(approved) = package.approved_dependency_proposal {
        let record: String = tx
            .query_row(
                "SELECT review FROM scene_proposal_v1 WHERE id=?1",
                [approved],
                |row| row.get(0),
            )
            .map_err(|_| invalid.clone())?;
        let review: Value = serde_json::from_str(&record).map_err(|_| invalid.clone())?;
        if stored.is_some()
            || review["receipt"]["status"] != "proposed"
            || review["receipt"]["next_action"] != "request_user_decision"
            || review["receipt"]["proposal_id"] != approved
            || review["receipt"]["affected_runtime_pin_id"] == id
            || review["snapshot"]["runtime_pin"]["engine"] != engine
            || review["receipt"]["proposed_new_lock_sha256"] != pin["dependency_lock_sha256"]
            || review["proposed_lock"] != lock
        {
            return Err(invalid);
        }
    }
    let mut h = Sha256::new();
    let mut done = 0u64;
    if let Some(previous) = stored {
        if previous != catalog {
            return Err(Failure::Invalid("A changed runtime requires a new pin"));
        }
        let mut query = tx
            .prepare("SELECT bytes FROM scene_image_v1 WHERE pin=?1 ORDER BY part")
            .map_err(sql)?;
        let mut rows = query.query([id]).map_err(sql)?;
        while let Some(row) = rows.next().map_err(sql)? {
            let part = row
                .get_ref(0)
                .map_err(sql)?
                .as_blob()
                .map_err(|_| invalid.clone())?;
            done += part.len() as u64;
            h.update(part);
            if cancelled() || !progress(done, size) {
                return Err(Failure::Cancelled("CC-148"));
            }
        }
    } else {
        if matches!(action, PackAction::Rollback) {
            return Err(Failure::Unavailable(
                "Install the missing previous pin first",
            ));
        }
        let mut source = std::io::BufReader::with_capacity(
            262144,
            (package.open)().map_err(|_| Failure::Unavailable("Runtime source unavailable"))?,
        );
        let mut buffer = vec![0; 262144];
        let mut insert = tx
            .prepare("INSERT INTO scene_image_v1 VALUES(?1,?2,?3)")
            .map_err(sql)?;
        loop {
            if cancelled() {
                return Err(Failure::Cancelled("CC-148"));
            }
            let n = (size - done).min(buffer.len() as u64) as usize;
            if n == 0 {
                if source
                    .read(&mut buffer[..1])
                    .map_err(|_| Failure::Unavailable("Runtime transfer interrupted"))?
                    != 0
                {
                    return Err(invalid);
                }
                break;
            }
            source
                .read_exact(&mut buffer[..n])
                .map_err(|_| Failure::Unavailable("Runtime transfer interrupted"))?;

            h.update(&buffer[..n]);
            insert
                .execute(params![id, done as i64, &buffer[..n]])
                .map_err(sql)?;
            done += n as u64;
            if !progress(done, size) {
                return Err(Failure::Cancelled("CC-148"));
            }
        }
        for item in m["references"].as_array().ok_or(invalid.clone())? {
            if cancelled() {
                return Err(Failure::Cancelled("CC-148"));
            }

            let key = item["id"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or(invalid.clone())?;
            let kind = item["kind"]
                .as_str()
                .filter(|s| matches!(*s, "documentation" | "source" | "examples" | "adapter"))
                .ok_or(invalid.clone())?;
            let title = item["title"].as_str().ok_or(invalid.clone())?;
            let body = package.references.get(key).ok_or(invalid.clone())?;
            let digest = sha(body.as_bytes());
            if item["sha256"] != digest {
                return Err(Failure::Invalid("Pinned reference checksum mismatch"));
            }
            tx.execute(
                "INSERT INTO scene_reference_v1 VALUES(?1,?2,?3,?4,?5,?6)",
                params![id, key, kind, title, body, digest],
            )
            .map_err(sql)?;
        }
        tx.execute(
            "INSERT INTO scene_runtime_v1 VALUES(?1,?2,?3,?4,?5,?6)",
            params![id, engine, record.to_string(), lock, catalog, size as i64],
        )
        .map_err(sql)?;
    }
    if done != size || pin["runtime_image_sha256"] != format!("{:x}", h.finalize()) {
        return Err(Failure::Invalid("Runtime size or checksum mismatch"));
    }
    tx.execute("INSERT INTO scene_default_v1 VALUES(?1,?2) ON CONFLICT(engine) DO UPDATE SET pin=excluded.pin",params![engine,id]).map_err(sql)?;
    if cancelled() {
        return Err(Failure::Cancelled("CC-148"));
    }
    tx.commit().map_err(sql)?;
    Ok(json!({"runtime":record,"dependencies":dependencies,"bytes":done}))
}
