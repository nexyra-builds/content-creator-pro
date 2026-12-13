//! CC-98 · Fit animation handles to the visible interval
//! Assignment: planning/tickets/CC-98.md
//! Prerequisites: CC-82, CC-97

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-98 · Fit animation handles to the visible interval
///
/// Silently clamping entry and exit durations makes short graphics difficult to control.
///
/// One timeline clip exposes start, hold and end with clear feedback on timing conflicts.
///
/// # Implementation checklist
/// - [ ] `CC-98.01` Initialize visibility from the selection and move phases with the clip body.
/// - [ ] `CC-98.02` Attach Enter to the start and Exit to the end with independent drag handles.
/// - [ ] `CC-98.03` Fit unlocked phases proportionally on a short clip and display adjusted values.
/// - [ ] `CC-98.04` Preserve locked durations and explain impossible fits without modifying them.
/// - [ ] `CC-98.05` Link optional sounds to the entrance separately and expose custom timing without arbitrary ceilings.
///
/// # Required behavior and failure handling
/// On 18–25 s use a 0.4 s entrance and 0.3 s exit. Verify boundaries at 18.4 and 24.7. Trim below 0.7 s with both locked and confirm an actionable conflict.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn fit_animation_handles(
    ctx: &TaskContext,
    scope: TimeSpan,
    enter: Duration,
    exit: Duration,
) -> Result<Vec<TimeSpan>, Failure> {
    ctx.pending("CC-98")
}
