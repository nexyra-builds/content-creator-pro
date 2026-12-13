# CC-214-sub-2 | Reuse qualified acceleration for existing proxies thumbnails and batched analysis

Authorized additive scope: hardware-acceleration parity, 2026-12-13.
Initial status: **Remaining**. Current status comes from `prod/planning/progress.tsv`; this specification is not implementation evidence.

Insert immediately after **CC-214**, ordinal **2**, before the next original ticket.
The insertion anchor is an ordering reference, not a native Jira parent key.

## Purpose and intended outcome

Apply already-qualified media/graphics routes to existing derivative and visible-tile work, sharing source decode and bounded intermediate data where safe and beneficial.

Background derivatives and visual analysis use available hardware when full-operation cost improves, while preserving visible-work priority, source indexes and recording/audio headroom.

## Prerequisites and downstream work

Prerequisites: [CC-43](CC-43.md), [CC-44](CC-44.md), [CC-45](CC-45.md), [CC-133](CC-133.md), [CC-134](CC-134.md), [CC-135](CC-135.md), [CC-135-sub-1](CC-135-sub-1.md), [CC-135-sub-2](CC-135-sub-2.md), [CC-138-sub-1](CC-138-sub-1.md), [CC-140-sub-1](CC-140-sub-1.md), [CC-142](CC-142.md), [CC-142-sub-1](CC-142-sub-1.md), [CC-144](CC-144.md), [CC-214](CC-214.md), [CC-214-sub-1](CC-214-sub-1.md).

Blocks: [CC-237](CC-237.md), [CC-268](CC-268.md), [CC-268-sub-1](CC-268-sub-1.md).

The expanded graph includes the additive gate edges in `trace/subtask-dependencies.json`. Original ticket specifications remain unchanged.

## Existing function mappings

Read the complete original owner tickets and these functions' comments together with this subticket. The first mapping is the primary implementation owner. Supporting changes are authorized only for the integration described here.

| Existing source | Function |
| --- | --- |
| `prod/crates/creator-media/src/cc_043.rs` | `build_indexed_proxy` |
| `prod/crates/creator-media/src/cc_044.rs` | `query_visible_timeline_tiles` |
| `prod/crates/creator-compute/src/cc_134.rs` | `reserve_realtime_capacity` |

At implementation, add this subticket's numbered checklist to its primary mapped function documentation without removing any original requirements. New adapter bindings/helpers are permitted only where explicitly authorized below. Do not add pending runtime stubs to represent planning work.

## Implementation checklist

- [ ] `CC-214-sub-2.01` Use qualified decode/scaling/graphics/analysis routes for existing proxy and thumbnail operations; only use an encoder compatible with the existing derivative format/profile rather than changing proxy semantics to force GPU usage.
- [ ] `CC-214-sub-2.02` Share decoded/downscaled batches or cached intermediates only when source digest, revision, time/index, parameters, output format and device/runtime generation agree.
- [ ] `CC-214-sub-2.03` Preserve proxy source indexes and verified-range publication, thumbnail PTS/color and visible-tile revision checks; never publish unverified derivative ranges or stale results.
- [ ] `CC-214-sub-2.04` Admit bounded background batches under existing CPU/RAM/device budgets, prioritize visible requests and release offscreen/cancelled intermediates; protect recording, playback and audio callback headroom.
- [ ] `CC-214-sub-2.05` Measure complete derivative/thumbnail/analysis work including setup/copies/readback; Auto retains CPU for small or slower workloads, while reporting actual fallback and honoring explicit user policy.
- [ ] `CC-214-sub-2.06` Preserve current CPU waveform/min-max behavior unless an independently qualified audio operation provides equivalent results; GPU video work must not change the audio reference or trigger unrelated audio features.

## API and integration direction

- Hardware video encode capability does not guarantee support for current MJPEG/ProRes proxy formats. Accelerated decode/scaling with CPU derivative encoding is valid; do not change formats solely to label the proxy GPU-accelerated.
- This ticket consumes existing qualified graphics/media/scene adapters. New kernels are allowed only for these already-defined operations and must preserve their CPU semantics and resource contracts.
- No reuse of device buffers across incompatible devices or destroyed contexts; cache admission/invalidation belongs the shared foundation.

## Scope boundaries

- No new proxy codec/product feature, universal audio offload, background service or speculative benchmark framework.
- No new tests or test cases.
- Recorded CC-43 completion does not excuse its original verified-range requirement; preserve and consult that contract.

## Verification and evidence

Run only existing CC-43/44/142/144 checks and manual existing proxy/timeline/scene workflows with the same media and hardware routes. Reuse cancellation/verified-range/visible-tile scenarios already specified by original tickets. Existing creator-media and compute builds are relevant; no new tests/cases.

Requested and actual route, identical source/revision/cache state, full-operation raw timings/sample counts, memory/headroom observations, resulting source index/PTS/tiles and stale/cancelled-publication evidence.

Never write new tests or add test cases. Use only directly relevant existing checks and native manual runs. Installer development remains deferred. Do not claim performance, native qualification, implementation completion or human UAT from this planning record.

## Official API references

These references describe candidate capabilities, not application support. Pin compatible versions when implementing; a rolling `latest` URL is not a dependency lock.

- [FFmpeg hardware frame API](https://ffmpeg.org/doxygen/trunk/hwcontext_8h.html) — consulted 2026-12-13. AVHWDeviceContext/AVHWFramesContext, transfer format negotiation, reference ownership and hardware/software frame copies; use APIs present in pinned build.
- [FFmpeg advanced video options](https://ffmpeg.org/ffmpeg.html#Advanced-Video-options) — consulted 2026-12-13. Hardware device selection, output surfaces and distinction between compiled accelerators and runtime availability.
- [wgpu 0.19.4 Adapter API](https://docs.rs/wgpu/0.19.4/wgpu/struct.Adapter.html) — consulted 2026-12-13. Adapter identity, features, limits and texture-format capabilities; repository locks wgpu0.19.4, not the latest API version.
