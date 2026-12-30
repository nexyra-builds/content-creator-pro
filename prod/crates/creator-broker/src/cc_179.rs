//! CC-179 · manim_update_timeline — Update an existing animation clip
//! Assignment: planning/tickets/CC-179.md
//! Prerequisites: CC-154, CC-178

use crate::cc_154::*;
use serde_json::{Value, json};

/// CC-179 · manim_update_timeline — Update an existing animation clip
///
/// Replace only the specified clip output/bindings with a newly verified render. Check both timeline and clip revisions, preserve placement by default, and produce one undo transaction. Never overwrite newer manual edits on a stale job completion.
///
/// Replace exactly one chosen clip while preserving its authored placement and rollback data.
///
/// # Implementation checklist
/// - [ ] `CC-179.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/17. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-179.02` Check host authorization and resource scope on each invocation. Required input fields include timeline_id, expected_timeline_revision, clip_id, expected_clip_revision, scope_id, output_id, verification_id, expected_source_digest, timing, idempotency_key.
/// - [ ] `CC-179.03` Check both clip and timeline versions, receipt, source digest and scope.
/// - [ ] `CC-179.04` Preserve layout and bindings by default.
/// - [ ] `CC-179.05` Apply authorized timing changes only inside the named interval.
/// - [ ] `CC-179.06` Keep the old verified output available for undo.
/// - [ ] `CC-179.07` A timing change is limited to the authorized interval and named clip. This tool cannot silently ripple unrelated clips or alter project frame rate, color, audio or export settings.
/// - [ ] `CC-179.08` Keep the previous verified output available for undo. Editing project source never destroys previously rendered media.
/// - [ ] `CC-179.09` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Move the clip while a replacement renders. Reject stale completion, then update the new revision and undo without moving unrelated clips.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
pub(crate) fn manim_update_timeline(
    args: &Value,
    clip: &mut Value,
    scope: (i64, i64),
    requested: Option<(i64, i64)>,
    duration: i64,
    media: &Value,
) -> Reply {
    if clip["id"] != args["clip_id"]
        || clip["revision"] != args["expected_clip_revision"]
        || clip.get("animation").is_none()
    {
        return Err(CONFLICT);
    }
    let revision = clip["revision"]
        .as_str()
        .and_then(|v| v.parse::<u64>().ok())
        .and_then(|v| v.checked_add(1))
        .ok_or(CORRUPT)?;
    let old = (
        clip["start"].as_i64().ok_or(CORRUPT)?,
        clip["end"].as_i64().ok_or(CORRUPT)?,
    );
    let (start, end) = requested.unwrap_or(old);
    if start >= end || start < scope.0 || end > scope.1 || old.0 < scope.0 || old.1 > scope.1 {
        return Err(DENIED);
    }
    let len = end - start;
    let fitting = args["timing"]["fitting"]
        .as_str()
        .unwrap_or("require_exact");
    if !match fitting {
        "trim_end" => len <= duration,
        "hold_last_frame" => len >= duration,
        "require_exact" => len == duration,
        _ => false,
    } {
        return Err(INVALID);
    }
    // Update only the media, requested fit and the named occurrence's revision.
    // Authored transform, attachment, track, bindings and other objects survive.
    clip["animation"] = media.clone();
    clip["start"] = json!(start);
    clip["end"] = json!(end);
    clip["revision"] = json!(revision.to_string());
    clip["fitting"] = json!(fitting);
    Ok(json!([old.0.min(start), old.1.max(end)]))
}
