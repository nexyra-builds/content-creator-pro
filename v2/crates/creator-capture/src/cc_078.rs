//! CC-78 · Record live picture-in-picture while retaining independent originals
//! Assignment: planning/tickets/CC-78.md
//! Prerequisites: CC-39, CC-41, CC-64, CC-66, CC-69, CC-71, CC-73, CC-77

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-78 · Record live picture-in-picture while retaining independent originals
///
/// Compose the optional webcam into the live preview and saved playback take while preserving a clean screen and synchronized editable camera.
///
/// Stop yields a playable inset recording immediately and later edits can remove or reposition the camera without a second copy.
///
/// # Implementation checklist
/// - [ ] `CC-78.01` Use the chosen live layout for both preview and composed take.
/// - [ ] `CC-78.02` Keep independent clean streams and prefer them in the editor layer stack.
/// - [ ] `CC-78.03` Exclude the camera preview from captured content or move or hide it with an explanation.
/// - [ ] `CC-78.04` Permit screen continuation with a marked gap on webcam loss.
/// - [ ] `CC-78.05` Maintain separate audio levels through pauses and edits.
/// - [ ] `CC-78.06` Retain an editable camera layout through reopen and export.
/// - [ ] `CC-78.07` Ensure disabled mode never opens the camera.
///
/// # Required behavior and failure handling
/// Record with PiP, inspect the raw screen, raw camera and composed file, then hide and reposition the camera after reopening. Test webcam removal and disabled mode with zero camera opens.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn compose_live_camera_preview(
    ctx: &TaskContext,
    take: &TakeManifest,
    camera: &Inset,
    at: Timestamp,
) -> Result<VideoFrame, Failure> {
    ctx.pending("CC-78")
}
