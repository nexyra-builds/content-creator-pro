//! CC-110 · Cut and restore video through transcript selections
//! Assignment: planning/tickets/CC-110.md
//! Prerequisites: CC-82, CC-108, CC-109

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-110 · Cut and restore video through transcript selections
///
/// Text editing must produce a synchronized nondestructive timeline edit.
///
/// Deleting a sentence removes the corresponding action, and restoring it recovers every attached item.
///
/// # Implementation checklist
/// - [ ] `CC-110.01` Map text selections to clip-instance source intervals and highlight edited sequence scope.
/// - [ ] `CC-110.02` Disambiguate repeated words and overlapping speakers or takes.
/// - [ ] `CC-110.03` Generate one transaction for screen, voice, camera, system audio, cursor, captions and connected cues.
/// - [ ] `CC-110.04` Show removed text with Restore this sentence and group undo.
/// - [ ] `CC-110.05` Rebuild visible text after split, reorder, insert, speed or hold changes.
/// - [ ] `CC-110.06` Require review for uncertain or reversed passages.
///
/// # Required behavior and failure handling
/// Cut one of two occurrences of the same sentence after a speed change. Confirm only that occurrence disappears from output, then restore it and verify every linked event.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn plan_transcript_edit(
    ctx: &TaskContext,
    words: &Transcript,
    selected_words: &[WordId],
    restore: bool,
    mapping: &TimeMap,
) -> Result<EditPlan, Failure> {
    ctx.pending("CC-110")
}
