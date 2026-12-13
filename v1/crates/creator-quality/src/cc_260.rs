//! CC-260 · Verify PROD-26 — Direct placement and combined Enter/During/Exit animation
//! Assignment: planning/tickets/CC-260.md
//! Prerequisites: CC-95, CC-96, CC-97, CC-98, CC-99, CC-112, CC-205, CC-208, CC-223

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-260 · Verify PROD-26 — Direct placement and combined Enter/During/Exit animation
///
/// Baseline (Partial). Text position can be dragged. Text has one fade OR slide entrance/exit and a shared transition duration.  Gap to close. All-element resize/rotate/group/z-order/lock/nudge, independent timings, combined slide-and-fade, During motion, pop/draw/typewriter, ghost poses and full easing/keyframes are missing. Current transition duration fitting is silently clamped.
///
/// Drag any supported element into place, select independent entry/hold/exit behavior and adjust it visibly. Frame- versus recording-attached transforms must behave correctly through zooms, cuts, aspect changes and export.
///
/// # Implementation checklist
/// - [ ] `CC-260.01` Move a slide-and-fade object after animation and verify the new resting pose.
/// - [ ] `CC-260.02` Drag any supported element into place, select independent entry/hold/exit behavior and adjust it visibly.
/// - [ ] `CC-260.03` Frame- versus recording-attached transforms must behave correctly through zooms, cuts, aspect changes and export.
/// - [ ] `CC-260.04` Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
/// - [ ] `CC-260.05` Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.
///
/// # Required behavior and failure handling
/// Exercise the linked implementation tests on the same installed candidate. Move a slide-and-fade object after animation and verify the new resting pose. Repeat after a restart. Omit a required proof and verify that release qualification fails.
///
/// # Evidence to close
/// Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.
#[allow(unused_variables)]
pub fn review_placement_and_motion(
    ctx: &TaskContext,
    curves: &[MotionCurve],
    evidence: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-260")
}
