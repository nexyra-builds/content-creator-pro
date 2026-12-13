# CC-135-sub-1 | Extend device inventory and Performance overrides to operation-specific NVIDIA, AMD and Apple routes

Authorized additive scope: hardware-acceleration parity, 2026-12-13.
Initial status: **Remaining**. Current status comes from `prod/planning/progress.tsv`; this specification is not implementation evidence.

Insert immediately after **CC-135**, ordinal **1**, before the next original ticket.
The insertion anchor is an ordering reference, not a native Jira parent key.

## Purpose and intended outcome

Extend the existing hardware-aware configuration to identify actual adapters and independently configure video, graphics, scene, speech and eligible offline audio operations. This is the common contract required before the new vendor adapters.

A user can start on CPU, retain CPU/RAM choices and override eligible operations in Settings > Performance while seeing the actual route and reason for fallback.

## Prerequisites and downstream work

Prerequisites: [CC-49](CC-49.md), [CC-55](CC-55.md), [CC-131](CC-131.md), [CC-132](CC-132.md), [CC-133](CC-133.md), [CC-134](CC-134.md), [CC-135](CC-135.md).

Blocks: [CC-135-sub-2](CC-135-sub-2.md), [CC-136-sub-1](CC-136-sub-1.md), [CC-137-sub-1](CC-137-sub-1.md), [CC-138-sub-1](CC-138-sub-1.md), [CC-139-sub-1](CC-139-sub-1.md), [CC-139-sub-2](CC-139-sub-2.md), [CC-140-sub-1](CC-140-sub-1.md), [CC-142-sub-1](CC-142-sub-1.md), [CC-145-sub-1](CC-145-sub-1.md), [CC-145-sub-2](CC-145-sub-2.md), [CC-214-sub-1](CC-214-sub-1.md), [CC-214-sub-2](CC-214-sub-2.md), [CC-268](CC-268.md), [CC-268-sub-1](CC-268-sub-1.md).

The expanded graph includes the additive gate edges in `trace/subtask-dependencies.json`. Original ticket specifications remain unchanged.

## Existing function mappings

Read the complete original owner tickets and these functions' comments together with this subticket. The first mapping is the primary implementation owner. Supporting changes are authorized only for the integration described here.

| Existing source | Function |
| --- | --- |
| `prod/crates/creator-compute/src/cc_132.rs` | `probe_stage_profile` |
| `prod/crates/creator-compute/src/cc_133.rs` | `choose_stage_routes` |
| `prod/crates/creator-resources/src/lib.rs` | `Hardware::detect` |
| `prod/crates/creator-resources/src/preferences.rs` | `Settings::load_with_setup` |
| `prod/crates/creator-resources/src/preferences.rs` | `Settings::save` |
| `prod/apps/creator-desktop/src/performance.rs` | `Snapshot::read` |
| `prod/apps/creator-desktop/src/performance.rs` | `State::configure` |
| `prod/apps/creator-desktop/src/ui/performance_page.rs` | `performance_page` |

At implementation, add this subticket's numbered checklist to its primary mapped function documentation without removing any original requirements. New adapter bindings/helpers are permitted only where explicitly authorized below. Do not add pending runtime stubs to represent planning work.

## Implementation checklist

- [ ] `CC-135-sub-1.01` Discover actual adapter identity, runtime and driver on the existing background startup/configuration path; support Windows/Linux NVIDIA or AMD and native Apple silicon M1 onward without inferring backend from OS or vendor alone.
- [ ] `CC-135-sub-1.02` Extend Backend, Capability and saved settings compatibly with explicit AMD media/compute identities and operation profiles: video codec/format/size/rate, speech verified model digest/precision/audio format, and graphics or audio operation/version/input properties.
- [ ] `CC-135-sub-1.03` Qualify draw, decode, compose, scene analysis, speech, eligible audio processing and encode independently; a codec engine must not require CUDA/ROCm compute eligibility and a failed operation must not disable unrelated qualified routes.
- [ ] `CC-135-sub-1.04` Add persisted per-stage device/backend preferences and preferred-versus-actual diagnostics in the existing Performance page; migrate existing settings without resetting CPU/RAM percentages, mode or saved choices.
- [ ] `CC-135-sub-1.05` Retain fresh-profile 80% CPU/80% RAM and Prefer device defaults. CPU only skips optional processing runtime loads; Auto requires a complete-operation benefit; Prefer device still requires correctness, resources and an exact qualified profile.
- [ ] `CC-135-sub-1.06` Represent untested, unavailable, busy and failed separately; preserve a stale saved preference for user visibility when hardware disappears, select a safe actual route and explain why.
- [ ] `CC-135-sub-1.07` Bound optional discovery/probe work, publish usable CPU state independently and reject stale asynchronous results after settings or device changes; never load GPU runtimes on the UI or real-time audio thread.

## API and integration direction

- wgpu latest documentation currently describes a newer major version; use the repository-pinned 0.19.4 API unless a scoped dependency change is required and documented by this ticket. Graphics adapter properties are only candidates.
- Explicitly authorized supporting edits: domain.rs operation/profile contracts, preferences serialization, background configuration and Performance controls. Keep saved data compatible and existing callers connected.

## Scope boundaries

- Do not implement codec/speech/effect algorithms in this foundation ticket; later subtickets own their adapters.
- No installer work, implicit runtime downloads, unrelated UI redesign or new tests.

## Verification and evidence

Use directly relevant existing checks and native manual runs only; never write new tests or add test cases. Record unavailable hardware as unqualified, not passed. A successful build alone does not establish the requested operation.

Retain exact revision, existing command, input/profile digest, OS/architecture, device/driver/runtime, preferred and actual backend, output verification and raw timings where measured. Human UAT requires recorded human acceptance; this planning record supplies none.

Never write new tests or add test cases. Use only directly relevant existing checks and native manual runs. Installer development remains deferred. Do not claim performance, native qualification, implementation completion or human UAT from this planning record.

## Official API references

These references describe candidate capabilities, not application support. Pin compatible versions when implementing; a rolling `latest` URL is not a dependency lock.

- [wgpu 0.19.4 Adapter API](https://docs.rs/wgpu/0.19.4/wgpu/struct.Adapter.html) — consulted 2026-12-13. Repository Cargo.lock pins wgpu 0.19.4: get_info, features, limits and get_texture_format_features expose candidate properties, not operation qualification.
- [NVIDIA CUDA device management](https://docs.nvidia.com/cuda/cuda-runtime-api/cuda_runtime_api/group__CUDART__DEVICE.html) — consulted 2026-12-13. cudaGetDeviceCount/cudaGetDeviceProperties identify compute devices; codec enumeration is separate.
- [AMD ROCm compatibility matrix](https://rocm.docs.amd.com/en/latest/compatibility/compatibility-matrix.html) — consulted 2026-12-13. Match the selected supported GPU/APU, native OS, driver and runtime tuple; support is not implied by an AMD CPU.
- [Apple capability-based graphics configuration](https://developer.apple.com/documentation/Metal/improving-your-games-graphics-performance-and-settings) — consulted 2026-12-13. Use MTLDevice.supportsFamily and operation features rather than a fixed M-series chip allowlist.
