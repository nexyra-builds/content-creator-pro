# CC-268-sub-1 | Extend the accelerator qualification gate to AMD and Apple M1 onward parity

Authorized additive scope: hardware-acceleration parity, 2026-12-13.
Initial status: **Remaining**. Current status comes from `prod/planning/progress.tsv`; this specification is not implementation evidence.

Insert immediately after **CC-268**, ordinal **1**, before the next original ticket.
The insertion anchor is an ordering reference, not a native Jira parent key.

## Purpose and intended outcome

Extend the existing per-stage hardware qualification review to the additive AMD and cross-vendor integration tasks, retaining the original release and CPU requirements.

The project reports precisely which native devices and operations were verified and refuses to treat missing AMD, Apple-generation or fallback evidence as complete parity.

## Prerequisites and downstream work

Prerequisites: [CC-135-sub-1](CC-135-sub-1.md), [CC-135-sub-2](CC-135-sub-2.md), [CC-136-sub-1](CC-136-sub-1.md), [CC-137-sub-1](CC-137-sub-1.md), [CC-138-sub-1](CC-138-sub-1.md), [CC-139-sub-1](CC-139-sub-1.md), [CC-139-sub-2](CC-139-sub-2.md), [CC-140-sub-1](CC-140-sub-1.md), [CC-142-sub-1](CC-142-sub-1.md), [CC-145-sub-1](CC-145-sub-1.md), [CC-145-sub-2](CC-145-sub-2.md), [CC-214-sub-1](CC-214-sub-1.md), [CC-214-sub-2](CC-214-sub-2.md), [CC-268](CC-268.md).

Blocks: [CC-279](CC-279.md).

The expanded graph includes the additive gate edges in `trace/subtask-dependencies.json`. Original ticket specifications remain unchanged.

## Existing function mappings

Read the complete original owner tickets and these functions' comments together with this subticket. The first mapping is the primary implementation owner. Supporting changes are authorized only for the integration described here.

| Existing source | Function |
| --- | --- |
| `prod/crates/creator-quality/src/cc_268.rs` | `review_accelerator_matrix` |

At implementation, add this subticket's numbered checklist to its primary mapped function documentation without removing any original requirements. New adapter bindings/helpers are permitted only where explicitly authorized below. Do not add pending runtime stubs to represent planning work.

## Implementation checklist

- [ ] `CC-268-sub-1.01` Extend the existing stage/device evidence matrix to qualified Windows/Linux AMD, Windows/Linux NVIDIA and Apple silicon M1 onward, with CPU baseline results on all supported OSs and exact model/OS/runtime/driver identifiers.
- [ ] `CC-268-sub-1.02` Keep video decode, encode, graphics/composition, scene analysis, speech and any admitted heavy audio operation separate. GPU UI rendering, CUDA/HIP presence and MLX availability cannot stand in for another stage.
- [ ] `CC-268-sub-1.03` For the same candidate and project/profile, review CPU-only, Auto and explicit Performance choices, no-accelerator startup, incompatible profile/model, cancellation and backend/device failure observations using existing checks and manual qualification.
- [ ] `CC-268-sub-1.04` Require recorded actual backend, correctness and full-operation transfer/warm-up/memory costs for each claimed supported route; keep untested tuples unqualified rather than promising every M-series model or Radeon architecture behaves identically.
- [ ] `CC-268-sub-1.05` Verify that background acceleration respects resource budgets and does not alter required recording/playback/audio delivery, committed edits or selected export quality; preserve the existing one-retry recovery contract.
- [ ] `CC-268-sub-1.06` Retain the original CC-268 prerequisites and release evidence requirements. Local source builds and developer human UAT can supply implementation evidence now, while deferred package/release qualification and human sign-off remain explicitly outstanding.

## API and integration direction

- M1 onward is capability-based hardware selection, not a hardcoded marketing-name whitelist or claim of all codec features on every chip. MLX remains optional and independently version-qualified.
- ROCm compute compatibility, graphics support and dedicated codec support are independent. Record the actually verified AMD route rather than flattening all into a single Supported GPU flag.
- This additive review must be consumed by any final completion/release calculation alongside original CC-268; a parent original pass must not hide an open additive gate.

## Scope boundaries

- No installer construction or expansion of original release requirements.
- No synthetic evidence, new acceptance thresholds, new tests or test cases.
- No human UAT credit without recorded human acceptance.

## Verification and evidence

Run existing stage-specific checks and manual native qualification already required by parent tickets against the same identifiable candidate. No new tests/test cases or installer work. Reuse the original matrix's missing-evidence/failure review behavior; do not fabricate native observations.

Candidate/revision digest, source/project/profile artifacts, native OS/GPU/CPU/RAM/runtime manifests, exact commands, observed backend and failure traces, comparable raw measurements, reviewer and separately recorded human acceptance. Missing native environments remain open.

Never write new tests or add test cases. Use only directly relevant existing checks and native manual runs. Installer development remains deferred. Do not claim performance, native qualification, implementation completion or human UAT from this planning record.

## Official API references

These references describe candidate capabilities, not application support. Pin compatible versions when implementing; a rolling `latest` URL is not a dependency lock.

- [AMD AMF FFmpeg hardware acceleration guide](https://github.com/GPUOpen-LibrariesAndSDKs/AMF/wiki/FFmpeg-and-AMF-HW-Acceleration) — consulted 2026-12-13. D3D11VA/native AMF decoding, AMF encoders, device selection and hardware-surface interoperability; exact binary availability must be probed.
- [ROCm Core SDK release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html) — consulted 2026-12-13. Observed SDK10.2/rocDecode1.12 notes add initial Windows vaon12 decoding; pin coherent component/runtime/driver tuple.
- [NVIDIA Video Codec SDK13.0 NVENC application note](https://docs.nvidia.com/video-technologies/video-codec-sdk/13.0/nvenc-application-note/index.html) — consulted 2026-12-13. NVENC is an independent media engine; codec/profile support varies by generation and must be qualified separately.
- [wgpu 0.19.4 Adapter API](https://docs.rs/wgpu/0.19.4/wgpu/struct.Adapter.html) — consulted 2026-12-13. Adapter identity, features, limits and texture-format capabilities; repository locks wgpu0.19.4, not the latest API version.
- [Apple hardware encoder session property](https://developer.apple.com/documentation/videotoolbox/kvtcompressionpropertykey_usinghardwareacceleratedvideoencoder) — consulted 2026-12-13. Query the actual VideoToolbox session rather than equating API availability with hardware use.
