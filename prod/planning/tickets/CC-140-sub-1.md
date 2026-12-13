# CC-140-sub-1 | Connect qualified decode routes to playback and bounded hardware surfaces

Authorized additive scope: hardware-acceleration parity, 2026-12-13.
Initial status: **Remaining**. Current status comes from `prod/planning/progress.tsv`; this specification is not implementation evidence.

Insert immediately after **CC-140**, ordinal **1**, before the next original ticket.
The insertion anchor is an ordering reference, not a native Jira parent key.

## Purpose and intended outcome

Connect the existing render request and source-viewer decode paths to qualified per-stage media backends, then preserve compatible device surfaces across decode and composition where the installed APIs allow it.

Actual playback/render work uses the reported decode backend with safe bounded ownership, current generations and truthful copy/fallback behavior across all supported platforms.

## Prerequisites and downstream work

Prerequisites: [CC-38](CC-38.md), [CC-39](CC-39.md), [CC-40](CC-40.md), [CC-52](CC-52.md), [CC-133](CC-133.md), [CC-134](CC-134.md), [CC-135](CC-135.md), [CC-135-sub-1](CC-135-sub-1.md), [CC-135-sub-2](CC-135-sub-2.md), [CC-136](CC-136.md), [CC-136-sub-1](CC-136-sub-1.md), [CC-138](CC-138.md), [CC-138-sub-1](CC-138-sub-1.md), [CC-140](CC-140.md).

Blocks: [CC-214-sub-1](CC-214-sub-1.md), [CC-214-sub-2](CC-214-sub-2.md), [CC-236](CC-236.md), [CC-268](CC-268.md), [CC-268-sub-1](CC-268-sub-1.md).

The expanded graph includes the additive gate edges in `trace/subtask-dependencies.json`. Original ticket specifications remain unchanged.

## Existing function mappings

Read the complete original owner tickets and these functions' comments together with this subticket. The first mapping is the primary implementation owner. Supporting changes are authorized only for the integration described here.

| Existing source | Function |
| --- | --- |
| `prod/crates/creator-media/src/cc_038.rs` | `request_render_buffers` |
| `prod/crates/creator-ui/src/cc_052.rs` | `apply_viewer_navigation` |
| `prod/crates/creator-compute/src/cc_133.rs` | `choose_stage_routes` |

At implementation, add this subticket's numbered checklist to its primary mapped function documentation without removing any original requirements. New adapter bindings/helpers are permitted only where explicitly authorized below. Do not add pending runtime stubs to represent planning work.

## Implementation checklist

- [ ] `CC-140-sub-1.01` Pass the qualified source/profile/device route into both existing render-buffer requests and source-viewer playback rather than hardcoding software FFmpeg or assuming a probe controls the real consumer.
- [ ] `CC-140-sub-1.02` Retain bounded decode sessions/pools across compatible sequential requests and respect seeks, source changes, exact PTS and generation cancellation; discard obsolete preview results while preserving required export frames.
- [ ] `CC-140-sub-1.03` Pass hardware surfaces between compatible same-device decode/composition stages when format and API interoperation are verified. Otherwise negotiate explicit download/upload with the correct depth, chroma, alpha and color metadata.
- [ ] `CC-140-sub-1.04` Represent surface ownership and completion explicitly within the worker/render contract. Prevent premature reuse, use-after-free and resource leaks during cancellation, device loss, format changes and shutdown.
- [ ] `CC-140-sub-1.05` Keep software RGBA output and existing CPU rendering available for incompatible consumers; charge pool memory and copies to shared budgets and avoid blocking UI/audio delivery.
- [ ] `CC-140-sub-1.06` Report the actual active backend and transfer path per request, and use shared one-retry CPU recovery for a failed accelerator without changing timing or disabling unrelated encoders/inference.

## API and integration direction

- FFmpeg AVHWDeviceContext/AVHWFramesContext, av_hwframe_transfer_get_formats and av_hwframe_transfer_data are reference APIs if direct bindings are required; retain existing process architecture where it can express the contract.
- NVDEC cuvidMapVideoFrame may block and every mapped output requires unmap; bounded ownership must prevent decoder surface reuse until consumers finish.
- AMF/D3D11/VAAPI/VideoToolbox/Metal/wgpu surface interoperability is conditional, not a universal shared handle. MLX unified memory does not prove media surface interoperability.
- Explicitly authorize necessary worker/IPC surface ownership extensions and decoder adapter helpers tied to these mapped callers. Do not change encode_cpu_mp4 or final export behavior here.
- On M1 and later, qualify VideoToolbox hardware sessions explicitly, request compatible pixel buffers and use CVMetalTextureCacheCreateTextureFromImage only with matched plane formats. Retain CVMetalTexture ownership through GPU completion; MLX is not required for this route.

## Scope boundaries

- No new capture backend, codecs or unrelated scheduler rewrite.
- No universal zero-copy guarantee; an explicit bounded transfer is valid when required.
- No new tests or test cases.

## Verification and evidence

Run existing CC-38 render path and CC-52 playback checks/manual native workflows with same HD/UHD sources in forced CPU and available backends. Reuse existing seek/cancel/generation/failure checks, observe memory bounds and copy path. Existing creator-media/creator-ui/creator-ipc builds only; no new tests.

Actual consumer command/runtime, device identity, requested and actual route, frame/surface format and PTS, queue/pool limits, seek/cancel/fallback observations, raw full-pipeline measurements and compared revision.

Never write new tests or add test cases. Use only directly relevant existing checks and native manual runs. Installer development remains deferred. Do not claim performance, native qualification, implementation completion or human UAT from this planning record.

## Official API references

These references describe candidate capabilities, not application support. Pin compatible versions when implementing; a rolling `latest` URL is not a dependency lock.

- [FFmpeg hardware frame API](https://ffmpeg.org/doxygen/trunk/hwcontext_8h.html) — consulted 2026-12-13. AVHWDeviceContext/AVHWFramesContext, transfer format negotiation, reference ownership and hardware/software frame copies; use APIs present in pinned build.
- [FFmpeg advanced video options](https://ffmpeg.org/ffmpeg.html#Advanced-Video-options) — consulted 2026-12-13. Hardware device selection, output surfaces and distinction between compiled accelerators and runtime availability.
- [NVIDIA Video Codec SDK13.0 NVDEC guide](https://docs.nvidia.com/video-technologies/video-codec-sdk/13.0/nvdec-video-decoder-api-prog-guide/index.html) — consulted 2026-12-13. Profile-specific capability query, surface ownership, bounded decode/map pipeline and map/unmap lifetime.
- [AMD AMF FFmpeg hardware acceleration guide](https://github.com/GPUOpen-LibrariesAndSDKs/AMF/wiki/FFmpeg-and-AMF-HW-Acceleration) — consulted 2026-12-13. D3D11VA/native AMF decoding, AMF encoders, device selection and hardware-surface interoperability; exact binary availability must be probed.
- [Apple hardware decode session requirement](https://developer.apple.com/documentation/videotoolbox/kvtvideodecoderspecification_requirehardwareacceleratedvideodecoder.md) — consulted 2026-12-13. Set kVTVideoDecoderSpecification_RequireHardwareAcceleratedVideoDecoder during qualification; unavailable, incompatible or busy hardware fails session creation.
- [Apple actual hardware decoder use](https://developer.apple.com/documentation/videotoolbox/kvtdecompressionpropertykey_usinghardwareacceleratedvideodecoder.md) — consulted 2026-12-13. VTSessionCopyProperty with kVTDecompressionPropertyKey_UsingHardwareAcceleratedVideoDecoder identifies the actual decoder session.
- [Core Video to Metal texture ownership](https://developer.apple.com/documentation/corevideo/cvmetaltexturecachecreatetexturefromimage(_:_:_:_:_:_:_:_:_:).md) — consulted 2026-12-13. CVMetalTextureCacheCreateTextureFromImage binds a compatible pixel-buffer plane to a Metal texture; retain the texture wrapper until commands complete.
