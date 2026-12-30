//! CC-88 · Map ramps, freezes, reverse and replay
//! Assignment: planning/tickets/CC-88.md
//! Prerequisites: CC-87

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-88 · Map ramps, freezes, reverse and replay
///
/// Nonlinear time changes require explicit event and audio behavior.
///
/// The presenter can freeze, replay or slow one action and inspect the result before committing.
///
/// # Implementation checklist
/// - [ ] `CC-88.01` Integrate speed ramps over edited time and expose editable controls.
/// - [ ] `CC-88.02` Implement a hold as a fixed sampled frame with a declared audio policy.
/// - [ ] `CC-88.03` Reverse using descending timestamps with explicit word and cue review.
/// - [ ] `CC-88.04` Create independent replay occurrences while preserving source references.
/// - [ ] `CC-88.05` Offer nearest, blended and qualified optical-flow sampling with artifact preview.
/// - [ ] `CC-88.06` Preserve the prior time map on unsupported conversion.
///
/// # Required behavior and failure handling
/// Reverse an uneven-rate span, replay a click and freeze its ending. Check no duplicated cut-boundary event and no misleading automatic transcript in reversed speech.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn plan_nonlinear_retime(
    ctx: &TaskContext,
    snapshot: &ProjectSnapshot,
    selection: &Selection,
    curve: &[TimeSegment],
) -> Result<EditPlan, Failure> {
    let invalid = Failure::Invalid("CC-88");
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-88"));
    }
    let Selection::Clips(ids) = selection else {
        return Err(invalid);
    };
    let [id] = ids.as_slice() else {
        return Err(invalid);
    };
    if ctx.revision.is_some_and(|v| v != snapshot.revision.0)
        || ctx
            .project
            .is_some_and(|v| v.to_string() != snapshot.project_id)
        || snapshot.settings.intent.locked.contains(id)
    {
        return Err(invalid);
    }
    let mut clip = snapshot
        .clips
        .iter()
        .find(|c| c.id == *id)
        .ok_or(invalid.clone())?
        .clone();
    // Each span is half open. Repeated source intervals stay separate in
    // the map so CC-28 can project clicks anew without firing on holds.
    let end = curve.last().ok_or(invalid.clone())?.sequence.end_exclusive;
    if curve[0].sequence.start != clip.sequence.start
        || curve
            .windows(2)
            .any(|pair| pair[0].sequence.end_exclusive != pair[1].sequence.start)
    {
        return Err(invalid);
    }
    clip.sequence.end_exclusive = end;
    let map = creator_core::cc_028::compile_time_map(ctx, &clip, &curve)?;
    let mut warnings = Vec::new();
    if map.segments.iter().any(|s| s.from == s.to) {
        warnings.push(
            "Freeze frames hold the sampled picture with silent audio. Events do not repeat."
                .into(),
        );
    }
    if map.segments.iter().any(|s| s.from.ticks > s.to.ticks) {
        warnings.push("Review words and cues in reversed sections before publishing.".into());
    }
    Ok(EditPlan {
        expected: snapshot.revision,
        media: vec![],
        removed: vec![],
        upsert: vec![clip],
        maps: vec![map],
        links: vec![],
        overlays: vec![],
        audio: vec![],
        warnings,
    })
}
