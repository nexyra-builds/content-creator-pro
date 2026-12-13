//! CC-134 · Protect live capture and playback from accelerator contention
//! Assignment: planning/tickets/CC-134.md
//! Prerequisites: CC-133

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-134 · Protect live capture and playback from accelerator contention
///
/// Reserve compute and memory for time-sensitive work before launching inference, proxy or export tasks.
///
/// The editor stays responsive while optional background workers wait or switch to safer execution paths.
///
/// # Implementation checklist
/// - [ ] `CC-134.01` Preflight sustainable capture throughput at the selected size and rate.
/// - [ ] `CC-134.02` Track RAM, VRAM, decoded surfaces and queue occupancy by worker.
/// - [ ] `CC-134.03` Reserve headroom for capture and playback, retaining deferred tasks.
/// - [ ] `CC-134.04` Throttle analysis and export concurrency under pressure without changing output intent.
/// - [ ] `CC-134.05` Measure peak allocation, queue delay and dropped capture events.
///
/// # Required behavior and failure handling
/// Exercise competing applications and a low-VRAM device such as a 6 GB laptop GPU. Queue speech during recording and confirm the job is deferred or rerouted rather than losing frames silently.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
pub fn reserve_realtime_capacity(
    ctx: &TaskContext,
    budget: &ResourceBudget,
    live: &[Reservation],
    requested: &WorkerRequest,
) -> Result<Reservation, Failure> {
    // CC-134.02–04 / CC-45.04. Leave expired but unreaped workers
    // charged, including their surface and scratch allocations. A single
    // owner makes the same admission decision for batches and new jobs.
    let (mut granted, _) = creator_media::cc_045::allocate_worker_resources(
        ctx,
        budget,
        std::slice::from_ref(requested),
        live,
        &[],
        &mut std::collections::VecDeque::<(std::sync::Arc<()>, _, _)>::new(),
    )
    .map_err(|e| match e {
        Failure::Invalid(_) => Failure::Invalid("CC-134"),
        Failure::Cancelled(_) => Failure::Cancelled("CC-134"),
        other => other,
    })?;
    granted.pop().ok_or(Failure::Unavailable("CC-134"))
}
