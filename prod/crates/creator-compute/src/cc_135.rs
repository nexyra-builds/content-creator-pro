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
pub fn resume_failed_stage(
    ctx: &TaskContext,
    failed: &StageRoute,
    checkpoint: &FileRecord,
    remaining: TimeSpan,
    cause: creator_ipc::Fault,
    mut input: &std::fs::File,
    budget: ResourceBudget,
) -> Result<WorkerRequest, Failure> {
    use creator_ipc::Fault;
    use sha2::{Digest as _, Sha256};
    use std::{
        io::{Read, Seek},
        sync::atomic::Ordering,
    };
    const INVALID: Failure = Failure::Invalid("CC-135");
    const UNAVAILABLE: Failure = Failure::Unavailable("CC-135");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) || cause == Fault::Cancelled {
            Err(Failure::Cancelled("CC-135"))
        } else {
            Ok(())
        }
    };
    check()?;
    // A CPU job is terminal. Capture cannot replay a live interval, and
    // publication errors must never cause a second encode.
    if failed.selected == Backend::Cpu
        || !matches!(
            cause,
            Fault::DeviceLost | Fault::Disconnected | Fault::Unsupported
        )
    {
        return Err(UNAVAILABLE);
    }
    let worker = match failed.stage {
        Stage::Capture | Stage::Publish => return Err(UNAVAILABLE),
        Stage::Speech | Stage::SceneAnalysis => WorkerKind::Analysis,
        Stage::Animate => WorkerKind::Animation,
        _ => WorkerKind::Render,
    };
    let job = JobHandle {
        project_id: ctx.project.ok_or(INVALID)?.to_string(),
        revision: Revision(ctx.revision.ok_or(INVALID)?),
        job_id: ctx.job.ok_or(INVALID)?.to_string(),
    };
    let (a, b) = (remaining.start, remaining.end_exclusive);
    if a.ticks < 0
        || (failed.stage == Stage::Encode && a.ticks != 0)
        || i128::from(a.ticks)
            * i128::from(a.rate.denominator.get())
            * i128::from(b.rate.numerator.get())
            >= i128::from(b.ticks)
                * i128::from(b.rate.denominator.get())
                * i128::from(a.rate.numerator.get())
        || checkpoint.bytes == 0
        || budget.threads == 0
        || budget.ram_bytes == 0
    {
        return Err(INVALID);
    }
    // Hash the caller's still-authorized file, never reopen a path from a
    // failed process. A stale or truncated source cannot seed the retry.
    let meta = input.metadata().map_err(|_| UNAVAILABLE)?;
    if !meta.is_file() || meta.len() != checkpoint.bytes {
        return Err(INVALID);
    }
    input.rewind().map_err(|_| UNAVAILABLE)?;
    let mut hash = Sha256::new();
    let mut left = checkpoint.bytes;
    let mut block = [0u8; 65536];
    while left > 0 {
        check()?;
        let len = left.min(block.len() as u64) as usize;
        input
            .read_exact(&mut block[..len])
            .map_err(|_| UNAVAILABLE)?;
        hash.update(&block[..len]);
        left -= len as u64;
    }
    if <[u8; 32]>::from(hash.finalize()) != checkpoint.sha256
        || input.metadata().map_err(|_| UNAVAILABLE)?.len() != checkpoint.bytes
    {
        return Err(INVALID);
    }
    input.rewind().map_err(|_| UNAVAILABLE)?;
    check()?;
    Ok(WorkerRequest {
        class: WorkClass::Background,
        demand: ResourceBudget {
            gpu_bytes: 0,
            ..budget
        },
        generation: 2, // Original dispatch followed by one replacement.
        version: creator_ipc::PROTOCOL_VERSION,
        worker,
        job,
        deadline: SystemTime::now()
            .checked_add(Duration::from_secs(86400))
            .ok_or(INVALID)?,
        stage: failed.stage,
    })
}
