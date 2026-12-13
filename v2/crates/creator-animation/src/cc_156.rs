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
/// - [ ] `CC-156.01` Offer authored timing change with rerender, explicit retime, hold or trim.
/// - [ ] `CC-156.02` Keep frame and recording attachments distinct.
/// - [ ] `CC-156.03` Persist source links, pins and verification IDs.
/// - [ ] `CC-156.04` Keep scene audio opt-in and separate.
/// - [ ] `CC-156.05` Respect locks, retain prior outputs and reject stale updates.
/// - [ ] `CC-156.06` Require final approval-quality media at delivery even if a draft is allowed for preview.
///
/// # Required behavior and failure handling
/// Fit an overlong scene without losing the ending silently. Cut and retime linked cues, change the project while rendering and prove a stale result cannot replace the edit.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn plan_animation_placement(
    ctx: &TaskContext,
    artifact: &VerifiedScene,
    selection: &Selection,
    placement: PlacementMode,
) -> Result<EditPlan, Failure> {
    ctx.pending("CC-156")
}
