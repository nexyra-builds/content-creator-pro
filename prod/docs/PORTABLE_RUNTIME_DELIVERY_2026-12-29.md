# Portable desktop runtime and hardware qualification · 29 December 2026

## CC-11 and CC-12 · Delivery

The only bundled animation engine is **ManimGL 1.7.2**. The separate Community adapter in the source tree has no place in this payload. A previous development pack can remain on disk. Staging selects the native ManimGL folder and its SHA-256 pin explicitly. The normal editor command remains `(cd prod && ./target/preview/creator-desktop --dev-unlimited-reports)`.

[Native staging](../../tools/ci/stage_runtime.py) consumes the editor, four workers, native media tools, optional compute libraries, brand assets and notices. It resolves the native library graph, checks architecture, records host imports and hashes the tree. [The Rust stager](../crates/creator-release/src/cc_011.rs) checks the supplied pack and its full file list. [Executable resolution](../crates/creator-probe/src/local.rs) checks installed worker, tool, pin and accelerator files against the inventory. The desktop uses native HTTPS for the existing provider request. A transport check does not establish API billing or access.

- Use a matching native build and fresh output folder. Pass `--binaries`, `--output`, `--cache`, `--target`, the full `--source-sha` and four-part `--version`. The optional `--cuda-runtime` folder supplies a matched cuBLAS and cuBLASLt pair and LICENSE. Only the build system needs the SDK inputs.
- With no prebuilt pack, [uv](https://docs.astral.sh/uv/guides/install-python/) 0.11.26 prepares private CPython 3.13.14 and installs the [ManimGL lock](../../tools/ci/manimgl-1.7.2.requirements.txt) using required hashes. Native package builds can require Cairo, Pango and compiler headers. The lock was generated with `uv --no-config pip compile --python-version 3.13.14 --universal --no-header --no-annotate --generate-hashes` from manimgl 1.7.2, mapbox-earcut 1.0.3, setuptools 80.10.2 and audioop-lts 0.3.1. A supplied pack needs its own verified inventory. A corrupt pack fails staging.
- Build on [Ubuntu 22.04](https://packages.ubuntu.com/jammy/libc6) and [26.04](https://packages.ubuntu.com/resolute/libc6) independently. Supply the completed 26.04 tree as `--ubuntu-26-runtime` on the 22.04 build. The launcher uses the 22.04 tree on 22.04 and 24.04 and selects 26.04 on Ubuntu 26+ with glibc 2.43+. Each tree keeps its own editor, workers and private libraries. Matching files can share storage through hard links. The launcher checks the chosen inventory and desktop digest. It rejects Ubuntu hosts below glibc 2.35.
- [OpenCV build selection](../../tools/ci/opencv.cmake) uses the native compiler on each Ubuntu release. Jammy uses CPAL's ALSA playback with matching speaker IDs because [PipeWire 0.3.48](https://packages.ubuntu.com/jammy/libpipewire-0.3-0) predates the [sized stream clock API](https://docs.pipewire.org/group__pw__stream.html). Portal capture keeps the host PipeWire service. The 22.04 build used newer PipeWire and SPA development headers via PKG_CONFIG_PATH to compile the pinned Rust bindings against the Jammy library. No host driver or daemon ships with the payload.
- Windows staging targets MSVC x64, walks [PE imports](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format) with dumpbin and selects [redistributable VC libraries](https://learn.microsoft.com/en-us/cpp/windows/redistributing-visual-cpp-files?view=msvc-170) from VCToolsRedistDir. Apple staging targets arm64, rejects translated builds, checks macOS 14 minimum versions and uses the existing Mach-O relocation logic. Pinned Python libraries must already be relocatable. The optional native MLX helper needs separate macOS 14 validation. [MLX Python requirements](https://ml-explore.github.io/mlx/build/html/install.html) do not establish native helper compatibility.

## CC-149, CC-132 and CC-214-sub-1 · Runtime use

The Linux sandbox mounts the staged libraries read-only. It still needs host namespace, graphics, Bubblewrap and systemd support. Windows and macOS scene execution still require the isolated adapters in CC-150 and CC-151. No unrestricted Python fallback was added.

[Scene scoring](../crates/creator-accelerate/src/linux.rs) checks for a driver and a verified matched pair before using CUDA. The [Windows loader](../crates/creator-accelerate/src/windows.rs) follows the same inventory contract. [Encoder probing](../crates/creator-compute/src/cc_132.rs) evaluates the actual sample from [export](../crates/creator-delivery/src/cc_214.rs) against the requested profile. [NVIDIA video encoding](https://docs.nvidia.com/video-technologies/video-codec-sdk/13.0/ffmpeg-with-nvidia-gpu/index.html), [Apple hardware encoding](https://developer.apple.com/documentation/videotoolbox/kvtcompressionpropertykey_usinghardwareacceleratedvideoencoder) and compute qualification are independent.

## CC-268 and CC-268-sub-1 · Evidence

[The review function](../crates/creator-quality/src/cc_268.rs) consumes existing Proof and Capability records. One JSON record identifies a reviewed native adapter and candidate. The record's byte count and SHA-256 must match the evidence file and the verified capability digest. Required fields include candidate_sha256, revision, target, os, os_version, vendor, hardware, driver, runtime, adapter, test_id, steps, expected, observed, failure_trace, input_sha256, artifact_sha256, physical_device, signed_candidate, regressions_passed and restarted.

Each routes entry matches the serialized stage, backend and profile. Its runs cover cpu_only, auto, preferred, no_accelerator, cancel and low_memory, plus incompatible and device_failure for accelerators. Each case records actual_backend, retries, total_ns, transfer_ns, warmup_ns, peak_bytes and applicable CPU comparison, cancellation and recovery fields. The review checks correctness, resource bounds, preservation of recording, playback, audio, edits and quality. Missing operating systems, device evidence or CPU profiles keep qualification open. The function reviews supplied evidence. It does not issue signatures, perform physical runs or provide CC-279 sign-off.

## Observed verification

Working tree based on `c50f7c7afb44141f6a5b78b04b1d363c38743b03`, including uncommitted changes. Preview profile, native x86-64 OpenCV PiP and scrub features. No installer was built. Clean Ubuntu 26.04 preparation checked 58 packages. Re-staging the same ManimGL pack and assembling both trees succeeded. The local output is `prod/target/jammy-29/dual-runtime`. The only engine folder on each platform is `runtimes/linux-x86_64/manimgl-1.7.2`.

| Environment | Files | SHA-256 of runtime-manifest.json |
| --- | ---: | --- |
| Ubuntu 22.04 container | 21,762 | ea6e30ec9a25c5d544e8107857eaeca6af7d0760fd1671c0a8dfd9f00f4ec30c |
| Ubuntu 26.04 host | 21,750 | 71d6f3e1acb6eaaf7e1a755abbadb770344a07ec2cdaca7e1adf8d7a4f15339e |

- Traced the launcher selecting each native tree. Each editor and its four workers passed `ldd -r`. With PATH set to /nonexistent, `--self-check`, `--probe` with the 11.367 second 1920×1080 H.264 clip, and `--performance` with each of `--cpu`, `--auto`, `--prefer-device` succeeded. The ManimGL adapter's `python3.13 -IB -m manimlib --help` succeeded separately on both with the private Python and library paths. Setuptools issued a pkg_resources deprecation warning. These checks did not render a scene in the combined payload or exercise physical Jammy capture.
- CPU-only avoided accelerator loading. The Jammy container had no NVIDIA driver and selected CPU. On the Ubuntu 26.04 RTX A3000 laptop, Auto chose CPU for the scene-scoring sample. Prefer Device chose CUDA with cuBLAS for that operation. No ManimGL speedup was measured.
- An earlier Ubuntu 26.04 development payload restored the existing recording project and exported 341 H.264 frames at 1920×1080, BT.709, 30 fps with h264_nvenc and stereo 48 kHz AAC. The earlier output SHA-256 was `701cc1deaba99643c7559ba6dc7328483e764329bdba82cc646afe48a7af6fc4`. That export predates the combined tree.
- Offline checks passed for creator-release and creator-quality. Rust checks for x86_64-pc-windows-gnu and aarch64-apple-darwin covered desktop, animation, analysis, render, MLX, release and quality. Windows capture also passed its Rust check. Mac capture required the missing Swift toolchain. Native Windows MSVC and Apple staging, post-signing inventories, driver testing, GUI capture, hardware matrix and human acceptance remain open.
- The pinned media tools use private glibc imports. Their eager-load version probes passed on these two systems. The stricter Rust Linux release gate still needs compatible media binaries. The standalone animation worker is diagnostic only and offline speech remains unavailable. No changes to shortcuts or project file formats.

## Ticket accounting

CC-11, CC-12, CC-132, CC-149 and CC-214-sub-1 each remained partial. CC-268 and CC-268-sub-1 each moved from remaining to partial. The planner was regenerated once for this batch. Intermediate columns show the individual ticket contributions to the recorded totals.

| Status | Previous | After each unchanged ticket | After CC-268 | Current after CC-268-sub-1 | Change |
| --- | ---: | ---: | ---: | ---: | ---: |
| Code completed to JIRA spec/req. | 53 | 53 | 53 | 53 | 0 |
| Partially implemented | 60 | 60 | 61 | 62 | +2 |
| Remaining | 180 | 180 | 179 | 178 | −2 |
| Human UAT completed | 0 | 0 | 0 | 0 | 0 |
| Total | 293 | 293 | 293 | 293 | 0 |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| CC-11 payload preparation | Unmeasured | Unmeasured | Unknown |
| CC-12 launcher and library selection | Unmeasured | Unmeasured | Unknown |
| CC-132 profile probe | Unmeasured | Unmeasured | Unknown |
| CC-149 sandbox startup | Unmeasured | Unmeasured | Unknown |
| CC-214-sub-1 encoder selection | Unmeasured | Unmeasured | Unknown |
| CC-268 evidence review | Unmeasured | Unmeasured | Unknown |
| CC-268-sub-1 route coverage review | Unmeasured | Unmeasured | Unknown |
