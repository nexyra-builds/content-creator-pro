# ManimGL and OpenAI authoring · 2026-12-29

See [Desktop integration](#desktop-integration) for the current build, access requirements, ticket changes and verification. The first pass below records the earlier source-only baseline.

## Historical source-only pass

The local prod register covers 293 tickets. This pass changed source authoring and proposal review. The original [implementation register](IMPLEMENTATION_2026-12-29.md) records the earlier baseline. No new tests, shortcuts, installer work or human sign-offs were added.

## CC-147 · Graphics authoring · Partial

[Static inspection](../crates/creator-animation/src/cc_147.rs) now recognizes aliases, decorators and local subclasses, checks cancellation during parsing and reports a line and column. [Graphics](../apps/creator-desktop/src/ui.rs) offers a blank scene, title, folder or individual files, a relative-path picker and scene selection. The [editor](../apps/creator-desktop/src/main.rs) and [project worker](../apps/creator-desktop/src/session.rs) commit a reviewed source revision without changing the highlighted interval. The editor restores the project tree on reopen and source undo/redo.

The [contract](../crates/creator-contracts/src/domain.rs), [document validation](../crates/creator-core/src/cc_030.rs), [codec](../crates/creator-storage/src/cc_032.rs) and [export eligibility](../apps/creator-desktop/src/export.rs) keep editable source separate from rendered media. The [state inventory](../../docs/PROJECT_STATE_PERSISTENCE.md) records coverage and omissions. Folder import uses the Windows [file naming rules](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file) and [reparse point attribute](https://learn.microsoft.com/en-us/windows/win32/fileio/file-attribute-constants).

The project keeps one source tree with a selected class. The picker does not manage dependencies or non-Python assets. The desktop still needs pinned archive binding, isolated rendering, verified preview, placement and clip positioning. The worker self-check confirms the absence of processing. No Python was executed.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 55 | 55 | 0 |
| Remaining | 185 | 185 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Inspect and commit source | Unmeasured | Unmeasured | No benchmark |

## CC-158 · OpenAI proposal refinement · Previously CodeComplete

The [Responses adapter](../crates/creator-broker/src/cc_158.rs) requests a complete file preserving unrelated classes and helpers. The [editor](../apps/creator-desktop/src/main.rs) sends the chosen class only with explicitly shared code. [Review controls](../apps/creator-desktop/src/ui.rs) let users copy a diagnostic into Describe, choose whether to include the proposed code and request another revision without accepting it. The working file remains distinct from the proposal. Failure and cancellation retain the previous proposal. The provider does not receive folder contents automatically. The [broker notes](ANIMATION_BROKER.md) describe the workflow.

The existing status covers the adapter only. No live API call, OS credential transaction, rate-limit response, malformed stream, content preservation or interactive cancellation was verified. The complete CC-181 workflow remains open.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 55 | 55 | 0 |
| Remaining | 185 | 185 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Generate or refine an approved file | Unmeasured | Unmeasured | No benchmark |

## Existing checks

Commands ran from prod on Linux x86-64. The desktop built successfully. Both desktop cross-checks passed with the existing Zig C wrappers and LLVM archiver. Windows reported two unused mutable bindings in existing code. Cross-checks do not establish native runtime behavior.

```sh
cargo check --locked --offline -p creator-desktop
cargo build --locked --offline -p creator-desktop
cargo test --locked --offline -p creator-storage --test cc_035 --test cc_035_history --test cc_036
target/debug/creator-animation --self-check
MACOSX_DEPLOYMENT_TARGET=14.0 CC_aarch64_apple_darwin=/tmp/ccp-jira-30/aarch64-apple-darwin-cc AR_aarch64_apple_darwin=/usr/bin/llvm-ar-21 cargo +stable check --locked --offline -p creator-desktop --target aarch64-apple-darwin
CC_x86_64_pc_windows_gnu=/tmp/ccp-jira-30/x86_64-pc-windows-gnu-cc AR_x86_64_pc_windows_gnu=/usr/bin/llvm-ar-21 cargo +stable check --locked --offline -p creator-desktop --target x86_64-pc-windows-gnu
```

All six storage checks passed. These cover source relinking, historical compatibility, undo, portable transfer and rejection paths. They do not contain an animation-specific round trip. The worker returned `processing_available: false`. No compatible executable pack was identified. No runtime acceleration claim follows from text inspection, file I/O or build times.


## Desktop integration

### Using this build

1. Open **Animation studio** with the ring on the timeline toolbar or **Graphics → Create animation**. The default shortcut is **Ctrl+Shift+G** on Windows and Linux or **Cmd+Shift+G** on macOS. Choose **Title** or edit a named ManimGL scene and check syntax.
2. For cloud assistance, use [OpenAI Platform API keys](https://platform.openai.com/api-keys) in your project. [Project permissions](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform) must allow model lookup and generation on the chosen model. [API billing](https://help.openai.com/en/articles/8156019) is separate. In **Settings → AI** enable OpenAI for this session, paste a key, choose **Load models** and search the list or enter a model ID and choose **Test and save key**. Discovery and access checks read [model metadata](https://developers.openai.com/api/reference/resources/models/methods/list/). A successful lookup alone cannot confirm generation, streaming or tool support.
3. Describe the animation. Review the prompt and any optional source or range. **Send to OpenAI** sends the approved request with the app’s ManimGL 1.7.2 instructions. The timeline grant permits the selection reader. Timed words can be copied into the prompt for review. Images stay local. Review the proposed Python before **Use & save**.
4. Choose **Save & preview** for local code or **Use & preview** after reviewing a proposal. These choices save source to project history and run it locally. **Render preview** reruns the saved scene. Authored timing starts at the playhead. A highlighted range can use retiming, end trimming or a final-frame hold. The app asks separately before conforming integer native frames to a fractional delivery rate.
5. Review the verified preview. Choose **New Graphics layer** or select a video row. Drag the scene and resize it with a corner or the size slider. Use **Reset** to restore the original placement. **Add Graphics layer** and **Add video overlay** apply the transform on an independent Graphics row. **Insert full frame** is a separate video ripple edit and ignores overlay placement. Reopen an occurrence to edit its source. Equal-duration replacement requires an intact clip. Generated movies are silent. See the [persistence inventory](../../docs/PROJECT_STATE_PERSISTENCE.md) for project assets and recovery limits.

### Runtime and verification

The Linux development account has a local [ManimGL 1.7.2](https://pypi.org/project/manimgl/1.7.2/) runtime under the application configuration directory with CPython 3.13.14. The adjacent digest file pins the 18,406-entry SHA256SUMS manifest to `ad3a44e0175ce77912c0e648fa179df1ff16125c6eb7c1a580b1ba197fccdce7`. This is a development pin. Distribution and publisher provenance remain open. ManimGL receives CLI arguments as strings. The bootstrap converts the validated native FPS to an integer before camera setup. Headless EGL uses CPU rendering. Bounded Rayon work verifies runtime files using the Performance budget. The worker receives no host GPU device. CUDA and MLX are unqualified for this renderer.

The Linux path requires a [systemd user scope](https://www.freedesktop.org/software/systemd/man/latest/systemd-run.html), [Bubblewrap](https://manpages.ubuntu.com/manpages/noble/man1/bwrap.1.html), user namespaces, prlimit, system libraries and fonts, EGL, FFmpeg and [ffprobe](https://ffmpeg.org/ffprobe.html). The Windows [AppContainer](https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation) and [job object](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects) worker and the signed [macOS sandbox helper](https://developer.apple.com/documentation/security/app-sandbox) are still missing. Native rendering is blocked there. No installer or production runtime package was created.

* Built the Linux debug desktop with `cargo build --locked --offline -p creator-desktop`. Ran a private Xvfb session with the built-in Title. Confirmed Settings → AI, saved source, verified 120 frames at 1920 × 1080 and 60 fps, placed an overlay, saw Hello in the viewer and reopened the auto-saved .ccpro. An earlier build also exercised insertion, horizontal placement and interrupted-session recovery. The earlier runtime symlink was rejected. The managed project media path resolved recovery and portable save problems.
* Export preparation originally failed to freeze a project on this machine’s RAM-backed temporary volume. Animation preparation now stages on the configuration volume with a private directory (0700 observed). Export compares the frozen and active placement maps, verifies each final receipt, checks stream format, dimensions, rate and cut bounds and surfaces failures. The reopened title reached **Timeline prepared**. ffprobe reported H.264, 1920 × 1080, 60/1, 120 frames and 2.000 seconds for the prepared MP4. The title was visible in the decoded frame at 1.6 seconds. The destination chooser and final publication were not exercised.
* The isolated FFmpeg conform operation on the 60-frame 640 × 360 title delivered 60 ARGB frames at 30000/1001 with 60060 duration ticks at 1/30000. Range controls, replacement and mixed live footage still require end-to-end qualification.
* Ran the existing storage checks and both cross-target check commands listed in the historical section again. All six storage checks passed. Both cross-checks compiled the desktop, with an unused-mut warning on Windows. No native Windows or macOS runtime execution. No live API calls, paid generation, credential persistence checks or negative isolation probes. No new tests, shortcuts or UAT approvals.
* Ran `python3 tools/jira_index.py check` from the repository root and `cargo run --locked -p creator-plan -- --write` from prod. Reviewed the 293-ticket register and ownership map. The per-ticket tables allocate the single batch update in the order shown. The standalone diagnostic worker and broader broker workflow remain separate from this desktop path. CC-150, CC-151, the remaining broker operations and the CC-181, CC-212 and production gates remain open.

### Per-ticket accounting

#### CC-157 · Partial

Settings → AI offers masked OpenAI key entry, model listing and access verification, OS secret storage, local model preference and session-only cloud opt-in. Source and range grants are separate.

Complete self-hosted profile authorization, context and capability negotiation and selectable frames for verified vision providers.

[settings.rs](../apps/creator-desktop/src/ui/settings.rs), [main.rs](../apps/creator-desktop/src/main.rs), [cc_157.rs](../crates/creator-broker/src/cc_157.rs)

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 55 | 55 | 0 |
| Remaining | 185 | 185 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | ---: | ---: | ---: |
| Model discovery and access check | Unmeasured | Unmeasured | No comparable benchmark |

#### CC-158 · Previously code complete

OpenAI Responses streams reviewed ManimGL requests and read-only selection calls through CC-154 with billing disclosure, opt-in source, selected class and explicit proposal refinement. Failures retain the working file and prior suggestion. Image review stays disabled. Live API qualification outstanding.

Live generation and failure-path qualification are outstanding.

[cc_158.rs](../crates/creator-broker/src/cc_158.rs), [ui.rs](../apps/creator-desktop/src/ui.rs)

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 55 | 55 | 0 |
| Remaining | 185 | 185 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | ---: | ---: | ---: |
| OpenAI generation | Unmeasured | Unmeasured | No comparable benchmark |

#### CC-149 · Partial

Linux renders in Bubblewrap with private namespaces, read-only runtime and inputs, isolated scratch, clean environment, systemd resource scope and cancellable subprocesses.

Complete restricted-mount and effective cgroup qualification, including file, network and descendant-denial evidence.

[cc_149.rs](../crates/creator-animation/src/cc_149.rs)

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 55 | 56 | +1 |
| Remaining | 185 | 184 | -1 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | ---: | ---: | ---: |
| Worker launch | Unmeasured | Unmeasured | No comparable benchmark |

#### CC-152 · Partial

Authenticates the ManimGL 1.7.2 runtime file manifest in bounded Rayon workers, probes CLI flags, selects a named class, renders an ARGB movie using private EGL and converts string FPS to a typed integer. Fractional conform requires approval.

Complete capability records, separate opaque and transparent qualification, still and sequence output and remaining platform adapters.

[cc_152.rs](../crates/creator-animation/src/cc_152.rs)

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 56 | 57 | +1 |
| Remaining | 184 | 183 | -1 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | ---: | ---: | ---: |
| Scene render | Unmeasured | Unmeasured | No comparable benchmark |

#### CC-155 · Partial

Binds output IDs to project revision, source, runtime, video profile, timing and quality. Rechecks file digests, decodes frame stamps and durations before and after isolated normalization and publishes only verified frames.

Complete independent color and straight versus premultiplied edge qualification and dependency-aware cache binding.

[cc_155.rs](../crates/creator-animation/src/cc_155.rs)

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 57 | 58 | +1 |
| Remaining | 183 | 182 | -1 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | ---: | ---: | ---: |
| Movie verification | Unmeasured | Unmeasured | No comparable benchmark |

#### CC-156 · Partial

Verified silent movies support playhead insert, graphics overlay, range trim, retime or hold, equal-duration replacement and independent positioning. Project history retains source, pin digest, verification and occurrence links. Export checks final receipts and source format against the frozen timeline.

Complete frame versus recording attachment policies and optional separate scene audio. Qualify export across output settings.

[cc_156.rs](../crates/creator-animation/src/cc_156.rs), [session.rs](../apps/creator-desktop/src/session.rs), [export.rs](../apps/creator-desktop/src/export.rs), [domain.rs](../crates/creator-contracts/src/domain.rs), [cc_030.rs](../crates/creator-core/src/cc_030.rs), [cc_032.rs](../crates/creator-storage/src/cc_032.rs)

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 58 | 59 | +1 |
| Remaining | 182 | 181 | -1 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | ---: | ---: | ---: |
| Placement and export preparation | Unmeasured | Unmeasured | No comparable benchmark |

#### CC-147 · Partial

Graphics covers editable Python, static inspection, templates, review, last verified preview, Stop, source reopening and independent overlay positioning. Linux desktop placement and playback exercised.

Finish native rendering dependencies on Windows and macOS and bind imported non-Python resources to the archive.

[cc_147.rs](../crates/creator-animation/src/cc_147.rs), [main.rs](../apps/creator-desktop/src/main.rs), [ui.rs](../apps/creator-desktop/src/ui.rs)

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 59 | 0 |
| Remaining | 181 | 181 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | ---: | ---: | ---: |
| Graphics workflow | Unmeasured | Unmeasured | No comparable benchmark |


### CC-157 · AI settings presentation · Preview

The [AI page](../apps/creator-desktop/src/ui/settings.rs) centers the connection controls and session estimate in a responsive panel. It uses the [OpenAI Blossom](https://openai.com/brand/) from the official logo download. Switch OpenAI on and choose **Load models** to enable autocomplete. You can enter a model ID directly. The access badge changes after a successful model check. Switching off clears unsaved input and sharing grants while leaving the previously saved key in the OS credential store. Navigating away clears unsaved key text. A new project session starts with cloud access off.

The [desktop UI](../apps/creator-desktop/src/main.rs) sums the existing token totals for returned drafts, including revisions. Enter an average USD price per million tokens across input and output. The estimate equals reported tokens multiplied by that price divided by one million. The budget controls the meter only. Missing reports, failed and cancelled jobs and activity outside the returned drafts can cause the estimate to differ from actual charges. Session counters reset on restart. Budget and rate now persist in the local settings database. See the [updated verification report](RUNTIME_PORTABILITY_2026-12-29.md). No organization credentials, billing queries or new permissions are needed. **API usage** opens the [provider dashboard](https://platform.openai.com/usage).

Used the optimized Linux preview with `cargo build --locked --offline --profile preview -p creator-desktop` and `./target/preview/creator-desktop --dev-unlimited-reports` in a private display. Inspected both layouts, masked input, switch behavior and budget entry. No provider credentials were used. Live model discovery, key verification and costs after generation remain unverified. No new shortcuts, tests or project schema changes. CC-157 remains partial for the integration items already listed above.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 59 | 0 |
| Remaining | 181 | 181 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | ---: | ---: | ---: |
| AI settings display | Unmeasured | Unmeasured | No benchmark run |


## Animation studio update

The centered editor occupies 90 percent of the available width and height. Chat and source editing share the left column. The right side uses the verified silent animation samples. For a video target the existing editor transport drives the same proxy and timeline preview paths, including direct seeks, the Performance policy and available shard caches. The studio solos the chosen video row. The final composite respects higher video rows and gaps. Review the final mix on the timeline.

Playback starts when verification succeeds. A new source revision needs explicit approval to execute. Dragging and resizing only change the local display transform until placement or **Apply position**. The placement time stays anchored while scrubbing. Studio chat retains up to eight prompt and status pairs in memory. A follow-up includes code only with the corresponding sharing control enabled. Project history stores saved source, not the chat. See the [state inventory](../../docs/PROJECT_STATE_PERSISTENCE.md).

### CC-147 · Authoring · Partial

The studio in [ui.rs](../apps/creator-desktop/src/ui.rs) and [main.rs](../apps/creator-desktop/src/main.rs) combines editable source, the existing OpenAI request and review path, local render controls and a large preview. Diagnostics record job type, lifecycle and correlation without prompt, source or key contents. Live generation, Windows and macOS renderer integration and bundled non-Python resources remain open.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 59 | 0 |
| Remaining | 181 | 181 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Render and preview | Unmeasured | Unmeasured | No comparable benchmark |

### CC-156 · Placement · Partial

[Session changes](../apps/creator-desktop/src/session.rs) allocate independent Graphics rows. [The compositor](../apps/creator-desktop/src/export.rs) applies size, translation and target visibility. The [codec](../crates/creator-storage/src/cc_032.rs) reads legacy placement data. Frame attachment, separate animation sound and full export qualification remain open.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 59 | 0 |
| Remaining | 181 | 181 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Scrub, resize and place | Unmeasured | Unmeasured | No comparable benchmark |

### CC-55 · Shortcut · Partial

[The shared registry](../apps/creator-desktop/src/ui/settings.rs) supplies the editable chord and How-to Guide entry. The guide targets the new [ring](../apps/creator-desktop/src/icons.rs) in the timeline toolbar. Native accessibility integration remains open.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 59 | 0 |
| Remaining | 181 | 181 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Open studio | Unmeasured | Unmeasured | No comparable benchmark |

### Verification of the studio

Used the Linux x86-64 preview on an isolated display with private application data. Opened the studio from the toolbar and Ctrl+Shift+G. Saved the built-in Title source and verified 120 frames. Exercised a new Graphics layer and a video overlay on a copy of the aktiver project. A software canvas initially dropped the animation image. A second layout shifted it when cropped. The final layout draws the transparent sample directly inside the viewer stack. Dragged the corner to 62 percent and moved the title partly outside the canvas. Scrubbed in the studio, added the overlay, checked playback, saved the copy and confirmed the title over the globe after reopening. The original user project stayed untouched.

The existing storage check `cargo test --locked --offline --profile preview -p creator-storage --test cc_035_history preexisting_v2_documents_keep_their_canonical_representation` passed. The desktop preview built with `cargo build --locked --offline --profile preview -p creator-desktop`. Cross-compilation checks use the existing Zig wrappers above with the preview profile. No new tests, live provider requests, native target runs or timing comparisons were performed.

## Portability and hardware selection

The studio uses the main viewer for targeted video playback and scrubbing. A ready proxy can satisfy a seek without a new hardware decoder. For eligible uncached seeks [the viewer](../crates/creator-ui/src/cc_052.rs) considers the current Performance mode and resource grant, hardware surface availability and observed transfer cost. Software decoding remains available. Hardware availability varies by codec, device and driver.

* On macOS 14 and Apple silicon, [VideoToolbox](https://developer.apple.com/documentation/videotoolbox/decompression-properties) supports optional hardware decoding and reports actual session use. [Metal](https://developer.apple.com/documentation/metal/mtldevice) provides graphics device capabilities. [MLX](https://ml-explore.github.io/mlx/build/html/usage/unified_memory.html) applies to supported array operations. The studio video path has no MLX dependency.
* On Windows 10 and 11 x86-64, [D3D11 video](https://learn.microsoft.com/en-us/windows/win32/api/d3d11/nf-d3d11-id3d11videodevice-checkvideodecoderformat) supports driver-specific output format checks. The viewer uses D3D11VA on eligible Windows devices, including compatible NVIDIA adapters. CUDA is optional.
* On Linux the existing viewer can consider NVIDIA or VA-API. [NVDEC](https://docs.nvidia.com/video-technologies/video-codec-sdk/13.0/nvdec-video-decoder-api-prog-guide/index.html) and [VA-API](https://intel.github.io/libva/group__api__core.html) have codec-specific capability checks. A GPU label alone cannot confirm support.

The current Linux runtime lookup starts relative to the application executable at `runtimes/linux-x86_64/manimgl-1.7.2` on x86-64. The adjacent pin is `manimgl-1.7.2.sha256`. A runtimes directory with an invalid or missing native pack fails closed. Only an absent runtimes directory permits the original settings-based development location. The digest checks integrity against the supplied pin. Publisher provenance remains unqualified. Media tools can live beside the executable. Linux retains the existing system fallback and requires system libraries, fonts, Bubblewrap and systemd. The isolated renderer uses software EGL. No CUDA or MLX rendering speedup is claimed.

Rendering new Python scenes on Windows and macOS remains blocked pending CC-150 and CC-151. The helpers require qualified [Windows AppContainer isolation](https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation) or a [signed sandboxed Mac helper](https://developer.apple.com/documentation/xcode/embedding-a-helper-tool-in-a-sandboxed-app) with [appropriate bundle placement](https://developer.apple.com/documentation/bundleresources/placing-content-in-a-bundle). Project files contain no helper executables or credentials. Existing verified movies can be reopened without executing Python. Installer work remains deferred.

### CC-149 · Linux confinement · Partial

[The sandbox](../crates/creator-animation/src/cc_149.rs) uses read-only bindings for adjacent FFmpeg and FFprobe binaries when present. Effective isolation and process-tree denial still require qualification.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 59 | 0 |
| Remaining | 181 | 181 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Mount local tools | Unmeasured | Unmeasured | No comparable benchmark |

### CC-152 · Runtime selection · Partial

[The editor](../apps/creator-desktop/src/main.rs) resolves the local native pack independently of the project directory. The existing [adapter](../crates/creator-animation/src/cc_152.rs) verifies the selected runtime. Platform workers and output capability qualification remain open.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 59 | 0 |
| Remaining | 181 | 181 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Verify a runtime pack | Unmeasured | Unmeasured | No comparable benchmark |

### CC-155 · Preview budget · Partial

[Verification](../crates/creator-animation/src/cc_155.rs) returns sample dimensions and stride alongside the verified receipt. At most one sixteenth of the job RAM up to 128 MiB goes to raw preview samples. A 640 × 360 preview requires at least two granted threads, sufficient source dimensions and room for every sample. Longer scenes use 320 × 180 with bounded sampling. Independent alpha and color qualification remains open.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 59 | 0 |
| Remaining | 181 | 181 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Prepare preview frames | Unmeasured | Unmeasured | No comparable benchmark |

### Application-local verification

The optimized Linux preview reopened a saved project copy from an isolated profile. Its executable ran in a directory named `Animation preview` alongside FFmpeg and FFprobe, with the pinned 1.7.2 runtime under `runtimes/linux-x86_64`. The profile had no remaining Manim runtime in settings. Rendering the saved Title scene returned 120 verified frames at 60 fps. The overlay played over the selected video. A corner drag to 51 percent, repositioning and a seek to 1.533 seconds displayed the title inside the handles. This used the same Linux host libraries and sandbox services. It does not qualify a standalone distribution. Final preview-profile checks for Windows x86-64 GNU and macOS arm64 passed with the existing unused-mut warnings.

## Chat preview and OpenAI limit handling

### CC-158 · OpenAI response handling · Previously code complete

The [broker](../crates/creator-broker/src/cc_158.rs) requests a complete JSON answer for source generation and retains streamed tool validation for authorized timeline reads. It excludes commentary, checks completion, handles a single enclosing Markdown fence and categorizes incomplete answers, refusals and known [provider limits](https://developers.openai.com/api/docs/guides/error-codes/). Only fixed error descriptions reach diagnostics. No automatic paid retries were added.

A single authorized prompt-only request using the saved model gpt-6.2-sol reached HTTP 429 in the Linux preview build. The description remained available, with no scene created. The intermediate build distinguished the HTTP limit but did not identify the subtype. The final build maps additional credit, spend and usage codes and keeps a generic 429 fallback. That mapping was compile-checked. No second request was sent. The two earlier failed writes recorded no specific cause. Successful cloud generation, refinement and recovery after a limit remain unverified.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 59 | 0 |
| Remaining | 181 | 181 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Generate a scene | Unmeasured | Blocked by HTTP 429 | No comparison |

### CC-147 · Chat-first Animation studio · Partial

The [studio](../apps/creator-desktop/src/ui.rs) opens with a prompt and preview. The [dispatcher](../apps/creator-desktop/src/main.rs) routes an inspected, unambiguous chat result through the existing revision transaction and isolated renderer. The preview plays after verification. Follow-up edits identify the current animation before sharing source. New animation allocates a separate file. Advanced retains source controls and manual authoring. The layer selector, size and placement controls appear with the preview. Placement requires a separate action. See [persistence coverage](../../docs/PROJECT_STATE_PERSISTENCE.md).

In a private Linux desktop session using the built-in Title template, the preview verified 120 frames, played at 60 fps and accepted a corner resize to 60% and a drag. Add Graphics layer inserted a single clip. Timeline playback showed the title in the adjusted position. This verifies the local portion. No new test cases, shortcuts, installer work or user sign-offs were added. The overlay path uses the existing proxy viewer and was not exercised with a live generated scene. Native isolated helpers for Windows and macOS and non-Python resource binding remain open.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 59 | 59 | 0 |
| Remaining | 181 | 181 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Preview and placement | Unmeasured | Unmeasured | No benchmark |

Both changes passed the Linux preview build and compile checks for Windows x86-64 and Apple Silicon. Cross-checks used the existing C compiler wrappers and macOS deployment target 14.0. These checks do not demonstrate native rendering on either platform.

```sh
cargo build --locked --offline --profile preview -p creator-desktop
cargo +stable check --locked --offline --profile preview -p creator-desktop --target aarch64-apple-darwin --target x86_64-pc-windows-gnu
cargo run --locked --offline --profile preview -p creator-plan -- --write
```

## CC-158 · Animation Studio system prompt

[The Responses adapter](../crates/creator-broker/src/cc_158.rs) embeds the [supplied creative brief](../crates/creator-broker/src/manimgl_system_prompt.md) at compile time. The instructions apply to creation, revision and the follow-up after an approved selection read. The user request and approved context stay separate in the request input. The app adds requirements for the pinned engine, overlay transparency, isolated execution, selection reads, preservation of unrelated code and a single Python code block. The previous default duration of 6–10 seconds is removed. Manual editing, credential checks and model discovery are unchanged.

The original attachment and embedded source file matched byte for byte with SHA-256 44cda28f684d2f4b4fff6f7c495a2dd1c58b0f557f00c3a94cf2c18d26070fde. The Linux preview build passed with `cargo build --locked --offline --profile preview -p creator-desktop`. The closing creative principle was present in the binary. No live provider call or generated scene was evaluated. The longer prompt adds input tokens. Actual cost and latency depend on the provider and model.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **53** | **53** | **0** |
| Partially implemented | 60 | 60 | 0 |
| Remaining | 180 | 180 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| OpenAI scene generation | Unmeasured | Unmeasured | No benchmark |


## CC-158 · Chapter instructions

[Complete prompt snapshot](../../MANIMGL_SYSTEM_PROMPT.md) includes the
[creative brief](../crates/creator-broker/src/manimgl_system_prompt.md)
and the [Animation Studio instructions](../crates/creator-broker/src/cc_158.rs).
The Responses request asks for one Scene with ordered, no-argument chapter
calls in construct. The scheduler can also group compatible direct play
calls. Dynamic scenes may still run serially. The root copy matched the
compiled preview instructions excluding its final newline. No live request
was sent for this check.
