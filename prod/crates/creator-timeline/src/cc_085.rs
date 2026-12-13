//! CC-85 · Distinguish insert, replacement and picture-over-voice
//! Assignment: planning/tickets/CC-85.md
//! Prerequisites: CC-82, CC-84

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-85 · Distinguish insert, replacement and picture-over-voice
///
/// Three commonly confused assembly operations must state their duration and audio consequences in advance.
///
/// A user can insert time, overwrite an exact interval or layer footage over uninterrupted narration.
///
/// # Implementation checklist
/// - [ ] `CC-85.01` Insert and continue shifts downstream objects according to attachment policy.
/// - [ ] `CC-85.02` Replace this part preserves the span and offers trim, fit or explicit gap on duration mismatch.
/// - [ ] `CC-85.03` Show over my narration adds independent picture and keeps voice selected.
/// - [ ] `CC-85.04` Make secondary clip sound an explicit choice.
/// - [ ] `CC-85.05` Support layered video, stills and logos with previewable crop, alpha, ordering and blend.
/// - [ ] `CC-85.06` Revert all affected lanes together.
///
/// # Required behavior and failure handling
/// Use one three-second clip in all modes. Only insert extends the sequence by three seconds. Cancel a short-source replacement and verify no gap was created.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn plan_media_placement(
    ctx: &TaskContext,
    source: &MediaSource,
    selection: &Selection,
    placement: PlacementMode,
) -> Result<EditPlan, Failure> {
    ctx.pending("CC-85")
}
