# Keyboard guide and desktop runtime audit

29 December 2026 · Working tree based on `c50f7c7afb44141f6a5b78b04b1d363c38743b03` · Preview profile

**The Linux preview can be used for the shortcut review. A self-contained three-platform runtime remains incomplete.** Local animation rendering currently stops on Windows and macOS before Python starts. The Linux preview has both animation engines, with external requirements detailed below.

## CC-55 · Settings → How-to Guide

The [guide](../apps/creator-desktop/src/ui/settings.rs) now lists 54 entries. There are 28 configurable commands, 17 other existing entries and nine contextual entries under **While editing**. The comparison covered the [command dispatcher](../apps/creator-desktop/src/main.rs), [editor fields and canvas](../apps/creator-desktop/src/ui.rs), [trace selection](../apps/creator-desktop/src/ui/acoustic.rs), Devices and the shortcut editor. All configurable commands already had entries. The new rows explain existing actions and do not create global shortcuts, change saved preferences or offer misleading navigation buttons.

| Context | What the guide now explains |
| --- | --- |
| Timeline | Shift-drag starts a fresh selection. Alt/Option-drag bypasses snapping. Esc cancels a drag. |
| Time and speed | F6 focuses position while paused. Enter/Return submits the From and To fields or confirms a custom playback speed. |
| Audio | Ctrl-click on Windows and Linux or Cmd-click on Mac combines traces. The Mac handler also accepts Control. |
| Recording and Devices | Enter/Return confirms the recording PIN or saves a changed background name. Esc dismisses the PIN request. |
| Animation studio | Esc closes the idle studio. The editable default launch shortcut remains Ctrl/Cmd + Shift + G. |
| Layer names and playhead | Enter/Return or Tab commits a rename. Esc cancels it. Arrow steps use 800 samples at 48 kHz, or 1/60 second. Shift steps by 1/6 second. Alt/Option-arrow nudges a clip on the project frame grid. |

The Linux preview was opened on a private virtual display. Settings opened via Ctrl + comma. The How-to Guide showed the new section with all three key columns and Linux highlighted. The final wording pass was rebuilt. Native Windows and macOS interaction and human acceptance remain open. The outstanding CC-55/56 native accessibility connection is unchanged.

## CC-11 · Runtime audit

### Coverage

A streaming SHA-256 pass read 120,482 regular files totaling 25,500,278,998 bytes from 13:43:53 to 13:45:01 CST. All 2,027 tracked paths were read. No read errors, missing tracked paths or changed-during-read files were reported. Two build sockets were excluded. This is a point-in-time inventory before the final guide wording, rebuild and evidence updates. Hashing a file establishes inventory coverage only. The audit did not execute every path, expand every third-party archive or certify clean-machine operation.

| Area | Regular files |
| --- | ---: |
| Working files including tracked sources | 2,033 |
| prod/target | 96,727 |
| .ci-cache | 18,047 |
| tmp_vendor | 830 |
| .git | 2,840 |
| tools/ci Python cache | 5 |

Cargo metadata identified 33 workspace packages. A text screen excluding those cache, vendor checkout, build and Git directories matched 655 files, including 125 application, worker and crate Rust files. The review traced executable lookup, subprocesses, dynamic loaders, platform branches, bundled assets, performance policy and existing staging definitions. The [JIRA catalog](../../docs/JIRA_REFERENCE.md) check covered 694 physical sources and 775 archive members.

### Blocking findings in dependency order

1. **Native execution boundary** · [Desktop render dispatch](../apps/creator-desktop/src/main.rs) returns ISOLATION_UNAVAILABLE on every non-Linux target. [CC-150](../crates/creator-animation/src/cc_150.rs) and [CC-151](../crates/creator-animation/src/cc_151.rs) return pending. [CC-152](../crates/creator-animation/src/cc_152.rs) uses Linux paths, shell commands and EGL. Native confinement, cancellation, limits and safe output handoff must precede running user scripts there. See [Microsoft AppContainer isolation](https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation) and [Apple App Sandbox](https://developer.apple.com/documentation/security/app-sandbox).
2. **Runtime delivery** · Only linux-x86_64 exists under target/preview/runtimes. The local Python environments live in ignored build output. A clean checkout loses them. [CC-148](../crates/creator-animation/src/cc_148.rs) defines pack management. The desktop checks a local manifest pin and can fall back to the settings directory if the whole runtimes directory is absent. [Existing staging](../../tools/ci/stage_runtime.py) covers workers and media tools but contains no equivalent step for the two animation packs. Every OS needs a verified native interpreter, engines, native libraries, font resources and any required script tools. Adjacent writable digest files alone cannot authenticate a publisher.
3. **Minimum OS** · The [macOS packaging defaults](../../tools/ci/package_macos.py) and [deferred workflow](../../.github/workflows/installers.yml) specify 15.0. The required minimum is 14.0. The Apple capture crate selects macOS 14 APIs. The Linux-hosted capture check stopped at apple-cf 0.12.0 because the Swift bridge build executable was missing. Native builds must check every linked library and helper on macOS 14. No installer work was performed.
4. **Missing application functionality** · The analysis worker reports speech unavailable. [CC-106](../crates/creator-speech/src/cc_106.rs) and the CC-107 through CC-117 speech entry points still return pending. No usable offline speech pack was verified. The standalone animation worker advertises diagnostics only. Desktop rendering follows the separate path above.
5. **Remaining host dependencies** · Linux capture uses ALSA, PulseAudio, PipeWire and device permissions. The Linux animation [sandbox](../crates/creator-animation/src/cc_149.rs) uses systemd user scopes, prlimit, Bubblewrap, dash, cat, system libraries, fonts and graphics drivers. Software rendering still needs a working software GL stack such as [Mesa LLVMpipe](https://docs.mesa3d.org/drivers/llvmpipe.html). The Python extensions reference host Cairo, Pango, GLib and Fontconfig. GitHub reporting invokes curl from PATH in two places. OpenAI uses [reqwest and rustls](../crates/creator-broker/Cargo.toml). Opening URLs and registering file types use OS utilities. App-owned dependencies should travel with the app. OS services, permissions and device drivers require explicit compatibility checks.
6. **Hardware qualification** · [CC-268](../crates/creator-quality/src/cc_268.rs) remains pending. The current checks cannot establish CPU-only recovery or accelerated parity across physical Windows 10, Windows 11, macOS 14+ and Linux machines. No native installer, signed candidate, GPU speedup or real-time guarantee was qualified.

### What is present

| Component | Observed evidence and limits |
| --- | --- |
| Media | [CC-11 resolver](../crates/creator-probe/src/local.rs) checks for a sibling FFmpeg/FFprobe pair. Only unstaged Linux Cargo development can fall back to /usr/bin. The sandbox mounts the selected pair inside its private filesystem. Both preview hashes matched the existing payload23 manifest. OpenImageIO is optional. [Media lock](../../tools/ci/media-lock.json) pins Linux and Windows archives and specifies a Mac formula and minimum version. |
| Animation | Both Linux CPython 3.13 environments had matching manifest pins. All 9,572 Manim Community 0.22.1 entries and 18,406 ManimGL 1.7.2 entries passed SHA-256 verification. No symlinks were found under runtimes. These checks do not cover arbitrary script imports. |
| Capture | [Worker dependencies](../workers/creator-capture/Cargo.toml) select Windows Graphics Capture, ScreenCaptureKit or Linux interfaces. [Camera effects](../crates/creator-studio/src/cc_193.rs) embed backgrounds and a segmentation model. OpenCV is feature gated and was outside these default-feature checks. No camera, microphone or screen capture was started. |
| CPU and RAM | [Resource policy](../crates/creator-resources/src/lib.rs) detects available parallelism and platform memory, applies Performance limits and caps memory against current availability. The animation dispatcher reduces threads during interactive work. CC-152 limits parallel segments by threads, memory, GPU allowance, work pieces and an eight-worker ceiling. Allocation is set at launch. |
| Animation acceleration | Linux ManimGL probes NVIDIA telemetry and verifies a real isolated OpenGL readback. CPU mode disables this route. Software EGL remains the fallback. Community rendering takes the CPU route. CUDA and MLX availability alone cannot qualify OpenGL. |
| Video analysis | [Worker backends](../crates/creator-accelerate/src/) dynamically load supported libraries. Linux and Windows use host CUDA driver and cuBLAS locations. Mac checks a signed application bundle and Frameworks/libmlxc.dylib. CPU scoring remains available. Several general compute entry points still return pending, including CC-132, CC-135 through CC-141 and CC-144/145. Worker code covers specific operations only. |
| Export | [CC-214](../crates/creator-delivery/src/cc_214.rs) considers CPU encoders, NVIDIA NVENC and Apple VideoToolbox among other candidates, with optional acceleration for scaling. Linux FFmpeg advertised CUDA, VAAPI, QSV, DRM, OpenCL, Vulkan and AMF, plus NVENC encoders. Listing a codec does not exercise the hardware. |

The [NVIDIA Windows guide](https://docs.nvidia.com/cuda/cuda-installation-guide-microsoft-windows/index.html) lists supported versions including Windows 10 22H2 and specific Windows 11 releases. Check actual driver capability and retain CPU mode. Review the [Windows DLL search rules](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-search-order) for transitive dependencies. [NVIDIA video codecs](https://docs.nvidia.com/video-technologies/video-codec-sdk/13.0/ffmpeg-with-nvidia-gpu/index.html) and [Apple VideoToolbox](https://developer.apple.com/documentation/videotoolbox) have separate media requirements. The [MLX installation guide](https://ml-explore.github.io/mlx/build/html/install.html) lists a macOS 15 requirement for the current Python package. This project [pins MLX-C 0.4.1 and MLX 0.30.1](../../tools/ci/stage-mlx.sh). Verify that native pair and Metal resources independently on macOS 14 and keep the baseline usable without them.

### Existing checks and results

- Linux preview build and PATH-disabled desktop self-check passed. The latter located the editor workers with the feature limits above. The final desktop SHA-256 was `541d632de11d26c7ea6509b43fd36863fd28d6f149548fd5218ebcaf4b771ccf`.
- Linux ldd covered the editor, five workers, both media programs and both interpreters. No unresolved direct or transitive links were reported there. Static readelf inspection covered 411 shared-object candidates in both packs. Dynamic loading and optional imports still need native exercises.
- The desktop, render, analysis, animation and MLX worker target checks passed for Windows x86-64 GNU and Apple Silicon. Windows capture passed separately. Apple capture stopped as described above. Checks used the existing Zig cross-compiler wrappers, llvm-ar-21 and the 14.0 Apple deployment target. Cross-compilation checks do not link or launch native applications.

From prod, with the existing cross-toolchain environment where applicable, the relevant commands were

```sh
cargo metadata --locked --offline --format-version 1 --no-deps
cargo build --locked --offline --profile preview -p creator-desktop
XDG_CONFIG_HOME=/tmp/nex-audit/profile PATH=/nonexistent target/preview/creator-desktop --self-check
cargo +stable check --locked --offline --profile preview -p creator-desktop -p creator-render -p creator-animation -p creator-mlx -p creator-analysis --target aarch64-apple-darwin --target x86_64-pc-windows-gnu
cargo +stable check --locked --offline --profile preview -p creator-capture --target x86_64-pc-windows-gnu
cargo +stable check --locked --offline --profile preview -p creator-capture --target aarch64-apple-darwin
```

## Progress for each task

Both CC-55 and CC-11 remained partial. Each task had the following workspace counts before and after. No human acceptance was recorded.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 60 | 60 | 0 |
| Remaining | 180 | 180 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| CC-55 guide display | Unmeasured | Unmeasured | No benchmark |
| CC-11 runtime audit | Unmeasured | Unmeasured | Audit only |
