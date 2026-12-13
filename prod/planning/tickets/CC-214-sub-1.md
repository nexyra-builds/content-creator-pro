# CC-214-sub-1 | Integrate qualified NVIDIA AMD and Apple encoders into production MP4 delivery

Authorized additive scope: hardware-acceleration parity, 2026-12-13.
Initial status: **Remaining**. Current status comes from `prod/planning/progress.tsv`; this specification is not implementation evidence.

Insert immediately after **CC-214**, ordinal **1**, before the next original ticket.
The insertion anchor is an ordering reference, not a native Jira parent key.

## Purpose and intended outcome

Add a separate hardware export route around the completed CPU-first delivery baseline, connecting qualified encoders to the shared immutable render/audio plan and existing delivery controls.

A user can export the same selected H.264/AAC project through a qualified GPU media encoder or the CPU baseline without losing edits, timing, selected quality or explicit backend reporting.

## Prerequisites and downstream work

Prerequisites: [CC-39](CC-39.md), [CC-41](CC-41.md), [CC-42](CC-42.md), [CC-133](CC-133.md), [CC-134](CC-134.md), [CC-135](CC-135.md), [CC-135-sub-1](CC-135-sub-1.md), [CC-135-sub-2](CC-135-sub-2.md), [CC-137](CC-137.md), [CC-137-sub-1](CC-137-sub-1.md), [CC-138-sub-1](CC-138-sub-1.md), [CC-140](CC-140.md), [CC-140-sub-1](CC-140-sub-1.md), [CC-213](CC-213.md), [CC-214](CC-214.md).

Blocks: [CC-214-sub-2](CC-214-sub-2.md), [CC-221](CC-221.md), [CC-236](CC-236.md), [CC-268](CC-268.md), [CC-268-sub-1](CC-268-sub-1.md), [CC-276](CC-276.md).

The expanded graph includes the additive gate edges in `trace/subtask-dependencies.json`. Original ticket specifications remain unchanged.

## Existing function mappings

Read the complete original owner tickets and these functions' comments together with this subticket. The first mapping is the primary implementation owner. Supporting changes are authorized only for the integration described here.

| Existing source | Function |
| --- | --- |
| `prod/crates/creator-compute/src/cc_133.rs` | `choose_stage_routes` |
| `prod/crates/creator-delivery/src/cc_213.rs` | `estimate_delivery_variants` |
| `prod/crates/creator-media/src/cc_038.rs` | `request_render_buffers` |

At implementation, add this subticket's numbered checklist to its primary mapped function documentation without removing any original requirements. New adapter bindings/helpers are permitted only where explicitly authorized below. Do not add pending runtime stubs to represent planning work.

## Implementation checklist

- [ ] `CC-214-sub-1.01` Keep encode_cpu_mp4 a CPU-only, independently working baseline; explicitly add a separate hardware encoder adapter/dispatch extension in creator-delivery and connect it through existing render/delivery consumers.
- [ ] `CC-214-sub-1.02` Resolve requested output profile against qualified NVENC, AMD AMF/VAAPI or VideoToolbox encode capabilities independently of decode, compositor and scene/speech choices; honor CPU-only and Performance overrides.
- [ ] `CC-214-sub-1.03` Use original media and the same frozen scene/audio/caption interpretation as CPU. Preserve exact chosen dimensions/rational rate, VFR mapping, frame conversion, color/precision and selected quality policy.
- [ ] `CC-214-sub-1.04` Accept compatible device surfaces only when the full pipeline qualifies; support CPU-rendered input to a hardware encoder and safe transfers without pretending all stages run on GPU.
- [ ] `CC-214-sub-1.05` Encode/mux the same audio intent and preserve timestamps, synchronization, duration and complete required frame delivery. Produce a unique staged artifact and cancellation state for the downstream CC-221 validation/publication contract; never overwrite the last successful destination in the encoder.
- [ ] `CC-214-sub-1.06` On busy encoder, unsupported profile or device loss use the documented recoverable CPU route once, preserving requested result, or explain a specific nonrecoverable incompatibility. Show requested versus actual backend in estimates and job progress.

## API and integration direction

- The new ticket explicitly authorizes a separate encode_accelerated_mp4-style helper/adapter and narrowly scoped export dispatch wiring; its exact function name must be recorded in entrypoints.tsv when implementation creates it. Do not turn encode_cpu_mp4 into a hardware selector.
- NVENC and AMD hardware encoders are video-only routes; AAC and shared audio processing remain the separately qualified audio path.
- Query VideoToolbox actual hardware-session property; a successful API call or software-assisted session is not hardware evidence.
- AMF/VAAPI options and encoder presets differ from libx264. Preserve the product's requested quality semantics; do not copy an unsupported option or use a lower profile silently.
- CC-221 owns independent final validation, atomic destination replacement and publication UI. This task supplies the staged hardware artifact and failure metadata for that existing contract; CC-221 explicitly depends on this addition in the expanded graph.

## Scope boundaries

- Only existing H.264/AAC MP4 profiles; no new delivery formats, upload integration or codec licensing work.
- No installer, packaging or new tests/test cases.
- Completion of this task does not fabricate CC-215 or platform UAT acceptance.

## Verification and evidence

Reuse existing HD/UHD timing fixtures and independent timing_lab.py/ffprobe checks against staged app outputs; use only directly relevant existing checks, without writing new cases. Compare CPU/NVENC/AMD/VideoToolbox staged exports and device failure for the same project/profile. Final destination publication is verified under downstream CC-221. Existing creator-delivery/media/compute build checks are relevant; native availability remains required.

Frozen project/source/fixture digests, binary/runtime/driver/encoder identity, exact invocation, requested/actual profile, decoded frame/timestamp/audio checks, target-player observation, cancellation/retry trace, raw throughput/memory and output digest.

Never write new tests or add test cases. Use only directly relevant existing checks and native manual runs. Installer development remains deferred. Do not claim performance, native qualification, implementation completion or human UAT from this planning record.

## Official API references

These references describe candidate capabilities, not application support. Pin compatible versions when implementing; a rolling `latest` URL is not a dependency lock.

- [AMD AMF FFmpeg hardware acceleration guide](https://github.com/GPUOpen-LibrariesAndSDKs/AMF/wiki/FFmpeg-and-AMF-HW-Acceleration) — consulted 2026-12-13. D3D11VA/native AMF decoding, AMF encoders, device selection and hardware-surface interoperability; exact binary availability must be probed.
- [libva core API](https://intel.github.io/libva/group__api__core.html) — consulted 2026-12-13. vaQueryConfigProfiles, vaQueryConfigEntrypoints and vaGetConfigAttributes qualify each profile/entrypoint independently.
- [NVIDIA Video Codec SDK13.0 NVENC application note](https://docs.nvidia.com/video-technologies/video-codec-sdk/13.0/nvenc-application-note/index.html) — consulted 2026-12-13. NVENC is an independent media engine; codec/profile support varies by generation and must be qualified separately.
- [Apple hardware encoder session property](https://developer.apple.com/documentation/videotoolbox/kvtcompressionpropertykey_usinghardwareacceleratedvideoencoder) — consulted 2026-12-13. Query the actual VideoToolbox session rather than equating API availability with hardware use.
- [FFmpeg advanced video options](https://ffmpeg.org/ffmpeg.html#Advanced-Video-options) — consulted 2026-12-13. Hardware device selection, output surfaces and distinction between compiled accelerators and runtime availability.
