//! CC-89 · Make cut transitions and jump-cut smoothing reviewable
//! Assignment: planning/tickets/CC-89.md
//! Prerequisites: CC-82, CC-88

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-89 · Make cut transitions and jump-cut smoothing reviewable
///
/// Smooth edits can otherwise duplicate source frames, cover UI text or reveal a masked area.
///
/// Users choose and shorten a transition while checking its actual effect on picture and sound.
///
/// # Implementation checklist
/// - [ ] `CC-89.01` Inspect outgoing and incoming handles before offering a transition.
/// - [ ] `CC-89.02` Show overlap, timing and affected audio.
/// - [ ] `CC-89.03` Offer a shorter blend or hard cut if handles are insufficient.
/// - [ ] `CC-89.04` Preview and bypass jump-cut smoothing with small text and moving objects.
/// - [ ] `CC-89.05` Retain source masks and linked events through overlap.
/// - [ ] `CC-89.06` Make the approved choice reversible.
///
/// # Required behavior and failure handling
/// Try a long blend at the source boundary, then shorten and export. Check for duplicate frames, audio pops and leaked masked pixels and block unsafe output.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn plan_cut_transition(
    ctx: &TaskContext,
    left: &Occurrence,
    right: &Occurrence,
    transition: &Transition,
    protected: &[Region],
) -> Result<EditPlan, Failure> {
    ctx.pending("CC-89")
}
