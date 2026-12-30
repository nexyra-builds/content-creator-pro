//! CC-173 · manim_job_status — Read validation/render job status
//! Assignment: planning/tickets/CC-173.md
//! Prerequisites: CC-154, CC-172

use crate::cc_154::*;
use creator_contracts::{TaskContext, domain::*};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

/// CC-173 · manim_job_status — Read validation/render job status
///
/// Read job progress, diagnostics and immutable result references. A successful process exit alone does not qualify a rendered output for insertion.
///
/// Provide accurate status and diagnostics for discovery, validation and rendering.
///
/// # Implementation checklist
/// - [ ] `CC-173.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/11. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-173.02` Check host authorization and resource scope on each invocation. Required input fields include job_id.
/// - [ ] `CC-173.03` Resolve the job inside current authorization.
/// - [ ] `CC-173.04` Distinguish queued, running, cancelled, failed and verified results.
/// - [ ] `CC-173.05` Expose immutable receipts only for validated artifacts.
/// - [ ] `CC-173.06` Redact paths, secrets and unrelated diagnostics.
/// - [ ] `CC-173.07` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Simulate exit code zero with corrupt frames. Polling must never label it verified or return a valid output receipt.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
pub(crate) fn manim_job_status(
    ctx: &TaskContext,
    host: &Host<'_>,
    args: &Value,
    tx: &rusqlite::Transaction<'_>,
    call: &ToolInvocation,
) -> Reply {
    let owner = format!(
        "{:x}",
        Sha256::digest(
            json!([
                host.principal,
                host.project.to_string(),
                host.scope.grant_id
            ])
            .to_string()
        )
    );
    let session = host.session.ok_or(DENIED)?;
    let id = args["job_id"]
        .as_str()
        .or_else(|| args["output_id"].as_str())
        .ok_or(INVALID)?;
    let mut jobs = session.jobs.lock().map_err(|_| STORAGE)?;
    let job = jobs
        .get_mut(id)
        .filter(|j| j.owner == owner)
        .ok_or(DENIED)?;
    let locked = job.result.lock().map_err(|_| STORAGE)?;
    let mut status = Value::Object(
        locked
            .as_object()
            .ok_or(CORRUPT)?
            .iter()
            .filter(|(key, _)| key.as_str() != "private")
            .map(|(key, v)| (key.clone(), v.clone()))
            .collect(),
    );
    let payload = &locked["private"];
    let private = match call.name.as_str() {
        "manim_job_status" if status["job"]["kind"] == "scene_discovery" => {
            json!({"locators":payload["locators"]})
        }
        "manim_job_status" => json!({"lengths":payload["lengths"]}),
        "manim_insert_timeline" | "manim_update_timeline" => {
            json!({"contents":payload["contents"]})
        }
        "manim_preview_frames" => {
            // Copy just the requested frame hashes before releasing the job lock.
            let mut hashes = Vec::new();
            if session.vision && session.share_images && args["include_images"] == true {
                for index in args["frame_indices"].as_array().ok_or(INVALID)? {
                    let i = index.as_u64().ok_or(INVALID)? as usize;
                    hashes.push(&payload["frames"][i]);
                }
            }
            json!({"width":payload["width"],"height":payload["height"],
                "output":payload["output"],"frames":hashes})
        }
        _ => Value::Null,
    };
    drop(locked);
    let snapshot = &status["job"]["snapshot"];
    let project = snapshot["project_id"].as_str().ok_or(CORRUPT)?;
    let revision = snapshot["revision"]
        .as_str()
        .ok_or(CORRUPT)?
        .parse::<i64>()
        .map_err(|_| CORRUPT)?;
    let digest = host
        .projects
        .get(project)
        .and_then(|r| r.get(&revision))
        .ok_or(DENIED)?;
    if snapshot["source_digest"]
        != digest
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
        || !host.pins.contains_key(
            snapshot["runtime_pin"]["runtime_pin_id"]
                .as_str()
                .ok_or(CORRUPT)?,
        )
    {
        return Err(DENIED);
    }
    if call.name == "manim_cancel_job" {
        return crate::cc_174::manim_cancel_job(job, args, call);
    }
    if job
        .source_ids
        .iter()
        .any(|id| !host.scope.files.iter().any(|f| &f.0 == id))
    {
        return Err(DENIED);
    }
    let directory = job.directory.clone();
    let progress = job.progress.clone();
    drop(jobs);
    let state = status["job"]["state"].as_str().ok_or(CORRUPT)?.to_owned();
    let done = state == "succeeded";
    let active = matches!(state.as_str(), "running" | "queued" | "cancelling");
    if active {
        let p = progress.lock().map_err(|_| STORAGE)?;
        status["progress"] = json!({"stage":if state=="cancelling"{"Stopping worker"}else{p.phase},"completed_units":p.frames,
            "total_units":(p.expected>0).then_some(p.expected),"fraction":(p.expected>0).then(||(p.frames as f64/p.expected as f64).min(1.0))});
        status["usage"]["elapsed_seconds"] = json!(p.started.elapsed().as_secs_f64());
    } else {
        status["progress"]["stage"] = json!(state);
        if done {
            status["progress"]["fraction"] = json!(1.0);
            status["progress"]["completed_units"] = json!(1);
            status["progress"]["total_units"] = json!(1);
        }
    }
    for kind in ["validation", "discovery"] {
        if !status[kind].is_null() {
            status[kind]["status"] = json!(if state == "cancelling" {
                "running"
            } else if done && kind == "validation" {
                "passed"
            } else {
                &state
            });
            status[kind]["diagnostics"] = status["diagnostics"].clone();
        }
    }
    if done && status["job"]["kind"] == "scene_discovery" {
        tx.execute_batch("CREATE TABLE IF NOT EXISTS scene_locator_v1(id TEXT, owner TEXT,locator TEXT NOT NULL,PRIMARY KEY(id,owner)) WITHOUT ROWID").map_err(|_|STORAGE)?;
        for (key, value) in private["locators"].as_object().ok_or(CORRUPT)? {
            tx.execute(
                "INSERT OR IGNORE INTO scene_locator_v1 VALUES(?1,?2,?3)",
                rusqlite::params![key, host.principal, value.to_string()],
            )
            .map_err(|_| STORAGE)?;
        }
    }
    if call.name == "manim_job_status" {
        if done && status["job"]["kind"] == "render" {
            for (index, name) in ["scene.mov", "preview.rgba"].into_iter().enumerate() {
                if !directory
                    .path()
                    .join(name)
                    .symlink_metadata()
                    .is_ok_and(|m| m.is_file() && private["lengths"][index] == m.len())
                {
                    return Err(CORRUPT);
                }
            }
        }
        return Ok(status);
    }
    let output = &status["outputs"][0];
    if !done
        || output["verification_status"] != "passed"
        || output["output_id"] != id
        || output["verification_id"] != args["verification_id"]
    {
        return Err(("OUTPUT_UNVERIFIED", "Choose the matching verified render."));
    }
    let preview = call.name == "manim_preview_frames";
    let sequence = output["artifact_kind"] == "image_sequence";
    let bank = preview || sequence;
    let path = directory
        .path()
        .join(if bank { "preview.rgba" } else { "scene.mov" });
    let expected = &private["contents"][usize::from(bank)];
    if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
        return Err(CORRUPT);
    }
    let mut file = std::fs::File::open(path).map_err(|_| MISSING)?;
    // Placement streams and validates the digest inside the undo transaction.
    if preview {
        return crate::cc_175::manim_preview_frames(ctx, host, args, &private, &mut file);
    }
    crate::cc_178::manim_insert_timeline(ctx, host, args, tx, call, output, expected, &mut file)
}
