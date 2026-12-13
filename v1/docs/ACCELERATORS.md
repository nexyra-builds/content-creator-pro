# GPU scene analysis in 0.3.0

CC-45 · CC-131–CC-135 · CC-139 · CC-142–CC-144

**New profiles use Prefer device in Settings → Performance.** Saved choices stay in effect. Select Auto for speed-based selection or CPU only to skip device loading. The analysis worker can offload one operation, the mean absolute difference between two consecutive 160 × 90 normalized luma planes. This score helps identify changes in a video. Decoding, RGB conversion, audio waveform analysis and candidate selection run on the CPU. This decision does not enable hardware encoding, transcription, playback or export.

## Understand the selected device

| Mode | Behavior |
|---|---|
| Auto | Use the accelerator only when its median score time beats the CPU. A tie keeps the CPU. |
| CPU only | Skip device loading and score on the CPU. |
| Prefer device | Prefer a qualifying device even when slower. Memory and numerical checks still apply. |

The [selection code](../workers/creator-analysis/src/route.rs) requires at least 256 MiB of effective RAM budget for a GPU attempt. It compares twelve runs of one synthetic frame pair. The first run warms up each backend. The remaining eleven determine the median in nanoseconds. Every device score must agree with the CPU within an absolute error of 0.00001. Timing includes uploads, calculation, synchronization and scalar readback. Device discovery, decoder time and CPU thumbnail preparation are excluded.

Inspect the selected backend and reason together. An available GPU can lose to the CPU because each plane holds just 14,400 samples. The probe measures this operation only. Cached reports describe the original analysis. A failed device call retries the same pair on the CPU and keeps subsequent pairs there. The [supervisor](../workers/creator-analysis/src/supervisor.rs) can restart interrupted or stalled analysis once in CPU mode unless cancelled.

## Install optional prerequisites

- **Linux x64.** Follow the [NVIDIA Linux guide](https://docs.nvidia.com/cuda/cuda-installation-guide-linux/). Install a compatible driver and cuBLAS 12 or 13. The worker looks for `libcuda.so.1` in [system directories](../crates/creator-accelerate/src/linux.rs) and `libcublas.so.13` or `libcublas.so.12` there or under standard `/usr/local/cuda*` toolkit directories. Resolved files and their parent directories must be root-owned and protected against group and other writes.
- **Windows x64.** Follow the [NVIDIA Windows guide](https://docs.nvidia.com/cuda/cuda-installation-guide-microsoft-windows/). The worker loads `nvcuda.dll` from System32 and looks for `cublas64_13.dll` or `cublas64_12.dll` under the machine-wide Program Files NVIDIA GPU Computing Toolkit CUDA installation in each version's `bin` or `bin/x64` directory.
- **Apple silicon.** Release engineers must include the analysis executable inside the signed app, stage the [MLX-C 0.4.1 ABI](https://ml-explore.github.io/mlx-c/build/html/index.html) at `Contents/Frameworks/libmlxc.dylib` with its Metal resources and dependent libraries, and sign the complete bundle. The worker checks the resolved path, verifies the bundle with the system codesign utility and checks Metal availability. A loose Cargo build falls back to CPU. Intel Macs use CPU.

## Native implementation and release boundaries

[The Rust adapter](../crates/creator-accelerate/src/lib.rs) restricts handles to one worker thread and validates plane lengths before foreign calls. The NVIDIA path retains a [CUDA primary context](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__PRIMARY__CTX.html), reuses two device buffers and calls [cuBLAS AXPY and ASUM](https://docs.nvidia.com/cuda/cublas/index.html). It requires 64 MiB of free device memory beyond those planes before cuBLAS initialization. The Apple path uses [MLX subtract, absolute value and mean](https://ml-explore.github.io/mlx-c/build/html/ops.html), evaluates the result and synchronizes the GPU stream before releasing arrays.

[NVIDIA/cuda-rust](https://github.com/NVIDIA/cuda-rust) offers Rust host libraries and custom SIMT and Tile kernel tooling. NVIDIA describes it as early-stage research. This build uses Rust bindings to existing vendor operations and ships no custom GPU kernels or cuda-rust compiler dependency.

Physical NVIDIA and Apple devices were unavailable for this handoff. Native driver compatibility, signed packaging, transitive library trust, sustained performance and agreement on representative footage remain unverified.
