//! CC-45 · Budget workers, frame pools and cache bytes without quotas
//! Assignment: planning/tickets/CC-45.md
//! Prerequisites: CC-34, CC-38, CC-41

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-45 · Budget workers, frame pools and cache bytes without quotas
///
/// Coordinate realtime and background workloads so growing projects do not exhaust RAM, VRAM or scratch storage.
///
/// Capture and playback remain responsive while lower-priority jobs wait safely under resource pressure.
///
/// # Implementation checklist
/// - [ ] `CC-45.01` Use a measured byte-based LRU with GPU surface and alignment costs.
/// - [ ] `CC-45.02` Start with two or three preview frames and protect in-flight buffers.
/// - [ ] `CC-45.03` Prioritize recording and playback, visible tiles, then background work.
/// - [ ] `CC-45.04` Bound active threads, memory, GPU reservations and scratch usage while retaining queued work.
/// - [ ] `CC-45.05` Keep realtime callbacks free of allocation, I/O and blocking locks.
/// - [ ] `CC-45.06` Coalesce scrub work but preserve all required export frames.
/// - [ ] `CC-45.07` Report pressure and recover after resources return.
///
/// # Required behavior and failure handling
/// Simulate low RAM, a busy GPU and low disk while exporting and scrubbing. Verify backpressure, no silently dropped export frames, no lost queued jobs and normal recovery.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// CC-45.01–07. Execute on the queue owner before dispatch. Never call
/// from a device callback. Each batch borrows the pending jobs. Only a
/// returned lease lets the owner dequeue a job. The other result records
/// (input index, reason, missing capacity) for every deferred or obsolete
/// request. QueueFull with zero shortage means queued behind live work.
/// Renew an expired admission deadline before resubmitting required work.
///
/// Only explicitly identified scrubs (input index, viewer, render request)
/// can supersede older seeks. A job ID or worker generation is not a seek.
/// The cache owner promotes reads to the back. Pass measured host and
/// device allocation layouts per resident surface, including row pitch,
/// planes and driver padding. Use zero-size layouts for absent allocations.
/// List each allocation once, separately from live worker reservations.
/// An Arc reader or fence pins both allocations until the owner releases it.
/// CC-38 sizes preview read-ahead at two or three frames inside the grant.
///
/// ```rust
/// use creator_contracts::{Failure, TaskContext, domain::*};
/// use creator_ipc::{Envelope, Fault, PROTOCOL_VERSION, Request, render::*};
/// use creator_media::cc_045::allocate_worker_resources as admit;
/// use std::{alloc::Layout, collections::VecDeque, sync::Arc};
/// let ctx = TaskContext::default();
/// let budget = |threads,ram_bytes,gpu_bytes,scratch_bytes|
///     ResourceBudget{threads,ram_bytes,gpu_bytes,scratch_bytes};
/// let job = |n:u128,class,stage,demand| WorkerRequest{
///     class,stage,demand,version:PROTOCOL_VERSION,generation:7,
///     job:JobHandle{project_id:"9".into(),revision:Revision(3),job_id:n.to_string()},
///     worker:if stage==Stage::Capture {WorkerKind::Capture} else {WorkerKind::Render},
///     deadline:SystemTime::now()+Duration::from_secs(10),
/// };
/// let message = |n,seek_generation,quality| Request {
///     envelope:Envelope{worker:creator_ipc::WorkerKind::Render,protocol:PROTOCOL_VERSION,
///         worker_generation:7, revision:3,project_id:9,job_id:n,lease_id:n},
///     payload:RenderRequest{project_digest:[6;32],sequence_id:8,layout_id:4,
///         ticks_per_second:60.try_into().unwrap(),start_tick:n as i64,end_tick:n as i64+1,
///         seek_generation,source_policy:SourcePolicy::Original,quality,output_profile:2},
/// };
/// let small = budget(1,64,0,0);
/// let mut q = [
///     job(1,WorkClass::Background,Stage::Compose,budget(1,64,0,100)),
///     job(2,WorkClass::Visible,Stage::Decode,small),
///     job(3,WorkClass::Visible,Stage::Decode,small),
///     job(4,WorkClass::Background,Stage::Compose,budget(1,64,0,100)),
///     job(5,WorkClass::Realtime,Stage::Capture,budget(1,256,128,0)),
///     job(6,WorkClass::Realtime,Stage::Mix,small),
///     job(7,WorkClass::Visible,Stage::Decode,small),
/// ];
/// let frames = [message(1,10,Quality::Delivery),message(2,18,Quality::Preview),
///     message(3,17,Quality::Preview),message(4,11,Quality::Delivery),message(7,13,Quality::Preview)];
/// let seeks = [(0,10,&frames[0]),(2,10,&frames[2]),(1,10,&frames[1]),(3,10,&frames[3]),(6,11,&frames[4])];
/// let names = |grants:&[Reservation]| grants.iter().map(|g|g.lease.job.job_id.clone()).collect::<Vec<_>>();
/// let bytes = |size| Layout::from_size_align(size,64).unwrap();
/// let fence = Arc::new(1);
/// let mut surfaces = VecDeque::from([
///     (fence.clone(),bytes(65),bytes(65)),
///     (Arc::new(2),bytes(0),bytes(63)),
///     (Arc::new(3),bytes(0),bytes(63)),
/// ]);
/// let (mut held,report)=admit(&ctx,&budget(4,256,128,0),&q,&[],&seeks,&mut surfaces).unwrap();
/// assert_eq!(names(&held),["6"]);
/// assert_eq!(report.len(),6);
/// assert_eq!(report[0].0,4);
/// assert_eq!(report[0].2.ram_bytes,128);
/// assert_eq!(report[0].2.gpu_bytes,128);
/// assert!(report.iter().any(|(i,f,_)|*i==2 && *f==Fault::StaleRequest));
/// assert_eq!(surfaces.len(),1);
/// assert_eq!(Arc::strong_count(&fence),2);
/// held[0].lease.expires=SystemTime::UNIX_EPOCH;
/// let (waiting,report)=admit(&ctx,&budget(1,64,128,0),&q[..1],&held,&[],&mut surfaces).unwrap();
/// assert!(waiting.is_empty());
/// assert_eq!(report[0].2.threads,1);
/// assert_eq!(report[0].2.scratch_bytes,100);
/// drop(fence);
/// let (ready,report)=admit(&ctx,&budget(6,576,128,199),&q,&[],&seeks,&mut surfaces).unwrap();
/// assert_eq!(names(&ready),["5","6","2","7","1"]);
/// assert!(surfaces.is_empty());
/// assert!(report.iter().any(|(i,f,s)|*i==3 && *f==Fault::QueueFull && s.scratch_bytes==1));
/// let (last,report)=admit(&ctx,&budget(6,576,128,200),&q[3..4],&ready,&[],&mut surfaces).unwrap();
/// assert_eq!(names(&last),["4"]);
/// assert!(report.is_empty());
/// surfaces.extend([(Arc::new(4),bytes(0),bytes(2)),(Arc::new(5),bytes(0),bytes(4)),
///                  (Arc::new(6),bytes(1),bytes(0))]);
/// let _ = admit(&ctx,&budget(1,64,64,0),&[],&[],&[],&mut surfaces).unwrap();
/// assert_eq!(surfaces.iter().map(|s| *s.0).collect::<Vec<_>>(),[5,6]);
/// q[0].deadline=SystemTime::UNIX_EPOCH;
/// let (_,report)=admit(&ctx,&small,&q[..1],&[],&[],&mut surfaces).unwrap();
/// assert_eq!(report[0].1,Fault::DeadlineExceeded);
/// q[0].job=q[1].job.clone();
/// assert!(matches!(admit(&ctx,&small,&q,&[],&[],&mut surfaces),Err(Failure::Invalid("CC-45"))));
/// ctx.cancelled.store(true,std::sync::atomic::Ordering::Release);
/// assert!(matches!(admit(&ctx,&small,&[],&[],&[],&mut surfaces),Err(Failure::Cancelled("CC-45"))));
/// ```
pub fn allocate_worker_resources(
    ctx: &TaskContext,
    budget: &ResourceBudget,
    requests: &[WorkerRequest],
    live: &[Reservation],
    scrubs: &[(
        usize,
        u128,
        &creator_ipc::Request<creator_ipc::render::RenderRequest>,
    )],
    surfaces: &mut std::collections::VecDeque<(
        std::sync::Arc<impl Send + Sync>,
        std::alloc::Layout,
        std::alloc::Layout,
    )>,
) -> Result<
    (
        Vec<Reservation>,
        Vec<(usize, creator_ipc::Fault, ResourceBudget)>,
    ),
    Failure,
> {
    use creator_ipc::{Fault, PROTOCOL_VERSION, render::Quality};
    use std::{
        collections::{HashMap, HashSet},
        sync::Arc,
    };
    const INVALID: Failure = Failure::Invalid("CC-45");
    const PRESSURE: Failure = Failure::Unavailable("CC-45");
    ensure_running(ctx)?;
    let mut jobs = HashSet::new();
    jobs.try_reserve(requests.len().checked_add(live.len()).ok_or(PRESSURE)?)
        .map_err(|_| PRESSURE)?;
    let mut left = *budget;
    let mut over = ResourceBudget::default();
    // A worker past its deadline can still own memory, threads or scratch.
    // Preserve debt when the user lowers the ceiling below current usage.
    let mut charge = |cost: ResourceBudget| {
        over.threads = over
            .threads
            .saturating_add(cost.threads.saturating_sub(left.threads));
        over.ram_bytes = over
            .ram_bytes
            .saturating_add(cost.ram_bytes.saturating_sub(left.ram_bytes));
        over.gpu_bytes = over
            .gpu_bytes
            .saturating_add(cost.gpu_bytes.saturating_sub(left.gpu_bytes));
        over.scratch_bytes = over
            .scratch_bytes
            .saturating_add(cost.scratch_bytes.saturating_sub(left.scratch_bytes));
        left.threads = left.threads.saturating_sub(cost.threads);
        left.ram_bytes = left.ram_bytes.saturating_sub(cost.ram_bytes);
        left.gpu_bytes = left.gpu_bytes.saturating_sub(cost.gpu_bytes);
        left.scratch_bytes = left.scratch_bytes.saturating_sub(cost.scratch_bytes);
    };
    for active in live {
        ensure_running(ctx)?;
        let held = &active.lease.job;
        if held.project_id.is_empty()
            || held.job_id.is_empty()
            || !jobs.insert((&held.project_id, &held.job_id))
        {
            return Err(INVALID);
        }
        charge(active.granted);
    }
    // A unique cache handle cannot gain a reader during this exclusive
    // pass. Keep a snapshot of the fences so a concurrent release never
    // produces a second credit. Any excess is reclaimed once, at commit.
    let mut idle = Vec::new();
    idle.try_reserve_exact(surfaces.len())
        .map_err(|_| PRESSURE)?;
    let (mut idle_host, mut idle_device) = (0u64, 0u64);
    let mut handles = HashSet::new();
    handles.try_reserve(surfaces.len()).map_err(|_| PRESSURE)?;
    for (handle, host, device) in surfaces.iter_mut() {
        ensure_running(ctx)?;
        if !handles.insert(Arc::as_ptr(handle)) {
            return Err(INVALID);
        }
        let ram_bytes = host.pad_to_align().size() as u64;
        let gpu_bytes = device.pad_to_align().size() as u64;
        if Arc::get_mut(handle).is_some() {
            idle_host = idle_host.checked_add(ram_bytes).ok_or(INVALID)?;
            idle_device = idle_device.checked_add(gpu_bytes).ok_or(INVALID)?;
            idle.push(Some((ram_bytes, gpu_bytes)));
        } else {
            charge(ResourceBudget {
                ram_bytes,
                gpu_bytes,
                ..Default::default()
            });
            idle.push(None);
        }
    }

    let mut indices = HashMap::new();
    let mut newest = HashMap::new();
    if scrubs.len() > requests.len() {
        return Err(INVALID);
    }
    indices.try_reserve(scrubs.len()).map_err(|_| PRESSURE)?;
    newest.try_reserve(scrubs.len()).map_err(|_| PRESSURE)?;
    for &(i, viewer, render) in scrubs {
        ensure_running(ctx)?;
        let r = requests.get(i).ok_or(INVALID)?;
        let e = render.envelope;
        let p = &render.payload;
        p.validate().map_err(|_| INVALID)?;
        if !matches!(r.worker, WorkerKind::Render)
            || !matches!(r.stage, Stage::Decode | Stage::Compose | Stage::Mix)
            || e.worker != creator_ipc::WorkerKind::Render
            || e.protocol != r.version
            || e.worker_generation != r.generation
            || e.revision != r.job.revision.0
            || e.project_id.to_string() != r.job.project_id
            || e.job_id.to_string() != r.job.job_id
            || indices.contains_key(&i)
        {
            return Err(INVALID);
        }
        let key = (
            e.project_id,
            e.revision,
            p.project_digest,
            viewer,
            p.sequence_id,
            p.layout_id,
            p.output_profile,
            r.stage as u8,
            e.worker_generation,
        );
        indices.insert(i, (key, p.quality, p.seek_generation));
        // Even an expired new scrub invalidates the old request. Delivery
        // is never replaceable, including when the same viewport is busy.
        if p.quality == Quality::Preview {
            let high = newest.entry(key).or_insert(p.seek_generation);
            *high = (*high).max(p.seek_generation);
        }
    }
    let mut admitted = Vec::new();
    let mut granted = Vec::new();
    let mut deferred = Vec::new();
    // The number of runnable jobs cannot exceed the admitted CPU slots.
    let limit = requests.len().min(left.threads);
    admitted.try_reserve_exact(limit).map_err(|_| PRESSURE)?;
    granted.try_reserve_exact(limit).map_err(|_| PRESSURE)?;
    deferred
        .try_reserve_exact(requests.len())
        .map_err(|_| PRESSURE)?;
    for r in requests {
        ensure_running(ctx)?;
        if r.version != PROTOCOL_VERSION
            || r.job.project_id.is_empty()
            || r.job.job_id.is_empty()
            || r.demand.threads == 0
            || !jobs.insert((&r.job.project_id, &r.job.job_id))
        {
            return Err(INVALID);
        }
    }

    drop(jobs);
    drop(handles);

    // Three stable linear passes keep FIFO order among eligible peers.
    // A blocked realtime request does not prevent another realtime job
    // from running. No lower class can take capacity away from a waiter.
    let mut waiting = false;
    for class in [
        WorkClass::Realtime,
        WorkClass::Visible,
        WorkClass::Background,
    ] {
        let held_back = waiting;
        for (i, r) in requests.iter().enumerate() {
            if r.class != class {
                continue;
            }
            ensure_running(ctx)?;
            if let Some((key, Quality::Preview, seek)) = indices.get(&i)
                && newest[key] > *seek
            {
                deferred.push((i, Fault::StaleRequest, ResourceBudget::default()));
                continue;
            }
            // Indexing a long queue can outlive a short scrub deadline.
            if r.deadline <= SystemTime::now() {
                deferred.push((i, Fault::DeadlineExceeded, ResourceBudget::default()));
                continue;
            }
            let cost = r.demand;
            let shortage = ResourceBudget {
                threads: over
                    .threads
                    .saturating_add(cost.threads.saturating_sub(left.threads)),
                ram_bytes: over
                    .ram_bytes
                    .saturating_add(cost.ram_bytes.saturating_sub(left.ram_bytes)),
                gpu_bytes: over
                    .gpu_bytes
                    .saturating_add(cost.gpu_bytes.saturating_sub(left.gpu_bytes)),
                scratch_bytes: over
                    .scratch_bytes
                    .saturating_add(cost.scratch_bytes.saturating_sub(left.scratch_bytes)),
            };
            if held_back
                || shortage.threads != 0
                || shortage.ram_bytes != 0
                || shortage.gpu_bytes != 0
                || shortage.scratch_bytes != 0
            {
                waiting = true;
                deferred.push((i, Fault::QueueFull, shortage));
                continue;
            }
            left = subtract(left, cost).ok_or(INVALID)?;
            admitted.push(i);
        }
    }
    ensure_running(ctx)?;
    // CC-45.01–02. Evict LRU-first only in the constrained memory
    // domain. A GPU-only shortage must not wipe unrelated CPU records.
    let mut costs = idle.into_iter();
    surfaces.retain(|_| {
        let Some(Some((host, device))) = costs.next() else {
            return true;
        };
        if (host != 0 && idle_host > left.ram_bytes)
            || (device != 0 && idle_device > left.gpu_bytes)
        {
            idle_host -= host;
            idle_device -= device;
            false
        } else {
            true
        }
    });
    drop(indices);
    drop(newest);
    for i in admitted {
        ensure_running(ctx)?;
        let r = &requests[i];
        // Recheck after the last priority pass and any cache eviction.
        // A missed deadline leaves the job with its owner for renewal.
        if r.deadline <= SystemTime::now() {
            deferred.push((i, Fault::DeadlineExceeded, ResourceBudget::default()));
            continue;
        }
        granted.push(Reservation {
            lease: Lease {
                job: r.job.clone(),
                owner: format!("{:?}", r.worker),
                generation: r.generation,
                expires: r.deadline,
            },
            granted: r.demand,
        });
    }
    Ok((granted, deferred))
}

fn ensure_running(ctx: &TaskContext) -> Result<(), Failure> {
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        Err(Failure::Cancelled("CC-45"))
    } else {
        Ok(())
    }
}

/// CC-45. Compute the new balance only if every demand fits. Existing
/// reservations are charged until the supervisor reaps their owners.
pub fn subtract(left: ResourceBudget, demand: ResourceBudget) -> Option<ResourceBudget> {
    Some(ResourceBudget {
        threads: left.threads.checked_sub(demand.threads)?,
        ram_bytes: left.ram_bytes.checked_sub(demand.ram_bytes)?,
        gpu_bytes: left.gpu_bytes.checked_sub(demand.gpu_bytes)?,
        scratch_bytes: left.scratch_bytes.checked_sub(demand.scratch_bytes)?,
    })
}
