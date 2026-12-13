//! CC-229 · Install, record, edit and finish a window demo
//! Assignment: planning/tickets/CC-229.md
//! Prerequisites: CC-80, CC-103, CC-221, CC-228

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-229 · Install, record, edit and finish a window demo
///
/// Run the complete user journey on a release candidate. Install on a clean supported machine → grant permissions → record a window with voice and optional editable webcam → stop → edit → export.
///
/// A new user can create a narrated take with or without an editable camera on a clean machine.
///
/// # Implementation checklist
/// - [ ] `CC-229.01` Install the exact signed candidate with no SDKs.
/// - [ ] `CC-229.02` Grant only selected permissions and record a window plus voice.
/// - [ ] `CC-229.03` Repeat with camera enabled and keep separate originals.
/// - [ ] `CC-229.04` Move the camera after Stop and verify a single image.
/// - [ ] `CC-229.05` Save and reopen before exporting and decoding the take.
///
/// # Required behavior and failure handling
/// Deny camera access once and repeat screen-only. Verify a valid recording, synchronized speech and no hidden camera use.
///
/// # Evidence to close
/// Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.
#[allow(unused_variables)]
pub fn review_window_demo_workflow(
    ctx: &TaskContext,
    take: &TakeManifest,
    output: &PublishedOutput,
    evidence: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-229")
}
