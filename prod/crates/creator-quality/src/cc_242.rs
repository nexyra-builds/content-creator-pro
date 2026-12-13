//! CC-242 · Verify PROD-08 — Native whole-screen/window capture on all three platforms
//! Assignment: planning/tickets/CC-242.md
//! Prerequisites: CC-12, CC-63, CC-64, CC-65, CC-67, CC-68, CC-70, CC-72, CC-79, CC-80, CC-228, CC-229, CC-230, CC-231

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-242 · Verify PROD-08 — Native whole-screen/window capture on all three platforms
///
/// Baseline (Partial. Native capture unverified). FFmpeg X11, Windows GDI/DirectShow and macOS AVFoundation command adapters exist.  Gap to close. Wayland capture is explicitly rejected. Native portal/PipeWire, Windows Graphics Capture and ScreenCaptureKit workflows are missing, along with complete display/window selection, mixed-DPI coordinates and display/source-change recovery.
///
/// Choose a real screen/window and capture it on qualified X11/Wayland/Windows/macOS desktops. Move/resize windows or change displays and preserve intended framing, correct permission behavior and usable saved footage.
///
/// # Implementation checklist
/// - [ ] `CC-242.01` Exercise display and window selection, permission denial, resizing and session loss on each desktop.
/// - [ ] `CC-242.02` Choose a real screen/window and capture it on qualified X11/Wayland/Windows/macOS desktops.
/// - [ ] `CC-242.03` Move/resize windows or change displays and preserve intended framing, correct permission behavior and usable saved footage.
/// - [ ] `CC-242.04` Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
/// - [ ] `CC-242.05` Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.
///
/// # Required behavior and failure handling
/// Exercise the linked implementation tests on the same installed candidate. Exercise display and window selection, permission denial, resizing and session loss on each desktop. Repeat after a restart. Omit a required proof and verify that release qualification fails.
///
/// # Evidence to close
/// Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.
#[allow(unused_variables)]
pub fn review_capture_platforms(
    ctx: &TaskContext,
    platforms: &[Platform],
    evidence: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-242")
}
