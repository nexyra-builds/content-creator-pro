//! CC-199 · Implement spherical preview, orientation and 360-degree export
//! Assignment: planning/tickets/CC-199.md
//! Prerequisites: CC-197

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-199 · Implement spherical preview, orientation and 360-degree export
///
/// Treat spherical projections and seam handling as a separate camera workflow.
///
/// A 360-degree clip retains its intended viewpoint and projection after editing and delivery.
///
/// # Implementation checklist
/// - [ ] `CC-199.01` Identify supported projection metadata.
/// - [ ] `CC-199.02` Provide viewer navigation and a saved initial orientation.
/// - [ ] `CC-199.03` Support seam-aware placement, patching and reframing.
/// - [ ] `CC-199.04` Distinguish a flat view extract from spherical output.
/// - [ ] `CC-199.05` Preserve projection and orientation metadata on compatible exports.
/// - [ ] `CC-199.06` Warn on unsupported projection changes.
///
/// # Required behavior and failure handling
/// Place a graphic over the seam, rotate the viewpoint and verify orientation and continuity in an independent 360 viewer. Reject an unsupported projection without silently flattening it.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn project_spherical_view(
    ctx: &TaskContext,
    frame: &VideoFrame,
    yaw: f32,
    pitch: f32,
    roll: f32,
    profile: &VideoProfile,
) -> Result<VideoFrame, Failure> {
    ctx.pending("CC-199")
}
