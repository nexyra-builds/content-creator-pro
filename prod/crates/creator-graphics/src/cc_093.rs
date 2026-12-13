//! CC-93 · Add live Ken Burns pan and pointer-follow modes
//! Assignment: planning/tickets/CC-93.md
//! Prerequisites: CC-90, CC-92

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-93 · Add live Ken Burns pan and pointer-follow modes
///
/// Smooth movement must react to meaningful changes rather than cursor jitter.
///
/// Users can pan between two areas on moving footage or follow a recorded pointer automatically.
///
/// # Implementation checklist
/// - [ ] `CC-93.01` Store editable start and destination rectangles with interpolation in content coordinates.
/// - [ ] `CC-93.02` Keep sampling live footage throughout the move.
/// - [ ] `CC-93.03` Filter pointer-follow targets with a dead zone, hysteresis and configurable strength.
/// - [ ] `CC-93.04` Glide to the next target without losing context or exceeding crop bounds.
/// - [ ] `CC-93.05` Limit motion blur to preserve small text and allow bypass.
/// - [ ] `CC-93.06` Offer fixed or manual pan when telemetry is missing.
///
/// # Required behavior and failure handling
/// Pan from menu to result and replay jitter near a dead-zone edge. Verify no shaking, frozen frames or claim of recorded clicks on flattened media.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn plan_live_pan(
    ctx: &TaskContext,
    selection: &Selection,
    start: Rect,
    end: Rect,
    follow: &[PointerSample],
) -> Result<CameraPath, Failure> {
    ctx.pending("CC-93")
}
