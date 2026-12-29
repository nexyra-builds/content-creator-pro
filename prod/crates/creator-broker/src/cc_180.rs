//! CC-180 · manim_restore_revision — Restore project source as a new revision
//! Assignment: planning/tickets/CC-180.md
//! Prerequisites: CC-154, CC-168

use crate::cc_154::{CONFLICT, CORRUPT, Host, Reply};
use creator_contracts::{TaskContext, domain::ToolInvocation};
use rusqlite::Transaction;
use serde_json::{Value, json};

/// CC-180 · manim_restore_revision — Restore project source as a new revision
///
/// Copy a prior project snapshot into a new revision using optimistic concurrency. Retain history, immutable outputs and runtime pins. This changes source/configuration only. It does not execute code or automatically alter timeline clips.
///
/// Recover old source as a new revision without mutating the timeline.
///
/// # Implementation checklist
/// - [ ] `CC-180.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/18. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-180.02` Check host authorization and resource scope on each invocation. Required input fields include project_id, expected_revision, restore_from_revision, idempotency_key.
/// - [ ] `CC-180.03` Authorize and locate both immutable source revisions.
/// - [ ] `CC-180.04` Use expected revision and idempotency checks.
/// - [ ] `CC-180.05` Copy the recovered tree and pin references forward.
/// - [ ] `CC-180.06` Retain history without executing code or auto-replacing active clips.
/// - [ ] `CC-180.07` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Restore the same snapshot twice and verify one new revision. A stale request must leave timeline bindings and render bytes unchanged.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
pub(crate) fn manim_restore_revision(
    ctx: &TaskContext,
    host: &Host<'_>,
    args: &Value,
    tx: &Transaction<'_>,
    call: &ToolInvocation,
) -> Reply {
    let (_, recovered) = crate::cc_165::manim_inspect_project(
        ctx,
        host,
        &json!({"project_id":args["project_id"],"revision":args["restore_from_revision"]}),
        false,
    )?;
    let target = args["expected_revision"]
        .as_str()
        .and_then(|s| s.parse::<i64>().ok())
        .ok_or(CONFLICT)?;
    if recovered["revision"].as_i64().ok_or(CORRUPT)? >= target {
        return Err(CONFLICT);
    }
    // The same writer authorizes the expected revision, checks the retry receipt
    // before the head, verifies source chunks and appends the recovered tree.
    // No timeline or render reference is writable through this operation.
    crate::cc_168::manim_apply_files(ctx, host, args, tx, call, Some(&recovered))
}
