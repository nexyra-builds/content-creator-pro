//! CC-223 · Combine a moving headline and snap on a selected slice
//! Assignment: planning/tickets/CC-223.md
//! Prerequisites: CC-42, CC-99, CC-123, CC-127, CC-221

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-223 · Combine a moving headline and snap on a selected slice
///
/// Run the complete user journey on a release candidate. Select a timeline slice → add an animated graphic and snap → drag/resize it → preview → export → reopen and refine.
///
/// The graphic lands where it was placed and its accent stays on the selected event in the saved project.
///
/// # Implementation checklist
/// - [ ] `CC-223.01` Select seconds 18 to 25 and add an editable headline and snap.
/// - [ ] `CC-223.02` Move and resize the group and combine slide and fade.
/// - [ ] `CC-223.03` Check waveform alignment with the motion cue at preview and full resolution.
/// - [ ] `CC-223.04` Reopen and revise just the headline.
/// - [ ] `CC-223.05` Compare the untouched time outside the selection.
///
/// # Required behavior and failure handling
/// Shorten the range below the requested entrance duration. Check the warning or fitted motion, absence of overflow and one-step undo.
///
/// # Evidence to close
/// Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.
#[allow(unused_variables)]
pub fn review_headline_and_snap(
    ctx: &TaskContext,
    selection: &Selection,
    timing: &TimingReport,
    evidence: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-223")
}
