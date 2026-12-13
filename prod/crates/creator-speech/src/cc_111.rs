//! CC-111 · Export original and finished transcripts without rendering video
//! Assignment: planning/tickets/CC-111.md
//! Prerequisites: CC-28, CC-109, CC-110

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-111 · Export original and finished transcripts without rendering video
///
/// Users need readable words from a finished presentation as well as an untouched source transcript.
///
/// One Export transcript action produces the chosen text scope offline.
///
/// # Implementation checklist
/// - [ ] `CC-111.01` Place TXT beside subtitle export and default to UTF-8 Finished edit with optional timestamps.
/// - [ ] `CC-111.02` Offer explicit Original recording scope preserving source order and language.
/// - [ ] `CC-111.03` Rebuild finished text from retained occurrences including spoken inserts, repeats and retimes.
/// - [ ] `CC-111.04` Exclude deleted speech, silent graphics, music and invented connective words.
/// - [ ] `CC-111.05` Label sources, take filenames and available speakers where ambiguous and mark low confidence.
/// - [ ] `CC-111.06` Support Markdown chapters and word-timed JSON without a video render.
/// - [ ] `CC-111.07` Offer local generation when speech data is absent.
///
/// # Required behavior and failure handling
/// Reorder and join two takes and disable the video encoder. Export both scopes and compare Unicode, IDs and times. A missing transcript must prompt generation instead of producing an empty success.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn export_transcript(
    ctx: &TaskContext,
    original: &Transcript,
    finished: Option<&Transcript>,
    format: TextFormat,
    destination: &Path,
) -> Result<FileRecord, Failure> {
    ctx.pending("CC-111")
}
