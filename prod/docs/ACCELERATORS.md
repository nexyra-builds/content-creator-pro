# CPU and optional GPU scene analysis in 0.3.0

## 2026-12-27 delivery update

CC-214-sub-1, CC-143. Compatible H.264 recordings retain matching encoded
pictures or stream planar YUV directly. A same-aspect resize can use the
hardware route. Auto compares qualified candidates with CPU. CPU only
disables all device probes. A failed CUDA scaler can still use CPU Lanczos
with NVENC. AMD candidates are AMF on Windows and AMD VAAPI on Linux.
Layered sequences still use the shared compositor.

Apple silicon selects Apple backends exclusively. The arm64 packaging step
stages MLX-C 0.4.1 and MLX 0.30.1 with their Metal library. The signed
helper processes one 1080p YUV420 frame at a time using a two-phase
Lanczos-3 kernel on [MLX Metal](https://developer.apple.com/videos/play/wwdc2025/315/).
No model or Python runtime participates. Only a matching BT.709 1080p to
3840 × 2160 scale can request MLX. [VideoToolbox](https://developer.apple.com/documentation/videotoolbox/kvtvideoencoderspecification_requirehardwareacceleratedvideoencoder)
encodes H.264 with software fallback disabled in the probe. Ordinary
VideoToolbox and CPU remain available if MLX is missing or unqualified.
An unsigned preview cannot authorize MLX. The portable workflow targets macOS 14 on Apple silicon. Native qualification on that baseline remains open.

Linux NVENC was exercised. Apple and AMD hardware, packaging, stage
preferences, independent VTSession property inspection, driver exhaustion
and quality parity still need native qualification. See the
[measurements](measurements/recording-2026-12-27/README.md).
The older scene-analysis notes below describe the earlier baseline.

CC-45 · CC-131–CC-135 · CC-139 · CC-142–CC-144

The [video, graphics and audio parity plan](ACCELERATOR_PARITY_PLAN.md) extends
this scene-analysis reference to NVIDIA/AMD and Apple silicon M1-through-latest
processing, automatic hardware configuration and per-stage Performance overrides.
It distinguishes implemented code from planned acceleration and covers other
existing core workloads where offloading is useful.

The authorized [additive JIRA scope](../../JIRA/ACCELERATOR_SUBTASKS.md) defines
14 new implementation/qualification tickets, inserted among the unchanged 279
originals. Use the [full execution order](../../JIRA/EXECUTION_ORDER.md) and each
ticket's exact function mappings before implementation. All new tickets start
Remaining; this documentation does not enable AMD, codecs or speech at runtime.

**New profiles use Auto in Settings → Performance.** Saved choices stay in effect. Auto compares verified scene score timings including transfers. CPU only skips device loading. Prefer device appears after a successful adapter check. The analysis worker can offload one operation, the mean absolute difference between two consecutive 160 × 90 normalized luma planes. This score helps identify changes in a video. Decoding, RGB conversion, audio waveform analysis and candidate selection run on the CPU. This decision does not enable hardware encoding, transcription, playback or export.

**Implemented adapters: NVIDIA CUDA on Linux/Windows x64 and MLX on Apple silicon, subject to native qualification. AMD ROCm/HIP is a proposed integration, not an implemented adapter.** Installing ROCm does not currently enable AMD scene scoring in this application. The design below identifies the work needed to add it without weakening CPU support or changing unrelated processing stages.

## Platform and hardware scope

| Platform | Current application scene-scoring path | AMD integration scope |
|---|---|---|
| Linux x64 | CPU; optional NVIDIA CUDA/cuBLAS | Proposed HIP runtime plus hipBLAS/rocBLAS on an AMD GPU and Linux configuration listed by AMD. |
| Windows x64 | CPU; optional NVIDIA CUDA/cuBLAS | Proposed native Windows HIP runtime plus compatible AMD BLAS libraries. Qualify Windows separately from Linux. |
| macOS on Apple silicon, M1 and later | CPU; optional bundled MLX-C/Metal | Keep MLX. AMD's published ROCm matrix does not list macOS. |
| macOS on Intel, including Macs with AMD graphics (existing fallback, outside the requested Mac product target) | CPU | No supported ROCm path established by the published matrix; retain existing CPU behavior. |
| Other architecture/OS combinations | CPU fallback in the accelerator wrapper | No AMD adapter or native qualification is established here. |

AMD's [current compatibility matrix](https://rocm.docs.amd.com/en/latest/compatibility/compatibility-matrix.html) distinguishes Instinct, Radeon and Ryzen devices and their supported OS, driver and firmware combinations. Use the exact device model and `gfx` architecture, not an “AMD” vendor string or CPU brand, to select a candidate. A supported Ryzen APU is a distinct case from a machine that merely has an AMD CPU. Linux support does not imply Windows support for the same model. WSL2 is a separate environment and does not supply native Windows DLLs to this application.

The pages consulted describe **ROCm Core SDK 10.2.0**, built with TheRock. AMD's [transition guide](https://rocm.docs.amd.com/en/latest/about/transition-guide-TheRock.html) distinguishes this stream from legacy ROCm/HIP SDK releases, changes the Linux prefix to `/opt/rocm/core-10.2`, and groups hipBLAS/rocBLAS in `amdrocm-blas`. The older [Windows HIP SDK requirements](https://rocm.docs.amd.com/projects/install-on-windows/en/latest/reference/system-requirements.html) are explicitly marked legacy. Pin a qualified release and its documentation; do not combine a legacy GPU support table with newer runtime binaries.

## Understand the selected device

| Mode | Behavior |
|---|---|
| Auto | Use the accelerator only when its median score time beats the CPU. A tie keeps the CPU. |
| CPU only | Skip device loading and score on the CPU. |
| Prefer device | Prefer a qualifying device even when slower. Memory and numerical checks still apply. |

CPU and RAM controls remain available on Linux, Windows and macOS regardless of GPU availability. [Fresh preferences](../crates/creator-resources/src/preferences.rs) start at 80% CPU and 80% RAM; loading a saved profile preserves its values and mode. [Hardware detection and budgeting](../crates/creator-resources/src/lib.rs) use process-visible resources, cap memory against current availability and share that budget across workers. A GPU selection does not replace CPU work or grant an additional host-memory budget. CPU-only mode must continue to avoid loading every optional device runtime, including a future AMD adapter.

The [selection code](../workers/creator-analysis/src/route.rs) requires at least 256 MiB of effective RAM budget for a GPU attempt. CUDA compares individual frame pairs. On Apple silicon, the isolated analysis worker warms up on 32 normalized thumbnails and then times 11 passes of the next 32 frames with one shared predecessor. Auto compares median time per score on identical CPU and MLX inputs. It keeps CPU on a tie or a slower MLX result. Every device score must agree with the CPU within an absolute error of 0.00001. Timing includes uploads, calculation, synchronization and readback. Device discovery, decoder time and CPU thumbnail preparation are excluded.

Inspect the selected backend and reason together. An available GPU can lose to the CPU because each plane holds just 14,400 samples. The probe measures this operation only. Cached reports describe the original analysis. A failed device call discards provisional scores and retries the ordered batch on CPU. Subsequent batches stay on CPU. The [supervisor](../workers/creator-analysis/src/supervisor.rs) can restart interrupted or stalled analysis once in CPU mode unless cancelled.

For AMD, retain these three modes and expose the actual device, measured route and fallback reason in Settings → Performance. Until the adapter exists, report AMD as not implemented rather than ready. After implementation, distinguish untested, unavailable, busy and failed from a successful scene-scoring probe. On machines with multiple eligible devices, compare actual candidates for this operation; do not infer CUDA from “not macOS” or select a vendor solely from the OS. Advanced preferences for other stages remain separate CC-133 work.

## Install optional prerequisites

- **Linux x64.** Follow the [NVIDIA Linux guide](https://docs.nvidia.com/cuda/cuda-installation-guide-linux/). Install a compatible driver and cuBLAS 12 or 13. The worker looks for `libcuda.so.1` in [system directories](../crates/creator-accelerate/src/linux.rs) and `libcublas.so.13` or `libcublas.so.12` there or under standard `/usr/local/cuda*` toolkit directories. Resolved files and their parent directories must be root-owned and protected against group and other writes.
- **Windows x64.** Follow the [NVIDIA Windows guide](https://docs.nvidia.com/cuda/cuda-installation-guide-microsoft-windows/). The worker loads `nvcuda.dll` from System32 and looks for `cublas64_13.dll` or `cublas64_12.dll` under the machine-wide Program Files NVIDIA GPU Computing Toolkit CUDA installation in each version's `bin` or `bin/x64` directory.
- **Apple silicon.** Release engineers must include the analysis executable inside the signed app, stage the [MLX-C 0.4.1 ABI](https://ml-explore.github.io/mlx-c/build/html/index.html) at `Contents/Frameworks/libmlxc.dylib` with its Metal resources and dependent libraries, and sign the complete bundle. The worker checks the resolved path, verifies the bundle with the system codesign utility and checks Metal availability. A loose Cargo build falls back to CPU. Intel Macs use CPU.

**CC-144 · Shot analysis.** The [MLX-C operations](https://github.com/ml-explore/mlx-c/blob/v0.4.1/mlx/c/ops.h) slice adjacent views from a shared array and reduce each row. The worker [forces evaluation](https://ml-explore.github.io/mlx/build/html/usage/lazy_evaluation.html) and synchronizes before reading results. Qualification compares suggested timestamps against Rust. The live path rechecks borderline values on CPU. The analysis worker uses the existing bundle libraries and system IOKit and Core Foundation frameworks. No new keyboard command or project field is required.

Settings → Performance retains the last uncached video run for the current project separately from slider calibration. The elapsed time covers the video worker after device selection. Peak bytes refer to the MLX allocator, including warm-up. [IOKit power sources](https://developer.apple.com/documentation/iokit/1523867-iopsgetpowersourcedescription) provide whole-system battery percentages when available at both endpoints. This cannot isolate app energy. No signed M1 corpus, power measurements or worker interruption results have been collected here.

For **future AMD qualification**, use AMD's [installation selector](https://rocm.docs.amd.com/en/latest/install/rocm.html) for the exact hardware/OS tuple. Linux requires a compatible driver, HIP runtime and AMD BLAS components. Native Windows uses the Windows distribution and compatible driver; the current guide includes Windows Core SDK archives. Keep dependent libraries and required runtime resources from the same supported distribution. These links describe external prerequisites, not an application installer change or a claim that arbitrary ROCm installations are currently loaded.

AMD's [hipBLAS Windows guide](https://rocm.docs.amd.com/projects/hipBLAS/en/latest/install/Windows_Install_Guide.html) requires a compatible `hipblas-common` and rocBLAS stack and recommends TheRock for building components. It also states that hipBLAS's cuBLAS backend is unsupported on Windows. Therefore retain the existing NVIDIA adapter rather than replacing it with a universal HIP wrapper. The AMD loader still needs a qualified ABI, explicit trusted search roots and dependency/resource validation; do not copy the CUDA library names or accept arbitrary current-directory/PATH libraries.

## Proposed AMD implementation for the existing score

The required operation is:

`MAD(a, b) = sum(abs(a[i] - b[i])) / 14_400`

AMD's [hipBLAS API](https://rocm.docs.amd.com/projects/hipBLAS/en/latest/reference/hipblas-api-functions.html) supplies single-precision AXPY and ASUM backed by rocBLAS. A direct equivalent of the current CUDA algorithm uploads the two normalized float planes, performs `hipblasSaxpy` with `alpha = -1` into one device buffer, calls `hipblasSasum`, and divides the synchronized scalar by the sample count. The direct rocBLAS API is an alternative; choose one pinned ABI. Calling these prebuilt operations does not require a custom HIP kernel. Two 14,400-element float buffers hold 115,200 bytes before runtime/workspace overhead.

Reuse the buffers, stream and BLAS handle within the owning isolated worker thread. Keep host inputs immutable for CPU recovery. Check every runtime/BLAS result, bound allocations, validate finite normalized output, and complete synchronization before reading the result or releasing live buffers. A nominally small input is not proof of sufficient device headroom: account for runtime/workspace allocations and competing capture/playback demand. An APU's shared memory must not be counted as independent extra RAM.

| Existing integration point | Required AMD change |
|---|---|
| [`Engine::open`, `Engine::mean_abs_diff`](../crates/creator-accelerate/src/lib.rs) | Add an AMD session alongside CUDA/MLX and explicit candidate/backend identity. Preserve length checks, thread ownership, resource cleanup and optional worker-only loading. The current compile-time backend choice cannot select AMD. |
| [Linux loader](../crates/creator-accelerate/src/linux.rs), [Windows loader](../crates/creator-accelerate/src/windows.rs) | Implement AMD-specific ABI and trusted runtime/dependency discovery for each OS. Missing or incompatible installations return an explainable unavailable result; CPU launch remains independent. |
| [`Backend`, `Capability`, `ProbeStatus`](../crates/creator-contracts/src/domain.rs) and [`choose_stage_routes`, `allowed`](../crates/creator-compute/src/cc_133.rs) | Represent AMD explicitly, update exhaustive matches and serialized-contract compatibility, and initially allow only qualified scene analysis on supported native hosts. Do not label AMD as CUDA, MLX or generic drawing. |
| [`Scorer::open`, `qualify`, `Scorer::score`](../workers/creator-analysis/src/route.rs) | Qualify the selected AMD device against the CPU, report its identity and cost, and keep the existing same-pair CPU fallback. Replace the current OS-derived CUDA/MLX identity with the adapter's actual identity. |
| [`Snapshot::read`, `State::configure`](../apps/creator-desktop/src/performance.rs) and [saved preferences](../crates/creator-resources/src/preferences.rs) | Keep discovery, loading and measurement on the blocking worker; preserve startup readiness, cancellation, saved CPU/RAM choices and CPU-only behavior. Show the route that actually ran. |
| [`probe`, `calibrate`, worker supervision](../workers/creator-analysis/src/supervisor.rs) | Retain bounded timeouts and cancellation, release failed worker resources, and allow only the existing eligible CPU retry. Record the real backend and cause; do not loop on failure. |

This first adapter would accelerate only the existing luma score. rocDecode, AMD media encoding, speech inference, drawing and export each need their own implementation and exact-profile qualification. A successful BLAS call provides no evidence for those stages.

## JIRA requirements and qualification still outstanding

| Ticket | Requirement that governs the AMD work |
|---|---|
| [CC-131](../planning/tickets/CC-131.md) | Keep CPU processing available. Existing CPU scene analysis does not establish all requested capture, speech, composition and delivery workflows. |
| [CC-132](../planning/tickets/CC-132.md) | Probe asynchronously and scope evidence to stage, OS, driver, device ID, worker digest and exact profile. Measure initialization and copies; invalidate changed or failed devices. The current synthetic scorer probe excludes initialization and is not full media-profile qualification. |
| [CC-133](../planning/tickets/CC-133.md) | Validate the CPU baseline, allow only matching stage/host capabilities, retain Auto/CPU-only controls, and expose requested versus actual routing. Full per-stage Advanced controls remain outstanding. |
| [CC-134](../planning/tickets/CC-134.md) | Account for host/device memory and queue occupancy; reserve live capture/playback headroom before background work. Preserve deferred work and output intent. |
| [CC-135](../planning/tickets/CC-135.md) | Retire failed devices and retry eligible immutable work once on CPU. Cancellation, corrupt input and exhausted storage are not retryable hardware failures. General encode/capture recovery remains separate. |
| [CC-139](../planning/tickets/CC-139.md) | This ticket explicitly covers NVIDIA CUDA analysis and local speech. AMD research does not complete its CUDA speech or native NVIDIA evidence requirements. |
| [CC-142](../planning/tickets/CC-142.md) | Match the CPU score, preserve ordered 32-frame batches and predecessor overlap, and retain the newer source PTS. Histogram fallback, sensitivity/approval and scene-quality evidence remain outstanding independently of AMD. |
| [CC-143](../planning/tickets/CC-143.md), [CC-144](../planning/tickets/CC-144.md) | Preserve the independent optional MLX path. AMD work supplies no Apple qualification or MLX batch-performance evidence. |

Before enabling an AMD route, retain native Linux and native Windows evidence for each supported GPU/driver/runtime tuple: input and worker digests, build profile, exact command, CPU/Auto/Prefer-device policy, RAM/VRAM headroom, cold initialization, transfer-inclusive warmed timings, sample counts, aggregation and raw results. Compare representative footage and threshold-adjacent scores against the CPU reference, including batch boundaries; the existing synthetic absolute tolerance of 0.00001 is only the first numerical gate. Use existing relevant checks and native qualification runs; this document adds no tests.

Exercise missing dependencies, unsupported hardware, low memory, device loss, worker timeout and cancellation without changing input/settings or retrying indefinitely. Verify preserved earlier output and explicit fallback reasons. Native device availability is required to establish results; source inspection and a successful build cannot substitute for it.

No AMD adapter, AMD benchmark or native hardware qualification was performed for this research update. These related tickets remain partial; this document does not change the progress register. No measured performance improvement is claimed. At this workload size, CPU may remain faster after uploads, dispatch and synchronization even on a supported GPU.

## Native implementation and release boundaries

[The Rust adapter](../crates/creator-accelerate/src/lib.rs) restricts handles to one worker thread and validates plane lengths before foreign calls. The NVIDIA path retains a [CUDA primary context](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__PRIMARY__CTX.html), reuses two device buffers and calls [cuBLAS AXPY and ASUM](https://docs.nvidia.com/cuda/cublas/index.html). It requires 64 MiB of free device memory beyond those planes before cuBLAS initialization. The Apple path uses [MLX subtract, absolute value and mean](https://ml-explore.github.io/mlx-c/build/html/ops.html), evaluates the result and synchronizes the GPU stream before releasing arrays.

[NVIDIA/cuda-rust](https://github.com/NVIDIA/cuda-rust) offers Rust host libraries and custom SIMT and Tile kernel tooling. NVIDIA describes it as early-stage research. This build uses Rust bindings to existing vendor operations and ships no custom GPU kernels or cuda-rust compiler dependency.

Physical NVIDIA and Apple devices were unavailable for this handoff. Native driver compatibility, signed packaging, transitive library trust, sustained performance and agreement on representative footage remain unverified.
