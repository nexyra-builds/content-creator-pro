//! CC-91 · Pulse the actual arrow around its pointing hotspot
//! Assignment: planning/tickets/CC-91.md
//! Prerequisites: CC-90

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-91 · Pulse the actual arrow around its pointing hotspot
///
/// The pointer must enlarge, follow the motion and shrink while the tip remains anchored.
///
/// A native pointer emphasis can be placed manually, on selected clicks or on suggested important events.
///
/// # Implementation checklist
/// - [ ] `CC-91.01` Evaluate pointer + scale × (vertex − hotspot) before applying the screen transform.
/// - [ ] `CC-91.02` Start with an editable 1.0× to 1.65× to 1.0× curve over 0.6 output seconds.
/// - [ ] `CC-91.03` Allow explicit source-relative timing and merge nearby triggers without runaway scaling.
/// - [ ] `CC-91.04` Support At this moment, On clicks in this range and individually removable suggestions using markers, clicks or dwell.
/// - [ ] `CC-91.05` Toggle ripple, glow, halo, click bounce, snap and zoom independently.
/// - [ ] `CC-91.06` Render on CPU and compare qualified acceleration without requiring a model.
///
/// # Required behavior and failure handling
/// Pulse a moving click at frame 225 of the 60 fps exercise. Verify 36 output frames of default pulse, fixed tip and no duplicated pulse on reapplication. Delete the source click and check its linked effect disappears.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn pulse_pointer_hotspot(
    ctx: &TaskContext,
    sample: &PointerSample,
    curve: &MotionCurve,
    scope: TimeSpan,
) -> Result<Vec<PointerSample>, Failure> {
    ctx.pending("CC-91")
}
