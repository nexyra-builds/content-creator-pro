# CC-145-sub-1 | Qualify independent Apple speech routes from M1 through current Apple silicon

Authorized additive scope: hardware-acceleration parity, 2026-12-13.
Initial status: **Remaining**. Current status comes from `prod/planning/progress.tsv`; this specification is not implementation evidence.

Insert immediately after **CC-145**, ordinal **1**, before the next original ticket.
The insertion anchor is an ordering reference, not a native Jira parent key.

## Purpose and intended outcome

Integrate the completed CPU, Metal and optional MLX speech paths with runtime capability and model compatibility checks across native Apple silicon.

M1 and newer Macs select a compatible local speech route without making MLX availability a prerequisite for CPU, Metal or media operations.

## Prerequisites and downstream work

Prerequisites: [CC-106](CC-106.md), [CC-107](CC-107.md), [CC-108](CC-108.md), [CC-132](CC-132.md), [CC-133](CC-133.md), [CC-134](CC-134.md), [CC-135](CC-135.md), [CC-135-sub-1](CC-135-sub-1.md), [CC-135-sub-2](CC-135-sub-2.md), [CC-141](CC-141.md), [CC-143](CC-143.md), [CC-145](CC-145.md).

Blocks: [CC-145-sub-2](CC-145-sub-2.md), [CC-250](CC-250.md), [CC-268](CC-268.md), [CC-268-sub-1](CC-268-sub-1.md).

The expanded graph includes the additive gate edges in `trace/subtask-dependencies.json`. Original ticket specifications remain unchanged.

## Existing function mappings

Read the complete original owner tickets and these functions' comments together with this subticket. The first mapping is the primary implementation owner. Supporting changes are authorized only for the integration described here.

| Existing source | Function |
| --- | --- |
| `prod/crates/creator-compute/src/cc_141.rs` | `transcribe_metal_speech` |
| `prod/crates/creator-compute/src/cc_143.rs` | `activate_mlx_worker` |
| `prod/crates/creator-compute/src/cc_145.rs` | `transcribe_mlx_speech` |
| `prod/crates/creator-compute/src/cc_132.rs` | `probe_stage_profile` |
| `prod/crates/creator-compute/src/cc_133.rs` | `choose_stage_routes` |
| `prod/crates/creator-speech/src/cc_106.rs` | `manage_speech_pack` |
| `prod/crates/creator-speech/src/cc_108.rs` | `stitch_recognition_chunks` |
| `prod/crates/creator-resources/src/macos.rs` | `detect` |

At implementation, add this subticket's numbered checklist to its primary mapped function documentation without removing any original requirements. New adapter bindings/helpers are permitted only where explicitly authorized below. Do not add pending runtime stubs to represent planning work.

## Implementation checklist

- [ ] `CC-145-sub-1.01` Replace chip-name or OS-only eligibility assumptions with native arm64, actual device features, compatible deployment target and verified optional-runtime checks. Preserve base CPU operation on unsupported environments.
- [ ] `CC-145-sub-1.02` Keep CPU whisper.cpp, Metal whisper.cpp and MLX speech as separate capabilities and Performance preferences. Missing, incompatible or corrupted MLX must leave CPU and qualified Metal speech usable and must not disable independently qualified media engines.
- [ ] `CC-145-sub-1.03` Extend verified model manifests to represent each supported runtime's local format/precision and compatible fallback pack explicitly. Never pass a missing local path or remote repository identifier into an upstream resolver that may download.
- [ ] `CC-145-sub-1.04` Connect all Apple routes to the same revisioned narration and CC-108 alignment boundary, retaining original sample offsets, source language, uncertainty and verified segment identities.
- [ ] `CC-145-sub-1.05` Account CPU, Metal and MLX against one shared host-memory allowance plus applicable device working-set guidance. Avoid concurrent model pools exceeding the reservation; measure initialization separately from retained-model jobs.
- [ ] `CC-145-sub-1.06` Preserve the CC-143 narrow, verified optional helper boundary. Resolve the difference between the app's pinned MLX-C runtime and upstream Python MLX Whisper explicitly inside that worker; a working array-scoring binding alone must not advertise speech.
- [ ] `CC-145-sub-1.07` Qualify native M1 and available newer Apple silicon/OS combinations through the same profiles. Record actual capabilities and fallback causes instead of promising later-chip features or speed on every M1.

## API and integration direction

- Current upstream MLX minimum OS is a research snapshot, not permission to silently raise the whole application's deployment target. Disable only the incompatible optional route.
- MLX Whisper converted weights and whisper.cpp GGML packs are different formats; fallback requires an explicitly verified compatible local pack, or a clear model-selection state.
- Limit supporting edits to runtime/model compatibility, worker protocol, resource accounting and Performance wiring required for these existing speech entrypoints; preserve CC-143 ownership/signature rules.

## Scope boundaries

- Do not duplicate original Metal/MLX speech implementation tickets or claim their completion from this integration record.
- No installer work, mandatory Python/MLX linkage in the editor, remote model resolution, or CPU/Metal removal.
- Never author tests or add test cases.

## Verification and evidence

Use existing relevant checks plus native M1 and available newer-Mac offline runs. Reuse CC-141/143/145 specified missing-runtime, absent-model, cancellation and helper-failure scenarios. Verify CPU/Metal independence with MLX absent and accurate route feedback. Record untested OS/chip/runtime combinations.

Retain native architecture/OS/device identity, pinned MLX/MLX-C/helper/model formats and digests, library-load observation, forced backend, matched labeled audio, aligned output review, shared-memory reservations, cold/warm raw measurements and local fallback result. Human UAT and measured throughput remain unclaimed until recorded.

Never write new tests or add test cases. Use only directly relevant existing checks and native manual runs. Installer development remains deferred. Do not claim performance, native qualification, implementation completion or human UAT from this planning record.

## Official API references

These references describe candidate capabilities, not application support. Pin compatible versions when implementing; a rolling `latest` URL is not a dependency lock.

- [MLX current installation requirements](https://ml-explore.github.io/mlx/build/html/install.html) — consulted 2026-12-13. MLX 0.32.5 documentation requires Apple silicon/native runtime and macOS 14 or later; independently qualify the app's pinned runtime.
- [MLX C API version](https://ml-explore.github.io/mlx-c/build/html/index.html) — consulted 2026-12-13. MLX-C 0.4.1 is an array C binding and language bridge, not a prebuilt Whisper application API.
- [MLX-C Metal availability](https://ml-explore.github.io/mlx-c/build/html/metal.html) — consulted 2026-12-13. mlx_metal_is_available and mlx_metal_device_info expose availability and device details for the pinned C API.
- [MLX Whisper model resolution](https://github.com/ml-explore/mlx-examples/blob/main/whisper/mlx_whisper/load_models.py) — consulted 2026-12-13. load_model calls snapshot_download when the supplied path does not exist; verify a local manifest/path before invocation and prohibit implicit remote resolution.
- [MLX Whisper transcription boundary](https://github.com/ml-explore/mlx-examples/blob/main/whisper/mlx_whisper/transcribe.py) — consulted 2026-12-13. transcribe accepts local model path, waveform and word_timestamps; its Python entrypoint is distinct from the pinned MLX-C ABI.
- [Metal working-set guidance](https://developer.apple.com/documentation/metal/mtldevice/recommendedmaxworkingsetsize.md) — consulted 2026-12-13. recommendedMaxWorkingSetSize is approximate performance guidance, not a separate RAM pool or a guaranteed allocatable budget.
- [Metal feature-family query](https://developer.apple.com/documentation/metal/mtldevice/supportsfamily(_:).md) — consulted 2026-12-13. supportsFamily reports the GPU family's supported features; real workload evidence remains required.
