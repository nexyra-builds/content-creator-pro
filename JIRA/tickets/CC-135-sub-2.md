# CC-135-sub-2 | Apply shared-memory budgets, qualification caching and bounded recovery across accelerator routes

Authorized additive scope: hardware-acceleration parity, 2026-12-13.
Initial status: **Remaining**. Current status comes from `prod/planning/progress.tsv`; this specification is not implementation evidence.

Insert immediately after **CC-135**, ordinal **2**, before the next original ticket.
The insertion anchor is an ordering reference, not a native Jira parent key.

## Purpose and intended outcome

Connect the expanded operation profiles to existing admission, probe-cache and recovery owners, accounting for discrete and unified memory without changing project intent.

Optional work yields to recording, playback and audio delivery, cached qualification remains specific and fresh, and eligible device failures recover once without changing requested output.

## Prerequisites and downstream work

Prerequisites: [CC-45](CC-45.md), [CC-131](CC-131.md), [CC-132](CC-132.md), [CC-133](CC-133.md), [CC-134](CC-134.md), [CC-135](CC-135.md), [CC-135-sub-1](CC-135-sub-1.md).

Blocks: [CC-136-sub-1](CC-136-sub-1.md), [CC-137-sub-1](CC-137-sub-1.md), [CC-138-sub-1](CC-138-sub-1.md), [CC-139-sub-1](CC-139-sub-1.md), [CC-139-sub-2](CC-139-sub-2.md), [CC-140-sub-1](CC-140-sub-1.md), [CC-142-sub-1](CC-142-sub-1.md), [CC-145-sub-1](CC-145-sub-1.md), [CC-145-sub-2](CC-145-sub-2.md), [CC-214-sub-1](CC-214-sub-1.md), [CC-214-sub-2](CC-214-sub-2.md), [CC-268](CC-268.md), [CC-268-sub-1](CC-268-sub-1.md).

The expanded graph includes the additive gate edges in `trace/subtask-dependencies.json`. Original ticket specifications remain unchanged.

## Existing function mappings

Read the complete original owner tickets and these functions' comments together with this subticket. The first mapping is the primary implementation owner. Supporting changes are authorized only for the integration described here.

| Existing source | Function |
| --- | --- |
| `prod/crates/creator-compute/src/cc_134.rs` | `reserve_realtime_capacity` |
| `prod/crates/creator-compute/src/cc_132.rs` | `probe_stage_profile` |
| `prod/crates/creator-compute/src/cc_135.rs` | `resume_failed_stage` |
| `prod/crates/creator-media/src/cc_045.rs` | `allocate_worker_resources` |
| `prod/crates/creator-resources/src/lib.rs` | `Hardware::budget` |

At implementation, add this subticket's numbered checklist to its primary mapped function documentation without removing any original requirements. New adapter bindings/helpers are permitted only where explicitly authorized below. Do not add pending runtime stubs to represent planning work.

## Implementation checklist

- [ ] `CC-135-sub-2.01` Key reusable evidence by actual adapter, OS/driver/runtime and worker digest plus exact operation profile; invalidate on relevant binary/model/profile changes, device loss or memory failure and do not equate discovery with qualification.
- [ ] `CC-135-sub-2.02` Admit bounded workers, surfaces, scratch and model allocations against CPU, current host RAM and device budgets; count Apple and AMD shared-memory allocations against the same host allowance instead of adding fictitious extra RAM.
- [ ] `CC-135-sub-2.03` Treat memory-query results as advisory and combine them with current platform budgets, own reservations and allocation outcomes; account for Windows HIP free-memory reporting limitations and changing competing applications.
- [ ] `CC-135-sub-2.04` Reserve capacity for recording, playback and real-time audio first; defer or reduce background speech, analysis, proxies and export concurrency while retaining required work and avoiding nested thread-pool oversubscription.
- [ ] `CC-135-sub-2.05` Measure complete operation cost including cold initialization, upload/download, synchronization, queue delay and peak allocation; keep stage results separate from application-wide presentation claims.
- [ ] `CC-135-sub-2.06` Retire the failed route and release or reap resources before one eligible CPU retry with identical immutable inputs/settings. Preserve checkpoints, committed words and outputs; do not retry cancellation, invalid content or storage exhaustion as device errors.
- [ ] `CC-135-sub-2.07` Restart indivisible encode attempts in a new staging file, never append incompatible output, and surface actual fallback/deferred state through the existing Performance diagnostics without silently reducing quality.

## API and integration direction

- Keep native API objects within their owning worker/context. The existing scheduler/admission contracts are the extension points; this task does not authorize a replacement scheduler.
- Exact library/driver versions must be recorded when implementing. A vendor memory number is neither a reservation nor proof that a following allocation will succeed.

## Scope boundaries

- Preserve original CC-132/134/135 behavior; this subtask extends it to the newly represented cross-vendor operation profiles.
- Do not place waits, inference or device synchronization in audio callbacks; no unrelated performance benchmarks or new tests.

## Verification and evidence

Use directly relevant existing checks and native manual runs only; never write new tests or add test cases. Record unavailable hardware as unqualified, not passed. A successful build alone does not establish the requested operation.

Retain exact revision, existing command, input/profile digest, OS/architecture, device/driver/runtime, preferred and actual backend, output verification and raw timings where measured. Human UAT requires recorded human acceptance; this planning record supplies none.

Never write new tests or add test cases. Use only directly relevant existing checks and native manual runs. Installer development remains deferred. Do not claim performance, native qualification, implementation completion or human UAT from this planning record.

## Official API references

These references describe candidate capabilities, not application support. Pin compatible versions when implementing; a rolling `latest` URL is not a dependency lock.

- [HIP memory-management reference](https://rocm.docs.amd.com/projects/HIP/en/latest/doxygen/html/group___memory.html) — consulted 2026-12-13. hipMemGetInfo documents optimistic Windows free-memory reporting limited to allocations by this process.
- [DXGI current video-memory budget](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/nf-dxgi1_4-idxgiadapter3-queryvideomemoryinfo) — consulted 2026-12-13. IDXGIAdapter3::QueryVideoMemoryInfo returns current budget and process usage for local/non-local segments.
- [Apple GPU working-set guidance](https://developer.apple.com/documentation/metal/mtldevice/recommendedmaxworkingsetsize) — consulted 2026-12-13. recommendedMaxWorkingSetSize is a performance estimate; currentAllocatedSize and hasUnifiedMemory inform resource accounting.
