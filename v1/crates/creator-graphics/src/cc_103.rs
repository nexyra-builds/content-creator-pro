//! CC-103 · Edit the independent live webcam layout after recording
//! Assignment: planning/tickets/CC-103.md
//! Prerequisites: CC-78, CC-95, CC-102

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-103 · Edit the independent live webcam layout after recording
///
/// The clean camera track must reopen in its recorded position without requiring manual assembly or showing a second face.
///
/// A presenter can move, hide, reshape or swap the live inset while retaining the synchronized sources.
///
/// # Implementation checklist
/// - [ ] `CC-103.01` Load clean screen and camera with recorded layout events and exclude the flattened take from the editable layer stack.
/// - [ ] `CC-103.02` Apply timestamped live repositioning to the composed take independently of recording audio.
/// - [ ] `CC-103.03` Support circle, square, rounded rectangle and wide shapes with size, crop, mirror, corner snap and free placement.
/// - [ ] `CC-103.04` Switch screen-only, presenter-only, both, swap and side-by-side.
/// - [ ] `CC-103.05` Keep audio timing independent of camera placement and activation.
/// - [ ] `CC-103.06` Preserve gaps and distinguish absent, disabled and baked-in camera imagery.
///
/// # Required behavior and failure handling
/// Reposition the inset while recording, stop and remove it in the editor. Confirm the old face disappears, the standalone take retains the live pose and an off camera never opens.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn reposition_recorded_camera(
    ctx: &TaskContext,
    take: &TakeManifest,
    selection: &Selection,
    inset: &Inset,
) -> Result<EditPlan, Failure> {
    ctx.pending("CC-103")
}
