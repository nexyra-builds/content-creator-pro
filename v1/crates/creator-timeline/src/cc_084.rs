//! CC-84 · Import video, audio, images and safe graphics
//! Assignment: planning/tickets/CC-84.md
//! Prerequisites: CC-27, CC-35, CC-51

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-84 · Import video, audio, images and safe graphics
///
/// Media availability must reflect actual streams and preserve source fidelity through editing.
///
/// Dragging files into the library or viewer creates usable references with accurate capabilities.
///
/// # Implementation checklist
/// - [ ] `CC-84.01` Probe supported movie, audio, still, animated illustration, logo and SVG inputs.
/// - [ ] `CC-84.02` Retain stream IDs, original dimensions, orientation, rate, time base, alpha and blend information.
/// - [ ] `CC-84.03` Sanitize SVG and prevent unauthorized external resource resolution.
/// - [ ] `CC-84.04` Identify baked camera and cursor imagery as flattened when metadata is absent.
/// - [ ] `CC-84.05` Stage multi-file drag and drop with per-file errors and no phantom successful assets.
/// - [ ] `CC-84.06` Reuse the original media identity for relinking.
///
/// # Required behavior and failure handling
/// Load transparent media and a flattened MP4, then drop a malformed or externally referencing SVG. Preserve the valid project and never offer a fabricated camera track.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn probe_imported_media(
    ctx: &TaskContext,
    granted_path: &Path,
    expected_digest: Option<Digest>,
) -> Result<MediaSource, Failure> {
    ctx.pending("CC-84")
}
