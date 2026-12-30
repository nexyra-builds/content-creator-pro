//! CC-96 · Edit placement, layer order and attachment space
//! Assignment: planning/tickets/CC-96.md
//! Prerequisites: CC-92, CC-95

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-96 · Edit placement, layer order and attachment space
///
/// A source-linked callout should follow a zoom while a frame title remains still.
///
/// Users can select overlapping objects, switch attachment and recover offscreen content.
///
/// # Implementation checklist
/// - [ ] `CC-96.01` Store composition-space rest pose, anchor, size, crop, angle and layer order.
/// - [ ] `CC-96.02` Expose element list, lock, group, individual child selection, arrange, duplicate and remove.
/// - [ ] `CC-96.03` Offer numeric editing, nudge, optional snapping, alignment and safe-area guides.
/// - [ ] `CC-96.04` Switch Stay on screen and Attach to recording while preserving visible pose.
/// - [ ] `CC-96.05` Default captions, titles and PiP to the frame and distinguish object tracking from coordinate attachment.
/// - [ ] `CC-96.06` Provide Reset position and Bring back into view.
///
/// # Required behavior and failure handling
/// Place an arrow over a sidebar and a title above it. Zoom, change anchor, lock the foreground and select the lower layer. Confirm no pose jump and recovery of an offscreen object.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn reanchor_overlay(
    ctx: &TaskContext,
    pose: &CanvasPose,
    anchor: Option<(u64, [f32; 3])>,
    z_order: i32,
    current: [f32; 3],
) -> Result<CanvasPose, Failure> {
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-96"));
    }
    if pose.locked || !current.iter().all(|v| v.is_finite()) || current[2] <= 0. {
        return Err(Failure::Invalid(
            "Unlock the overlay and select a valid camera.",
        ));
    }
    let mut next = pose.clone();
    if pose.recording != anchor {
        // Transform from the camera at attachment through the current
        // camera before dropping a link. New links start at identity.
        if let Some((_, [x, y, scale])) = pose.recording {
            let [u, v, w] = current;
            next.rect[0] = (x + pose.rect[0] * scale - u) / w;
            next.rect[1] = (y + pose.rect[1] * scale - v) / w;
            next.rect[2] *= scale / w;
            next.rect[3] *= scale / w;
        }
        next.recording = anchor;
    }
    next.z = z_order;
    Ok(next)
}
