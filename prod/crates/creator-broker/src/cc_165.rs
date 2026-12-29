//! CC-165 · manim_inspect_project — Inspect an animation project
//! Assignment: planning/tickets/CC-165.md
//! Prerequisites: CC-146, CC-154

use crate::cc_154::{CANCELLED, CONFLICT, CORRUPT, DENIED, Error, Host, INVALID, MISSING};
use creator_contracts::TaskContext;
use rusqlite::params;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::sync::atomic::Ordering;

/// CC-165 · manim_inspect_project — Inspect an animation project
///
/// Read the animation project manifest and file inventory at an immutable revision, including engine pin, asset bindings and hashes. Imported Python is not executed.
///
/// Make an immutable project inventory available to the selected assistant.
///
/// # Implementation checklist
/// - [ ] `CC-165.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/3. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-165.02` Check host authorization and resource scope on each invocation. Required input fields include project_id.
/// - [ ] `CC-165.03` Return source revision, runtime and asset bindings.
/// - [ ] `CC-165.04` Expose file identities and hashes with the correct page behavior.
/// - [ ] `CC-165.05` Separate reading a manifest from importing a Python scene.
/// - [ ] `CC-165.06` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Inspect a project with import side effects and verify none run. Deny foreign project IDs.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
///
/// The pinned 0.1.0 contract has no page/cursor fields for this tool. Return
/// the complete authorized inventory, without any source text or arbitrary cap.
pub(crate) fn manim_inspect_project(
    ctx: &TaskContext,
    host: &Host<'_>,
    args: &Value,
    files_only: bool,
) -> Result<(Value, Value), Error> {
    let id = args["project_id"].as_str().ok_or(INVALID)?;
    let revisions = host.projects.get(id).ok_or(DENIED)?;
    let revision = match args.get("revision") {
        Some(v) => {
            let rev = v
                .as_str()
                .ok_or(INVALID)?
                .parse::<i64>()
                .map_err(|_| CONFLICT)?;
            if rev <= 0 || v.as_str() != Some(rev.to_string().as_str()) {
                return Err(CONFLICT);
            }
            rev
        }
        None => *revisions.keys().next_back().ok_or(DENIED)?,
    };
    let expected = revisions.get(&revision).ok_or(DENIED)?;
    let (digest, packet): (String, String) = host
        .archive
        .query_row(
            "SELECT digest,document FROM scene_revision_v1 WHERE project=?1 AND revision=?2",
            params![id, revision],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|_| MISSING)?;
    let mut envelope: Value = serde_json::from_str(&packet).map_err(|_| CORRUPT)?;
    let doc = envelope["document"].take();
    let actual = Sha256::digest(doc.to_string());
    if doc["schema"] != 1
        || doc["project"] != id
        || doc["revision"] != revision
        || actual[..] != expected[..]
        || format!("{actual:x}") != digest
    {
        return Err(CORRUPT);
    }
    let hash = |value: &Value| format!("{:x}", Sha256::digest(value.to_string()));
    let snapshot = json!({"project_id":id,"revision":revision.to_string(),"source_digest":digest,
   "runtime_pin":doc["runtime_pin"],"asset_manifest_sha256":hash(&json!([doc["asset_bindings"],doc["assets"]])),
   "parameter_values_sha256":hash(&doc["parameters"])});
    if snapshot != envelope["snapshot"] {
        return Err(CORRUPT);
    }
    if !files_only {
        // Verify bound portable assets without loading whole media into memory.
        let mut chunks = host
            .archive
            .prepare("SELECT data FROM scene_resource_v1 WHERE digest=?1 ORDER BY part")
            .map_err(|_| CORRUPT)?;
        for asset in doc["assets"].as_array().ok_or(CORRUPT)? {
            let sha = asset["sha256"].as_str().ok_or(CORRUPT)?;
            let mut rows = chunks.query([sha]).map_err(|_| CORRUPT)?;
            let mut h = Sha256::new();
            while let Some(row) = rows.next().map_err(|_| CORRUPT)? {
                if ctx.cancelled.load(Ordering::Acquire) {
                    return Err(CANCELLED);
                }
                h.update(
                    row.get_ref(0)
                        .map_err(|_| CORRUPT)?
                        .as_blob()
                        .map_err(|_| CORRUPT)?,
                );
            }
            if format!("{:x}", h.finalize()) != sha {
                return Err((
                    "DEPENDENCY_MISSING",
                    if asset["usage"] == "font" {
                        "A required font is missing or damaged. Restore the archived font."
                    } else {
                        "Restore the missing or damaged animation asset."
                    },
                ));
            }
        }
    }
    let known = doc
        .get("known_scenes")
        .cloned()
        .unwrap_or_else(|| json!([]));
    if known.as_array().is_none_or(|scenes| {
        scenes.iter().any(|scene| {
            scene["source_revision"] != snapshot["revision"]
                || !doc["files"].as_array().is_some_and(|files| {
                    files
                        .iter()
                        .any(|f| f["file_id"] == scene["module_file_id"])
                })
        })
    }) {
        return Err(CORRUPT);
    }
    let inventory = json!({"name":doc["name"],"snapshot":snapshot,"files":doc["files"],"assets":doc["assets"],
    "parameter_manifest_id":doc["parameter_manifest_id"],"known_scenes":known,"source_execution_state":"never_executed"});
    Ok((inventory, doc))
}
