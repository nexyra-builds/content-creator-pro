//! CC-105 · Resolve conflicts among focus, captions, graphics and PiP
//! Assignment: planning/tickets/CC-105.md
//! Prerequisites: CC-92, CC-99, CC-102, CC-103

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-105 · Resolve conflicts among focus, captions, graphics and PiP
///
/// An automatic zoom can hide the very control a presenter is demonstrating.
///
/// A reversible layout action keeps critical targets visible while respecting deliberate placement.
///
/// # Implementation checklist
/// - [ ] `CC-105.01` Evaluate safe areas against target bounds, captions, graphics and camera for each active interval.
/// - [ ] `CC-105.02` Offer Shrink while zooming, Avoid captions and Fit around captions and camera.
/// - [ ] `CC-105.03` Reposition or shrink the inset and reflow captions when enabled.
/// - [ ] `CC-105.04` Prefer a side-by-side alternative when an inset cannot fit.
/// - [ ] `CC-105.05` Respect manual pins, allow disabling avoidance and expose unresolved conflicts.
/// - [ ] `CC-105.06` Store changes per layout and make them undoable.
///
/// # Required behavior and failure handling
/// Focus a sidebar beneath a camera and two-line caption, then repeat in portrait. Verify readable controls, restore the original layout and surface conflicting pinned items for review.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn resolve_overlay_collisions(
    ctx: &TaskContext,
    variant: &LayoutVariant,
    targets: &[Region],
    layers: &[Overlay],
) -> Result<Vec<Overlay>, Failure> {
    ctx.pending("CC-105")
}
