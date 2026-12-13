//! CC-246 · Verify PROD-12 — Optional live webcam PiP with independent editing
//! Assignment: planning/tickets/CC-246.md
//! Prerequisites: CC-64, CC-69, CC-71, CC-73, CC-78, CC-80, CC-103, CC-104, CC-105, CC-193, CC-228, CC-229

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-246 · Verify PROD-12 — Optional live webcam PiP with independent editing
///
/// Baseline (Partial. Hardware behavior unverified). Camera is off by default. Enabling it can bake a fixed lower-right inset into the saved screen video.  Gap to close. Live preflight/recording preview and separate clean-screen/camera sources are missing. The inset cannot be freely moved, resized, cropped, mirrored, reshaped, hidden, swapped or automatically kept away from zoom targets/captions after recording.
///
/// Record with or without a camera, then reposition/reshape/remove its independent synchronized layer. Save/reopen and export the same composition. Support agreed screen/presenter/both/side-by-side layouts and imported-video insets.
///
/// # Implementation checklist
/// - [ ] `CC-246.01` Inspect clean camera and screen, then move the live inset after Stop. Check zero opens when off.
/// - [ ] `CC-246.02` Record with or without a camera, then reposition/reshape/remove its independent synchronized layer.
/// - [ ] `CC-246.03` Save/reopen and export the same composition.
/// - [ ] `CC-246.04` Support agreed screen/presenter/both/side-by-side layouts and imported-video insets.
/// - [ ] `CC-246.05` Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
/// - [ ] `CC-246.06` Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.
///
/// # Required behavior and failure handling
/// Exercise the linked implementation tests on the same installed candidate. Inspect clean camera and screen, then move the live inset after Stop. Check zero opens when off. Repeat after a restart. Omit a required proof and verify that release qualification fails.
///
/// # Evidence to close
/// Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.
#[allow(unused_variables)]
pub fn review_optional_camera_inset(
    ctx: &TaskContext,
    takes: &[TakeManifest],
    evidence: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-246")
}
