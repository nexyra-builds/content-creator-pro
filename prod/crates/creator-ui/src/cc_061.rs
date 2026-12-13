//! CC-61 · Teach first-time users one reversible edit
//! Assignment: planning/tickets/CC-61.md
//! Prerequisites: CC-04, CC-50, CC-53, CC-56, CC-58

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-61 · Teach first-time users one reversible edit
///
/// Novices need contextual help without a mandatory tutorial or front-loaded device jargon.
///
/// A beginner can select a range, apply an effect, preview it and undo it unaided.
///
/// # Implementation checklist
/// - [ ] `CC-61.01` Offer Record a demo and Import a video plus a deliberately selected sample only, never implicit media.
/// - [ ] `CC-61.02` Explain select a moment, choose a contextual action and Preview selection.
/// - [ ] `CC-61.03` After the first successful edit point out Undo once without obscuring the timeline or stealing keyboard focus.
/// - [ ] `CC-61.04` Use editing vocabulary and move model or codec details into contextual setup.
/// - [ ] `CC-61.05` Observe novice tasks for sidebar focus, name protection, false-start removal, quiet snap, PiP positioning and vertical export with transcript.
/// - [ ] `CC-61.06` Record completion, time to first correct file, wrong scope and recovery using keyboard and reduced motion too.
/// - [ ] `CC-61.07` Use the actual Nexyra asset on cold start and File → New.
/// - [ ] `CC-61.08` Open a separate example only after Try the sample.
/// - [ ] `CC-61.09` Wait until a destination choice affects the edit before offering LinkedIn or YouTube defaults.
/// - [ ] `CC-61.10` Keep the onboarding dismissal in user preferences across sessions and use an explicit help command to replay it.
/// - [ ] `CC-61.11` Explain model size and purpose before any optional download. Let a user decline and complete manual edits.
/// - [ ] `CC-61.12` Preserve the prior document if sample import is cancelled.
///
/// # Required behavior and failure handling
/// Dismiss guidance and restart, then run an uncoached task session. A failed task remains a documented issue even when the underlying command ran successfully. Test a fresh profile. Skip guidance, choose an example explicitly, return to New and restart. Assert empty tracks and no automatic webcam or sample opening.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn suggest_next_edit(
    ctx: &TaskContext,
    session: &DesktopSession,
    selection: Option<&Selection>,
) -> Result<UiNotice, Failure> {
    ctx.pending("CC-61")
}
