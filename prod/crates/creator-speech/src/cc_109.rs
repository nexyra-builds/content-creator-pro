//! CC-109 · Edit caption wording and repair untimed legacy cues
//! Assignment: planning/tickets/CC-109.md
//! Prerequisites: CC-108

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-109 · Edit caption wording and repair untimed legacy cues
///
/// Text correction must remain distinct from media deletion, particularly for old manual captions lacking word timings.
///
/// Users can find and correct speech and resolve partially clipped cues without invented word boundaries.
///
/// # Implementation checklist
/// - [ ] `CC-109.01` Store correction layers for word, phrase and timing changes without mutating source words.
/// - [ ] `CC-109.02` Allow cue creation, search, split, replacement, removal and restoration.
/// - [ ] `CC-109.03` Distinguish caption-text deletion from a cut to the underlying video.
/// - [ ] `CC-109.04` Mark legacy cues with empty word arrays for alignment or correction when partially cut.
/// - [ ] `CC-109.05` Surface unresolved fragments before finished subtitle and transcript delivery.
/// - [ ] `CC-109.06` Persist original, edited and unresolved states across restart.
///
/// # Required behavior and failure handling
/// Cut through a manual cue with words set to an empty array. Confirm the full stale sentence cannot silently appear in finished text and an explicit repair survives reopen.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn repair_caption_cue(
    ctx: &TaskContext,
    cue: &CaptionCue,
    replacement: &str,
    timing: Option<TimeSpan>,
) -> Result<CaptionCue, Failure> {
    ctx.pending("CC-109")
}
