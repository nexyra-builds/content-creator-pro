# Hardware-aware video, graphics and audio parity

Research and source audit: 2026-12-13. Plan only; no new accelerator is enabled
by this document. The user-authorized [14 additive JIRA tasks](../../JIRA/ACCELERATOR_SUBTASKS.md)
now specify implementation alongside the original owners. Consult the
[complete 293-ticket execution order](../../JIRA/EXECUTION_ORDER.md) before work.
CC-38–CC-45, CC-47, CC-52, CC-106–CC-108, CC-118, CC-131–CC-145 and
CC-214 retain their original requirements.

The requested product scope is Windows and Linux/Ubuntu with optional NVIDIA
and AMD acceleration, and native Apple silicon Macs from M1 through the latest
supported hardware. CPU/RAM processing remains available. The application
self-configures from actual capabilities and respects saved user overrides in
Settings → Performance. Graphics, video, audio and other existing core tasks
are candidates for acceleration when the complete operation benefits.

Parity means consistent user features, output requirements, settings and
recovery behavior. Device speed, codec profiles and memory capacity vary. A
successful scene-scoring probe cannot establish codec, graphics or audio
support. The original vendor-specific tickets remain intact. The user's latest
instruction adds 14 subtickets with shared-function mappings, official API
references and additive dependencies; original ticket IDs are not renumbered.
All additions begin Remaining. No runtime accelerator implementation or new
performance evidence accompanies the planning extension.

## What the repository actually implements

| Area | Current implementation | Work still needed |
|---|---|---|
| Scene scoring | Optional NVIDIA CUDA/cuBLAS and Apple MLX-C compute normalized-luma mean absolute difference. CPU reference, transfer-inclusive comparison and bounded CPU recovery exist. | AMD adapter, broader scene requirements and native device qualification. |
| Video decode/playback | FFmpeg produces software RGBA; desktop audio output uses CPAL. | NVDEC, AMD media routes and VideoToolbox integration/qualification. CC-136 and CC-140 entrypoints are pending. |
| Encoding/export | Software proxy generation exists. | Production CPU H.264/AAC MP4 at CC-214 is pending, as are NVENC and VideoToolbox qualification. Proxy encoding is not finished-product export. |
| Graphics | Shared scene logic and CPU rendering exist; `gpu-ui` optionally enables Iced/wgpu drawing. | GPU media composition/effects and their parity qualification; CC-138 is pending. A GPU-drawn window does not establish GPU media rendering. |
| Ordinary audio | CPU PCM decoding, streamed waveform/peak/RMS analysis, sample-timed mix processing and bounded playback buffers exist. | Finish the specified voice-cleanup workflow at CC-118 and integration gaps. |
| Speech | Analysis worker explicitly reports `speech=unavailable`. | Verified model management, CPU transcription/alignment, CUDA, AMD, Metal and optional MLX speech workers. |
| Performance settings | CPU/RAM percentages and Auto / CPU only / Prefer device; existing scene route discovery runs away from the UI thread. | Real device inventory and preferred/actual backend per stage. Current route code still infers CUDA versus MLX from the OS. |

These are source findings, not native hardware acceptance. See the current
[scene adapter details](ACCELERATORS.md), [render worker boundary](../crates/creator-media/src/cc_038.rs),
[playback](../crates/creator-ui/src/cc_052.rs), [CPU mix](../crates/creator-media/src/cc_041.rs),
[waveform analysis](../workers/creator-analysis/src/streams.rs) and
[delivery entrypoint](../crates/creator-delivery/src/cc_214.rs).

## Target operation-to-hardware mapping

Every entry below is a candidate that must pass its own operation/profile
probe. CPU remains the fallback for supported operations.

| Operation | NVIDIA, Windows/Linux | AMD, Windows/Linux | Apple silicon M1 and later |
|---|---|---|---|
| Video decode | NVDEC | Windows D3D11VA / qualified AMF; Linux VA-API / qualified AMF; rocDecode where useful and supported | VideoToolbox |
| Video encode | NVENC | Windows AMF; Linux VA-API / qualified AMF | VideoToolbox |
| Frame composition, transforms, color conversion and supported effects | Qualified wgpu graphics/compute or existing compatible vendor kernels | Qualified wgpu graphics/compute; HIP kernels only where relevant | Metal/wgpu; MLX only for suitable array computation |
| Scene analysis / batched frame reductions | CUDA/cuBLAS | HIP plus hipBLAS/rocBLAS | MLX-C or a separately qualified Metal implementation |
| Local transcription | whisper.cpp CUDA | whisper.cpp HIP/ROCm; separately qualified Vulkan candidate where appropriate | whisper.cpp Metal; optional MLX Whisper |
| Playback, mixing, audio decode/encode, ordinary DSP | Shared CPU/native audio path | Shared CPU/native audio path | Shared CPU/native audio path |
| Heavy offline audio analysis / existing cleanup stages | Optional qualified compute when a concrete workload benefits | Same operation and output contract on a qualified AMD backend | Same operation and output contract on Metal/MLX when useful |

NVIDIA's [NVENC documentation](https://docs.nvidia.com/video-technologies/video-codec-sdk/13.0/nvenc-application-note/index.html)
describes a dedicated media engine. Codec availability must remain independent
of CUDA. Likewise AMD media capability must not depend on ROCm eligibility.
AMD's [FFmpeg/AMF guide](https://github.com/GPUOpen-LibrariesAndSDKs/AMF/wiki/FFmpeg-and-AMF-HW-Acceleration)
describes platform-specific paths and newer AMF surfaces. Inspect the deployed
FFmpeg binary: current upstream options may be absent from this repository's
pinned stack. Qualify H.264/AAC delivery first; enable other documented profiles
only when implemented and verified.

[ROCm 10.2 release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html)
introduce Windows rocDecode through vaon12/HIP. Older component documentation
still describes Linux-only versions. Pin a coherent release and treat this as
an additional decode candidate; it is neither an encoder nor a prerequisite
for every useful AMD media path. Match the exact GPU/APU, OS, driver and runtime
in [AMD's matrix](https://rocm.docs.amd.com/en/latest/compatibility/compatibility-matrix.html).

[whisper.cpp](https://github.com/ggml-org/whisper.cpp) documents CUDA, HIP, Vulkan
and Metal backends; those upstream options are not yet implemented application
speech routes. Keep the same model/segment ownership and cancellation contract.
[MLX Whisper](https://github.com/ml-explore/mlx-examples/tree/main/whisper) is a
separate optional worker. Resolve verified local models only; a remote model
identifier must not cause an implicit download.

## Self-configuration and user control

1. **Inventory and probe without blocking interaction.** Detect CPU, available
   RAM, devices, drivers, media engines and optional runtimes on the existing
   background path. Start usable CPU work independently. Reuse valid evidence;
   probe additional profiles with bounded work when needed rather than running
   every codec/model benchmark at every launch.
2. **Choose independently for each stage.** Keep decode, composition, scene
   analysis, speech, audio processing and encode separate. A missing compute
   runtime must not disable a working media engine. A failed decoder must not
   disable a working encoder. Identify candidates by actual device/backend,
   including compatible integrated graphics, rather than OS or vendor name.
3. **Respect policy and overrides.** Preserve saved CPU/RAM percentages and
   current new-profile defaults of 80%/80% and Prefer device. Auto chooses a
   qualified route with a real end-to-end advantage; CPU only bypasses optional
   processing runtimes; Prefer device still requires correctness and headroom.
   Add Advanced per-stage device preferences, actual selection and a readable
   fallback reason. Migrate preferences without resetting existing values.
4. **Reserve interactive capacity first.** Account for CPU threads, RAM,
   device allocations, surfaces and queue depth. Protect recording, playback
   and audio delivery before admitting background inference, proxies or
   exports. Apple/AMD shared-memory devices use one host-memory budget.
5. **Recover without changing the project.** Retire a failed device and retry
   eligible immutable work once on CPU. Preserve requested quality, timestamps,
   committed words and prior output. Restart indivisible encodes in a fresh
   staging file. Cancellation, corrupt content and full storage do not trigger
   blind hardware retries. Defer work when no safe resource budget exists.

Capability evidence must include stage, device identity, OS/driver/runtime,
worker digest and requested profile. Video adds codec, pixel format, size and
rational rate; speech adds verified model digest, precision and audio format;
effects add operation/version and relevant image properties. Record cold
initialization, copies, synchronization and steady-state processing separately.
Invalidate evidence on binary/driver/model changes, device loss or memory failure.

## Graphics and audio offload priorities

Graphics is a first-class core workload. Evaluate the existing shared scene
plan on qualified GPU paths for scaling, transforms, compositing, alpha/masks,
color conversion and supported effects. Preserve shaped text, protected fields,
pointer timing and preview/export semantics. Keep decoded surfaces resident
through compatible effects and encoding when supported; measure transfers when
crossing devices or APIs. Choose a coherent pipeline when it outperforms several
individually fast stages separated by expensive copies.

Thumbnail/proxy generation and existing scene-analysis batches are additional
candidates under CC-43/44/142. Use bounded streaming, reusable buffers, cached
results and coalesced visible-work requests. GPU reductions are useful only at
batch sizes that repay submission and synchronization costs. MLX is suitable
for array/inference work; it is not the codec or native GUI drawing backend.

Audio is included across capture, playback, waveform analysis, mixing, voice
cleanup and transcription. Preserve sample clocks, source samples, envelopes,
delay compensation and bypass. Real-time callbacks must not wait on a GPU,
model load or device synchronization. Keep the shared CPU mix required by
CC-138 and the CPU RNNoise evaluation required by CC-118. Evaluate GPU/MLX for
documented heavy offline analysis/cleanup only when a concrete implementation
and complete-cost measurements justify it. This adds no unrelated AI effects.
Speech inference is the clearest initial audio GPU workload.

Bound concurrency by the admitted budget. Avoid nested OpenMP/Rayon pools and
multiple model workers consuming the same allowance. Reuse streams, frame
surfaces and model allocations within their owning workers; preserve revision
and cancellation checks. These choices serve the task and do not replace its
JIRA behavior or introduce an unrelated scheduler rewrite.

## Apple M1-through-latest policy

Target native arm64 Macs from M1 onward. Discover GPU/media capabilities at
runtime instead of maintaining a fixed chip-name allowlist. Each codec and
effect must qualify for the exact profile; newer chips may expose additional
capabilities, and an M1 does not promise every later media feature or throughput.
Check [actual VideoToolbox encoder use](https://developer.apple.com/documentation/videotoolbox/kvtcompressionpropertykey_usinghardwareacceleratedvideoencoder.md)
and require a hardware decode session during qualification. Keep codecs,
Metal processing and MLX availability independent.

Current [MLX installation requirements](https://ml-explore.github.io/mlx/build/html/install.html)
specify Apple silicon and macOS 14 or later. The application's pinned MLX-C
0.4.1/runtime needs its own deployment qualification. Supporting M1 hardware
does not imply MLX availability on every historical macOS version. A missing or
incompatible MLX runtime preserves qualified CPU/Metal/VideoToolbox operations.
Retain optional worker isolation and the existing runtime validation rules;
installer development remains deferred.

## Implementation sequence and exact owners

The sequence below groups related work conceptually. The authoritative execution
order is the [expanded JIRA sequence](../../JIRA/EXECUTION_ORDER.md): it places
each subticket after all prerequisites, including AMD scene scoring after CC-142
and production hardware export after CC-214.

1. **Shared capability and settings foundation — CC-131–135.** Extend
   [`Backend`/`Capability`](../crates/creator-contracts/src/domain.rs),
   [`probe_stage_profile`](../crates/creator-compute/src/cc_132.rs),
   [`choose_stage_routes`](../crates/creator-compute/src/cc_133.rs),
   [resource budgets](../crates/creator-resources/src/lib.rs),
   [preferences](../crates/creator-resources/src/preferences.rs) and
   [Performance snapshots](../apps/creator-desktop/src/performance.rs).
   Connect per-stage actual/preferred routes to the existing
   [Performance page](../apps/creator-desktop/src/ui/performance_page.rs).
2. **Close current AMD scene-scoring gap — CC-132/133/135/142.** Add the AMD
   session beside [CUDA/MLX](../crates/creator-accelerate/src/lib.rs), retain
   trusted native loading, reusable buffers and CPU equivalence, and replace
   [OS-derived identity](../workers/creator-analysis/src/route.rs) with actual
   adapter identity. Preserve CC-139's NVIDIA and CC-143/144's Apple requirements.
3. **Graphics and video pipeline — CC-38/39/47/52/138.** Connect qualified GPU
   composition/effects to the existing immutable scene contract. Qualify the
   window renderer separately. Add independent decoder routes through CC-132/133
   and the existing [NVDEC](../crates/creator-compute/src/cc_136.rs) and
   [VideoToolbox](../crates/creator-compute/src/cc_140.rs) owners, with AMD-specific
   supporting adapters under the shared requirements.
4. **Audio/speech baseline and parity — CC-106/107/108/118/139/141/145.** Finish
   verified models, [CPU narration](../crates/creator-speech/src/cc_107.rs),
   chunk alignment and [reversible voice cleanup](../crates/creator-audio/src/cc_118.rs).
   Then connect NVIDIA CUDA, AMD HIP and Apple Metal speech through the same
   job boundary; add optional MLX speech independently. Preserve completed
   segments and avoid duplicated words on recovery. Offline audio offloads
   follow the concrete operation's existing requirements.
5. **Production delivery and codec parity — CC-42/131/214/137/140.** Complete
   [`encode_cpu_mp4`](../crates/creator-delivery/src/cc_214.rs), then qualify
   NVENC, AMD AMF/VA-API and VideoToolbox against the same requested output.
   Decoder and encoder decisions remain independent. A CPU fallback must
   preserve the selected resolution/rate/audio and report any capture limits.
6. **Extend useful offloads and qualify each path — CC-43/44/132/134/138/142.**
   Reuse the common policy for existing thumbnail/proxy/analysis and eligible
   graphics/audio work. Include allocation, transfer, synchronization, cache
   state, contention, output quality and actual presentation/delivery where
   applicable. Use existing relevant checks and native runs only; never add
   new tests. Keep unsupported stages explicitly unavailable and preserve the
   CPU equivalent. Native UAT and hardware evidence remain separate from build
   success; no real-time 4K or universal latency claim follows from this plan.

The first code batch should deliver the shared AMD identity/policy path and
existing-score parity together, making AMD visible and functional in Performance
for that operation. Subsequent batches follow the dependencies above. This
planning update changes no runtime code or JIRA completion counts and reports
no measured performance improvement.
