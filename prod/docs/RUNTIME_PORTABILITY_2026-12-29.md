# Animation Studio and local runtimes · 2026-12-29

The Linux preview supports local script authoring. A fully portable three-platform application is still pending. This report supplements the [prior authoring evidence](MANIM_AUTHORING_2026-12-29.md). CC-153 moved from Remaining to Partially implemented. All other categories stayed unchanged. Human UAT is pending. No installers, new test cases, shortcuts or paid retries were added.

## CC-147 · Manual and ChatGPT · Partial

In [Animation Studio](../apps/creator-desktop/src/ui.rs), select **Manual**, paste a ManimGL 1.7.2 script using `manimlib`, then select **Render preview**. The [desktop dispatcher](../apps/creator-desktop/src/main.rs) runs existing local syntax inspection on an uninspected script. One scene selects automatically. Multiple scenes require choosing a class before rendering. Manual blocks generation and transcript requests. Switching tabs resets sharing choices and keeps the draft and last successful preview. ChatGPT still requires explicit cloud consent.

Both tabs share the [CC-52 viewer](../crates/creator-ui/src/cc_052.rs). For a graphics-only preview the verified scene movie temporarily becomes the viewer source, including on an empty timeline. The editor retains its prior state and selection. For video overlays, the existing proxy viewer plays the selected row and verified alpha samples follow its playhead. The graphics-only timer and separate seek actions were removed. The temporary source does not grant project access or become a media item until placement. See [project state](../../docs/PROJECT_STATE_PERSISTENCE.md).

In the earlier isolated Linux preview with OpenAI off, copied and pasted the existing Title template, used Save & preview, and observed 120 frames at 60 fps. Scrubbing to 0.466 s showed the partially written title. Switched tabs during playback, dragged a corner to 60%, repositioned and added a new Graphics layer. Editor playback showed the placed title. The existing CC-52 navigation doctest passed. No new video overlay, cloud generation or native Windows/macOS run was qualified here. The Windows and macOS isolated renderers and non-Python asset archival remain outstanding.

### Render progress, local library and quality

The Script library tab beside ChatGPT and Manual stores pasted Python from both Manual and Advanced in the local SQLite library. Save to library records the title and use case. In a private app profile, the description, title, engine and Python were recovered after restart. Selecting an item did not run Python. The first version lists the newest 1,024 items. See the [local schema and limits](../../docs/PROJECT_STATE_PERSISTENCE.md). No keyboard binding changed.

- **CC-149**. The [worker](../crates/creator-animation/src/cc_149.rs) drains output in fixed blocks, retains only approved error categories and numeric hints and reports deadlines separately. A line number is available when a traceback identifies staged source. Missing or unfamiliar exceptions can still give generic guidance. Settings → Logs records phase and quarter-progress updates in session context and stores errors according to log preferences. Fast phases may complete between 250 ms UI refreshes. Frame hints do not authorize a result.
- **CC-152**. The [GL adapter](../crates/creator-animation/src/cc_152.rs) uses the pinned engine's timing pass and counts submitted frames. ETA covers drawing. Runtime verification, scene planning and final validation have no reliable upfront duration. Dynamic scripts may run different branches between planning and rendering. The editor plays a verified movie after rendering. Playing incomplete frames would require buffered, independently validated output and underrun handling.
- **CC-155**. The [verifier](../crates/creator-animation/src/cc_155.rs) binds the quality flag into each receipt. The desktop selects up to 768 pixels on the long edge and 15 fps for standard integer-rate drafts, reducing to 480 pixels with a small resource grant. Fractional profiles retain their approved conform behavior. Timing passes execute scene construction twice inside the restricted environment. The original job ran at 1920×1080 and 60 fps on software EGL with a 300-second worker deadline. No final cause was established for the original failed job.
- **CC-156**. [Placement](../crates/creator-animation/src/cc_156.rs) requires a final receipt. Deploy rerenders a draft at project quality with a 1,800-second worker deadline. A verified draft remains visible during that operation. The built-in Title scene deployed onto a new Graphics layer. FFprobe reported 120 frames, 1920×1080, 60 fps and 2 seconds. The two supplied long scenes were checked through draft playback only. Video-layer placement and physical input latency were not requalified.

### CC-153 · Independent Manim Community renderer · Partial

The [adapter](../crates/creator-animation/src/cc_153.rs) uses its own locally staged 0.22.1 environment, CLI capability probe, Cairo and a transparent MOV output profile. Manual suggests the engine from the import and exposes an explicit selector. Project output settings apply after module initialization. The same isolation, hashing, normalization, verification and proxy viewer serve both engines.

| Linux desktop operation | Observed result |
| --- | --- |
| Manual paste of supplied ManimGL Python section | 1,147 ARGB frames, 768×432 at 15 fps, 76.467 seconds of video. Preview played. |
| Manual paste of supplied Community scene | 952 ARGB frames, 768×432 at 15 fps, 63.467 seconds of video. Preview played. |
| GL Title with Community selected | Rejected before execution. The UI and stored SCENE_FAILED event identified the import mismatch and suggested ManimGL. |

These are video durations and frame counts. There was no comparable performance benchmark. The GL script draws an opaque full-frame rectangle. Alpha-capable output alone does not remove that background. Outstanding work includes real transparency edge qualification, image sequences, managed optional TeX and both native workers. The local packs are ignored preview build outputs. The scripts and rendered user media are outside the repository.

## CC-157 · Saved settings · Partial

[AI settings](../apps/creator-desktop/src/ui/settings.rs) distinguish a saved key reference, a verified model and a session estimate. The [broker](../crates/creator-broker/src/cc_157.rs) uses a fixed OS account reference. The app migrates a valid legacy model ID and stores it with the reference. An independent table stores the USD budget and average USD per million tokens. One background write runs at a time and pending edits coalesce. A normal quit waits for pending writes. Empty fields clear their saved value. Only counters and cloud consent reset each session. No settings are embedded in project history.

Verified in a private Linux profile that `15.00` and `2.25` survived restart with OpenAI off, along with the migrated profile indicator and model. These were example amounts in the private profile. No personal budget was assigned, no secret was copied and no live key check was run. A saved profile cannot guarantee that the OS vault still has the entry. A missing entry is reported on use. The screenshot corresponds to the [broker mapping](../crates/creator-broker/src/cc_158.rs) for `credit_balance_exhausted`. [OpenAI recommends identifying the paying account](https://developers.openai.com/api/docs/guides/error-codes/). The local estimate has no effect on [API billing](https://platform.openai.com/settings/organization/billing/overview). Self-hosted profiles, broader capability negotiation and vision selection remain outstanding.

Credential interfaces reviewed include [Microsoft Credential Manager](https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew), [Apple Keychain](https://developer.apple.com/documentation/security/keychain-services) and [Linux Secret Service](https://specifications.freedesktop.org/secret-service/latest/).

## CC-11 · Runtime inventory and media tool resolution · Partial

The point-in-time inventory covered 2,027 of 2,027 tracked files. The working checkout had 2,035 regular files including 1,882 text files and 153 binaries. Additional directories contained 65,914 files in prod/target, 18,047 in .ci-cache, 2,840 in .git and 830 in tmp_vendor. The scan covered 89,666 regular files with no reported read errors and skipped two sockets. Text was screened for runtime and platform references. Binary enumeration does not establish runtime behavior. Build output changed after the inventory.

[Media tool resolution](../crates/creator-probe/src/local.rs) now selects the FFmpeg and FFprobe pair beside the executable in the editor, proxy generation, streaming, rendering, verification, animation sandbox, capture and delivery. The resolver rejects nonregular entries, Windows reparse points, nonexecutable Unix files and caller-supplied paths. A partial pair blocks fallback. Only unstaged Linux Cargo development can use /usr/bin when the pair is absent. OpenImageIO remains optional. Tool selection checks placement and file type. Full installed binary integrity enforcement still requires the package inventory.

The existing Linux payload supplied both executables. Their copies under target/preview matched the payload manifest. The local ManimGL 1.7.2 pack under target/preview/runtimes/linux-x86_64 matched its SHA-256 pin and file manifest. This is local build output, excluded from source control and removed by a clean build. The development pin does not certify publisher identity. Self-check passed with PATH disabled. Its animation worker is diagnostic only. The local renderer was exercised separately through the desktop.

| Target | Evidence and open work |
| --- | --- |
| Linux x86-64 | Desktop and native workers built. The sandbox uses systemd scopes, Bubblewrap, prlimit, system libraries and software EGL. Capture can need ALSA, PulseAudio and PipeWire. Speech support was unavailable in the self-check. No clean-machine certification. |
| Windows 10/11 x86-64 | GNU target compile checks passed for desktop, render, analysis and capture. No native launch or signed dependency checks. CC-150 isolation and the corresponding ManimGL pack remain required. |
| macOS 14+ Apple Silicon | Desktop, render and analysis target checks passed with a 14.0 deployment target. Capture stopped at apple-cf because the Linux host lacks the Swift bridge tools. CC-151 isolation and native ManimGL assets are pending. The deferred package script still defaults to 15.0. Verify every native library and optional helper on macOS 14 before claiming that minimum. |

[Hardware routing](../crates/creator-accelerate/src/) retains explicit Performance settings, device detection and CPU fallback. CUDA/cuBLAS support and hardware video codecs have separate prerequisites. MLX-C/Metal is an optional helper with version-specific system requirements. No new GPU path was added to the isolated software renderer. The Performance budget bounds verification work and preview samples. No CUDA, MLX, native driver, or cross-device performance claims follow from compile checks.

References include [NVIDIA CUDA for Windows](https://docs.nvidia.com/cuda/cuda-installation-guide-microsoft-windows/index.html), [NVIDIA video codecs](https://docs.nvidia.com/video-technologies/video-codec-sdk/13.0/ffmpeg-with-nvidia-gpu/index.html), [MLX installation](https://ml-explore.github.io/mlx/build/html/install.html), [VideoToolbox](https://developer.apple.com/documentation/videotoolbox), [Apple bundle layout](https://developer.apple.com/documentation/bundleresources/placing-content-in-a-bundle) and [Windows DLL search](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-search-order).

The repeated Linux self-check with PATH disabled located the sibling media tools and workers. Inspection with `ldd` covered the editor, capture, render, analysis, animation, FFmpeg, FFprobe and both CPython executables. The desktop links ALSA. Capture also links PulseAudio and PipeWire. The isolated renderer needs host namespaces, systemd, fonts and graphics libraries. The Linux runtime is not a self-contained distribution. The development packs cannot substitute for native Windows or macOS builds. [Microsoft AppContainer](https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation) and [Apple App Sandbox](https://developer.apple.com/documentation/security/app-sandbox) are the relevant native isolation boundaries. The corresponding CC-150 and CC-151 functions still return pending. Native helpers, package signing, driver qualification and native OS runs remain outstanding.

## Verification

Used the existing project commands and preview profile from prod, with the existing cross-compiler wrappers for the target checks. The Apple capture check reported a missing Swift bridge build executable. Existing unused-code warnings remain on cross targets.

```sh
cargo build --locked --offline --profile preview -p creator-desktop -p creator-capture -p creator-analysis -p creator-render
PATH=/nonexistent target/preview/creator-desktop --self-check
cargo test --locked --offline --profile preview -p creator-ui --doc apply_viewer_navigation
cargo +stable check --locked --offline --profile preview -p creator-desktop --target aarch64-apple-darwin --target x86_64-pc-windows-gnu
cargo +stable check --locked --offline --profile preview -p creator-render -p creator-analysis --target aarch64-apple-darwin --target x86_64-pc-windows-gnu
cargo +stable check --locked --offline --profile preview -p creator-capture -p creator-render -p creator-analysis --target x86_64-pc-windows-gnu
cargo run --locked --offline --profile preview -p creator-plan -- --write
```

### CC-147 · Progress and performance

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 59 | 0 |
| Remaining | 181 | 181 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Preview playback and seek | Unmeasured | Unmeasured | No comparable benchmark |

### CC-157 · Progress and performance

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 59 | 0 |
| Remaining | 181 | 181 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Save and restore settings | Unmeasured | Unmeasured | No comparable benchmark |

### CC-11 · Progress and performance

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 59 | 0 |
| Remaining | 181 | 181 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Resolve media runtime | Unmeasured | Unmeasured | No comparable benchmark |

### CC-149 · Progress and performance

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 59 | 0 |
| Remaining | 181 | 181 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Restricted worker diagnostics | Unmeasured | Unmeasured | No comparable benchmark |

### CC-152 · Progress and performance

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 59 | 0 |
| Remaining | 181 | 181 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| GL timing and frame reporting | Unmeasured | Unmeasured | No comparable benchmark |

### CC-155 · Progress and performance

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 59 | 0 |
| Remaining | 181 | 181 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Draft verification | Unmeasured | Unmeasured | No comparable benchmark |

### CC-156 · Progress and performance

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 59 | 0 |
| Remaining | 181 | 181 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Draft to final placement | Unmeasured | Unmeasured | No comparable benchmark |

### CC-153 · Progress and performance

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 60 | +1 |
| Remaining | 181 | 180 | −1 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Community render and verification | Unmeasured | Unmeasured | No comparable benchmark |


### CC-147 · Script library and stale preview follow-up

The [Animation Studio view](../apps/creator-desktop/src/ui.rs) now offers **ChatGPT**, **Manual** and **Script library** at the same level. The local list can be browsed during a render. **Save to library** edits the current script's title and use case. **Open** retrieves that script in Manual. Chat prompts do not enter the library. There is no database migration. Previously pasted Advanced scripts that were never saved must be opened or pasted again for the library to see them.

The [desktop dispatcher](../apps/creator-desktop/src/main.rs) detaches the prior animation from the shared viewer when the source changes, cancels its decoder and returns the parked editor viewer. Overlay playback stops without changing timeline clips. The CC-147.04 last-good preview applies to the same script during verification and deployment. Replacing the source clears stale playback and placement controls immediately, as requested in UAT.

In the isolated Linux preview, opened the saved Title script in Manual, rendered it, switched to ChatGPT → Advanced and pasted the supplied ManimGL scene over it. The Title frame, completed playhead and deployment controls disappeared. The new script appeared in Script library. Saved a title and use case, then opened it in Manual. Windows x86-64 and macOS ARM64 desktop compile checks passed. Native execution on those hosts and video-overlay playback were not requalified. No shortcuts, tests or installers were added.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 60 | 60 | 0 |
| Remaining | 180 | 180 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Switching scripts and releasing the viewer | Unmeasured | Unmeasured | No benchmark |

### CC-156 · Animation deployment feedback

[Animation Studio](../apps/creator-desktop/src/ui.rs) switches to a deployment view showing the intended placement and project profile. This addresses the UAT request to hide the video only during deployment. The [editor](../apps/creator-desktop/src/main.rs) pauses the existing transport and retains the last verified preview for cancellation or failure. Preview renders of the same script still show the previous verified picture per CC-147.04. A successful placement returns to the editor.

The screen follows the existing worker phase updates. Render estimates use reported frames and elapsed drawing time. [Placement](../apps/creator-desktop/src/session.rs) counts bytes in the existing copy and digest loop. The display uses a moving activity indicator during stages without a known total. Estimates apply to the current measured operation and exclude later checks and timeline writes. The counters are transient. Project data, shortcuts, rendering profiles and hardware selection are unchanged.

Verified in the isolated Linux preview built with `cargo build --locked --offline --profile preview -p creator-desktop`. Reopened Title from Script library, clicked Deploy during playback, observed the view switch, then stopped and recovered the paused preview at 0.350 s. Retried deployment to a new Graphics layer. The view showed the project profile (1920 × 1080 at 60 fps), frame counts and render ETA, then file placement. The studio closed, the editor confirmed the edit and the two-second clip played on Graphics 2. This was the built-in Title example. Long user renders, placement failures and overlay placement were not exercised in this check.

The existing preview-profile cross checks for `aarch64-apple-darwin` with macOS deployment target 14.0 and `x86_64-pc-windows-gnu` passed with warnings about unused Linux-specific code and unnecessary mutability. Native rendering on those platforms remains unverified. No new tests or installer work.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 60 | 60 | 0 |
| Remaining | 180 | 180 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Deploying an animation | Unmeasured | Unmeasured | No benchmark |

### ManimGL parallel rendering · CC-147, CC-149, CC-152 and CC-155

This change extends the earlier [animation authoring work](MANIM_AUTHORING_2026-12-29.md). All four tickets remain partial. The status counts below apply before and after each ticket.

- [CC-147](../apps/creator-desktop/src/main.rs) plays contiguous verified chapters through the editor transport for a new standalone preview. It carries the playback position into the finished movie. The [studio](../apps/creator-desktop/src/ui.rs) reports frames, verified chapters, workers, renderer and reuse. Estimates use completed sections and can vary considerably. Same-source retries retain the existing picture. Video overlays wait for the final verified result. Deployment continues to show the dedicated progress screen.
- [CC-149](../crates/creator-animation/src/cc_149.rs) gives the Linux probe and renderer access to the selected NVIDIA character device and control node. This exposes the driver to the isolated script. No host display socket is required. Worker scopes share the job's resource allowance and cancellation. Driver memory is a scheduling estimate, with no hard VRAM quota. Device denial evidence and confinement qualification remain open.
- [CC-152](../crates/creator-animation/src/cc_152.rs) checks NVIDIA device load, available VRAM and a real isolated EGL framebuffer readback. CPU mode avoids the device grant. Failed GPU attempts can retry with software EGL. Rayon worker slots depend on the current Performance limits, process capacity, available RAM, image dimensions, device memory and chapter count, capped at eight. Recording or export reduces the CPU allowance. Single-file, integer-rate scenes with 2–32 distinct chapter calls can replay their prefixes in skip mode without a separate duration pass. The first chapters get playback priority and one worker starts the longest prefix early when at least three workers are available. Eligibility is conservative but static analysis cannot establish equivalence for arbitrary Python. Unsupported layouts run serially. Native Windows and macOS execution still depends on CC-150/151 and their qualified runtime packs. Other output modes remain open.
- [CC-155](../crates/creator-animation/src/cc_155.rs) checks individual transparent movies and the assembled frame count, timing and format. Only the final result receives placement authority. The [in-memory cache](../crates/creator-contracts/src/domain.rs) stores at most 64 verified compressed sections within 512 MiB and the Performance cache allowance. The key includes project, engine pin, backend, target, quality, scene and source dependencies. Earlier edits invalidate later sections. Some edits conservatively invalidate the whole scene. General dependency qualification, color and alpha edge checks remain outstanding.

References for the platform decision include [NVIDIA EGL](https://developer.nvidia.com/blog/egl-eye-opengl-visualization-without-x-server/), [NVIDIA telemetry](https://docs.nvidia.com/deploy/nvidia-smi/index.html), [Mesa software rendering](https://docs.mesa3d.org/envvars.html), [ManimGL skip behavior](https://github.com/3b1b/manim/blob/v1.7.2/manimlib/scene/scene.py), [Microsoft isolation](https://learn.microsoft.com/en-us/windows/security/book/application-security-application-isolation) and [Apple helper isolation](https://developer.apple.com/documentation/xcode/embedding-a-helper-tool-in-a-sandboxed-app).

Checks from prod used `cargo build --locked --offline --profile preview -p creator-desktop` and `cargo +stable check --locked --offline --profile preview -p creator-desktop --target aarch64-apple-darwin --target x86_64-pc-windows-gnu` with macOS deployment target 14.0 and the existing cross compiler wrappers. Both passed with warnings on cross targets. JIRA index check passed. No new tests, installer, shortcut, cloud request or human acceptance.

Linux x86-64, i9-11950H, 16 logical threads, 125 GiB RAM, NVIDIA RTX A3000 Laptop GPU, driver 595.112.07, six workers. Working tree on c50f7c7afb44141f6a5b78b04b1d363c38743b03, preview binary SHA-256 0c6cd0333f14fd8117b871bbc5fd35caf12988bf1f1af4156367b3a6c553ca58. In a disposable Xvfb session, ran `target/preview/creator-desktop`, Ctrl+Shift+G, Script library, Business reasoning, Render preview twice. Script SHA-256 6db09efb52b2a73618eaa25b1bae313afd7bfd599a608750a7f9fa80b8eaae26. Observed playback during rendering at 34 seconds, then sections 2 and 3 and the complete viewer around 42 seconds into the scene. Both outputs matched the prior preview's 1,147 frames, 768 × 432, 15 fps and 76.466667 s with `ffprobe -v error -show_entries stream=duration,nb_frames,width,height,r_frame_rate -of compact scene.mov`. Pixel identity, partial-edit reuse, native Windows/macOS runtime and smoothness under contention were not measured.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 60 | 60 | 0 |
| Remaining | 180 | 180 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| CC-147 / 149 / 152 / 155 preview pipeline | No comparable pre-change measurement | One observation per cache state below | No before/after benchmark |

Staging directory birth to final verification file modification via `stat -c '%w %y %n' . scene.mov verify` on 2026-12-29 CST. Empty chapter cache 12:58:55.271639249 to 13:00:02.253874392 (66.98 s). Same session with all seven reused 13:00:12.104761907 to 13:00:19.573676621 (7.47 s). One sample each, no aggregation or OS cache flush. These intervals exclude final preview sample loading and presentation.

### CC-153 · Parallel Community preview on Ubuntu 26.04

The supplied BusinessReasoning script was opened in Manual mode in an
isolated editor profile using the preview build described in
[the runtime report](PORTABLE_RUNTIME_DELIVERY_2026-12-29.md). The Cairo
renderer launched six concurrent Python workers, played verified sections
during the render and reported six verified sections. The assembled movie
played through the editor preview with a displayed duration of 01:03.466,
consistent with the earlier serial preview. No pixel comparison or timing
benchmark was performed.
