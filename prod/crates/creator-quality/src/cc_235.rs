//! CC-235 · Verify PROD-01 — Native Rust interface, gel/water motion and measured responsiveness
//! Assignment: planning/tickets/CC-235.md
//! Prerequisites: CC-02, CC-04, CC-07, CC-08, CC-11, CC-25, CC-38, CC-46, CC-47, CC-48, CC-49, CC-50, CC-51, CC-52, CC-54, CC-58, CC-59, CC-60, CC-61, CC-138

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-235 · Verify PROD-01 — Native Rust interface, gel/water motion and measured responsiveness
///
/// Baseline (Partial. Architecture unmet). Rust host/core and reference-style webview UI exist, with short CSS transitions and reduced-motion behavior.  Gap to close. The explicit Rust-rendered/no-web-shell requirement is unmet. The native interruptible gel motion system, exact native visual acceptance and measured input/frame/startup/scrubbing budgets under media load are absent or unverified.
///
/// Run the required native UI on all targets. Interrupt animations and scrub/edit during rendering without blocked input, unstable hit targets or timeline movement. Meet the agreed performance budgets on named hardware, including reduced-motion and software-rendering cases.
///
/// # Implementation checklist
/// - [ ] `CC-235.01` Measure input-to-present latency during an interrupted panel transition and a busy 4K timeline.
/// - [ ] `CC-235.02` Run the required native UI on all targets.
/// - [ ] `CC-235.03` Interrupt animations and scrub/edit during rendering without blocked input, unstable hit targets or timeline movement.
/// - [ ] `CC-235.04` Meet the agreed performance budgets on named hardware, including reduced-motion and software-rendering cases.
/// - [ ] `CC-235.05` Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
/// - [ ] `CC-235.06` Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.
///
/// # Required behavior and failure handling
/// Exercise the linked implementation tests on the same installed candidate. Measure input-to-present latency during an interrupted panel transition and a busy 4K timeline. Repeat after a restart. Omit a required proof and verify that release qualification fails.
///
/// # Evidence to close
/// Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.
#[allow(unused_variables)]
pub fn review_native_motion_evidence(
    ctx: &TaskContext,
    latency: &LatencySummary,
    evidence: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-235")
}
