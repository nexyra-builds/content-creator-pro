//! CC-116 · Calibrate conservative cleanup for meaning and screen action
//! Assignment: planning/tickets/CC-116.md
//! Prerequisites: CC-115

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-116 · Calibrate conservative cleanup for meaning and screen action
///
/// A misplaced deletion can change the presenter's message or remove a necessary explanation.
///
/// Natural cleanup protects deliberate interjections while offering a more aggressive review option.
///
/// # Implementation checklist
/// - [ ] `CC-116.01` Build consented annotated positive and protected examples by supported language.
/// - [ ] `CC-116.02` Combine speech context, clicks, markers, screen changes and reading or loading time.
/// - [ ] `CC-116.03` Preserve meaningful oh, thoughtful hmm, acronyms and quoted fillers.
/// - [ ] `CC-116.04` Offer Natural by default and Tighter with explicit confidence bands.
/// - [ ] `CC-116.05` Route unqualified languages and uncertain events to review only.
/// - [ ] `CC-116.06` Report false removals separately from misses and word error rate.
/// - [ ] `CC-116.07` Require zero deletions in the protected regression set before enabling automatic acceptance.
///
/// # Required behavior and failure handling
/// Run protected examples including “Oh, that fixed it” and “type the word um” alongside genuine fillers. Disable automatic acceptance for any failing language or threshold.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn rank_cleanup_candidates(
    ctx: &TaskContext,
    transcript: &Transcript,
    candidates: &[SpeechCandidate],
    actions: &[PointerSample],
    conservative: bool,
) -> Result<Vec<SpeechCandidate>, Failure> {
    ctx.pending("CC-116")
}
