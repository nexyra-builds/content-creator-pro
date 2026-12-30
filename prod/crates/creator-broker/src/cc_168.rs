//! CC-168 · manim_apply_files — Atomically edit project files
//! Assignment: planning/tickets/CC-168.md
//! Prerequisites: CC-154, CC-166, CC-167

use crate::cc_154::{CANCELLED, CONFLICT, CORRUPT, DENIED, Host, INVALID, Reply, STORAGE};
use creator_animation_api::cc_146::{
    BoundResources, RevisionInputs, SourceContent, SourceFile, archive_animation_revision,
};
use creator_contracts::{Failure, TaskContext, domain::ToolInvocation};
use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::Ordering,
};

/// CC-168 · manim_apply_files — Atomically edit project files
///
/// Apply an all-or-nothing file transaction against expected_revision and per-file hashes. Create a new recoverable revision. Never write outside the project or execute changed code.
///
/// Apply a multi-file patch atomically with a recoverable revision.
///
/// # Implementation checklist
/// - [ ] `CC-168.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/6. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-168.02` Check host authorization and resource scope on each invocation. Required input fields include project_id, expected_revision, operations, summary, idempotency_key.
/// - [ ] `CC-168.03` Validate paths, operations, expected revision and file hashes.
/// - [ ] `CC-168.04` Stage all operations before publishing one revision.
/// - [ ] `CC-168.05` Reject escape attempts, symlinks and stale writes.
/// - [ ] `CC-168.06` Leave current working content intact on failure.
/// - [ ] `CC-168.07` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Fail the last operation of a multi-file change and verify byte-for-byte preservation of earlier files. Retry valid work exactly once.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
pub(crate) fn manim_apply_files(
    ctx: &TaskContext,
    host: &Host<'_>,
    args: &Value,
    tx: &Transaction<'_>,
    call: &ToolInvocation,
    restore: Option<&Value>,
) -> Reply {
    let project = args["project_id"].as_str().ok_or(INVALID)?;
    let expected = &args["expected_revision"];
    let (_, current) = crate::cc_165::manim_inspect_project(
        ctx,
        host,
        &json!({"project_id":project,"revision":expected}),
        restore.is_some(),
    )?;
    let head = current["revision"].as_u64().ok_or(CORRUPT)?;
    let doc = restore.unwrap_or(&current);
    let operations = if restore.is_some() {
        &[][..]
    } else {
        if args["summary"].as_str().is_none_or(|s| s.trim().is_empty()) {
            return Err(INVALID);
        }
        args["operations"].as_array().ok_or(INVALID)?.as_slice()
    };
    // A retry must still have the grant for every targeted source file.
    let allowed: BTreeSet<_> = host.scope.files.iter().map(|id| id.0.as_str()).collect();
    for op in operations {
        if let Some(id) = op["file_id"].as_str()
            && !allowed.contains(id)
        {
            return Err(DENIED);
        }
    }
    let key = format!(
        "{:x}",
        Sha256::digest(
            json!([
                host.principal,
                host.project.to_string(),
                call.name,
                project,
                args["idempotency_key"]
            ])
            .to_string()
        )
    );
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS scene_mutation_v1(
        key TEXT PRIMARY KEY, request BLOB NOT NULL, receipt TEXT NOT NULL) WITHOUT ROWID",
    )
    .map_err(|_| STORAGE)?;
    let prior: Option<(Vec<u8>, String)> = tx
        .query_row(
            "SELECT request,receipt FROM scene_mutation_v1 WHERE key=?1",
            [&key],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|_| STORAGE)?;
    if let Some((hash, receipt)) = prior {
        if hash != call.request_digest {
            return Err(CONFLICT);
        }
        let mut data: Value = serde_json::from_str(&receipt).map_err(|_| CORRUPT)?;
        let packet: String = tx
            .query_row(
                "SELECT document FROM scene_revision_v1 WHERE project=?1 AND revision=?2",
                params![project, i64::try_from(head + 1).map_err(|_| CORRUPT)?],
                |row| row.get(0),
            )
            .map_err(|_| CORRUPT)?;
        let packet: Value = serde_json::from_str(&packet).map_err(|_| CORRUPT)?;
        if data["previous_revision"] != *expected
            || data["snapshot"] != packet["snapshot"]
            || data["snapshot"]["source_digest"]
                != format!("{:x}", Sha256::digest(packet["document"].to_string()))
        {
            return Err(CORRUPT);
        }
        data["replayed_idempotent_result"] = json!(true);
        return Ok(data);
    }
    let actual: i64 = tx
        .query_row(
            "SELECT max(revision) FROM scene_revision_v1 WHERE project=?1",
            [project],
            |r| r.get(0),
        )
        .map_err(|_| STORAGE)?;
    if actual as u64 != head {
        return Err(CONFLICT);
    }

    // Stage logical names only. No directory, file or symlink on the host is opened.
    let original = doc["files"].as_array().ok_or(CORRUPT)?;
    let binary = doc["binary"].as_array().ok_or(CORRUPT)?;
    let mut registrations: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for scene in doc["known_scenes"].as_array().into_iter().flatten() {
        if scene["discovery"] == "registered" {
            registrations
                .entry(scene["module_file_id"].as_str().ok_or(CORRUPT)?)
                .or_default()
                .push(scene["class_name"].as_str().ok_or(CORRUPT)?);
        }
    }
    let mut index = BTreeMap::new();
    let mut staged = Vec::with_capacity(original.len());
    let mut verified = BTreeSet::new();
    let mut chunks = tx
        .prepare("SELECT data FROM scene_resource_v1 WHERE digest=?1 ORDER BY part")
        .map_err(|_| STORAGE)?;
    for (i, file) in original.iter().enumerate() {
        let id = file["file_id"].as_str().ok_or(CORRUPT)?;
        if index.insert(id, i).is_some() {
            return Err(CORRUPT);
        }
        let sha = file["sha256"].as_str().ok_or(CORRUPT)?;
        let length = file["byte_length"].as_u64().ok_or(CORRUPT)?;
        if verified.insert((sha, length)) {
            let mut rows = chunks.query([sha]).map_err(|_| STORAGE)?;
            let mut hash = Sha256::new();
            let mut size = 0u64;
            while let Some(row) = rows.next().map_err(|_| STORAGE)? {
                if ctx.cancelled.load(Ordering::Acquire) {
                    return Err(CANCELLED);
                }
                let part = row
                    .get_ref(0)
                    .map_err(|_| CORRUPT)?
                    .as_blob()
                    .map_err(|_| CORRUPT)?;
                hash.update(part);
                size += part.len() as u64;
            }
            if size != length || format!("{:x}", hash.finalize()) != sha {
                return Err(CORRUPT);
            }
        }
        staged.push(Some(SourceFile {
            path: file["logical_path"].as_str().ok_or(CORRUPT)?,
            role: file["role"].as_str().ok_or(CORRUPT)?,
            media_type: file["media_type"].as_str().ok_or(CORRUPT)?,
            content: SourceContent::Archived(file),
            registered_classes: registrations.remove(id).unwrap_or_default(),
            text: !binary.iter().any(|b| b == id),
        }));
    }
    let mut deleted = Vec::new();
    let mut changed = BTreeSet::new();
    let mut renamed = BTreeSet::new();
    for op in operations {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(CANCELLED);
        }
        let kind = op["operation"].as_str().ok_or(INVALID)?;
        let content = || {
            op["text"]
                .as_str()
                .map(|s| SourceContent::Bytes(s.as_bytes()))
                .ok_or(INVALID)
        };
        if kind == "add" {
            let role = op["role"].as_str().ok_or(INVALID)?;
            changed.insert(staged.len());
            staged.push(Some(SourceFile {
                role,
                path: op["logical_path"].as_str().ok_or(INVALID)?,
                media_type: if role == "python_source" {
                    "text/x-python"
                } else {
                    "text/plain"
                },
                content: content()?,
                text: true,
                registered_classes: Vec::new(),
            }));
            continue;
        }
        let id = op["file_id"].as_str().ok_or(INVALID)?;
        let i = *index.get(id).ok_or(DENIED)?;
        if original[i]["sha256"] != op["expected_sha256"] {
            return Err(CONFLICT);
        }
        let file = staged[i].as_mut().ok_or(INVALID)?;
        match kind {
            "replace" if file.text && matches!(file.content, SourceContent::Archived(_)) => {
                // Registrations are scoped to the previous source, never to arbitrary replacement text.
                file.registered_classes.clear();
                file.content = content()?
            }
            "rename" if renamed.insert(i) => {
                file.path = op["new_logical_path"].as_str().ok_or(INVALID)?
            }
            "delete" if !changed.contains(&i) => {
                deleted.push(id);
                staged[i] = None;
            }
            _ => return Err(INVALID),
        }
        changed.insert(i);
    }
    let mut files = Vec::new();
    let mut updated = Vec::new();
    for (i, file) in staged.into_iter().enumerate() {
        if let Some(file) = file {
            if changed.contains(&i) {
                updated.push(files.len());
            }
            files.push(file);
        }
    }
    let draft = RevisionInputs {
        project_id: project,
        expected_head: head,
        name: doc["name"].as_str().ok_or(CORRUPT)?,
        runtime_pin: &doc["runtime_pin"],
        dependency_lock: doc["lock"].as_str().ok_or(CORRUPT)?,
        entry_id: doc["entry_id"].as_str(),
        seed: doc["seed"].as_u64().ok_or(CORRUPT)?,
        parameters: if call.name == "manim_expose_controls" {
            &args["current"]
        } else {
            &doc["parameters"]
        },
        files,
        resources: BoundResources::Inherited(doc),
    };
    // The archive validates the complete final namespace, including portable aliases.
    let inventory = archive_animation_revision(ctx, &draft, tx).map_err(|err| match err {
        Failure::Cancelled(_) => CANCELLED,
        Failure::Unavailable(_) => STORAGE,
        Failure::Invalid("REVISION_CONFLICT") => CONFLICT,
        Failure::Invalid(msg) => ("INVALID_INPUT", msg),
        _ => CORRUPT,
    })?;
    let mut reply = json!({"previous_revision":expected,"snapshot":inventory["snapshot"],"replayed_idempotent_result":false});
    if restore.is_some() {
        reply["restored_from_revision"] = args["restore_from_revision"].clone();
        reply["timeline_changed"] = json!(false);
    } else {
        reply["deleted_file_ids"] = json!(deleted);
        reply["changed_files"] = Value::Array(
            updated
                .into_iter()
                .map(|i| inventory["files"][i].clone())
                .collect(),
        );
    }
    tx.execute(
        "INSERT INTO scene_mutation_v1 VALUES(?1,?2,?3)",
        params![key, call.request_digest.as_slice(), reply.to_string()],
    )
    .map_err(|_| STORAGE)?;
    Ok(reply)
}
