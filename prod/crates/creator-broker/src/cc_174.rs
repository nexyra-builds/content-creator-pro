//! CC-174 · manim_cancel_job — Cancel an isolated job
//! Assignment: planning/tickets/CC-174.md
//! Prerequisites: CC-154, CC-173

use crate::cc_154::*;
use creator_contracts::domain::*;
use serde_json::{Value, json};

/// CC-174 · manim_cancel_job — Cancel an isolated job
///
/// Request cancellation of the named job and reap its worker/process tree. Preserve source revisions and previously verified outputs. Partial artifacts never become verified timeline media.
///
/// Stop a named job and its descendants without losing the prior revision.
///
/// # Implementation checklist
/// - [ ] `CC-174.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/12. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-174.02` Check host authorization and resource scope on each invocation. Required input fields include job_id, idempotency_key.
/// - [ ] `CC-174.03` Verify job ownership, reason and idempotency.
/// - [ ] `CC-174.04` Coordinate cancellation with a concurrently finishing worker.
/// - [ ] `CC-174.05` Reap descendants and quarantine partial results.
/// - [ ] `CC-174.06` Retain the previous successful render.
/// - [ ] `CC-174.07` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Cancel twice while the child is writing. Confirm no surviving process or partial replacement and stable final status.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
pub(crate) fn manim_cancel_job(
    job: &mut crate::cc_172::Job,
    args: &Value,
    call: &ToolInvocation,
) -> Reply {
    let key = args["idempotency_key"].as_str().ok_or(INVALID)?;
    if args["reason"]
        .as_str()
        .is_some_and(|s| s.trim().is_empty() || s.len() > 1024 || s.chars().any(char::is_control))
    {
        return Err(INVALID);
    }
    if let Some((digest, receipt)) = job.cancels.get(key) {
        if *digest != call.request_digest {
            return Err(CONFLICT);
        }
        let mut replay = receipt.clone();
        replay["replayed_idempotent_result"] = json!(true);
        return Ok(replay);
    }
    // The worker owns the process tree until the isolation adapter returns.
    // Serialize the cancellation decision with publication of its result.
    let mut report = job.result.lock().map_err(|_| STORAGE)?;
    let state = match report["job"]["state"].as_str() {
        Some("queued" | "running" | "cancelling") => {
            job.task
                .cancelled
                .store(true, std::sync::atomic::Ordering::Release);
            report["job"]["state"] = json!("cancelling");
            "cancelling"
        }
        Some("cancelled") => "cancelled",
        Some("succeeded" | "failed") => "already_finished",
        _ => return Err(CORRUPT),
    };
    let receipt = json!({"job_id":args["job_id"],"state":state,"worker_cleanup":if state=="cancelling"{"pending"}else{"completed"},
        "partial_output_ids":[],"replayed_idempotent_result":false});
    job.cancels
        .insert(key.into(), (call.request_digest, receipt.clone()));
    Ok(receipt)
}
