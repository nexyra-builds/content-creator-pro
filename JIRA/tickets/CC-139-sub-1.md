# CC-139-sub-1 | Integrate qualified AMD HIP speech on Windows and Linux

Authorized additive scope: hardware-acceleration parity, 2026-12-13.
Initial status: **Remaining**. Current status comes from `prod/planning/progress.tsv`; this specification is not implementation evidence.

Insert immediately after **CC-139**, ordinal **1**, before the next original ticket.
The insertion anchor is an ordering reference, not a native Jira parent key.

## Purpose and intended outcome

Add AMD local transcription parity to the completed CPU speech and shared capability foundation; retain the original NVIDIA-specific CC-139 obligations.

A supported AMD device can transcribe verified local narration through an optional HIP worker, with accurate Performance routing and local recovery.

## Prerequisites and downstream work

Prerequisites: [CC-106](CC-106.md), [CC-107](CC-107.md), [CC-108](CC-108.md), [CC-132](CC-132.md), [CC-133](CC-133.md), [CC-134](CC-134.md), [CC-135](CC-135.md), [CC-135-sub-1](CC-135-sub-1.md), [CC-135-sub-2](CC-135-sub-2.md), [CC-139](CC-139.md).

Blocks: [CC-250](CC-250.md), [CC-268](CC-268.md), [CC-268-sub-1](CC-268-sub-1.md).

The expanded graph includes the additive gate edges in `trace/subtask-dependencies.json`. Original ticket specifications remain unchanged.

## Existing function mappings

Read the complete original owner tickets and these functions' comments together with this subticket. The first mapping is the primary implementation owner. Supporting changes are authorized only for the integration described here.

| Existing source | Function |
| --- | --- |
| `prod/crates/creator-compute/src/cc_132.rs` | `probe_stage_profile` |
| `prod/crates/creator-compute/src/cc_133.rs` | `choose_stage_routes` |
| `prod/crates/creator-speech/src/cc_107.rs` | `transcribe_cpu_narration` |
| `prod/crates/creator-speech/src/cc_108.rs` | `stitch_recognition_chunks` |

At implementation, add this subticket's numbered checklist to its primary mapped function documentation without removing any original requirements. New adapter bindings/helpers are permitted only where explicitly authorized below. Do not add pending runtime stubs to represent planning work.

## Implementation checklist

- [ ] `CC-139-sub-1.01` Pin compatible whisper.cpp/ggml, HIP, hipBLAS and rocBLAS revisions and native target architectures. Make AMD libraries optional worker dependencies; ordinary CPU editing and transcription must launch without them.
- [ ] `CC-139-sub-1.02` Discover and identify the actual AMD worker/device/runtime on Windows and Linux separately, validate against the corresponding vendor compatibility matrix, and return unavailable for unsupported combinations. A Windows build or WSL run does not qualify native Windows.
- [ ] `CC-139-sub-1.03` Invoke the verified local model and immutable narration job from CC-106/107. Preserve language selection, mono-16-kHz source offsets, word/source IDs and the CC-108 chunk-overlap contract; do not create a separate transcript format.
- [ ] `CC-139-sub-1.04` Produce speech-specific evidence keyed by model digest, model format/precision, audio format, actual adapter, runtime and worker digest. Keep scene-scoring, HIP speech and AMD media engine evidence independent.
- [ ] `CC-139-sub-1.05` Use admitted CPU/RAM/device-memory budgets and bounded model contexts. Retain a worker-owned context only while its model/profile and reservation remain valid; cancel promptly and release its resources.
- [ ] `CC-139-sub-1.06` Connect Auto/CPU only/Prefer device and per-stage overrides to actual HIP selection and clear fallback reasons. Require complete-job benefit including initialization, conversion, synchronization and transfers before Auto prefers HIP.
- [ ] `CC-139-sub-1.07` On eligible device failure retire the HIP capability and perform at most one compatible CPU retry without losing verified segments, duplicating words or replacing the existing transcript with partial/stale results.

## API and integration direction

- whisper_context is not safe for simultaneous calls on the same context. GPU selection must be verified for the pinned ggml backend; the public gpu_device field is documented as CUDA-oriented, so it alone is not proof of AMD adapter identity.
- Shared foundation tasks must extend the current VideoProfile-only probe to speech profiles and AMD identities before this work. Map AMD qualification to shared probe/routing functions; do not rename or repurpose probe_cuda_analysis.
- This ticket explicitly permits the necessary optional AMD speech-worker adapter, narrow FFI ownership and IPC wiring supporting these mapped functions; it does not authorize unrelated worker restructuring.
- transcribe_cpu_narration remains the CPU-only baseline and shared narration contract. Add the explicitly authorized optional GPU worker adapter beside it; never silently route the forced-CPU function through HIP or Vulkan.

## Scope boundaries

- Do not implement installers, cloud transcription, new speech models/features or GPU audio mixing.
- Do not mark base CC-139 complete from AMD evidence; NVIDIA requirements remain independent.
- Never author tests or add test cases.

## Verification and evidence

Use existing relevant creator-speech/creator-compute checks and the existing build command. Perform the original offline speech, cancellation and failure scenarios using installed labeled audio on native Windows and Linux AMD hosts; record unsupported hosts as unqualified. Verify missing HIP leaves CPU speech and independently qualified codecs usable.

Retain pinned worker/runtime/model digests, GPU/OS/driver manifest, forced route, immutable input digest, CPU comparison, aligned transcript/timing review, cold/warm complete-job raw timings and memory reservations, cancellation/recovery observation and exact commands. Human UAT is separate; no measurements exist from this planning task.

Never write new tests or add test cases. Use only directly relevant existing checks and native manual runs. Installer development remains deferred. Do not claim performance, native qualification, implementation completion or human UAT from this planning record.

## Official API references

These references describe candidate capabilities, not application support. Pin compatible versions when implementing; a rolling `latest` URL is not a dependency lock.

- [whisper.cpp optional GPU backends](https://github.com/ggml-org/whisper.cpp) — consulted 2026-12-13. GGML_HIP build option and GPU architecture targets; CUDA remains a separate upstream backend.
- [whisper.cpp HIP build requirements](https://github.com/ggml-org/whisper.cpp/blob/master/ggml/src/ggml-hip/CMakeLists.txt) — consulted 2026-12-13. Current source requires HIP at least 6.3, hipBLAS and rocBLAS, has a Windows build branch, and rejects GGML_STATIC for HIP. Pin a coherent revision rather than treating master as a release.
- [whisper.cpp C speech boundary](https://github.com/ggml-org/whisper.cpp/blob/master/include/whisper.h) — consulted 2026-12-13. whisper_init_from_file_with_params, whisper_full, abort_callback, segment/token data and explicit resource release.
- [AMD ROCm compatibility matrix](https://rocm.docs.amd.com/en/latest/compatibility/compatibility-matrix.html) — consulted 2026-12-13. Current 10.2.0 matrix; match actual GPU/APU, OS and runtime rather than assume all AMD hardware qualifies.
