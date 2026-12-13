//! CC-120 · Build beat and shot suggestions with dialogue protection
//! Assignment: planning/tickets/CC-120.md
//! Prerequisites: CC-82, CC-108, CC-119

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-120 · Build beat and shot suggestions with dialogue protection
///
/// Music and picture cues should align without slicing a spoken word.
///
/// A creator can review rhythmic placement and scene markers individually.
///
/// # Implementation checklist
/// - [ ] `CC-120.01` Extract onset candidates and a local beat grid with confidence.
/// - [ ] `CC-120.02` Align available shot-boundary analyses and existing edits to source positions.
/// - [ ] `CC-120.03` Suppress timing suggestions inside protected speech or critical UI activity.
/// - [ ] `CC-120.04` Present editable advisory markers with preview and rejection.
/// - [ ] `CC-120.05` Rebuild mapped proposals after edits without duplicating accepted cues.
/// - [ ] `CC-120.06` Expose Split into shots and Cut to the beat on approved markers with optional beat-grid snapping.
/// - [ ] `CC-120.07` Protect spoken phrases and user locks. Apply and undo each proposed edit set as a single transaction.
///
/// # Required behavior and failure handling
/// Use known beat positions, a hard cut and a one-frame flash under speech. Confirm the real boundary is proposed and no automatic edit interrupts the word. Approve one beat on a word boundary and reject a second beat inside speech. Verify the applied cut and a full undo.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn suggest_beats_and_shots(
    ctx: &TaskContext,
    music: &AudioTrack,
    cuts: &[ShotScore],
    protected_speech: &[TimeSpan],
) -> Result<Vec<Timestamp>, Failure> {
    ctx.pending("CC-120")
}
