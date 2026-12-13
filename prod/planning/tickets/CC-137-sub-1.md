# CC-137-sub-1 | Qualify AMD H.264 encoder sessions and CPU-input interoperability

Authorized additive scope: hardware-acceleration parity, 2026-12-13.
Initial status: **Remaining**. Current status comes from `prod/planning/progress.tsv`; this specification is not implementation evidence.

Insert immediately after **CC-137**, ordinal **1**, before the next original ticket.
The insertion anchor is an ordering reference, not a native Jira parent key.

## Purpose and intended outcome

Extend the generic encoder-profile qualification path with AMD candidates, using the same requested H.264 output semantics as the original NVIDIA encoder qualification.

AMD H.264 encoding is selected only for a proven encoder session/profile and remains independently usable when decode or ROCm compute is unavailable.

## Prerequisites and downstream work

Prerequisites: [CC-132](CC-132.md), [CC-133](CC-133.md), [CC-135](CC-135.md), [CC-135-sub-1](CC-135-sub-1.md), [CC-135-sub-2](CC-135-sub-2.md), [CC-137](CC-137.md).

Blocks: [CC-214-sub-1](CC-214-sub-1.md), [CC-268](CC-268.md), [CC-268-sub-1](CC-268-sub-1.md).

The expanded graph includes the additive gate edges in `trace/subtask-dependencies.json`. Original ticket specifications remain unchanged.

## Existing function mappings

Read the complete original owner tickets and these functions' comments together with this subticket. The first mapping is the primary implementation owner. Supporting changes are authorized only for the integration described here.

| Existing source | Function |
| --- | --- |
| `prod/crates/creator-compute/src/cc_132.rs` | `probe_stage_profile` |
| `prod/crates/creator-compute/src/cc_133.rs` | `choose_stage_routes` |
| `prod/crates/creator-compute/src/cc_135.rs` | `resume_failed_stage` |

At implementation, add this subticket's numbered checklist to its primary mapped function documentation without removing any original requirements. New adapter bindings/helpers are permitted only where explicitly authorized below. Do not add pending runtime stubs to represent planning work.

## Implementation checklist

- [ ] `CC-137-sub-1.01` Discover h264_amf on supported Windows/Linux builds and h264_vaapi where qualified on Linux, tied to the selected adapter and exact runtime. Do not infer availability from GPU vendor, installed ROCm or a listed encoder name.
- [ ] `CC-137-sub-1.02` Run the existing 120-frame 1080p60 generator and separate UHD reference through a real session; verify dimensions, rate, frame count, timestamps and declared profile with independent decoding.
- [ ] `CC-137-sub-1.03` Qualify software-decode/CPU-frame input to the encoder separately from device-surface input; make encode-only hardware useful without requiring AMD decoding or shared graphics support.
- [ ] `CC-137-sub-1.04` Map requested quality/rate-control/pixel-format intent to supported backend options; reject incompatible combinations or choose equivalent CPU encoding without silently changing output size, precision, timing or quality policy.
- [ ] `CC-137-sub-1.05` Capture encoder busy, unavailable profile and device-loss failures through the shared recovery policy. Preserve complete frame/audio timing in the CPU retry and avoid retry loops or duplicate publication.
- [ ] `CC-137-sub-1.06` Record encoder/session evidence and complete throughput/memory cost independently from CUDA/HIP/MLX scene scoring or UI rendering, exposing actual backend and fallback reason to the existing capability consumer.

## API and integration direction

- FFmpeg h264_amf and h264_vaapi are separately discovered candidates, not mandatory interchangeable aliases. Native AMF frame/device initialization varies by OS and binary version.
- The current AMF guide's multi-device D3D11-to-AMF initialization example is Windows-specific; it explicitly does not establish macOS support or generic Vulkan AMF initialization on Linux.
- Explicitly authorize only AMD encoder probe/supporting records here. Actual edited-project export routing is CC-214-sub-1; the existing NVIDIA-specific probe_nvenc_profile retains its scope.

## Scope boundaries

- No new HEVC/AV1 delivery requirement, encoder preset library, installer or driver work.
- A successful synthetic encoder probe does not complete edited-sequence export.
- No new tests or cases.

## Verification and evidence

Reuse original CC-137 HD/UHD generator/timing checker and existing native commands. Manually exercise CPU input, hardware input where available, encoder busy/device loss and unavailable profile on Windows/Linux AMD. Existing creator-compute cargo check validates compilation only; no tests added.

Exact source/build/runtime/GPU/driver and FFmpeg digest; requested/actual encoder/profile; decoded output checks; fixture digest; raw timing/memory samples; failure and recovery observations.

Never write new tests or add test cases. Use only directly relevant existing checks and native manual runs. Installer development remains deferred. Do not claim performance, native qualification, implementation completion or human UAT from this planning record.

## Official API references

These references describe candidate capabilities, not application support. Pin compatible versions when implementing; a rolling `latest` URL is not a dependency lock.

- [AMD AMF FFmpeg hardware acceleration guide](https://github.com/GPUOpen-LibrariesAndSDKs/AMF/wiki/FFmpeg-and-AMF-HW-Acceleration) — consulted 2026-12-13. D3D11VA/native AMF decoding, AMF encoders, device selection and hardware-surface interoperability; exact binary availability must be probed.
- [libva core API](https://intel.github.io/libva/group__api__core.html) — consulted 2026-12-13. vaQueryConfigProfiles, vaQueryConfigEntrypoints and vaGetConfigAttributes qualify each profile/entrypoint independently.
- [FFmpeg advanced video options](https://ffmpeg.org/ffmpeg.html#Advanced-Video-options) — consulted 2026-12-13. Hardware device selection, output surfaces and distinction between compiled accelerators and runtime availability.
- [NVIDIA Video Codec SDK13.0 NVENC application note](https://docs.nvidia.com/video-technologies/video-codec-sdk/13.0/nvenc-application-note/index.html) — consulted 2026-12-13. NVENC is an independent media engine; codec/profile support varies by generation and must be qualified separately.
