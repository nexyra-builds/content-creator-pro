# CC-138-sub-1 | Implement cross-vendor GPU composition with equivalent CPU effects

Authorized additive scope: hardware-acceleration parity, 2026-12-13.
Initial status: **Remaining**. Current status comes from `prod/planning/progress.tsv`; this specification is not implementation evidence.

Insert immediately after **CC-138**, ordinal **1**, before the next original ticket.
The insertion anchor is an ordering reference, not a native Jira parent key.

## Purpose and intended outcome

Extend the existing shared scene rendering contract to compatible AMD/NVIDIA graphics adapters and Apple Metal, while keeping the desktop UI draw backend and media compositor as distinct capabilities.

The same immutable scene produces equivalent visible content on qualified graphics hardware with per-operation CPU fallback and bounded transfer cost.

## Prerequisites and downstream work

Prerequisites: [CC-38](CC-38.md), [CC-39](CC-39.md), [CC-42](CC-42.md), [CC-47](CC-47.md), [CC-131](CC-131.md), [CC-133](CC-133.md), [CC-134](CC-134.md), [CC-135](CC-135.md), [CC-135-sub-1](CC-135-sub-1.md), [CC-135-sub-2](CC-135-sub-2.md), [CC-138](CC-138.md).

Blocks: [CC-140-sub-1](CC-140-sub-1.md), [CC-214-sub-1](CC-214-sub-1.md), [CC-214-sub-2](CC-214-sub-2.md), [CC-235](CC-235.md), [CC-236](CC-236.md), [CC-268](CC-268.md), [CC-268-sub-1](CC-268-sub-1.md).

The expanded graph includes the additive gate edges in `trace/subtask-dependencies.json`. Original ticket specifications remain unchanged.

## Existing function mappings

Read the complete original owner tickets and these functions' comments together with this subticket. The first mapping is the primary implementation owner. Supporting changes are authorized only for the integration described here.

| Existing source | Function |
| --- | --- |
| `prod/crates/creator-compute/src/cc_138.rs` | `probe_graphics_stages` |
| `prod/crates/creator-media/src/cc_038.rs` | `request_render_buffers` |
| `prod/crates/creator-media/src/cc_039.rs` | `compile_shared_scene` |
| `prod/crates/creator-media/src/cc_042.rs` | `review_preview_export_parity` |

At implementation, add this subticket's numbered checklist to its primary mapped function documentation without removing any original requirements. New adapter bindings/helpers are permitted only where explicitly authorized below. Do not add pending runtime stubs to represent planning work.

## Implementation checklist

- [ ] `CC-138-sub-1.01` Select an actual compatible graphics adapter and qualify required texture formats, limits and operations; keep successful Iced/wgpu UI drawing separate from successful video Compose/Draw/effect stages.
- [ ] `CC-138-sub-1.02` Execute existing scene transforms, composition, color conversion and supported effects using the frozen shared scene plan; use the same source decisions, timing, typography and operation order as CPU.
- [ ] `CC-138-sub-1.03` Preserve premultiplied/straight alpha conventions, color/range/transfer intent, shaped glyphs, masks, protected source regions, focus geometry and pointer timing across CPU/GPU boundaries; never remove an unsupported effect.
- [ ] `CC-138-sub-1.04` Retain an equivalent CPU implementation for each admitted operation and select it on unsupported features or GPU failure. A device loss invalidates affected resources and replays safe work under the existing recovery policy.
- [ ] `CC-138-sub-1.05` Reuse bounded textures/buffers and cached compiled pipelines by device, format and effect version. Keep GPU waits, uploads and readbacks off the UI thread and under shared admission/cancellation control.
- [ ] `CC-138-sub-1.06` Qualify end-to-end scene output and timing including all copies on Windows/Linux AMD and NVIDIA and Apple Metal; keep shared audio mix independent and prefer CPU when acceleration loses after full costs.

## API and integration direction

- Repository Cargo.lock currently pins wgpu0.19.4 and iced_wgpu0.13.5. Latest wgpu docs were researched but cannot be copied as if they describe the pinned API; verify adapter.features(), limits(), get_info() and get_texture_format_features() against that version.
- Use graphics APIs for graphics; HIP/cuBLAS/MLX support alone does not qualify a compositor. Optional Metal is independent of the MLX runtime.
- Explicitly permit the smallest renderer adapter/kernel/supporting contract additions necessary to execute existing scene operations; this is not a new effect or architecture redesign.

## Scope boundaries

- No new effect family, color standard, privacy feature, UI redesign or CUDA/HIP requirement for generic graphics.
- No universal zero-copy or real-time claim from an isolated draw/kernel probe.
- No new tests or test cases.

## Verification and evidence

Use existing CC-39/42/138 matched-scene fixtures/checks and native manual runs with text, alpha, protected fields and animated pointer. Repeat CPU and selected hardware and disable one supported GPU effect to observe equivalent CPU fallback. Existing cargo check --locked -p creator-compute -p creator-media plus existing desktop gpu-ui feature build are relevant checks; add no tests.

Identical project revision/time/profile, source digest, adapter/backend/driver, rendered artifacts, alpha/color/geometry comparisons, transfer-inclusive raw timing/memory measurements and failure recovery. UI GPU availability is recorded separately.

Never write new tests or add test cases. Use only directly relevant existing checks and native manual runs. Installer development remains deferred. Do not claim performance, native qualification, implementation completion or human UAT from this planning record.

## Official API references

These references describe candidate capabilities, not application support. Pin compatible versions when implementing; a rolling `latest` URL is not a dependency lock.

- [wgpu 0.19.4 Adapter API](https://docs.rs/wgpu/0.19.4/wgpu/struct.Adapter.html) — consulted 2026-12-13. Adapter identity, features, limits and texture-format capabilities; repository locks wgpu0.19.4, not the latest API version.
- [FFmpeg hardware frame API](https://ffmpeg.org/doxygen/trunk/hwcontext_8h.html) — consulted 2026-12-13. AVHWDeviceContext/AVHWFramesContext, transfer format negotiation, reference ownership and hardware/software frame copies; use APIs present in pinned build.
