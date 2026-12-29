//! CC-119 · Arrange music and effects using editable waveform lanes
//! Assignment: planning/tickets/CC-119.md
//! Prerequisites: CC-41, CC-82

use creator_contracts::domain::{ClipFades, ClipMix, Splice};

/// CC-119 · Arrange music and effects using editable waveform lanes
///
/// Narration, computer sound, music and effects need independent timing and level controls.
///
/// Users can drag audio, adjust trims and see or hear fades on the selected slice.
///
/// # Implementation checklist
/// - [ ] `CC-119.01` Display independent role-labeled waveform lanes and source offsets.
/// - [ ] `CC-119.02` Support drag, insert, trim, move, delete, split and numeric sample position.
/// - [ ] `CC-119.03` Provide gain including above unity, mute, solo and pan per role or clip.
/// - [ ] `CC-119.04` Expose Fade in and Fade out handles with exact durations and clear overlap behavior.
/// - [ ] `CC-119.05` Keep editable envelopes aligned through linked cuts and retimes.
/// - [ ] `CC-119.06` Route preview and export through the same sample evaluation.
///
/// # Required behavior and failure handling
/// Trim a music clip under narration at greater than 100% gain, move its fades and reopen. Compare preview and export and reject negative fade durations without clamping silently.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn place_waveform_clip(
    clip: &mut Splice,
    track: u32,
    gain: u16,
    edit: Option<(ClipMix, Option<[i64; 2]>)>,
) -> Result<(), &'static str> {
    if gain > 200 || clip.lanes & 2 == 0 || (track != 0 && clip.lanes != 2) {
        return Err("Choose an audio clip and a level between 0 and 200%.");
    }
    if let Some((mut mix, fades)) = edit {
        if !(-100..=100).contains(&mix.pan) {
            return Err("Pan must be between −100 and 100.");
        }
        if let Some([fade_in, fade_out]) = fades {
            if fade_in < 0 || fade_out < 0 || fade_in > clip.len || fade_out > clip.len {
                return Err("Each fade must be between zero and the clip length in samples.");
            }
            mix.envelope = (fade_in != 0 || fade_out != 0).then_some(ClipFades {
                offset: clip.offset,
                span: clip.source_len.unwrap_or(clip.len),
                duration: clip.len,
                fade_in,
                fade_out,
            });
        }
        clip.mix = (mix != ClipMix::default()).then_some(mix);
    }
    clip.track = (track != 0).then_some(track);
    clip.gain = (gain != 100).then_some(gain);
    Ok(())
}
