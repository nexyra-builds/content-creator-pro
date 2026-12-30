//! CC-178 · manim_insert_timeline — Insert a verified animation into the timeline
//! Assignment: planning/tickets/CC-178.md
//! Prerequisites: CC-154, CC-156, CC-173

use crate::cc_154::*;
use creator_contracts::{TaskContext, domain::*};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

/// CC-178 · manim_insert_timeline — Insert a verified animation into the timeline
///
/// Insert the explicitly named verified output as overlay, insert or replacement within a host-authorized scope. Compare timeline revision atomically and commit one undo transaction. Draft use must be explicit. No unrelated timeline changes.
///
/// Insert verified animation media once at the authorized selection.
///
/// # Implementation checklist
/// - [ ] `CC-178.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/16. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-178.02` Check host authorization and resource scope on each invocation. Required input fields include timeline_id, expected_timeline_revision, output_id, verification_id, expected_source_digest, placement, idempotency_key.
/// - [ ] `CC-178.03` Check current timeline revision, receipt, source digest, alpha and scope.
/// - [ ] `CC-178.04` Honor overlay, insert and replace rules.
/// - [ ] `CC-178.05` Keep draft use explicit and separate from approved final delivery.
/// - [ ] `CC-178.06` Commit one reversible edit.
/// - [ ] `CC-178.07` Host verifies passed artifact receipt, matching immutable source/runtime hashes, availability, alpha compatibility, active authorization and any applicable visual-review policy.
/// - [ ] `CC-178.08` Importing or rendering code does not imply permission to insert it into any arbitrary timeline. Honor the existing task scope without redundant approval prompts.
/// - [ ] `CC-178.09` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Insert an approved transparent overlay twice with the same request key. Confirm one clip, unchanged narration and one undo. Deny a forged receipt.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
pub(crate) fn manim_insert_timeline(
    ctx: &TaskContext,
    host: &Host<'_>,
    args: &Value,
    tx: &rusqlite::Transaction<'_>,
    call: &ToolInvocation,
    output: &Value,
    media_hash: &Value,
    file: &mut std::fs::File,
) -> Reply {
    use rusqlite::{OptionalExtension, params};
    use std::io::Read;
    let session = host.session.ok_or(DENIED)?;
    let selection = crate::cc_164::manim_read_selection(host, args)?;
    let timeline = selection["timeline_id"].as_str().ok_or(DENIED)?;
    let snapshot = &output["snapshot"];
    if args["expected_source_digest"] != snapshot["source_digest"]
        || output["verification_status"] != "passed"
        || output["quality"] == "draft" && args["allow_draft_output"] != true
        || output["color_profile_id"] != selection["composition"]["color_profile_id"]
    {
        return Err(DENIED);
    }
    let verification = output["verification_id"].as_str().ok_or(DENIED)?;
    if session.require_review && !session.reviewed.contains(verification) {
        return Err((
            "VISUAL_REVIEW_REQUIRED",
            "Review this output before placement.",
        ));
    }
    let runtime = crate::cc_162::manim_get_runtime(
        host,
        &json!({"runtime_pin_id":snapshot["runtime_pin"]["runtime_pin_id"]}),
    )?;
    if runtime["runtimes"][0]["pin"] != snapshot["runtime_pin"] {
        return Err(CONFLICT);
    }
    let update = call.name == "manim_update_timeline";
    let placement = &args["placement"];
    let mode = if update {
        "update_clip"
    } else {
        placement["mode"].as_str().ok_or(INVALID)?
    };
    let grant = if update {
        &args["scope_id"]
    } else {
        &placement["scope_id"]
    };
    let scopes = selection["allowed_mutation_scopes"]
        .as_array()
        .ok_or(DENIED)?;
    let scope = scopes
        .iter()
        .find(|s| {
            s["scope_id"] == *grant
                && s["operations"]
                    .as_array()
                    .is_some_and(|ops| ops.contains(&json!(mode)))
        })
        .ok_or(DENIED)?;
    let allowed = |track: &Value| {
        scope["track_ids"]
            .as_array()
            .is_some_and(|a| a.contains(track))
    };
    let ticks = |v: &Value, ceil: bool| -> Result<i64, Error> {
        let n = i128::from(v["numerator"].as_u64().ok_or(INVALID)?) * 48000;
        let d = i128::from(
            v["denominator"]
                .as_u64()
                .filter(|v| *v > 0)
                .ok_or(INVALID)?,
        );
        if !ceil && n % d != 0 {
            return Err(INVALID);
        }
        i64::try_from((n + d - 1) / d).map_err(|_| INVALID)
    };
    let interval = |v: &Value| -> Result<(i64, i64), Error> {
        let a = ticks(&v["start"], false)?;
        let b = ticks(&v["end"], false)?;
        if a >= b {
            return Err(INVALID);
        }
        Ok((a, b))
    };
    let span = interval(&scope["interval"])?;
    let duration = ticks(&output["duration"], true)?;
    let hash = |v: Value| format!("{:x}", Sha256::digest(v.to_string()));
    let key = hash(json!([
        host.project.to_string(),
        host.principal,
        timeline,
        call.name,
        args["idempotency_key"]
    ]));
    tx.execute_batch("CREATE TABLE IF NOT EXISTS scene_timeline_v1(
        timeline TEXT PRIMARY KEY,revision TEXT NOT NULL,clips TEXT NOT NULL) WITHOUT ROWID;
        CREATE TABLE IF NOT EXISTS scene_undo_v1(id TEXT PRIMARY KEY,timeline TEXT NOT NULL,request BLOB NOT NULL,
        previous TEXT NOT NULL,updated TEXT NOT NULL,receipt TEXT NOT NULL) WITHOUT ROWID;").map_err(|_|STORAGE)?;
    let previous: Option<(Vec<u8>, String)> = tx
        .query_row(
            "SELECT request,receipt FROM scene_undo_v1 WHERE id=?1",
            [&key],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(|_| STORAGE)?;
    if let Some((digest, body)) = previous {
        if digest != call.request_digest {
            return Err(CONFLICT);
        }
        let mut receipt: Value = serde_json::from_str(&body).map_err(|_| CORRUPT)?;
        if receipt["source_snapshot"] != *snapshot || receipt["output_id"] != args["output_id"] {
            return Err(CONFLICT);
        }
        receipt["replayed_idempotent_result"] = json!(true);
        return Ok(receipt);
    }
    if selection["timeline_revision"] != args["expected_timeline_revision"] {
        return Err(CONFLICT);
    }
    let old_revision = host.revision.to_string();
    let new_revision = host.revision.checked_add(1).ok_or(CONFLICT)?.to_string();
    let row: Option<(String, String)> = tx
        .query_row(
            "SELECT revision,clips FROM scene_timeline_v1 WHERE timeline=?1",
            [timeline],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(|_| STORAGE)?;
    let mut body = if let Some((version, clips)) = row {
        if version != old_revision {
            return Err(CONFLICT);
        }
        serde_json::from_str(&clips).map_err(|_| CORRUPT)?
    } else {
        let initial = session.timeline.as_ref().ok_or(DENIED)?;
        if initial["timeline_id"] != timeline || initial["revision"] != old_revision {
            return Err(CONFLICT);
        }
        initial["clips"].clone()
    };
    let before = body.to_string();
    let clips = body.as_array_mut().ok_or(CORRUPT)?;
    let mut ids = std::collections::BTreeSet::new();
    for clip in clips.iter() {
        if !ids.insert(clip["id"].as_str().ok_or(CORRUPT)?.to_owned())
            || clip["start"].as_i64().is_none_or(|start| {
                start < 0 || clip["end"].as_i64().is_none_or(|end| end <= start)
            })
        {
            return Err(CORRUPT);
        }
    }
    let mut affected = Vec::new();
    let mut intervals = Vec::new();
    let time = |a: i64, b: i64| json!({"start":{"numerator":a,"denominator":48000},"end":{"numerator":b,"denominator":48000}});
    let media = json!({"receipt":output,"sha256":media_hash});
    let selected = selection["selected_clips"].as_array().ok_or(DENIED)?;
    if update {
        let clip = clips
            .iter_mut()
            .find(|c| c["id"] == args["clip_id"])
            .ok_or(MISSING)?;
        if !allowed(&clip["track_id"])
            || !selected.iter().any(|s| {
                s["clip_id"] == clip["id"]
                    && s["clip_revision"] == clip["revision"]
                    && s["track_id"] == clip["track_id"]
            })
        {
            return Err(DENIED);
        }
        let requested = args["timing"].get("interval").map(interval).transpose()?;
        let range =
            crate::cc_179::manim_update_timeline(args, clip, span, requested, duration, &media)?;
        affected.push(clip["id"].clone());
        intervals.push(time(
            range[0].as_i64().ok_or(INVALID)?,
            range[1].as_i64().ok_or(INVALID)?,
        ));
    } else {
        let mut track = placement["track_id"].clone();
        let at = match mode {
            "overlay" => {
                if output["alpha_present"] != true
                    || output["alpha_mode"] != "straight"
                    || placement["transform"].as_object().is_some_and(|t| {
                        ["scale_x", "scale_y"]
                            .iter()
                            .any(|k| t[*k].as_f64().is_none_or(|v| v <= 0.0))
                    })
                {
                    return Err(INVALID);
                }
                ticks(&placement["start"], false)?
            }
            "insert" => ticks(&placement["at"], false)?,
            "replace_selection" => {
                if selection["selection_id"] != placement["selection_id"] || selected.is_empty() {
                    return Err(DENIED);
                }
                let (start, end) = interval(&selection["interval"])?;
                if start < span.0
                    || end > span.1
                    || placement["duration_policy"] == "require_exact_selection_duration"
                        && end - start != duration
                {
                    return Err(INVALID);
                }
                track = selected[0]["track_id"].clone();
                for descriptor in selected {
                    let index = clips
                        .iter()
                        .position(|c| {
                            c["id"] == descriptor["clip_id"]
                                && c["revision"] == descriptor["clip_revision"]
                                && c["track_id"] == track
                        })
                        .ok_or(CONFLICT)?;
                    let old = clips.remove(index);
                    if old["start"].as_i64().ok_or(CORRUPT)? < start
                        || old["end"].as_i64().ok_or(CORRUPT)? > end
                    {
                        return Err(DENIED);
                    }
                    affected.push(old["id"].clone());
                }
                intervals.push(time(start, end));
                start
            }
            _ => return Err(INVALID),
        };
        let end = at.checked_add(duration).ok_or(INVALID)?;
        if !allowed(&track) || at < span.0 || end > span.1 {
            return Err(DENIED);
        }
        if mode == "insert" {
            let ripple = scopes
                .iter()
                .find(|s| {
                    s["scope_id"] == placement["authorized_ripple_scope_id"]
                        && s["operations"]
                            .as_array()
                            .is_some_and(|a| a.contains(&json!("insert")))
                })
                .ok_or(DENIED)?;
            let tracks = ripple["track_ids"].as_array().ok_or(DENIED)?;
            let (lo, hi) = interval(&ripple["interval"])?;
            if !tracks.contains(&track) || at < lo || end > hi {
                return Err(DENIED);
            }
            for clip in clips.iter_mut().filter(|c| tracks.contains(&c["track_id"])) {
                let a = clip["start"].as_i64().ok_or(CORRUPT)?;
                let b = clip["end"].as_i64().ok_or(CORRUPT)?;
                if b <= at || a >= hi {
                    continue;
                }
                let stop = b.checked_add(duration).ok_or(INVALID)?;
                if a < at || stop > hi {
                    return Err((
                        "INVALID_INPUT",
                        "Split at the insertion point or extend the ripple range.",
                    ));
                }
                clip["start"] = json!(a + duration);
                clip["end"] = json!(stop);
                clip["revision"] = json!(
                    clip["revision"]
                        .as_str()
                        .and_then(|v| v.parse::<u64>().ok())
                        .and_then(|v| v.checked_add(1))
                        .ok_or(CORRUPT)?
                        .to_string()
                );
                affected.push(clip["id"].clone());
                intervals.push(time(a, stop));
            }
        }
        let clip_id = hash(json!(["animation", key]));
        if ids.contains(&clip_id) {
            return Err(CONFLICT);
        }
        clips.push(json!({"id":clip_id,"revision":"1","track_id":track,"start":at,"end":end,"animation":media,
            "attachment":placement["attachment"],"transform":placement["transform"]}));
        affected.push(json!(clip_id));
        intervals.push(time(at, end));
    }
    for clip in clips.iter().filter(|clip| affected.contains(&clip["id"])) {
        if clips.iter().any(|other| {
            other["id"] != clip["id"]
                && other["track_id"] == clip["track_id"]
                && other["start"].as_i64() < clip["end"].as_i64()
                && other["end"].as_i64() > clip["start"].as_i64()
        }) {
            return Err(CONFLICT);
        }
    }
    // Preserve verified bytes for undo even when the worker cache is discarded.
    let mut block = vec![0; 262144];
    let mut part = 0i64;
    let mut digest = Sha256::new();
    loop {
        if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
            return Err(CANCELLED);
        }
        let n = file.read(&mut block).map_err(|_| STORAGE)?;
        if n == 0 {
            break;
        }
        digest.update(&block[..n]);
        let values = params![media_hash.as_str().ok_or(CORRUPT)?, part, &block[..n]];
        if tx
            .execute(
                "INSERT OR IGNORE INTO scene_resource_v1 VALUES(?1,?2,?3)",
                values,
            )
            .map_err(|_| STORAGE)?
            == 0
            && !tx
                .query_row(
                    "SELECT data=?3 FROM scene_resource_v1 WHERE digest=?1 AND part=?2",
                    values,
                    |r| r.get::<_, bool>(0),
                )
                .map_err(|_| CORRUPT)?
        {
            return Err(CORRUPT);
        }
        part += 1;
    }
    if *media_hash != format!("{:x}", digest.finalize()) {
        return Err(CORRUPT);
    }
    let receipt = json!({"timeline_id":timeline,"previous_revision":old_revision,"revision":new_revision,
        "undo_transaction_id":key,"affected_clip_ids":affected,"affected_intervals":intervals,"output_id":args["output_id"],
        "source_snapshot":snapshot,"replayed_idempotent_result":false});
    let after = body.to_string();
    tx.execute(
        "INSERT INTO scene_undo_v1 VALUES(?1,?2,?3,?4,?5,?6)",
        params![
            key,
            timeline,
            call.request_digest.as_slice(),
            before,
            after,
            receipt.to_string()
        ],
    )
    .map_err(|_| STORAGE)?;
    tx.execute(
        "INSERT OR REPLACE INTO scene_timeline_v1 VALUES(?1,?2,?3)",
        params![timeline, new_revision, after],
    )
    .map_err(|_| STORAGE)?;
    Ok(receipt)
}
