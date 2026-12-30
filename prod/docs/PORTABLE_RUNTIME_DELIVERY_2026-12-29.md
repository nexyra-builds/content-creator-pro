# Portable desktop runtime and hardware qualification · 29 December 2026

## CC-11 and CC-12 · Delivery

The desktop runtime includes **ManimGL 1.7.2** and **Manim Community 0.22.1**. Each uses a separate CPython directory, dependency lock and SHA-256 pin. Manual mode selects the engine. The OpenAI brief targets ManimGL. The normal editor command remains `(cd prod && ./target/preview/creator-desktop --dev-unlimited-reports)`.

[Native staging](../../tools/ci/stage_runtime.py) consumes the editor, four workers, native media tools, optional compute libraries, brand assets and notices. It resolves the native library graph, checks architecture, records host imports and hashes the tree. [The Rust stager](../crates/creator-release/src/cc_011.rs) checks the supplied pack and its full file list. [Executable resolution](../crates/creator-probe/src/local.rs) checks installed worker, tool, pin and accelerator files against the inventory. The desktop uses native HTTPS for the existing provider request. A transport check does not establish API billing or access.

- Use a matching native build and fresh output folder. Pass `--binaries`, `--output`, `--cache`, `--target`, the full `--source-sha` and four-part `--version`. The optional `--cuda-runtime` folder supplies a matched cuBLAS and cuBLASLt pair and LICENSE. Only the build system needs the SDK inputs.
- With no prebuilt pack, [uv](https://docs.astral.sh/uv/guides/install-python/) 0.11.26 prepares private CPython 3.13.14 and installs the [ManimGL lock](../../tools/ci/manimgl-1.7.2.requirements.txt) and [Community lock](../../tools/ci/manim-0.22.1.requirements.txt) using required hashes. Native package builds can require Cairo, Pango and compiler headers. The ManimGL lock was generated with `uv --no-config pip compile --python-version 3.13.14 --universal --no-header --no-annotate --generate-hashes` from manimgl 1.7.2, mapbox-earcut 1.0.3, setuptools 80.10.2 and audioop-lts 0.3.1. A supplied pack needs its own verified inventory. A corrupt pack fails staging.
- Build on [Ubuntu 22.04](https://packages.ubuntu.com/jammy/libc6) and [26.04](https://packages.ubuntu.com/resolute/libc6) independently. Supply the completed 26.04 tree as `--ubuntu-26-runtime` on the 22.04 build. The launcher uses the 22.04 tree on 22.04 and 24.04 and selects 26.04 on Ubuntu 26+ with glibc 2.43+. Each tree keeps its own editor, workers and private libraries. Matching files can share storage through hard links. The launcher checks the chosen inventory and desktop digest. It rejects Ubuntu hosts below glibc 2.35.
- [OpenCV build selection](../../tools/ci/opencv.cmake) uses the native compiler on each Ubuntu release. Jammy uses CPAL's ALSA playback with matching speaker IDs because [PipeWire 0.3.48](https://packages.ubuntu.com/jammy/libpipewire-0.3-0) predates the [sized stream clock API](https://docs.pipewire.org/group__pw__stream.html). Portal capture keeps the host PipeWire service. The 22.04 build used newer PipeWire and SPA development headers via PKG_CONFIG_PATH to compile the pinned Rust bindings against the Jammy library. No host driver or daemon ships with the payload.
- Windows staging targets MSVC x64, walks [PE imports](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format) with dumpbin and selects [redistributable VC libraries](https://learn.microsoft.com/en-us/cpp/windows/redistributing-visual-cpp-files?view=msvc-170) from VCToolsRedistDir. Apple staging targets arm64, rejects translated builds, checks macOS 14 minimum versions and uses the existing Mach-O relocation logic. Pinned Python libraries must already be relocatable. The optional native MLX helper needs separate macOS 14 validation. [MLX Python requirements](https://ml-explore.github.io/mlx/build/html/install.html) do not establish native helper compatibility.

## CC-149, CC-132 and CC-214-sub-1 · Runtime use

The Linux sandbox mounts the staged libraries read-only. It needs user namespaces, graphics and a systemd user session. The preview supplies Bubblewrap on Jammy and uses the system profile on newer Ubuntu releases. Windows and macOS adapters still need native qualification. No unrestricted Python fallback was added.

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

## Resumed development preview · 29 December 2026

The working tree for this pass is based on `95e331f8ac7a03b1e124fd6db28e71c984a10d6d`. The staged source SHA identifies the base commit. Local edits were present. No installer, publication or human acceptance occurred.

- **CC-09 and CC-11**. [Portable development preview](../../.github/workflows/portable-preview.yml) builds on native Windows x64, Apple Silicon and two Ubuntu baselines. It uses pinned [vcpkg triplets](https://learn.microsoft.com/en-us/vcpkg/users/triplets/) for OpenImageIO and Apple FFmpeg. [Staging](../../tools/ci/stage_runtime.py) inspects the software codecs and platform capture devices, records available components and requires the filters and encoders used by the editor. The pinned CUDA libraries are optional at runtime. Platform graphics drivers, the OS audio and capture services, user permissions and a working desktop session remain host requirements.
- **CC-12, CC-69 and CC-149**. [PipeWire discovery](../workers/creator-capture/src/sources.rs) uses the inventoried pw-dump utility. [Linux confinement](../crates/creator-animation/src/cc_149.rs) uses the pinned [Bubblewrap 0.13.1](https://github.com/containers/bubblewrap/releases/tag/v0.13.1) build on [Jammy](https://manpages.ubuntu.com/manpages/jammy/man1/bwrap.1.html). [Noble](https://manpages.ubuntu.com/manpages/noble/man1/bwrap.1.html) and [Resolute](https://manpages.ubuntu.com/manpages/resolute/man1/bwrap.1.html) provide the required namespace controls through the system helper. Local policy can still deny user namespaces.
- **CC-84**. [Video import](UNIVERSAL_MEDIA_IMPORT.md) now covers additional camera, desktop, broadcast and elementary video files. The shared [FFmpeg demuxers](https://ffmpeg.org/ffmpeg-formats.html) use [descriptor input](https://ffmpeg.org/ffmpeg-protocols.html#fd) and real stream checks. The picker has no authority to grant access. ProRes and QuickTime Animation require CPU decoding even on machines with accelerated video hardware.
- **CC-143**. The Mac preview assembles a native app with a Resources inventory and relocated Frameworks. The existing [MLX staging script](../../tools/ci/stage-mlx.sh) accepts the preview path. A Developer ID build can include the helper, MLX-C, MLX and Metal shader resource. Default ad-hoc previews use CPU compute. No developer credentials were used. The preview carries purpose strings for [camera](https://developer.apple.com/documentation/bundleresources/information-property-list/nscamerausagedescription), [microphone](https://developer.apple.com/documentation/bundleresources/information-property-list/nsmicrophoneusagedescription) and [system audio](https://developer.apple.com/documentation/bundleresources/information-property-list/nsaudiocaptureusagedescription).
- **CC-150 and CC-151**. The [Windows adapter](../crates/creator-animation/src/cc_150.rs) uses a private [AppContainer](https://learn.microsoft.com/en-us/windows/win32/secauthz/implementing-an-appcontainer), explicit handles and a [job object](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects). The [Apple adapter](../crates/creator-animation/src/cc_151.rs) uses a [signed XPC service](../workers/creator-animation/src/scene_macos.m) with an independent App Sandbox. Its host transfers staged inputs through file descriptors. Only the service launches scene tools. The service monitors output sizes and stops the process group when its client disconnects. Denial of unrelated files and network access, driver compatibility, child containment, stop and failure recovery need native qualification. Untrusted scripts should wait for those checks.
- **CC-152**. The [ManimGL adapter](../crates/creator-animation/src/cc_152.rs) translates private inputs and output paths, checks native OpenGL framebuffer readback together with the CLI flags, and includes the renderer in the chapter cache identity. Worker limits consider threads, memory and the configured graphics budget. The [OpenGL context](https://github.com/moderngl/glcontext) remains necessary for ManimGL. A CPU preference limits scheduling and optional compute. It cannot force a software WGL or CGL provider on a system without one. Neither CUDA nor MLX supplies OpenGL.

### Checks and limitations

On Ubuntu 26.04 x86-64, built the preview with the existing OpenCV PiP and scrub features. Ran the existing desktop diagnostics with `PATH=/nonexistent` on a staged tree. `--self-check` reached the workers. Its animation response is diagnostic only. `--probe` and CPU `--analyze` handled the repository HD MP4 (1920 × 1080 H.264/AAC, 9 seconds, 36 sampled frames) and an existing cached Motion JPEG MOV (960 × 378, 77.067 seconds, 309 sampled frames). MOV `--media-frame` produced 5,184,000 bytes of offscreen output. The CPU and automatic `--performance` modes selected CPU. Device preference selected cuBLAS on the NVIDIA RTX A3000 Laptop GPU. No camera-original ProRes clip was available. These checks leave interactive playback, camera-original edits, export round trips and native hardware qualification open.

Rust `cargo +stable check --locked --offline --profile preview` covered desktop, animation, release, quality, analysis, render and MLX for aarch64-apple-darwin and x86_64-pc-windows-gnu with Zig C compilers. Windows capture also checked. Apple capture needs the Apple SDK. Cross-checks do not link Windows MSVC, exercise Swift capture or run native workers. The ManimGL CPython 3.13.14 wheel lock resolved in uv dry runs for arm64 macOS (60 packages) and x64 Windows (56 packages). Native installation, signing and launch remain unverified. Actionlint 1.7.12 reported one unknown runner label. [GitHub lists ubuntu-26.04](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), and lint passed when ignoring only that label. No hosted workflow was dispatched.

## Desktop dependency closure · 29 December 2026

This pass uses the working tree based on `333d0052e3e38e12ca12f9693e89ed3fad98a3bf`. The source SHA in the local inventory identifies the base commit. The local changes are uncommitted.

| Ticket | Change | Qualification remaining |
| --- | --- | --- |
| CC-09 | [Native preview workflow](../../.github/workflows/portable-preview.yml) installs build inputs on the runners and exports the Windows triplet using a native drive path. The protected default branch can use the existing Mac certificate, password and team secrets in a [temporary keychain](https://docs.github.com/en/actions/how-tos/deploy/deploy-to-third-party-platforms/sign-xcode-applications). | Run the native preview jobs including both Ubuntu builds. |
| CC-11 | [Staging](../../tools/ci/stage_runtime.py) includes the x64 [Visual C++ runtime](https://learn.microsoft.com/en-us/cpp/windows/redistributing-visual-cpp-files) together before pinning Python. It builds the [LLVM host OpenMP runtime](https://openmp.llvm.org/Building.html) from pinned source for Windows and macOS. | The Windows worker accepts only signed OpenMP. An unsigned development DLL leaves the bounded Rayon path active. Confirm Windows DLL resolution and Mac bundle loading on clean systems. |
| CC-12 | The Ubuntu builds include the Wayland client, X keyboard, cursor and input libraries plus dependencies loaded after startup. [Analysis](../workers/creator-analysis/src/batch.rs) loads GNU OpenMP through the [app inventory](../crates/creator-probe/src/local.rs). A missing or invalid library leaves the bounded CPU pool available. | Check the combined launcher and GUI on 22.04 and newer desktops. Drivers, PipeWire and desktop portals remain host services per CC-12.04. |
| CC-143 | Apple Silicon previews stage the [MLX](https://ml-explore.github.io/mlx/build/html/install.html) worker, MLX-C 0.4.1, MLX 0.30.1 and colocated Metal kernels. The native loader requires a verified [Apple signature](https://developer.apple.com/documentation/xcode/creating-distribution-signed-code-for-the-mac). Ad hoc previews use CPU analysis. | Verify signed activation on M1 with macOS 14, Metal readback and fallback after a failed probe. |
| CC-149 | Both Ubuntu trees include Bubblewrap. The [sandbox](../crates/creator-animation/src/cc_149.rs) uses the verified private helper on Jammy or when the newer system helper is absent. Newer desktops retain the installed AppArmor profile when present. | Confirm namespace permissions, service limits and isolation on each desktop. A policy denial stops rendering. |
| CC-152 | The [Windows adapter](../crates/creator-animation/src/cc_152.rs) selects a hash-pinned [Mesa LLVMpipe pair](https://docs.mesa3d.org/drivers/llvmpipe.html#windows) only inside the private Python copy. CPU jobs use the software driver. A native renderer launch failure retries the framebuffer probe once under the same AppContainer restrictions. | Verify native WGL and software rendering on Windows, CGL on macOS and actual end-to-end animation export. |

### Local checks

- Ubuntu 26.04 x86-64, preview profile with OpenCV PiP and scrub enabled. Staged `target/portable-333-full` from the rebuilt editor and workers, the prebuilt private CPython 3.13.14 and ManimGL 1.7.2 pack, x64 OpenImageIO and bundled CUDA 12 cuBLAS. The inventory has 21,799 files. Its SHA-256 is `85d2e343ecb8f05ef3d127fac8eac13e6e07e64af98f849c4ee2c1ef13876a36`. The ManimGL CLI capability check ran during staging. The pack emitted a pkg_resources deprecation warning.
- `ldd -r` reported no missing libraries or symbols for the desktop, four workers, FFmpeg, FFprobe, oiiotool and Bubblewrap. With `PATH=/nonexistent`, the staged editor passed `--self-check`, `--probe` and `--analyze --cpu` on the repository H.264 MP4 and a cached MJPEG MOV. Both analyses reported GNU OpenMP with up to five workers. MOV frame extraction produced 5,184,000 bytes. The worker diagnostic reports speech unavailable and does not render a scene.
- `--performance` selected CPU for CPU and Auto, and CUDA with cuBLAS on the RTX A3000 Laptop GPU for Prefer Device. [NVIDIA driver compatibility](https://docs.nvidia.com/deploy/cuda-compatibility/minor-version-compatibility.html) still applies. A successful compute probe covers that operation only.
- uv 0.11.26 dry runs resolved the hash-locked dependencies for Windows x64, Apple Silicon and the glibc 2.35 target. Linux uses a source build for ManimPango on the runner. The Windows Mesa archive matched its SHA-256. PE inspection showed the x64 pair imports each other or OS DLLs. The LLVM, MLX and MLX-C source archives matched their recorded hashes.
- Rust cross-checks passed for ARM64 macOS and x64 Windows GNU including the desktop, animation, analysis, rendering and MLX code. Windows capture also passed. Native MSVC linking, Apple SDK capture, clean-machine launch, actual hardware and user acceptance remain open. No installers, new tests or comparative benchmarks were produced.

All six tickets were partial before and after this pass. Each has the same zero change to the register.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| Code completed to JIRA spec/req. | 53 | 53 | 0 |
| Partially implemented | 64 | 64 | 0 |
| Remaining | 176 | 176 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| Total | 293 | 293 | 0 |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| CC-09 native preparation | Unmeasured | Unmeasured | Unknown |
| CC-11 dependency staging | Unmeasured | Unmeasured | Unknown |
| CC-12 library selection | Unmeasured | Unmeasured | Unknown |
| CC-143 MLX startup | Unmeasured | Unmeasured | Unknown |
| CC-149 sandbox startup | Unmeasured | Unmeasured | Unknown |
| CC-152 renderer selection | Unmeasured | Unmeasured | Unknown |


## CC-11, CC-152 and CC-153 · Two animation runtimes

The Ubuntu 26.04 staging run based on `cab9b60` included 31,114 files.
Both pinned interpreters passed the dependency checks and isolated CLI
probes. This used the previously built native executables. Native Windows
and macOS scene execution and the combined Ubuntu payload remain unverified.

The desktop preview built separately from the working tree with
`cargo build --profile preview --offline --locked -p creator-desktop` in
`prod`. The saved CPGImmersiveReasoning script ran from an isolated copy
of the local library in the Linux editor. With the existing accelerated
settings (78% CPU, 50% RAM) on the RTX A3000, six Python workers ran
concurrently. The editor showed verified sections during rendering and
then played a 20.533-second preview. That duration describes the movie.
No comparative timing benchmark was run.

### CC-11 · Apple Silicon interpreter staging

[Run 52683377257](https://github.com/nexyra-builds/content-creator-pro/actions/runs/52683377257/job/163042793351)
stopped in the CPython link check before building either engine. The pinned
uv 0.11.26 CPython 3.13.14 macOS arm64 distribution has eight internal
file links. The old comparison rejected valid links when the temporary
directory used an alias. Staging now resolves the temporary directory and
interpreter root before checking the resolved files. External targets,
directories, broken links and nonregular targets remain disallowed.

On Ubuntu 26.04, running the existing native staging command with
`TMPDIR=/var/run/user/$(id -u)` reproduced the line 166 failure at
`f1b5534`. After the path correction the same command staged 31,114 files
and the staged editor passed `--self-check` with `PATH=/nonexistent`.
This used the local preview executables, bundled CUDA option and x64-ccpro
media dependencies. The macOS arm64 dependency plan also resolved static
Cairo 1.18.6 with the pinned vcpkg revision for the Pycairo source build.
A native macOS run is still needed to verify linking and launch.

## Runtime dependency follow-up · 30 December 2026

- **CC-11 and CC-216** require the FFmpeg `lavfi` input device and the `color` and `anullsrc` filters during staging. Export preflight uses them to generate the requested picture and audio format.
- **CC-76** queries the active and locked properties of the desktop session over the system bus. Ubuntu must provide logind. If the session cannot be verified, scheduled starts stay blocked.
- **CC-152 and CC-153** use [pinned TeX Live packages](../../tools/ci/texlive-lock.json) in each private interpreter. Staging generates the English LaTeX format and includes dvisvgm, fonts and the default template packages. Additional languages, XeLaTeX and arbitrary packages are outside this subset. The staged pin changes when adding TeX. Existing authenticated packs and project files are left untouched.
- **CC-151** requires the signed Apple Silicon app bundle. The host and renderer are built for macOS 14. The service receives no network, editor or capture entitlements. Native launch, isolation, cancellation and hardware operation remain for Mac UAT. Rust cross-checks do not compile the Objective-C service.

On Linux x86-64, the staging checks found all 31 required filters, 12 encoders, 40 decoders, 28 demuxers and 6 muxers. The runtime stage produced a private LaTeX format for each existing engine pack. Both relocated packs passed the CLI probes and SHA-256 inventory checks. These checks did not exercise diagram rendering, scheduled recording or native Windows and macOS execution.
