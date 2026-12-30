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
pub fn transform_canvas_overlay(
    ctx: &TaskContext,
    layer: &Overlay,
    drag: &Drag,
    viewport: Rect,
) -> Result<Overlay, Failure> {
    use std::sync::atomic::Ordering;
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-95"));
    }
    let b = &layer.placement.bounds;
    let (w, h) = (viewport.width, viewport.height);
    let s = &layer.placement.range;
    if ctx.revision != Some(drag.revision.0)
        || w <= 0.
        || h <= 0.
        || b.width <= 0.
        || b.height <= 0.
        || drag.anchor.rate != s.start.rate
        || s.start.rate != s.end_exclusive.rate
        || drag.anchor.ticks < s.start.ticks
        || drag.anchor.ticks >= s.end_exclusive.ticks
        || ![
            w,
            h,
            viewport.origin.x,
            viewport.origin.y,
            drag.start.x,
            drag.start.y,
            drag.end.x,
            drag.end.y,
            b.origin.x,
            b.origin.y,
            b.width,
            b.height,
        ]
        .into_iter()
        .all(f32::is_finite)
    {
        return Err(Failure::Invalid(
            "Select a visible overlay in this revision.",
        ));
    }
    let x = (drag.start.x - viewport.origin.x) / w - b.origin.x;
    let y = (drag.start.y - viewport.origin.y) / h - b.origin.y;
    let dx = (drag.end.x - drag.start.x) / w;
    let dy = (drag.end.y - drag.start.y) / h;
    let mut moved = layer.clone();
    let out = &mut moved.placement.bounds;
    let corner = (x.abs().min((x - b.width).abs()) * w <= 10.)
        && (y.abs().min((y - b.height).abs()) * h <= 10.);
    if corner {
        // Project the dragged corner onto the original diagonal. Pin its
        // opposite corner and preserve the actual pixel aspect at every zoom.
        let u = if x < b.width / 2. { -b.width } else { b.width };
        let v = if y < b.height / 2. {
            -b.height
        } else {
            b.height
        };
        let ratio = 1. + (dx * u * w * w + dy * v * h * h) / ((u * w).powi(2) + (v * h).powi(2));
        let factor = ratio.clamp(0.05 / b.width.max(b.height), 3. / b.width.max(b.height));
        out.width *= factor;
        out.height *= factor;
        if u < 0. {
            out.origin.x += b.width - out.width;
        }
        if v < 0. {
            out.origin.y += b.height - out.height;
        }
    } else if x >= 0. && x <= b.width && y >= 0. && y <= b.height {
        out.origin.x += dx;
        out.origin.y += dy;
    } else {
        return Err(Failure::Invalid("Select the object or its corner."));
    }
    out.origin.x = out.origin.x.clamp(-out.width * 0.95, 1. - out.width * 0.05);
    out.origin.y = out
        .origin
        .y
        .clamp(-out.height * 0.95, 1. - out.height * 0.05);
    Ok(moved)
}
