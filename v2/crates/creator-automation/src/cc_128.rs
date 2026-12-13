//! CC-128 · Apply Add music to an explicit selection
//! Assignment: planning/tickets/CC-128.md
//! Prerequisites: CC-121, CC-123, CC-125

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-128 · Apply Add music to an explicit selection
///
/// Users need a fast route from a selected time slice to properly mixed music.
///
/// Choosing a track or mood creates an editable bed with timing and voice protection already applied.
///
/// # Implementation checklist
/// - [ ] `CC-128.01` Resolve the selected interval or explicit Whole video scope and display it.
/// - [ ] `CC-128.02` Audition a licensed track, mood or imported user sound.
/// - [ ] `CC-128.03` Generate fit, loop, fade and ducking objects on a visible lane.
/// - [ ] `CC-128.04` Retain source and credit metadata plus manual level decisions.
/// - [ ] `CC-128.05` Refresh only managed objects when the user switches music.
/// - [ ] `CC-128.06` Roll back every generated element together.
///
/// # Required behavior and failure handling
/// Add a short track to 18–25 s and confirm no audio outside that interval. Clear the selection and verify no implicit full-project edit. Undo and confirm the original voice remains.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn draft_music_bed(
    ctx: &TaskContext,
    input: &RecipeInput,
    track: &AudioTrack,
    speech: &[AudioTrack],
) -> Result<RecipeDraft, Failure> {
    ctx.pending("CC-128")
}
