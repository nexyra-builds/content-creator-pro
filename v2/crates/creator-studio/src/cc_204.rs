//! CC-204 · Add advanced rotoscoping and surface or camera tracking
//! Assignment: planning/tickets/CC-204.md
//! Prerequisites: CC-194, CC-203

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-204 · Add advanced rotoscoping and surface or camera tracking
///
/// Implement separately qualified desktop workflows for traced shapes, planar attachments and camera-relative graphics.
///
/// An editor can refine a subject boundary or attach an effect to a moving plane or solved camera where data supports it.
///
/// # Implementation checklist
/// - [ ] `CC-204.01` Version editable contour points and correction keys.
/// - [ ] `CC-204.02` Estimate planar motion and expose a corner alignment preview.
/// - [ ] `CC-204.03` Keep 3D camera solutions distinct from 2D region motion.
/// - [ ] `CC-204.04` Store reference coordinates and solve confidence per interval.
/// - [ ] `CC-204.05` Allow manual correction, bypass and rollback.
/// - [ ] `CC-204.06` Publish capability-specific proof and report unsolved intervals.
/// - [ ] `CC-204.07` Define track coordinates and per-frame confidence.
/// - [ ] `CC-204.08` Provide rotoscope corrections, surface pins and camera transforms.
/// - [ ] `CC-204.09` Expose loss of tracking and conservative behavior through occlusion.
/// - [ ] `CC-204.10` Keep user fixes when reanalyzing.
/// - [ ] `CC-204.11` Verify final alpha and geometry on the CPU path.
///
/// # Required behavior and failure handling
/// Track a labeled plane under perspective changes and a separate camera move with parallax. Introduce a textureless section and confirm low confidence is flagged, never misreported as a successful solve. Project a checkerboard on a moving surface and mask an occluded face. Inject a lost track and confirm unsafe output is stopped for review.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn track_rotoscope_contours(
    ctx: &TaskContext,
    keyframes: &[Contour],
    frames: &[VideoFrame],
    camera: &CameraPath,
) -> Result<Vec<Contour>, Failure> {
    ctx.pending("CC-204")
}
