//! CC-135 · Recover a failed accelerator without damaging output
//! Assignment: planning/tickets/CC-135.md
//! Prerequisites: CC-133, CC-134

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-135 · Recover a failed accelerator without damaging output
///
/// Distinguish retryable device failures from content, storage and user cancellation errors.
///
/// A failed optional stage recovers on CPU where possible and any unavoidable interruption remains visible.
///
/// # Implementation checklist
/// - [ ] `CC-135.01` Invalidate the failing device and release outstanding buffers and worker leases.
/// - [ ] `CC-135.02` Retry eligible work once on CPU using the same immutable input and settings.
/// - [ ] `CC-135.03` Restart indivisible encodes in a fresh staging file and never append incompatible output.
/// - [ ] `CC-135.04` During recording finalize the last intact fragment and mark the actual switch boundary or lost interval.
/// - [ ] `CC-135.05` Do not retry cancellation, disk exhaustion or corrupt input as a hardware issue.
/// - [ ] `CC-135.06` Preserve earlier outputs and record the typed cause and actual backend.
///
/// # Required behavior and failure handling
/// Kill an encoding worker and inspect the CPU replacement and existing destination. Simulate loss during capture and verify any gap is reported. A failed CPU retry must stop without looping.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
#[allow(unused_variables)]
pub fn resume_failed_stage(
    ctx: &TaskContext,
    failed: &StageRoute,
    checkpoint: &FileRecord,
    remaining: TimeSpan,
) -> Result<WorkerRequest, Failure> {
    ctx.pending("CC-135")
}
