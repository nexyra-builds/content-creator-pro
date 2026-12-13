//! CC-238 · Verify PROD-04 — Disk-backed history, durable jobs, relinking and portable projects
//! Assignment: planning/tickets/CC-238.md
//! Prerequisites: CC-04, CC-06, CC-32, CC-33, CC-34, CC-35, CC-36, CC-45, CC-51, CC-54, CC-77, CC-84, CC-135, CC-221, CC-224, CC-225, CC-227

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-238 · Verify PROD-04 — Disk-backed history, durable jobs, relinking and portable projects
///
/// Baseline (Partial). Session undo, atomic project saves, one recovery checkpoint and cancellable in-memory export jobs exist.  Gap to close. History is not a durable disk-backed journal. Jobs do not resume after restart. Media identity, relink, consolidation, portable packaging and full crash-recovery workflows are missing.
///
/// Save/restart/crash-recover a complex project, restore its supported history, relink moved media and transfer it to another machine. Resume or safely restart interrupted jobs while preserving existing destination files.
///
/// # Implementation checklist
/// - [ ] `CC-238.01` Restore a killed job and transfer a project with renamed and missing media.
/// - [ ] `CC-238.02` Save/restart/crash-recover a complex project, restore its supported history, relink moved media and transfer it to another machine.
/// - [ ] `CC-238.03` Resume or safely restart interrupted jobs while preserving existing destination files.
/// - [ ] `CC-238.04` Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
/// - [ ] `CC-238.05` Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.
///
/// # Required behavior and failure handling
/// Exercise the linked implementation tests on the same installed candidate. Restore a killed job and transfer a project with renamed and missing media. Repeat after a restart. Omit a required proof and verify that release qualification fails.
///
/// # Evidence to close
/// Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.
#[allow(unused_variables)]
pub fn review_storage_evidence(
    ctx: &TaskContext,
    snapshots: &[FileRecord],
    evidence: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-238")
}
