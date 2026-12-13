//! CC-188 · Correct webcam lighting and match selected camera shots
//! Assignment: planning/tickets/CC-188.md
//! Prerequisites: CC-39, CC-103

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-188 · Correct webcam lighting and match selected camera shots
///
/// Provide reversible presenter correction plus detailed grading tools, with independent treatment of the captured software interface.
///
/// The presenter can match cameras or improve lighting without tinting product colors.
///
/// # Implementation checklist
/// - [ ] `CC-188.01` Analyze selected camera exposure and white balance.
/// - [ ] `CC-188.02` Offer reference-shot matching with intensity, before/after and bypass.
/// - [ ] `CC-188.03` Expose wheels, curves, color looks, scopes and LUT controls under advanced settings.
/// - [ ] `CC-188.04` Version parameters and preserve effect order.
/// - [ ] `CC-188.05` Exclude protected screen layers from camera corrections.
/// - [ ] `CC-188.06` Explain unavailable or incompatible LUTs.
///
/// # Required behavior and failure handling
/// Use a mixed-lighting scene with a known UI color chart. Match the cameras, replace a LUT and toggle bypass. Confirm protected pixels remain unchanged and a missing LUT raises a visible issue.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn match_camera_lighting(
    ctx: &TaskContext,
    reference: &VideoFrame,
    target: &VideoFrame,
    protected: &[Region],
) -> Result<ColorTransform, Failure> {
    ctx.pending("CC-188")
}
