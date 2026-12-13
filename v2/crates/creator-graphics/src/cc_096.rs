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
#[allow(unused_variables)]
pub fn reanchor_overlay(
    ctx: &TaskContext,
    layer: &Overlay,
    anchor: &Attachment,
    z_order: i32,
) -> Result<Overlay, Failure> {
    ctx.pending("CC-96")
}
