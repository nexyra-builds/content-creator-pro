//! CC-95 · Enable direct drag, selection and resize for all overlays
//! Assignment: planning/tickets/CC-95.md
//! Prerequisites: CC-39, CC-81, CC-84

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-95 · Enable direct drag, selection and resize for all overlays
///
/// Users need free placement on the actual image without entering coordinate values or authoring keyframes.
///
/// Library drops and one-click additions produce independently movable on-canvas objects.
///
/// # Implementation checklist
/// - [ ] `CC-95.01` Handle text, callout, arrow, shape, highlight, privacy region, picture, camera and video targets.
/// - [ ] `CC-95.02` Link viewer and timeline selection with a bounding box and Position, Animate, Duplicate, Delete and More.
/// - [ ] `CC-95.03` Preserve image and video proportions on default corner resize.
/// - [ ] `CC-95.04` Commit a drag once for the entire visible interval and cancel transient state with Escape.
/// - [ ] `CC-95.05` Keep viewport pan distinct from object movement and never auto-keyframe on seek.
/// - [ ] `CC-95.06` Hide bounding boxes, snapping marks and handles from delivery.
///
/// # Required behavior and failure handling
/// Drag a logo between arbitrary positions, then cancel a second drag. Verify one undo item, identical output across viewer magnifications and no exported guides.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn transform_canvas_overlay(
    ctx: &TaskContext,
    layer: &Overlay,
    drag: &Drag,
    viewport: Rect,
) -> Result<Overlay, Failure> {
    ctx.pending("CC-95")
}
