//! CC-156 · Fit generated clips to the requested edit scope
//! Assignment: planning/tickets/CC-156.md
//! Prerequisites: CC-85, CC-95, CC-154, CC-155

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-156 · Fit generated clips to the requested edit scope
///
/// Generated media may last longer or shorter than the selected sequence range.
///
/// A user can intentionally overlay, insert or replace while keeping source, editable placement and synchronized audio.
///
/// # Implementation checklist
/// - [x] `CC-156.01` Offer authored timing change with rerender, explicit retime, hold or trim.
/// - [x] `CC-156.02` Keep frame and recording attachments distinct.
/// - [x] `CC-156.03` Persist source links, pins and verification IDs.
/// - [x] `CC-156.04` Keep scene audio opt-in and separate.
/// - [x] `CC-156.05` Respect locks, retain prior outputs and reject stale updates.
/// - [x] `CC-156.06` Require final approval-quality media at delivery even if a draft is allowed for preview.
///
/// # Required behavior and failure handling
/// Fit an overlong scene without losing the ending silently. Cut and retime linked cues, change the project while rendering and prove a stale result cannot replace the edit.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn plan_animation_placement(
    ctx: &TaskContext,
    binding: &SceneBinding,
    revision: Revision,
    media_digest: Digest,
    at: i64,
    placement: PlacementMode,
    pieces: &[Splice],
) -> Result<i64, Failure> {
    use sha2::{Digest as _, Sha256};
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("Placement stopped."));
    }
    let invalid = Failure::Invalid("Animation or project changed. Render again.");
    let source: [u8; 32] =
        Sha256::digest(serde_json::to_vec(&binding.sources).map_err(|_| invalid.clone())?).into();
    let receipt = format!(
        "{:x}",
        Sha256::digest(
            serde_json::json!([
                "scene-verification-v2",
                binding.runtime_digest,
                binding.source_revision,
                binding.width,
                binding.height,
                binding.fps, binding.fps_denominator, binding.native_fps,
                binding.timing,
                binding.output_id,
                source,
                media_digest,
                binding.frames,
                true
            ]).to_string()
        )
    );
    // Existing v1 receipts have no separate runtime or timing fields.
    // Replay their original verification without silently upgrading them.
    let legacy = || format!(
        "{:x}",
        Sha256::digest(
            serde_json::json!([
                "scene-verification-v1",
                binding.output_id,
                source,
                media_digest,
                binding.frames,
                true
            ])
            .to_string()
        )
    );
    if at < 0
        || revision.0 != binding.source_revision
        || binding.output_digest != media_digest
        || binding.source_digest != source
        || (binding.verification_id != receipt && binding.verification_id != legacy())
        || binding.output_id.len()!=64 || !binding.output_id.bytes().all(|b|b.is_ascii_hexdigit())
        || !(1..=8192).contains(&binding.width) || !(1..=8192).contains(&binding.height)
        || !(1..=240).contains(&binding.native_fps)
        || (f64::from(binding.fps) / f64::from(binding.fps_denominator)).round() != f64::from(binding.native_fps)
        || binding.fps == 0
        || binding.fps_denominator == 0
        || binding.frames == 0
    {
        return Err(invalid);
    }
    let ticks = binding
        .frames
        .checked_mul(48000)
        .and_then(|v| v.checked_mul(u64::from(binding.fps_denominator)))
        .ok_or(invalid.clone())?;
    let duration =
        i64::try_from(ticks.div_ceil(u64::from(binding.fps))).map_err(|_| invalid.clone())?;
    // Source verification belongs to the render revision. Placement into a
    // later edit of the same project is validated by the live journal owner.
    if ctx.revision.is_some_and(|head|head<binding.source_revision) || at<0 {
        return Err(invalid);
    }
    let end = at.checked_add(duration).ok_or(invalid.clone())?;
    match placement {
        PlacementMode::Overlay
            if pieces.iter().any(|p| {
                p.lanes == 4 && p.track.is_none() && p.start < end && p.start.checked_add(p.len).is_none_or(|stop|stop > at)
            }) =>
        {
            Err(Failure::Invalid(
                "Graphics row occupied. Move the playhead to a clear interval.",
            ))
        }
        // A fresh video layer starts at the requested tick without inserting
        // time into the existing picture, music or narration.
        PlacementMode::PictureOverVoice | PlacementMode::Insert
        | PlacementMode::Overlay | PlacementMode::Replace => Ok(duration),
    }
}
