//! CC-86 · Expose connected groups and nested demo steps
//! Assignment: planning/tickets/CC-86.md
//! Prerequisites: CC-82, CC-85

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-86 · Expose connected groups and nested demo steps
///
/// Users need to move a whole demonstration step while retaining deliberately fixed cues.
///
/// A grouped scene moves, opens for child edits and returns to its parent with attachments intact.
///
/// # Implementation checklist
/// - [ ] `CC-86.01` Provide Follow this moment and Stay at this time choices separate from visual anchoring.
/// - [ ] `CC-86.02` Link narration, camera, graphics, music, markers and pointer cues by clip instance.
/// - [ ] `CC-86.03` Group and ungroup compound scenes and secondary storylines with visible local time.
/// - [ ] `CC-86.04` Explain deleted anchors and allow reassignment of manual items.
/// - [ ] `CC-86.05` Preserve locked and fixed events on reorder and retime.
/// - [ ] `CC-86.06` Refuse ancestor cycles before changing the graph.
///
/// # Required behavior and failure handling
/// Move and retime a nested step, then undo and reopen it. Verify connected items follow, a fixed chapter stays put and a self-reference is rejected.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn group_connected_clips(
    ctx: &TaskContext,
    snapshot: &ProjectSnapshot,
    clips: &[ClipId],
    links: &[Attachment],
) -> Result<EditPlan, Failure> {
    ctx.pending("CC-86")
}
