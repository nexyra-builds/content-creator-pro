//! CC-175 · manim_preview_frames — Return actual rendered preview frames
//! Assignment: planning/tickets/CC-175.md
//! Prerequisites: CC-154, CC-157, CC-173

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-175 · manim_preview_frames — Return actual rendered preview frames
///
/// Extract requested frames from a verified output and return host image references. Only a vision-capable model receiving image content can visually inspect them. A text-only model receives metadata and must not claim it saw the frames.
///
/// Offer actual frame samples from verified media for deliberate review.
///
/// # Implementation checklist
/// - [ ] `CC-175.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/13. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-175.02` Check host authorization and resource scope on each invocation. Required input fields include output_id, verification_id, frame_indices, background.
/// - [ ] `CC-175.03` Check the receipt and zero-based frame indices.
/// - [ ] `CC-175.04` Honor background preview and optional image delivery.
/// - [ ] `CC-175.05` Provide scoped host references.
/// - [ ] `CC-175.06` Use negotiated vision capabilities and explicit context permissions.
/// - [ ] `CC-175.07` The host determines model capabilities. Caller assertions never grant vision support. Delivering frames does not itself establish that a model/user reviewed them.
/// - [ ] `CC-175.08` Reject out-of-range frame indices. Cache previews by immutable output hash, frame index and display background. Never rerun arbitrary Python to extract a frame.
/// - [ ] `CC-175.09` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Accept indices 0 and 179 for 180 frames, reject 180 and verify a text-only model never receives unauthorized images or claims visual approval.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
#[allow(unused_variables)]
pub fn manim_preview_frames(
    ctx: &TaskContext,
    call: &AuthorizedCall,
    verified: &VerifiedScene,
    frame_indices: &[u64],
    background: PreviewBackground,
) -> Result<Vec<VideoFrame>, Failure> {
    ctx.pending("CC-175")
}
