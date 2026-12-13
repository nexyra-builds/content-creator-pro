# CC-145-sub-2 | Offload bounded offline audio analysis while preserving CPU playback and cleanup

Authorized additive scope: hardware-acceleration parity, 2026-12-13.
Initial status: **Remaining**. Current status comes from `prod/planning/progress.tsv`; this specification is not implementation evidence.

Insert immediately after **CC-145**, ordinal **2**, before the next original ticket.
The insertion anchor is an ordering reference, not a native Jira parent key.

## Purpose and intended outcome

Apply optional compute to existing waveform/level-analysis workloads and concrete implemented narration-cleanup stages only when complete-cost benefit and equivalent sample behavior are demonstrated.

Eligible offline audio jobs can use qualified NVIDIA/AMD graphics compute or Apple Metal/MLX while recording, playback, shared CPU mixing and reversible narration remain dependable.

## Prerequisites and downstream work

Prerequisites: [CC-41](CC-41.md), [CC-44](CC-44.md), [CC-52](CC-52.md), [CC-118](CC-118.md), [CC-119](CC-119.md), [CC-132](CC-132.md), [CC-133](CC-133.md), [CC-134](CC-134.md), [CC-135](CC-135.md), [CC-135-sub-1](CC-135-sub-1.md), [CC-135-sub-2](CC-135-sub-2.md), [CC-138](CC-138.md), [CC-143](CC-143.md), [CC-145](CC-145.md), [CC-145-sub-1](CC-145-sub-1.md).

Blocks: [CC-237](CC-237.md), [CC-254](CC-254.md), [CC-262](CC-262.md), [CC-268](CC-268.md), [CC-268-sub-1](CC-268-sub-1.md).

The expanded graph includes the additive gate edges in `trace/subtask-dependencies.json`. Original ticket specifications remain unchanged.

## Existing function mappings

Read the complete original owner tickets and these functions' comments together with this subticket. The first mapping is the primary implementation owner. Supporting changes are authorized only for the integration described here.

| Existing source | Function |
| --- | --- |
| `prod/workers/creator-analysis/src/streams.rs` | `audio` |
| `prod/crates/creator-audio/src/cc_118.rs` | `enhance_narration` |
| `prod/crates/creator-compute/src/cc_132.rs` | `probe_stage_profile` |
| `prod/crates/creator-compute/src/cc_133.rs` | `choose_stage_routes` |
| `prod/crates/creator-media/src/cc_044.rs` | `query_visible_timeline_tiles` |

At implementation, add this subticket's numbered checklist to its primary mapped function documentation without removing any original requirements. New adapter bindings/helpers are permitted only where explicitly authorized below. Do not add pending runtime stubs to represent planning work.

## Implementation checklist

- [ ] `CC-145-sub-2.01` Use existing streamed waveform bins, absolute peaks and RMS as the first concrete optional offload workload. Preserve source/sample offsets, finite-input rejection, peaks above unity, bin boundaries and output/cache identities.
- [ ] `CC-145-sub-2.02` Implement bounded reusable compute batches behind the existing audio analysis function using qualified wgpu compute for NVIDIA/AMD and Metal or optional MLX on Apple. Keep CPU processing for small workloads or devices whose total allocation/transfer/synchronization cost loses.
- [ ] `CC-145-sub-2.03` Preserve the existing f64 square-sum accuracy contract. Do not replace it with an unqualified lower-precision GPU reduction; retain that component on CPU unless its equivalent numeric behavior is established for the implemented operation.
- [ ] `CC-145-sub-2.04` After CC-118 is implemented, evaluate only its actual heavy offline cleanup operations for reuse through the same capability and reservation contract. Enable a concrete stage only when it has a matching CPU result, preserved algorithm-delay compensation and measurable whole-operation benefit; explicitly report retained CPU stages.
- [ ] `CC-145-sub-2.05` Keep CC-118's CPU RNNoise candidate and full bypass, editable settings and unmodified source samples. GPU array or shader availability alone cannot establish RNNoise, voice isolation or quality parity.
- [ ] `CC-145-sub-2.06` Schedule background audio work with the shared admission/cancellation/revision checks and bounded cache/buffer ownership. Release device resources on cancellation; retry eligible immutable jobs once on CPU without publishing stale or incomplete analysis.
- [ ] `CC-145-sub-2.07` Keep CPAL delivery and CC-138's shared CPU mix independent of GPU queues, model load and device synchronization. Expose preferred versus actual offline audio backend and a readable retained-CPU/fallback reason in Performance.

## API and integration direction

- Current streams::audio performs a single bounded pass with f64 square accumulation and f32 output; an accelerator must preserve that numerical contract or leave the affected reduction on CPU.
- Native wgpu hardware backend and optional MLX array reduction are alternatives qualified per operation, not reasons to require CUDA or ROCm for audio analysis on every supported GPU.
- This task permits only the compute kernels/adapters and supporting stage-profile/worker wiring necessary for the named existing operations. It does not authorize a generic new audio engine or new AI effect.

## Scope boundaries

- Real-time capture/playback callbacks and the shared sample-timed mix stay on the existing CPU/native path.
- No unsupported RNNoise-GPU claim, new cleanup feature, source-sample mutation, installer or mandatory accelerator.
- Never author tests or add test cases; no invented quality thresholds or performance claims.

## Verification and evidence

Use existing audio/render checks and native runs with current audio fixtures. Compare peak/bin/sample identity and RMS against CPU, use existing CC-118 quiet/noisy level-matched bypass and delay checks for any enabled cleanup stage, and observe recording/playback while background analysis runs. If complete-cost benefit is absent, record the CPU decision without claiming acceleration.

Retain exact input/operation/settings digests, GPU/runtime/worker identity, numerical comparisons, batch sizes, resident/transferred bytes, cold and warm timing samples, queue contention and actual audio-delivery observation. Distinguish kernel time from complete operation and preserve raw comparison data; planning provides no speedup evidence.

Never write new tests or add test cases. Use only directly relevant existing checks and native manual runs. Installer development remains deferred. Do not claim performance, native qualification, implementation completion or human UAT from this planning record.

## Official API references

These references describe candidate capabilities, not application support. Pin compatible versions when implementing; a rolling `latest` URL is not a dependency lock.

- [wgpu 0.19.4 compute and platform support](https://docs.rs/wgpu/0.19.4/wgpu/) — consulted 2026-12-13. Cross-platform graphics/compute API and platform backend feature flags matching the repository Cargo.lock version.
- [wgpu 0.19.4 source API](https://github.com/gfx-rs/wgpu/blob/v0.19.4/wgpu/src/lib.rs) — consulted 2026-12-13. ComputePipeline, Device::create_compute_pipeline, command buffers and Queue::submit; actual operation/device capability must still be qualified.
- [MLX-C 0.4.1 reductions](https://ml-explore.github.io/mlx-c/build/html/ops.html) — consulted 2026-12-13. mlx_abs, mlx_max and mlx_sum are candidate array primitives; they do not establish identical RMS precision or an audio-cleanup implementation.
- [RNNoise official C API](https://github.com/xiph/rnnoise/blob/main/include/rnnoise.h) — consulted 2026-12-13. rnnoise_get_frame_size, rnnoise_create/process_frame/destroy and explicit custom-model lifetimes support the required CPU candidate; no GPU adapter is promised by this API.
