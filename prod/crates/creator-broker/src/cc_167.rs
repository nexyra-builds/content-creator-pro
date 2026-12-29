//! CC-167 · manim_create_project — Create an authored Manim project
//! Assignment: planning/tickets/CC-167.md
//! Prerequisites: CC-146, CC-154, CC-162

use crate::cc_154::{CANCELLED, CONFLICT, CORRUPT, DENIED, Host, INVALID, RUNTIME, Reply, STORAGE};
use creator_animation_api::cc_146::{
    BoundResources, Resource, RevisionInputs, SourceContent, SourceFile, archive_animation_revision,
};
use creator_contracts::{Failure, TaskContext, domain::ToolInvocation};
use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// CC-167 · manim_create_project — Create an authored Manim project
///
/// Create a versioned project for an explicitly pinned runtime. Accept arbitrary user/model-authored Python within the project. Templates and exposed parameter forms are optional. Saving code never runs it.
///
/// Create one editable, versioned scene project per authorized creation request.
///
/// # Implementation checklist
/// - [ ] `CC-167.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/5. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-167.02` Check host authorization and resource scope on each invocation. Required input fields include name, runtime_pin_id, idempotency_key.
/// - [ ] `CC-167.03` Resolve the requested runtime and validate supplied bindings.
/// - [ ] `CC-167.04` Allow blank and custom multi-file source.
/// - [ ] `CC-167.05` Initialize a recoverable immutable revision.
/// - [ ] `CC-167.06` Handle retries without cloning the project.
/// - [ ] `CC-167.07` No prescribed scene-template count or feature whitelist. Execution remains subject to declared runtime capabilities and genuine isolation.
/// - [ ] `CC-167.08` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Replay an identical creation, then change the payload under its key. Only the first creation may persist.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
pub(crate) fn manim_create_project(
    ctx: &TaskContext,
    host: &Host<'_>,
    args: &Value,
    tx: &Transaction<'_>,
    call: &ToolInvocation,
) -> Reply {
    let pin = args["runtime_pin_id"].as_str().ok_or(INVALID)?;
    let name = args["name"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or(INVALID)?;
    let mut resources = Vec::new();
    for binding in args["asset_bindings"].as_array().into_iter().flatten() {
        let id = binding["asset_id"].as_str().ok_or(INVALID)?;
        let asset = host.assets.get(id).ok_or(DENIED)?;
        if asset.metadata["asset_id"] != id || asset.metadata["usage"] != binding["usage"] {
            return Err(DENIED);
        }
        resources.push(Resource {
            binding: binding["binding_name"].as_str().ok_or(INVALID)?,
            metadata: asset.metadata,
            bytes: asset
                .content
                .ok_or(("DEPENDENCY_MISSING", "Reauthorize the original asset."))?,
        });
    }
    // Scope retries to the stable principal and editor project, never the transient
    // call ID, session, grant expiry or current default runtime.
    let key = json!([
        host.principal,
        host.project.to_string(),
        call.name,
        args["idempotency_key"]
    ]);
    let project = format!("{:x}", Sha256::digest(key.to_string()));
    tx.execute_batch("CREATE TABLE IF NOT EXISTS scene_creation_v1(project TEXT PRIMARY KEY,request BLOB NOT NULL,receipt TEXT NOT NULL)").map_err(|_|STORAGE)?;
    let previous: Option<(Vec<u8>, String)> = tx
        .query_row(
            "SELECT request,receipt FROM scene_creation_v1 WHERE project=?1",
            [&project],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(|_| STORAGE)?;
    if let Some((hash, receipt)) = previous {
        if hash != call.request_digest {
            return Err(CONFLICT);
        }
        let mut data: Value = serde_json::from_str(&receipt).map_err(|_| CORRUPT)?;
        let packet: String = tx
            .query_row(
                "SELECT document FROM scene_revision_v1 WHERE project=?1 AND revision=1",
                [&project],
                |r| r.get(0),
            )
            .map_err(|_| CORRUPT)?;
        let original: Value = serde_json::from_str(&packet).map_err(|_| CORRUPT)?;
        if data["snapshot"]["project_id"] != project
            || data["snapshot"] != original["snapshot"]
            || data["files"] != original["document"]["files"]
            || data["snapshot"]["source_digest"]
                != format!("{:x}", Sha256::digest(original["document"].to_string()))
        {
            return Err(CORRUPT);
        }
        data["replayed_idempotent_result"] = json!(true);
        return Ok(data);
    }
    let runtime = crate::cc_162::manim_get_runtime(host, args)?;
    let record = &runtime["runtimes"][0];
    if record["availability"] != "available" {
        return Err(RUNTIME);
    }
    let lock: String = host
        .registry
        .query_row(
            "SELECT lock FROM scene_runtime_v1 WHERE pin=?1",
            [pin],
            |r| r.get(0),
        )
        .map_err(|_| RUNTIME)?;
    let mut files = Vec::new();
    for f in args["initial_files"].as_array().into_iter().flatten() {
        let role = f["role"].as_str().ok_or(INVALID)?;
        files.push(SourceFile {
            path: f["logical_path"].as_str().ok_or(INVALID)?,
            role,
            media_type: if role == "python_source" {
                "text/x-python"
            } else {
                "text/plain"
            },
            content: SourceContent::Bytes(f["text"].as_str().ok_or(INVALID)?.as_bytes()),
            text: true,
            registered_classes: Vec::new(),
        });
    }
    // No entrypoint is inferred from filenames. Static/runtime discovery and
    // parameter editing are separate tools. Saving a blank project is valid.
    let draft = RevisionInputs {
        project_id: &project,
        expected_head: 0,
        name,
        runtime_pin: &record["pin"],
        dependency_lock: &lock,
        entry_id: None,
        seed: 0,
        parameters: &json!({}),
        files,
        resources: BoundResources::New(resources),
    };
    let inventory = archive_animation_revision(ctx, &draft, tx).map_err(|err| match err {
        Failure::Cancelled(_) => CANCELLED,
        Failure::Unavailable(_) => STORAGE,
        Failure::Invalid("REVISION_CONFLICT") => CONFLICT,
        Failure::Invalid(msg) => ("INVALID_INPUT", msg),
        _ => CORRUPT,
    })?;
    let reply = json!({"snapshot":inventory["snapshot"],"files":inventory["files"],"replayed_idempotent_result":false});
    tx.execute(
        "INSERT INTO scene_creation_v1 VALUES(?1,?2,?3)",
        params![project, call.request_digest.as_slice(), reply.to_string()],
    )
    .map_err(|_| STORAGE)?;
    Ok(reply)
}
