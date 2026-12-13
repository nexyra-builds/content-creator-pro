//! CC-97 · Provide independent Enter, During and Exit animation
//! Assignment: planning/tickets/CC-97.md
//! Prerequisites: CC-96

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-97 · Provide independent Enter, During and Exit animation
///
/// A beginner should be able to combine a slide and fade while keeping the chosen resting position.
///
/// One action applies an editable preset with live preview and no manual keyframes.
///
/// # Implementation checklist
/// - [ ] `CC-97.01` Supply Enter choices None, Fade, Slide, Slide + fade, Pop and Gentle zoom.
/// - [ ] `CC-97.02` Supply During choices Still, Drift, Pulse and Move A to B.
/// - [ ] `CC-97.03` Supply Exit choices None, Fade, Slide, Slide + fade and Shrink.
/// - [ ] `CC-97.04` Support rise, draw and typewriter where applicable with direction, intensity, speed and duration.
/// - [ ] `CC-97.05` Interpolate offset and opacity together relative to rest pose with ghost start and draggable endpoints.
/// - [ ] `CC-97.06` Expose advanced curves and keyframes plus Remove animation and use the same CPU render evaluation in preview and export.
///
/// # Required behavior and failure handling
/// Apply Slide + fade to a label, drag its resting position and reopen. Verify the new endpoint persists, removing motion keeps position and exported effects ignore UI reduced-motion settings.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn animate_overlay_phases(
    ctx: &TaskContext,
    layer: &Overlay,
    enter: &MotionCurve,
    during: &MotionCurve,
    exit: &MotionCurve,
) -> Result<EditPlan, Failure> {
    ctx.pending("CC-97")
}
