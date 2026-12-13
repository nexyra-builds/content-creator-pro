//! CC-81 · Unify selection, snapping and drag interpretation
//! Assignment: planning/tickets/CC-81.md
//! Prerequisites: CC-28, CC-33, CC-53, CC-55

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-81 · Unify selection, snapping and drag interpretation
///
/// Each gesture must resolve to a single edit intent against the correct project revision.
///
/// Ruler, numeric, keyboard and transcript selections target the same edited interval and lanes.
///
/// # Implementation checklist
/// - [ ] `CC-81.01` Carry revision, half-open interval, target tracks, active object and attachment policy in one Rust selection.
/// - [ ] `CC-81.02` Resolve ruler and empty-band drags, From/To fields, keyboard In/Out and transcript ranges consistently.
/// - [ ] `CC-81.03` Map toolbar commands to Select range, Snap, Split, Measure duration and Link.
/// - [ ] `CC-81.04` Use hit testing and pointer capture to separate body moves, edge trims and range gestures.
/// - [ ] `CC-81.05` Provide frame nudges, real snapping guides and bypass.
/// - [ ] `CC-81.06` Preview scope and cancel interrupted drags without mutation.
///
/// # Required behavior and failure handling
/// Select seconds 18–25 through all four paths. Drag over a trim edge and release outside the window, then confirm no unintended range or duplicate operation.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn resolve_selection_drag(
    ctx: &TaskContext,
    snapshot: &ProjectSnapshot,
    drag: &Drag,
    anchors: &[Timestamp],
) -> Result<Selection, Failure> {
    ctx.pending("CC-81")
}
