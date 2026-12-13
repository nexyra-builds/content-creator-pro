# CC-136-sub-1 | Qualify AMD decode profiles and hardware transfers independently of ROCm compute

Authorized additive scope: hardware-acceleration parity, 2026-12-13.
Initial status: **Remaining**. Current status comes from `prod/planning/progress.tsv`; this specification is not implementation evidence.

Insert immediately after **CC-136**, ordinal **1**, before the next original ticket.
The insertion anchor is an ordering reference, not a native Jira parent key.

## Purpose and intended outcome

Add AMD decoding parity to the generic stage/profile probe and capability record. Reuse the original NVDEC fixture and transfer semantics without modifying the NVIDIA-specific probe into an AMD implementation.

An AMD machine exposes only successfully qualified decode routes for its exact source profile; missing HIP/ROCm does not hide otherwise working native video decoding.

## Prerequisites and downstream work

Prerequisites: [CC-38](CC-38.md), [CC-132](CC-132.md), [CC-133](CC-133.md), [CC-135](CC-135.md), [CC-135-sub-1](CC-135-sub-1.md), [CC-135-sub-2](CC-135-sub-2.md), [CC-136](CC-136.md).

Blocks: [CC-140-sub-1](CC-140-sub-1.md), [CC-268](CC-268.md), [CC-268-sub-1](CC-268-sub-1.md).

The expanded graph includes the additive gate edges in `trace/subtask-dependencies.json`. Original ticket specifications remain unchanged.

## Existing function mappings

Read the complete original owner tickets and these functions' comments together with this subticket. The first mapping is the primary implementation owner. Supporting changes are authorized only for the integration described here.

| Existing source | Function |
| --- | --- |
| `prod/crates/creator-compute/src/cc_132.rs` | `probe_stage_profile` |
| `prod/crates/creator-compute/src/cc_133.rs` | `choose_stage_routes` |

At implementation, add this subticket's numbered checklist to its primary mapped function documentation without removing any original requirements. New adapter bindings/helpers are permitted only where explicitly authorized below. Do not add pending runtime stubs to represent planning work.

## Implementation checklist

- [ ] `CC-136-sub-1.01` Add AMD media candidates to the shared device/profile inventory using the actual selected adapter and driver. Qualify Windows D3D11VA/AMF and Linux VA-API/AMF independently of HIP, rocBLAS and speech backends.
- [ ] `CC-136-sub-1.02` Discover the exact deployed FFmpeg executable, digest, version, build configuration, supported hardware-device types and decoder paths; run a bounded actual decode before recording Supported. A name in -hwaccels is insufficient.
- [ ] `CC-136-sub-1.03` Decode the existing HD fixture and supported UHD/source profiles through actual hardware surfaces. Negotiate NV12 only for compatible 8-bit 4:2:0; preserve other supported depth/chroma formats or use CPU without truncation.
- [ ] `CC-136-sub-1.04` Preserve display order, original PTS, dimensions, color metadata and owner lifetime across download; bound the hardware-frame pool by the shared resource budget and release it on cancellation.
- [ ] `CC-136-sub-1.05` Where a matching supported runtime exists, admit optional rocDecode as a separate decode candidate using a pinned release tuple and genuine hardware session. Missing rocDecode leaves native media paths and CPU usable.
- [ ] `CC-136-sub-1.06` Record source/profile/device-specific results and end-to-end cost including transfer. On unsupported profile, missing driver or failed session use the existing bounded CPU fallback, without disabling independent encode or compute routes.

## API and integration direction

- Windows: ID3D11VideoDevice::GetVideoDecoderProfile and CheckVideoDecoderFormat; FFmpeg -hwaccel d3d11va and actual matching surface formats. Linux: vaQueryConfigProfiles/vaQueryConfigEntrypoints/vaGetConfigAttributes and actual VA-API device.
- Current AMF guide documents newer -hwaccel amf/-hwaccel_output_format amf paths on supported Windows/Linux. Do not assume these flags exist in the repository's deployed FFmpeg or add a dependency on them merely because the latest guide contains them.
- rocDecode uses rocDecGetDecoderCaps/rocDecCreateDecoder/rocDecDecodeFrame and is decoder-only. Observed SDK10.2 release notes describe rocDecode1.12 initial Windows vaon12 requiring HIP/TheRock; older component landing pages still advertise Linux-only. Pin one coherent supported version/OS/GPU/driver tuple and record unsupported otherwise.
- Explicitly permit an AMD probe adapter/supporting records within creator-compute and contracts only as needed by this ticket; preserve probe_nvdec_transfer and the CPU path.

## Scope boundaries

- No installer or driver installation work.
- No claim that AMD compute support implies codec support, or that an API probe completes playback integration.
- No new codec product promises; qualify existing source profiles only.
- No new tests or test cases.

## Verification and evidence

Use existing CC-136 HD/UHD media and FFmpeg/ffprobe commands on Windows AMD and Linux/Ubuntu AMD; compare forced CPU and each actually available AMD candidate, including missing driver and unsupported-profile manual runs. Existing cargo check for creator-compute and creator-media is a build check only. Never add tests or cases.

Retain revision, exact executable/runtime/driver/device identifiers, commands, fixture digest, requested/actual backend, frame counts/PTS/color/format, cold/warm sample details, raw timings including copies and fallback result. Untested devices remain unqualified.

Never write new tests or add test cases. Use only directly relevant existing checks and native manual runs. Installer development remains deferred. Do not claim performance, native qualification, implementation completion or human UAT from this planning record.

## Official API references

These references describe candidate capabilities, not application support. Pin compatible versions when implementing; a rolling `latest` URL is not a dependency lock.

- [AMD AMF FFmpeg hardware acceleration guide](https://github.com/GPUOpen-LibrariesAndSDKs/AMF/wiki/FFmpeg-and-AMF-HW-Acceleration) — consulted 2026-12-13. D3D11VA/native AMF decoding, AMF encoders, device selection and hardware-surface interoperability; exact binary availability must be probed.
- [FFmpeg advanced video options](https://ffmpeg.org/ffmpeg.html#Advanced-Video-options) — consulted 2026-12-13. Hardware device selection, output surfaces and distinction between compiled accelerators and runtime availability.
- [libva core API](https://intel.github.io/libva/group__api__core.html) — consulted 2026-12-13. vaQueryConfigProfiles, vaQueryConfigEntrypoints and vaGetConfigAttributes qualify each profile/entrypoint independently.
- [Microsoft D3D11 decoder format qualification](https://learn.microsoft.com/en-us/windows/win32/api/d3d11/nf-d3d11-id3d11videodevice-checkvideodecoderformat) — consulted 2026-12-13. CheckVideoDecoderFormat checks a given decoder profile and DXGI format; enumerate profiles before actual session probe.
- [ROCm Core SDK release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html) — consulted 2026-12-13. Observed SDK10.2/rocDecode1.12 notes add initial Windows vaon12 decoding; pin coherent component/runtime/driver tuple.
- [rocDecode hardware decoder API](https://rocm.docs.amd.com/projects/rocDecode/en/latest/reference/rocDecode-hw-decoder.html) — consulted 2026-12-13. Optional AMD decode capability/session API, distinct from encoder and graphics support.
