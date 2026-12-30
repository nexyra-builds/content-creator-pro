//! CC-171 · manim_validate_scene — Validate syntax or run isolated validation
//! Assignment: planning/tickets/CC-171.md
//! Prerequisites: CC-149, CC-150, CC-151, CC-154, CC-169

use crate::cc_154::{CONFLICT, CORRUPT, DENIED, Host, INVALID, MISSING, Reply, STORAGE};
use creator_contracts::{TaskContext, domain::ToolInvocation};
use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// CC-171 · manim_validate_scene — Validate syntax or run isolated validation
///
/// Syntax mode parses/compiles without importing or executing source. Omit scene_id to validate all Python files in the project snapshot before any scene has been registered. Runtime mode requires a scene_id and may import modules/construct scenes, so it runs in a genuinely isolated worker and may return an asynchronous job. Neither mode proves final visual correctness.
///
/// Return project-wide syntax diagnostics or verified isolated runtime validation as requested.
///
/// # Implementation checklist
/// - [ ] `CC-171.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/9. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-171.02` Check host authorization and resource scope on each invocation. Required input fields include project_id, revision, mode, idempotency_key.
/// - [ ] `CC-171.03` Parse syntax without a scene ID or imports.
/// - [ ] `CC-171.04` Require a resource profile for execution.
/// - [ ] `CC-171.05` Validate runtime bindings and parameter values.
/// - [ ] `CC-171.06` Refuse executable validation if the isolation boundary is unavailable.
/// - [ ] `CC-171.07` For runtime mode, resolve/record the resource profile before execution. If genuine isolation is unavailable, return ISOLATION_UNAVAILABLE. Syntax checking is not a substitute sandbox.
/// - [ ] `CC-171.08` Validation snapshots are immutable. Later file edits never alter an already-running validation.
/// - [ ] `CC-171.09` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Remove isolation and try both modes. Syntax reporting remains available while runtime returns ISOLATION_UNAVAILABLE.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
pub(crate) fn manim_validate_scene(
    ctx: &TaskContext,
    host: &Host<'_>,
    args: &Value,
    tx: &Transaction<'_>,
    call: &ToolInvocation,
) -> Reply {
    // Recheck the exact immutable snapshot and current file grants even for
    // retries. A previous receipt is never sufficient authority to disclose it.
    let runtime = args["mode"] == "runtime";
    let (inventory, doc) = crate::cc_165::manim_inspect_project(ctx, host, args, !runtime)?;
    let granted: std::collections::BTreeSet<_> =
        host.scope.files.iter().map(|f| f.0.as_str()).collect();
    let mut modules = 0;
    for file in doc["files"].as_array().ok_or(CORRUPT)? {
        if file["role"] == "python_source"
            || file["logical_path"]
                .as_str()
                .is_some_and(|s| s.ends_with(".py"))
        {
            if !granted.contains(file["file_id"].as_str().ok_or(CORRUPT)?) {
                return Err(DENIED);
            }
            modules += 1;
        }
    }
    if modules == 0 {
        return Err(MISSING);
    }
    if runtime {
        let scene = args["scene_id"].as_str().ok_or(INVALID)?;
        if args["resource_budget_profile_id"]
            .as_str()
            .is_none_or(|s| s.trim().is_empty())
        {
            return Err(INVALID);
        }
        let pin = doc["runtime_pin"]["runtime_pin_id"]
            .as_str()
            .ok_or(CORRUPT)?;
        if !host.pins.contains_key(pin) {
            return Err(DENIED);
        }
        // Resolve the exact authorized record, including its platform,
        // catalog digest and dependency lock. Never use the current default.
        let resolved = crate::cc_162::manim_get_runtime(host, &json!({"runtime_pin_id":pin}))?;
        let record = &resolved["runtimes"][0];
        if record["availability"] != "available" || record["pin"] != doc["runtime_pin"] {
            return Err(crate::cc_154::RUNTIME);
        }
        if record["pin"]["dependency_lock_sha256"]
            != format!("{:x}", Sha256::digest(doc["lock"].as_str().ok_or(CORRUPT)?))
        {
            return Err(CORRUPT);
        }
        let scan = crate::cc_169::manim_list_scenes(ctx, host, args)?;
        if scan["snapshot"] != inventory["snapshot"] {
            return Err(CONFLICT);
        }
        if scan["discovery_complete"] == true
            && !scan["scenes"]
                .as_array()
                .ok_or(CORRUPT)?
                .iter()
                .any(|s| s["scene_id"] == scene)
        {
            return Err(MISSING);
        }
        if args
            .get("parameter_values")
            .is_some_and(|v| *v != doc["parameters"])
        {
            return Err((
                "UNSUPPORTED_CAPABILITY",
                "Validate the saved parameter bindings first.",
            ));
        }
        // No executable budget profiles can be assigned without a qualified
        // native helper. Never issue a successful runtime receipt for a parse.
        return Err((
            "ISOLATION_UNAVAILABLE",
            "No isolated validation worker is available.",
        ));
    }
    if args.get("parameter_values").is_some() || args.get("resource_budget_profile_id").is_some() {
        return Err(INVALID);
    }
    let id = format!(
        "{:x}",
        Sha256::digest(
            json!([
                host.project.to_string(),
                host.principal,
                call.name,
                args["project_id"],
                args["idempotency_key"]
            ])
            .to_string()
        )
    );
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS scene_syntax_v1(
        id TEXT PRIMARY KEY, request BLOB NOT NULL, receipt TEXT NOT NULL) WITHOUT ROWID",
    )
    .map_err(|_| STORAGE)?;
    let previous: Option<(Vec<u8>, String)> = tx
        .query_row(
            "SELECT request,receipt FROM scene_syntax_v1 WHERE id=?1",
            [&id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|_| STORAGE)?;
    if let Some((digest, data)) = previous {
        if digest != call.request_digest {
            return Err(CONFLICT);
        }
        let receipt: Value = serde_json::from_str(&data).map_err(|_| CORRUPT)?;
        if receipt["snapshot"] != inventory["snapshot"]
            || receipt["mode"] != "syntax"
            || receipt["validation_id"] != id
        {
            return Err(CORRUPT);
        }
        return Ok(receipt);
    }
    let scan = crate::cc_169::manim_list_scenes(ctx, host, args)?;
    if scan["snapshot"] != inventory["snapshot"] {
        return Err(CONFLICT);
    }
    if let Some(scene) = args.get("scene_id")
        && !scan["scenes"]
            .as_array()
            .ok_or(CORRUPT)?
            .iter()
            .any(|s| s["scene_id"] == *scene)
    {
        return Err(MISSING);
    }
    let diagnostics = scan["diagnostics"].as_array().ok_or(CORRUPT)?;
    let failed = diagnostics.iter().any(|d| d["severity"] == "error");
    let receipt = json!({"validation_id":id,"mode":"syntax","status":if failed{"failed"}else{"passed"},
        "snapshot":scan["snapshot"],"job_id":null,"isolation_profile_id":null,
        "checks_performed":["Static Python syntax for the authorized revision"],
        "checks_not_performed":["Import","Scene construction","Runtime bindings","Visual review"],
        "diagnostics":diagnostics});
    tx.execute(
        "INSERT INTO scene_syntax_v1 VALUES(?1,?2,?3)",
        params![id, call.request_digest.as_slice(), receipt.to_string()],
    )
    .map_err(|_| STORAGE)?;
    Ok(receipt)
}
