//! CC-121 · Fit music to scope and duck only beneath chosen speech
//! Assignment: planning/tickets/CC-121.md
//! Prerequisites: CC-118, CC-119, CC-120

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-121 · Fit music to scope and duck only beneath chosen speech
///
/// Long or short beds require seamless fitting, and only the selected voice should drive default ducking.
///
/// Music fits the highlighted time, fades smoothly and stays below speech without pumping on effects.
///
/// # Implementation checklist
/// - [ ] `CC-121.01` Trim or loop beds with beat-aware crossfades and adjustable fades.
/// - [ ] `CC-121.02` Show Music level and Keep music below my voice with a selectable narration key.
/// - [ ] `CC-121.03` Generate an editable gain envelope from selected speech with latency compensation.
/// - [ ] `CC-121.04` Exclude system and sound-effect roles from default triggering.
/// - [ ] `CC-121.05` Recompute managed envelopes after a time or narration edit while preserving manual changes.
/// - [ ] `CC-121.06` Prevent accidental loud transients in the final mix.
///
/// # Required behavior and failure handling
/// Place a short bed beneath a long sentence and play a snap during silence. Verify the music ducks only under narration, loop boundaries remain smooth and the level returns after speech.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn duck_music_to_dialogue(
    ctx: &TaskContext,
    music: &AudioTrack,
    speech: &[AudioTrack],
    scope: TimeSpan,
    depth_db: f32,
) -> Result<GainEnvelope, Failure> {
    ctx.pending("CC-121")
}
