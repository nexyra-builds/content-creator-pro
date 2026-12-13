//! CC-192 · Validate the editable narrated-demo recipe with first-time creators
//! Assignment: planning/tickets/CC-192.md
//! Prerequisites: CC-61, CC-100, CC-103, CC-126, CC-127, CC-128, CC-129, CC-130, CC-191

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-192 · Validate the editable narrated-demo recipe with first-time creators
///
/// The suggested 45-second example provides a reproducible learning scenario without imposing a duration or effect quota.
///
/// A presenter can adapt a result-first demo, control emphasis and deliver a clear local file without coaching.
///
/// # Implementation checklist
/// - [ ] `CC-192.01` Offer an explicitly selected original editable template with opening result, task, sidebar action, comparison and closing card.
/// - [ ] `CC-192.02` Use example boundaries 0/4/10/25/36/45 seconds and let users change every duration.
/// - [ ] `CC-192.03` Coordinate restrained reveal sounds, quiet tension, ducked narration, captions, callouts and a fading end.
/// - [ ] `CC-192.04` Keep the template optional and the default viewer empty.
/// - [ ] `CC-192.05` Test comprehension without sound and usability with keyboard and reduced motion.
/// - [ ] `CC-192.06` Measure actual task errors, recovery and time to a correct export and avoid unverified engagement claims.
///
/// # Required behavior and failure handling
/// Ask first-time users to adapt the example to a longer take, add a privacy cover, move PiP and export a vertical file plus TXT. Document observed failures and verify no template-duration cap or forced sounds.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn review_first_time_demo_edits(
    ctx: &TaskContext,
    recipe: &RecipeDraft,
    sessions: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-192")
}
