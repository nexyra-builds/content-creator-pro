# Content Creator Pro by Nexyra — validation and full specification audit

Updated 9 December 2026. This document preserves the original 0.1.0 build record and adds a complete requirement audit plus a separately reported Nexyra empty-state UI revision.

**The product is not feature-complete.** Of the 56 existing capability records, 30 are partial, 23 are missing, one deviates from the required native Rust UI architecture, and two implement open-source/no-gate and no-watermark policies. These are not completion percentages. All 19 planned Manim tools remain unimplemented.

The audit restores the full specification to the source package; it does not implement the missing recording, editing, inference or Manim features. The targeted UI revision removes the girl/sample media, uses the Nexyra logo when no video is loaded and provides File → New Video. Its specific verification and packaging results appear below. Historical screenshots with sample artwork and the original binary hashes do not describe the revised UI.

## Revised UI and specification update — 9 December 2026

### Changes actually implemented

- Removed the girl/sample illustration from the viewer, project avatar, asset tiles and decorative timeline. The old image is no longer an application asset.
- Added the unmodified official Nexyra logo as the empty/new-project viewer. No video loaded means no pretend footage or timeline clips. The logo is UI branding and is never added to rendered media.
- Added a visible File menu with New Video, Open, Save and Import. New Video uses the existing save/discard/keep-editing protection, clears the previous video source and restores the empty state.
- Preserved the existing project and preview after a cancelled or failed import, and after cancelled New Video/save choices.
- Restored the complete prior product/design/automation/Manim specification into the source package. Added a 56-record gap matrix, full categorized audit and all 19 unimplemented Manim contracts. Original IDs and acceptance tests are retained.

### Focused verification

| Check | Result and scope |
| --- | --- |
| JavaScript syntax | node --check frontend/app.js passed |
| Existing frontend smoke | Passed unchanged, including 1440/1024/390 layouts, panel navigation, mocked project/edit/export/recovery flows |
| Empty/New Video/import/save behavior | All 14 focused checks passed, with no JavaScript page errors |
| Brand identity | Logo bytes match the exact asset on the user-supplied Nexyra site; provenance and SHA-256 recorded |
| Requirement traceability | All 56 original IDs, beginner actions and acceptance tests retained; all 19 Manim tools inventoried |
| Revised Linux native build | Passed; warm release compile completed in 1 minute 38 seconds |
| Final package refresh | DEB and RPM bundling passed after the final documentation update |
| Packaged resources | All 20 bundled documentation/spec/license resources match final source bytes |
| Embedded UI | New logo asset key present; old sample-art key absent; old source asset removed |
| Payload inspection | Application and intended Tauri GStreamer plugin only; no build sysroot, headers or Node modules |
| Native command-line checks | --version and --self-check passed |
| Native GUI/recording/hardware | Not tested; no new claim of native window, camera, microphone, GPU, Wayland or 4K/60 acceptance |

Frontend checks ran in headless Chromium with an explicitly mocked native bridge. The accompanying interface screenshot shows that actual frontend's empty state, not a native installed window. Neither those checks nor the packaging build implement or validate the missing automation features. Rust/media test results below are historical and were not rerun for this UI-only correction.

### Revised downloadable Linux packages

The application version remains **0.1.0 development**. These are revised artifacts with the new empty state and bundled specification, distinguished from the original binaries by their hashes:

| Delivery filename | Bytes | SHA-256 |
| --- | ---: | --- |
| content-creator-pro-0.1.0-linux-x64.deb | 4,870,186 | a982591f4de32deab6f43333973784f365c65b577546b366ee414f87dd6eb96f |
| content-creator-pro-0.1.0-linux-x64.rpm | 4,879,206 | d9b23f3d853197eeeb92531b1b72da5266266598093550775c0524a251cfbca0 |

Actual Windows, macOS and AppImage installers remain unavailable. Their build recipes are included, but no native build or successful installer run for those targets is claimed. The Linux packages still need real clean-machine GUI/install/capture qualification.

Evidence is in validation/empty-state-ui.json, linux-revised-ui-packaging.json, linux-revised-ui-self-check.json, linux-release-build-revised-ui.log and linux-revised-ui-rebundle.log. The source archive includes these records, the full requirements and gap matrix. SHA256SUMS.txt covers the final delivered files.

---

## Historical build and validation record — original 0.1.0

Recorded for the development build on 9 December 2026. This document describes the delivered source and actual local results, not a claim of full product completion.

## Platform artifacts

| Target | Actual result in this environment |
| --- | --- |
| Linux x86_64 | Rust application compiled; DEB and RPM installers produced. Native `--version` and `--self-check` run successfully. |
| Windows x86_64 | NSIS/MSI configuration, PowerShell build script and native Windows CI job included. No Windows executable or installer was built or run here. |
| macOS Apple silicon | APP/DMG configuration and native macOS CI job included. No Apple silicon executable or DMG was built or run here. |
| macOS Intel | Intel target configuration and macOS CI job included. No Intel Mac executable or DMG was built or run here. |
| Linux AppImage | Build recipe included; no AppImage artifact delivered. |

The Linux binaries were built in a Debian 13 environment, using a userspace development prefix assembled from SHA-256-verified official Debian packages. The shipped payload does not contain those development packages. The application has a strong GLIBC 2.34 symbol requirement, which is declared in the package dependencies. Weak GLIBC 2.39 references are not presented as a hard minimum. GTK 3 and WebKitGTK 4.1 are runtime dependencies. This is not a clean-machine compatibility test across Linux distributions.

The source workflow uses Ubuntu 22.04 for the intended broader Linux build baseline, Windows 2022 and macOS 14. That workflow has not been executed in a hosted repository during this session. Packages are development artifacts; Windows signing and Apple signing/notarization are not configured with publisher credentials.

## Native Rust and media verification

| Check | Result |
| --- | --- |
| Full Linux desktop compile | Passed |
| Release DEB/RPM bundle | Passed |
| Rust formatting | Passed |
| Editing-engine unit tests | 13 passed |
| Native capture-argument unit tests | 2 passed |
| Real FFmpeg core integration tests | 2 passed |
| Real FFmpeg native export-worker integration tests | 3 passed |
| Binary version/capability commands | Passed |
| Native GUI launch, desktop recording, mic or webcam | Not tested here |
| NVIDIA/Apple hardware encoding | Adapter/probe code exists; no successful hardware test here |

The real core tests generate media, render actual MP4/WAV outputs and inspect them with FFprobe. Cases include filenames with quotes, cut/splice, speed changes with audio, silent clips, separately mixed music, fades, voice ducking, literal text, fade/slide animation and burned subtitles.

The native worker tests observe real FFmpeg progress and verify a successfully committed output. Cancellation waits until the encoder has written a partial file, stops the job, and checks that an existing destination is unchanged. A deliberate encoder failure checks the same preservation property. All three tests verify cleanup of owned staging/work files.

The tests do not establish long-duration capture stability, native A/V drift tolerance, 4K/60 throughput, every codec/container combination or pixel-identical preview/export. Configurable dimensions and frame rates are implemented; a particular computer's speed depends on its resources and encoder.

Native GUI validation was blocked because this execution environment rejects the display server's AF_UNIX socket creation. No workaround to that restriction was attempted. Browser interface tests are reported separately below.

## Frontend verification

The actual `frontend/index.html`, `styles.css` and `app.js` were exercised in Chromium with an explicitly mocked native command bridge. Media playback used a real locally generated WebM. The final harness passed at widths 1440, 1024 and 390 pixels.

Tested interactions include default/nested panel visibility, Escape and panel navigation, project creation/import/save command wiring, playback and seeking, draggable text with slide settings, undo/redo, audio gain/fade settings, speed changes with synchronized narration and word timing, split/ripple-delete command routing, manual captions, TXT/SRT export routing, export cancellation, recording dialog cancellation, recording-finalization failure recovery, native checkpoint queue ordering, visible checkpoint failure and recovery loading.

Additional edge cases cover three overlapping text overlays occupying different lanes, common ruler/clip time coordinates, and narration crossing both boundaries of a retimed clip. These tests do not exercise native dialogs, Tauri IPC itself, OS permissions or actual screen/camera capture. The supplied interface screenshot is a rendering of this frontend, with its clearly labeled sample artwork.

## Toolchain and local build settings

- Rust and Cargo: 1.100.1, pinned in `rust-toolchain.toml`.
- Tauri app/CLI: 2.13.0; Tauri build helper: 2.8.0.
- Cargo and npm lockfiles included.
- Normal source release profile uses thin LTO and one codegen unit.
- The delivered local Linux binary used the lower-memory profile in `packaging/low-memory-build.toml`, with LTO disabled and 16 general codegen units. GTK/GIO binding crates use optimization level 0 and 256 codegen units; application and media code remain optimized. The normal optimized GUI-binding build exceeded this environment's memory allowance.

Reproduce the constrained Linux build after installing the dependencies in BUILDING.md:

```sh
npm ci
CARGO_BUILD_JOBS=1 CARGO_PROFILE_RELEASE_LTO=false \
  CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
  npm run build -- --bundles deb,rpm -- --locked \
  --config "$PWD/packaging/low-memory-build.toml"
```

The optional npm package is a build CLI only. The application does not ship Node or run a web server.

Test commands (the same optional low-memory Cargo profile can be supplied):

```sh
cargo test --release --workspace --locked -- --test-threads=1
cargo test --release --workspace --locked -- --ignored --nocapture --test-threads=1
python tests/mocked-native-bridge/smoke.py --browser /path/to/chromium
```

Raw Rust/FFmpeg test output is in `validation/`. Packaging manifests/checksums accompany the installer artifacts.

## Implementation boundary

This release implements local project editing and export plus platform capture command adapters. It is not Final Cut Pro feature parity or the complete one-click automation specification. Automatic zoom, separate pointer telemetry/pulse effects, native Wayland capture, independent editable webcam video, offline speech recognition, filler/pause removal, MLX inference, model connections and Manim generation remain unimplemented. Captions and transcript content are entered manually in this build.

The browser preview and FFmpeg export are separate renderers: font/subtitle appearance can differ; music ducking/limiting is export-only; preview gain is capped at 100% while export accepts greater gain. Optional webcam capture is baked into the screen video. No application paywall, watermark, account or imposed recording-duration quota is present. See FEATURE_STATUS.md for the detailed matrix.


---

# Content Creator Pro by Nexyra — full specification and implementation gap audit

**Audit date: 9 December 2026. Runtime baseline: development version 0.1.0.**

## 1. Finding and scope

**The delivered application is a manual editing foundation, not the complete recorder, automated editor, Manim authoring system or Final Cut Pro equivalent requested.** The short limitation paragraph in the original validation document was accurate but substantially incomplete. This audit restores the complete requirements to the source package, identifies the remaining work and keeps it required scope.

The comparison covers the user's conversation; the existing product plan; design specification revision 5; all 56 existing automation/capability records and their original acceptance tests; all 19 proposed Manim tool contracts; and the current Rust, frontend, capture, export and packaging source. The original acceptance tests and requirement IDs are retained in FEATURE_GAP_MATRIX.csv. Delivery-order labels describe sequencing, not permission to omit a feature.

The latest UI instructions take precedence over earlier mockup details: the reference-style workspace remains the default; clicking the timeline opens a chooser; advanced controls appear in a nested, closable inspector; and an empty project shows the Nexyra logo, never a sample girl illustration or pretend video. File → New Video must return to that branded empty state. This last instruction is a focused UI correction; it does not implement the missing media automation.

The audit distinguishes source implementation from execution evidence. A configured encoder, input device or installer job is not a successful hardware recording, a sustained 4K/60 benchmark or a delivered platform installer. Historical tests remain historical; new UI verification and any revised package build are reported separately in VALIDATION.md.

### Capability-record counts

| Status | Records | Meaning |
| --- | ---: | --- |
| Partial | 30 | A manual or foundational subset exists; the complete acceptance criterion is unmet. |
| Missing | 23 | No working implementation of the named capability was found. |
| Architecture deviation | 1 | The implementation uses a different UI architecture from the explicit acceptance criterion. |
| Implemented policy | 2 | Open source/no feature gates and watermark-free output policies exist. |
| Total | 56 | All original broad capability records are accounted for. |

These counts are **not a completion percentage, an estimate of development effort or a count of individual features**. A broad row can include dozens of behaviors. No runtime Manim tool implements any of the 19 contracts.

## 2. Your seven mandatory capabilities

| Mandatory capability | Current reality | Work still required |
| --- | --- | --- |
| Automatic zoom that follows the pointer | Missing. Viewer magnification only changes inspection size. | Record pointer/click/dwell/marker metadata; suggest focus intervals; generate an editable camera path with easing, hold, return and follow behavior; render it in the output. |
| Captions and SRT subtitles | Partial. Captions are manually added; SRT and burn-in exist. | Offline speech recognition, language/model selection, word alignment, correction/deletion/timing controls, eight styles, karaoke and safe placement. |
| 1080p and 4K export at 60 fps | Partial. Output numbers and encoder paths are configurable. | Named presets, correct rate conversion, qualified formats and actual platform/hardware tests at these settings. No sustained performance result exists. |
| Every background | Partial. Solid output color exists. | Wallpaper, gradients, custom/animated images, blur, frames, padding, corners, shadows and a reusable licensed catalog. |
| Pointer and annotation | Partial only because timed text exists. | Editable cursor rendering, pulse/ripple/halo, styles, smoothing, idle fade, arrows/shapes/highlighters and privacy masks. |
| Remove pauses and filler sounds | Missing. Manual range deletion exists. | Voice activity and acoustic disfluency analysis, contextual cuts, useful-wait protection, boundary repair, review and individual restore. |
| No watermark | Implemented policy. | Preserve it across every future export path. No paid quality unlocks, trials or imposed project/duration quotas. |

## 3. Foundational gaps that were previously understated

### Native Rust interface

CCP-046 explicitly requires a Rust-rendered interface without a web shell. The current app has a genuine Rust/Tauri host and Rust editing library, but its interface and part of its editing logic are HTML/CSS/JavaScript in a webview. That does not satisfy the written native-UI requirement. The earlier plan named Iced as a leading candidate; it did not establish that Iced had already passed renderer, accessibility or software-fallback qualification. The requirement remains open until a native implementation is selected and verified.

### Timeline editing and project integrity

The current timeline supports selecting a range, split, ripple delete and numeric changes. It does not implement clip-body dragging, trim handles, reorder, frame nudging or real snapping. The hand button toggles a state and notification without actually panning the viewer.

Export dimensions, frame rate, background, encoder, burn-in and ducking settings are stored in global frontend preferences, not the project document or undo history. Reopening another project can therefore use those global values. Project-owned output/composition settings, schema migrations and atomic undoable edit commands are required.

The simple project stores one nonoverlapping primary video sequence, audio layers, text and captions. It lacks the attachment graph needed for cursor events, independent cameras, masks, generated scenes, grouped graphics and complex time changes. Adding buttons without that model would leave automation unable to keep related media synchronized.

### Real editable captions

The GUI can add captions and export them, but it lacks a complete caption update/delete workflow. Selecting a caption does not load an editable correction field. The TXT transcript is constructed from manually entered captions; it is not a recognized transcript of the recording. These distinctions must remain visible in feature descriptions.

### Preview and export agreement

The browser preview and FFmpeg exporter are separate renderers. Font/subtitle appearance can differ. Preview gain stops at 100%, and ducking/limiting are export-only. Export ducking uses primary/non-music audio, which can include sound effects, rather than an explicitly selected narration-only sidechain. A canonical composition and audio contract must produce the same intended result in preview and final output.

### Capture and hardware claims

The recording capability flags detect available FFmpeg backends, not a real camera frame, a microphone sample or an approved OS permission. The webcam is currently baked into a fixed lower-right inset. Capture always uses software libx264. NVENC and VideoToolbox export options do not establish accelerated capture, decode, composition, speech inference or MLX support.

### Import and recovery

There is no functioning still-image/graphics importer despite a media-probe error referring to one. Recovery currently means atomic project saving, one recovery checkpoint and safe export destination handling. It does not mean segmented recording, a capture journal, durable history, missing-media repair or a resumable render queue.

## 4. Missing and incomplete features, by workflow

### A. Recording the demonstration

- A simple display/window selector on every platform, with native Wayland portal/PipeWire capture, Windows Graphics Capture and macOS ScreenCaptureKit paths. The current Linux adapter rejects Wayland; Windows window capture is not exposed through the normal interface; Linux/macOS lack the requested window picker.
- Preflight previews and source meters: screen, optional camera, microphone and optional computer sound; automatic device/loopback discovery; actionable permission/device errors; available-disk checks and source-loss recovery.
- A visible countdown; recording pause/resume; restart/discard take; scheduled recording with local-time, sleeping/missed/blocked states; global remappable start/stop/pause/focus shortcuts; focus-marker recording; minimized/tray controls and exclusion of recording controls from the captured picture.
- A common monotonic capture clock, per-source timestamps/start offsets, drift correction and long-take synchronization. Separate mic/system streams exist in the adapter, but this does not prove the complete synchronization requirement.
- Script/notes/checklist support, frame-drop/overload feedback and recoverable recording segments with a durable session journal.

**Acceptance example:** a beginner records a selected window with narration, optionally enables webcam and computer audio, pauses/resumes, marks a focus moment and reopens the synchronized sources after a forced interruption. This must be tested on real supported desktops.

### B. Optional webcam and picture in picture

- A real camera preview before and during recording; the camera remains off until the user enables it.
- Independent clean screen and camera video plus the composed take, so the inset can move, resize or disappear after recording.
- Circle, square, rounded and wide shapes; drag/resize/crop/mirror; corner snapping; screen/presenter/both/side-by-side/swap layouts; imported video overlays and multiple insets.
- Automatic inset shrink during focus zoom and avoidance of captions, the active control and other graphics, with manual overrides preserved.

The current FFmpeg overlay produces a saved PiP picture, but it is baked into the screen pixels at a fixed position. That is not editable camera support or a live in-app camera preview.

### C. Pointer, zoom and pan

- Timestamped cursor positions, clicks, button state, cursor image/shape/hotspot and visibility; DPI/monitor/window/crop coordinate maps; a cursor-free capture where supported.
- An independently rendered pointer with sizes/styles, smoothing, resting fade, click ripple and halo. The requested enlarge → pulse → shrink effect must scale around the cursor hotspot so the apparent click target does not jump.
- Manual Focus here, follow-pointer zoom, live-video Ken Burns/A→B pan, ease/hold/return and a unified camera path. Inspector zoom is not an exported video zoom.
- Click/dwell/focus-marker analysis, spatial clustering, sensible dead zones and minimum holds, readable sidebar targets, bounded motion blur, transitions between nearby targets and explicit manual override precedence.
- Suggestions that can be rerun without duplication; source-event attachments that survive cuts, moves and speed changes; clear fallbacks when an imported file has a baked cursor or a Wayland session cannot provide clicks.

The hidden pointer markup/CSS pulse in the prototype does not implement any of these renderer or telemetry requirements.

### D. Speech, captions, transcripts and cleanup

- Local Whisper recognition with CPU support and optional CUDA/Metal/MLX backends. Model management must show download size and license, verify hashes, support offline import/cache/delete and work offline after setup.
- Language selection/detection; the intended narration source; word timestamps/confidence; editable word/sentence timing and caption correction/delete; eight starting styles: Plain, Dark plate, High contrast, Minimal, Large social, Phrase emphasis, Word highlight and Karaoke.
- Caption safe areas, adaptive placement and line wrapping; SRT import/export, VTT, burn-in/sidecar choices and separate language versions where supplied.
- Transcript-based search, word/sentence selection, deletion and restoration that keep camera, cursor, captions and effects aligned. Preserve the original source transcript as well as the finished edit.
- TXT, Markdown and timed word-JSON transcript outputs; original-versus-finished scope, optional timestamps and source/speaker labels. Current manual-caption TXT export is only a subset.
- Audio-based pause and filler detection, including uh, um, er, hmm/hmmm, mm/mmm and humm. Meaningful uses of “oh” must not be blindly removed. Recognition systems can omit hesitations, so transcript matching alone is insufficient.
- Natural/Tighter cleanup strength; protection for useful loading/reading/action waits; boundary padding and short audio crossfades; uncertain-suggestion review, individual restore and a single undo for the whole pass.
- Voice denoise/hum reduction, EQ, clarity/isolation, level matching and per-source bypass. A peak limiter at export does not fulfill voice cleanup.

### E. Timeline assembly and direct manipulation

- Clip move/trim/reorder/duplicate by dragging; trim before/after playhead; frame-accurate snapping/nudging, keyboard range selection and clear timecode.
- Insert at selection, replace picture while retaining narration, show a video/graphic over the existing scene, and multiple video layers with alpha.
- Import stills, SVGs, logos and animated graphics. Source sound handling should be explicit when splicing another video.
- Connected attachments, independent/pinned events, grouped demo steps, nested/compound scenes and secondary storylines. Moving a step must carry attached narration, zooms, labels and sounds according to their declared attachment policy.
- Freeze/hold/replay/reverse, variable speed ramps and wait-skipping. Fixed positive speed already exists, but does not cover these operations.
- Libraries/events, thumbnails/waveforms, tags/ratings/favorites/smart collections, take alternatives, unused-media search and useful metadata. Filename filtering alone is not media intelligence.

### F. Graphics, titles, privacy and motion

- Direct drag/resize/rotate for every added element; z-order, grouping, lock, duplicate, snapping and keyboard nudges. Current viewer dragging is limited to text position.
- Editable lower thirds, headline bars, topic ribbons, corner teasers, logos, step cards, metric cards and diagonal/split comparisons like the supplied broadcast examples. Each should be an editable original template, with long-text reflow and safe placement.
- Arrows, rings, shapes, underlines, highlighters, step numbers and object-linked labels; static and tracked blur/mosaic/opaque privacy masks with correction controls.
- Separate Enter/During/Exit animation controls: combine slide and fade; pop, draw-on, typewriter, drift, gentle zoom and A→B poses; independent timing, easing/keyframes and visible duration fitting. The current shared transition duration is silently clamped and does not meet this contract.
- Title/end cards, chapters and chapter metadata; reusable Templates/Create/My graphics collections; frame-attached versus recording-attached transforms; sound cues attached to the relevant animation event.
- Wallpapers, gradients, custom/animated backgrounds, blur, padding, rounded frames and shadows; Fit/Fill/crop and independent layouts for 16:9, 9:16, 1:1 and 4:5.

### G. Music, sound effects and attention

- Waveform-based audio placement/trim/delete, source ranges and drag fades; music length fitting, looping/crossfades and an editable narration-ducking envelope that is audible in preview.
- A reusable, appropriately licensed sound catalog: finger/thumb snaps, restrained pops, whooshes, impacts and risers, with audition, gain/peak control and source-event attachments.
- Music mood choices such as Calm focus, Serious tension, Confident progress and Punchy launch; author/license/hash/credit records for distributed assets.
- One-click Add impact that coordinates a focus move, short graphic and optional sound. The user can remove or change each component afterward.
- Shot/beat analysis and narration-safe suggestions; hook/reveal/chapter/CTA scene recipes. These are editing tools, not a promise of viewer retention or a reason to invent urgency, claims or numbers.
- Mute/solo/pan, roles/subroles, separate computer-audio handling, routing/buses, multichannel output and independent stems.

### H. One-click automation as a complete interaction

| Beginner action | Required generated result | Missing implementation |
| --- | --- | --- |
| Polish recording | Cleaned pauses/fillers, captions, sensible focus, framing and optional music | Analysis pipeline, edit proposals, review/restore and coordinated application |
| Focus here / Follow pointer / Pan here | Editable camera interval/path tied to the selected time slice | Telemetry, camera model, target selection and shared renderer |
| Add impact | Coordinated zoom/label/optional snap on the intended event | Recipe planner, licensed assets, attachments and cue mixing |
| Add music | Suitable source, fitted duration, fades and narration ducking | Catalog, fit/loop planning and preview-consistent mix automation |
| Hide this | Static or tracked privacy treatment through the whole interval | Mask/tracker, lost-track state and reviewed render |
| Make a short | Coherent selected segment, readable reframing and captions | Transcript/scene analysis, layout transformation and multi-output planning |
| Finish for LinkedIn / YouTube / Shorts / Reels | Reviewable output versions with intended framing, captions and sound | Platform presets, layout variants and queued rendering |
| Create animation | Editable Manim source, verified render and timeline insertion | Model tools, runtimes, render worker and source-linked clip |

Every recipe must declare whether it affects the selected slice, selected element or whole project. It must preserve manual edits, expose uncertain choices, support original/edited comparison, produce ordinary editable timeline objects and undo as one transaction. Closing a panel must preserve the selection. Reapplying a recipe must not duplicate its previous generated objects.

## 5. Manim, models and automation tools — all still missing

The requirement is unrestricted Manim authoring within a managed project, not a fixed template picker. The first-class engine is [3b1b/ManimGL](https://github.com/3b1b/manim); Manim Community is a separate optional adapter with an explicit engine/version choice. Importing a pre-rendered video does not integrate either engine.

Required authoring includes arbitrary multi-file Python, helper modules/plugins, assets/fonts/TeX, imported custom projects, editable code and manual rendering without a model. A novice can describe an animation, let the chosen model write or modify it, preview a draft, refine it and insert/replace/overlay it in the selected interval. Parameter forms are optional conveniences; they must not restrict the available Python features.

Required providers are an optional OpenAI API key, Ollama including suitable Qwen models, and vLLM endpoints. Implement discovery, test connection, streaming, history, capability checks and actual local/server/cloud execution labels. Keep credentials in OS credential storage, out of projects/logs/worker environments. Local-only mode must never silently fall back to a cloud provider. Context attachments must match the user's selected task.

Managed runtimes need pinned dependencies, size/progress/offline import, exact-engine documentation, source/environment/asset hashes and recoverable dependency changes. Python executes in a real OS-isolated worker controlled by a Rust broker; JSON schemas alone do not provide isolation. Static inspection and executable scene discovery are different operations.

Renders need transparent-overlay support, actual timing/frame/rate/alpha verification, draft/final distinctions, cached immutable outputs and last-good-result preservation. Cancellation must stop the process tree. Stale results must not overwrite newer source or timeline edits. Keep the authored source linked to the generated clip so it can be reopened and regenerated. An optional MCP interface should wrap the same broker rather than introduce a second editing authority.

### Tool contract inventory

All 19 contracts below exist as specifications in specs/MANIM_TOOLS.json. None is registered as an implemented Manim runtime tool in the current application.

| Contract | Required purpose | Status |
| --- | --- | --- |
| manim_get_runtime | Exact selected engine/version and available runtime capabilities | Missing |
| manim_search_reference | Search the documentation/source index for that exact runtime | Missing |
| manim_read_selection | Read the authorized timeline range and selected assets | Missing |
| manim_inspect_project | Read the immutable animation manifest and inventory | Missing |
| manim_read_files | Read specified source/config files or controlled asset references | Missing |
| manim_create_project | Create a versioned arbitrary-code animation project | Missing |
| manim_apply_files | Apply atomic, revision-checked multi-file source changes | Missing |
| manim_list_scenes | Static scene discovery without importing Python | Missing |
| manim_discover_scenes | Isolated executable discovery for dynamic scenes | Missing |
| manim_validate_scene | Distinct static syntax and isolated runtime validation | Missing |
| manim_render | Queue a pinned, isolated draft/final render | Missing |
| manim_job_status | Progress, diagnostics and verified immutable results | Missing |
| manim_cancel_job | Cancel/reap the worker tree without losing good outputs | Missing |
| manim_preview_frames | Inspect frames from a verified render with model capability awareness | Missing |
| manim_propose_dependencies | Manage explicit pinned dependency changes | Missing |
| manim_expose_controls | Optional editable parameter forms without restricting authored code | Missing |
| manim_insert_timeline | Insert a verified result atomically at the intended revision/scope | Missing |
| manim_update_timeline | Replace only the intended generated clip without clobbering edits | Missing |
| manim_restore_revision | Restore source/configuration as a new recoverable revision | Missing |

## 6. Final Cut Pro capability comparison

**Comparison baseline, checked 9 December 2026:** Apple’s directly opened US release notes list **Final Cut Pro 13.0, released 18 November 2026**. This is a **category-level comparison using the accessible 12.4 Mac guide plus the 13.0 release changes**, not certification that every current menu item has been inventoried or reproduced. The 13.0 guide endpoint could not be retrieved; the older `/features/` page also failed, while `/specs/` redirected to Apple’s combined product page. [Apple release notes](https://support.apple.com/en-us/102825) · [Accessible 12.4 guide](https://support.apple.com/en-tj/guide/final-cut-pro/welcome/12.4/mac).

The application already has parts of basic editing, text, audio mixing and export. The rows below identify the broader capabilities that must be completed to substantiate the requested parity. The main feature register supplies implementation status and code evidence. **Every beginner-facing action in the final column is our proposed Content Creator Pro interaction**, derived from the user’s requirements; it is not an assertion that Apple or the current application implements that exact automation.

| ID | Reference capability that must be covered | Beginner-facing action proposed for Content Creator Pro |
| --- | --- | --- |
| FCP-01 | **Connected timeline behavior.** Storyline edits reposition surrounding footage, while attached titles, sound and supplementary video follow their parent. Free placement is also available. [Apple: Magnetic Timeline](https://support.apple.com/en-mz/guide/final-cut-pro/verb8fcfc133/mac) | **Keep this step together:** moving a demo step carries its narration, annotations, zooms and sounds. Offer an explicit **Move independently** control. |
| FCP-02 | **Precision trimming.** Cover ripple, roll, slip, slide and split audio/video edits, plus precise source/time navigation and snapping. [Apple: Trimming](https://support.apple.com/en-tj/guide/final-cut-pro/ver1632d3c8/mac) | **Tighten this section:** suggest boundaries around words and actions; preserve enough context and show Before/After. |
| FCP-03 | **Grouped edits and alternative takes.** Compound clips, auditions and precision editing are documented workflow families. [Apple: Mac guide](https://support.apple.com/en-tj/guide/final-cut-pro/welcome/12.4/mac) | **Try another take:** compare alternatives without losing the surrounding edit; collapse a demo step into one expandable block. |
| FCP-04 | **Multicamera work.** Synchronize angles, inspect them together and switch picture independently of the chosen audio. [Apple: Multicam workflow](https://support.apple.com/en-tj/guide/final-cut-pro/ver10e087fd/mac) | **Sync cameras**, then **Choose the clearest view**. Present the proposed angle changes for review. |
| FCP-05 | **Roles, subroles and stems.** Categorize media, organize audio lanes and deliver functional components separately. [Apple: Roles](https://support.apple.com/guide/final-cut-pro/intro-to-roles-verb71cbcbe/12.4/mac/26.6) | **Organize my tracks** and **Export voice, music and effects separately**. Keep custom categories available in a nested panel. |
| FCP-06 | **Media organization.** Libraries, events, ratings, keywords, metadata, collections and indexes extend beyond a flat imported-file list. [Apple: Mac guide](https://support.apple.com/en-tj/guide/final-cut-pro/welcome/12.4/mac) | **Organize this recording:** suggest chapters, takes and reusable assets; let the user rename or regroup them. |
| FCP-07 | **Proxy and optimized media.** Playback can use generated media independently of originals, with regeneration and explicit quality switching. [Apple: Proxies](https://support.apple.com/en-mo/guide/final-cut-pro/verb8e5f6fd/mac) | **Make editing smooth:** choose a suitable proxy automatically and retain original-quality export. Add **Repair missing files** to the project workflow. |
| FCP-08 | **Content search and analysis.** The release history documents visual/spoken-content search and edit detection; beat analysis supplies a music grid and snapping. [Apple: Release notes](https://support.apple.com/en-us/102825) · [Apple: Beat detection](https://support.apple.com/en-mide/guide/final-cut-pro/ver65b55a2b7/mac) | **Find where I explained this**, **Find this screen**, **Split into shots** and **Cut to the beat**. Results select actual source ranges. |
| FCP-09 | **Motion editing.** Property animation, curves, framing and pan/zoom require editable timing controls. [Apple: Mac guide](https://support.apple.com/en-tj/guide/final-cut-pro/welcome/12.4/mac) | **Focus here**, **Follow this**, **Slide in**, **Fade out** and **Make it smooth** create editable animation underneath. Viewer magnification alone does not satisfy this requirement. |
| FCP-10 | **Titles and generated graphics.** Styled two- and three-dimensional titles, generators and reusable effects are broader than a single text overlay. [Apple: Mac guide](https://support.apple.com/en-tj/guide/final-cut-pro/welcome/12.4/mac) | **Add a branded lower third**, **Show this metric**, **Add a step card**; drag, resize and edit the result directly. |
| FCP-11 | **Transitions and retiming.** Include transition controls, jump-cut smoothing, speed ramps, reverse, replay and held frames. [Apple: Mac guide](https://support.apple.com/en-tj/guide/final-cut-pro/welcome/12.4/mac) | **Smooth this cut**, **Skip the waiting**, **Slow this action**, **Freeze and explain**. Each action preserves source media and remains reversible. |
| FCP-12 | **Compositing.** Alpha, opacity, blend operations, chroma/luma keying and complex masks enable independent visual layers. [Apple: Mac guide](https://support.apple.com/en-tj/guide/final-cut-pro/welcome/12.4/mac) | **Remove the background**, **Put this graphic behind me**, **Reveal this area**. Explain occlusion and layer order visually. |
| FCP-13 | **Tracking and intelligent masks.** Tracked motion can drive attached graphics or effects; Apple also documents automatically isolating subjects. [Apple: Object tracking](https://support.apple.com/en-lb/guide/final-cut-pro/vera2cbb5ce9/mac) · [Apple: Product overview](https://www.apple.com/final-cut-pro/) | **Attach this label**, **Keep this face blurred**, **Highlight this moving item**. Permit correction of failed tracking without redoing the whole effect. |
| FCP-14 | **Stabilization and rolling-shutter repair.** These compensate for shake or sensor-related distortion; stabilization can change the usable framing. [Apple: Stabilization](https://support.apple.com/en-by/guide/final-cut-pro/verbacf92b/mac) | **Steady this clip**, with a visible crop preview and an optional strength control. |
| FCP-15 | **Color correction.** Exposure/color controls, wheels, curves and automated light/color enhancement support correction beyond an export background color. [Apple: Color effects](https://support.apple.com/guide/final-cut-pro/intro-to-color-correction-effects-verca9e937d/12.4/mac/26.6) | **Fix my webcam lighting**, **Match these clips**, **Apply my brand look**. Preserve an advanced correction panel for manual refinement. |
| FCP-16 | **Color management and HDR.** Source, working, display and delivery spaces must be handled deliberately, with standard and wide-gamut workflows. [Apple: HDR and wide gamut](https://support.apple.com/id-id/guide/final-cut-pro/ver09be4f91f/12.4/mac/26.6) | **Make colors consistent everywhere**, choosing the output profile from the intended destination while exposing explicit overrides. |
| FCP-17 | **Audio repair and mixing.** Equalization, voice isolation, loudness adjustment, noise reduction and electrical-hum removal supplement ordinary gain and fades. [Apple: Audio enhancement](https://support.apple.com/en-tj/guide/final-cut-pro/verc1fab873/mac) | **Clean my voice** and **Balance all audio**, with per-source bypass and Before/After playback. Retain channel, pan, crossfade and effect controls underneath. |
| FCP-18 | **Caption workflows.** Timed text has distinct language, format and embedding/sidecar requirements; Apple supports SRT, iTT and CEA-608. [Apple: Captions](https://support.apple.com/en-mz/guide/final-cut-pro/ver00e40835d/mac) | **Caption this recording**, **Fix this word**, **Export transcript and subtitles**. Preview readability and timing; do not present manual text entry as transcription. |
| FCP-19 | **Specialized media.** The guide includes 360°, camera RAW and Cinematic workflows. Spatial/stereoscopic editing also covers paired views and associated metadata. [Apple: Mac guide](https://support.apple.com/en-tj/guide/final-cut-pro/welcome/12.4/mac) · [Apple: Spatial video](https://support.apple.com/en-is/guide/final-cut-pro/verdad9a56bb/mac) | **Prepare this footage** detects its type and reveals the appropriate specialized controls. These are parity obligations even when ordinary product demos are implemented first. |
| FCP-20 | **Professional delivery and interchange.** Role-based files or multitrack outputs, channel layouts, captions and reusable presets are documented. FCPXML exchanges media/edit metadata but is not a complete native-library representation. [Apple: Role exports](https://support.apple.com/en-ca/guide/final-cut-pro/verc9c84cdbc/mac) · [Apple Developer: FCPXML](https://developer.apple.com/documentation/professional-video-applications/fcpxml-reference) | **Create my YouTube and LinkedIn versions** and **Send an editable project**. Report unsupported interchange features instead of silently losing them. |
| FCP-21 | **Workspace and command customization.** Remappable shortcuts, layouts, secondary displays and workflow extensions are documented. [Apple: Mac guide](https://support.apple.com/en-tj/guide/final-cut-pro/welcome/12.4/mac) | **Simple / Detailed** views, searchable plain-language actions and custom shortcuts. Preserve the user’s reference layout as the default. |

### Version 13 additions that must not be missed

The 13.0 parity delta adds finer easing controls, optical-flow Natural Motion Blur, independent placement of previously connected clips, and FCPXML 1.15. Caption generation and transcript search gain 23 additional languages, with macOS 27+ specified for that language expansion. Older English-only documentation must therefore be treated as version-specific. [Apple: Current release notes](https://support.apple.com/en-us/102825).

**Our proposed novice equivalents:** **Smooth the movement**, **Keep this element in place**, **Caption in my language** and **Export an editable project**. Each should operate on the selected range and retain editable settings. Their implementation belongs in the required feature register, not in a cosmetic UI checklist.

### Separate the Mac editor from Apple’s broader ecosystem

| Scope | How it belongs in this specification |
| --- | --- |
| **Final Cut Pro for Mac** | The core parity target above. Use independently implemented functionality and document compatibility boundaries. |
| **Motion** | A separate graphics-authoring application; its complete animation, particle and template-authoring environment is an ecosystem-equivalence scope, beyond merely displaying titles in the editor. |
| **Compressor** | A separate encoding/delivery application with extended output controls. Distinguish its wider delivery capabilities from ordinary exports already available in Final Cut Pro. |
| **Final Cut Pro for iPad / Final Cut Camera** | Apple’s page presents Live Multicam, Live Drawing, Montage Maker and adaptive soundtracks in the iPad context. Specify desired desktop equivalents explicitly rather than assuming these are Mac-editor features. |
| **Apple Creator Studio additions** | The 13.0 notes separately identify MotionVFX integration, advanced rotoscoping/camera/surface tools, Content Hub and image generation/editing. Record required functional equivalents separately, using original or appropriately licensed assets and optional model providers. |

Sources: [Apple’s combined product page](https://www.apple.com/final-cut-pro/) and [13.0 release notes](https://support.apple.com/en-us/102825). The source product’s commercial asset entitlement is not a distributable content library for this open source application.

### Hardware, language and interoperability qualifications

- Apple’s release history specifies Apple silicon for its visual and transcript search features. That restriction describes Apple’s product, not a requirement to disable the corresponding Content Creator Pro feature on CPUs or NVIDIA systems. [Release notes](https://support.apple.com/en-us/102825).
- The spatial-video guide specifies Apple silicon/macOS 14+ for MV-HEVC handling; that is a feature-specific requirement, not a complete statement of the current app’s minimum OS. [Spatial video guide](https://support.apple.com/en-is/guide/final-cut-pro/verdad9a56bb/mac).
- **Our architecture distinction:** VideoToolbox encoding, Metal rendering and MLX inference require separate capability checks and implementations. Providing one does not implement the other two.
- **Our compatibility rule:** FCPXML import/export needs a tested supported-feature matrix and visible handling of unsupported effects, fonts, media or timing constructs; XML support alone does not establish lossless arbitrary project interchange. Apple expressly describes FCPXML as representing only certain aspects of its projects. [FCPXML reference](https://developer.apple.com/documentation/professional-video-applications/fcpxml-reference).

### Preserve the user’s independent requirements

The following remain explicit obligations regardless of the Apple comparison: screen recording on Linux/macOS/Windows; native Wayland capture; separate pointer coordinates/clicks with editable pulse/ripple styles; recording-time zoom markers; optional synchronized and independently editable webcam capture; offline speech recognition and transcript export; filler/pause removal; local CPU/NVIDIA/MLX processing; Manim scene tooling; OpenAI API/Ollama/vLLM connections; no paywall/watermark/artificial quotas; and the reference-based UI with nested timeline panels and fluid motion. Each needs its own implementation and acceptance criteria. A Final Cut feature checklist cannot replace them.


## 7. Hardware, speed, reliability and distribution

### CPU, NVIDIA and Apple modes

CPU must remain a complete functional path for the released feature set. NVIDIA and Apple acceleration are optional and feature-stage-specific: capture, decoding, composition, inference and encoding have separate capabilities. NVENC is an encoder; VideoToolbox is distinct from MLX; an Apple M1 machine does not automatically establish that an MLX inference worker exists.

Missing work includes per-stage Auto selection, GPU capture/decode/composition, Whisper/MLX workers, representative hardware checks, resource-aware scheduling, bounded memory and result-preserving CPU fallback after backend failure. Qualify performance on named hardware and representative projects. A tiny successful encoder probe must not be described as proven 4K/60 editing or recording.

### Snappy gel-like interface and scale

The current short CSS transitions are a partial visual prototype. The specification still requires a reusable native interruptible motion system, stable hit targets/timeline geometry, reduced-motion support and graceful simplification while rendering. Interaction must not wait for decorative animation.

The previously proposed p95 input and frame budgets are targets, not measurements. Missing implementation includes native preview/proxies, coalesced latest-seek requests, bounded decoded-frame caches, incremental waveform/thumbnail generation, virtualized timeline/media lists, disk-backed indexes and undo journals. Prioritize recording and playback over background inference/export. No artificial project/clip/duration/quality quota should be introduced; real memory/storage/device failures need recoverable behavior.

### Persistence and recovery

Add project-owned output settings, stable media identities, schema migrations, portable project consolidation, relinking, automatic snapshots and durable undo. Capture requires segments/journal/repair and storage/device-loss recovery. Render jobs need a persistent queue, retry/resume and safe multi-output completion. Existing atomic save and destination-preservation tests are useful foundations, not proof of this entire subsystem.

### Exports and installers

Keep MP4, MOV, WebM, GIF, MP3 and WAV support, and finish source-size/1080p/1440p/4K, 24/30/60 and rational-rate handling. Add platform presets, conversion/upscale notices, size/time estimates, GIF loop controls, chapters, thumbnails/stills, batch outputs and completed-file/folder actions. A shared composition must replace preview/export discrepancies.

Actual Windows EXE/MSI, Apple-silicon and Intel Mac DMGs, and Linux AppImage remain missing. Linux DEB/RPM artifacts exist; any revised empty-state packages are identified separately in the validation record. All platforms still need clean-machine install/launch/upgrade/uninstall and real recording/permissions/media acceptance. Requested signing/notarization and signed update metadata remain incomplete. Current external FFmpeg setup on macOS/Windows does not meet the beginner requirement to avoid developer/runtime setup.

### Accessibility and languages

Finish keyboard-only editing, shortcut rebinding, screen-reader and high-contrast behavior, 200% scaling and matched-size native screenshot acceptance. Implement English, German, Spanish, French, Italian, Japanese, Dutch, Brazilian Portuguese, Turkish, Swedish, Icelandic, Estonian, Lithuanian and Slovak; treat Swiss German/French/Italian as locale variants rather than calling Switzerland a language. Current English literals are not localization support.

## 8. Implementation order and completion gates

The following is dependency order, not a reduction in required scope. No delivery date or completion percentage is inferred from this audit.

| Order | Work | Gate before claiming it complete |
| --- | --- | --- |
| 1 | Native Rust UI decision and canonical document/edit/time/composition model; project settings; source identities/attachments; persistence | Native interface acceptance, deterministic time mapping, undo/save/reopen and preview/export agreement on representative edits |
| 2 | Native capture, optional independent camera, separate audio, clocks, pointer and markers | Real OS/window/device/Wayland recordings with synchronized sources and recovery |
| 3 | Local speech, word alignment, captions/transcripts and pause/filler cleanup | Offline operation, accurate reviewed boundaries, original/finished transcript exports and individual restore |
| 4 | Camera paths, pointer effects, graphics, audio catalog and one-click recipes | A novice can select a time slice, apply/edit/undo each outcome and export the same result seen in preview |
| 5 | Model providers, full Manim authoring and 19 broker tools | Generate/edit/repair/cancel/render/inspect/insert with correct engine, alpha/timing and revision safety; manual/no-model path works |
| 6 | Remaining professional families: multicam, color/HDR, tracking/masks, advanced motion, specialized formats and interchange | Per-family behavior tests, explicit supported-format/feature coverage and honest loss reports |
| 7 | Cross-platform packaging and sustained scale/performance/accessibility qualification | Real installers on each target, dependency setup, representative hardware results and recoverable long-project workflows |

Release qualification should run throughout implementation, not wait until the last feature is written. A feature is not complete because its panel, schema, CI recipe or capability flag exists. Each capability needs a real edit/record/render path and its acceptance evidence.

## 9. Full requirement traceability

The table below retains every existing requirement ID. The companion CSV includes the original beginner action, original acceptance test, delivery-order label, source/spec evidence, implemented subset and exact missing work for each row.

| ID | Capability | Status | Remaining required work |
| --- | --- | --- | --- |
| CCP-001 | Canonical Rust project and time model | Partial | Canonical integer/rational time and source PTS; identities and explicit source-to-sequence maps; camera/cursor/effects/masks/nested scenes; project output settings, provenance, migrations and all editing authority in Rust. |
| CCP-002 | Shared render plan and isolated native workers | Partial | One composition for preview/export, native preview worker, full CPU/GPU effect parity, stale-result control and a documented media-engine qualification. Browser preview and FFmpeg export currently differ. |
| CCP-003 | Undoable connected timeline | Partial | Drag/reorder/trim clips, connected attachments, pinned events, multi-object atomic edits, nested scenes, persistent undo and independent media/video layer editing. Precision ripple/roll/slip/slide, split audio/video J/L trims and three-point edits also remain missing. |
| CCP-004 | Open source and unrestricted features | Implemented policy | Preserve this policy as missing features are built; the policy does not make those absent features available. All-platform release qualification remains separate. |
| CCP-B01 | Auto Zoom That Follows Your Pointer | Missing | Pointer/click/dwell/marker capture; suggestions and target clustering; readable fixed/follow focus; smooth easing/pan; manual overrides; duplicate-free re-analysis and exported camera paths. |
| CCP-B02 | Captions & .srt Subtitles | Partial | Offline recognition, model management, language detection, word alignment/correction, caption update/delete/timing UI, eight starter styles/karaoke, safe-area placement, import/VTT and full edit-aware rebuilding. Broader parity also requires qualified iTT and CEA-608 import/export/embedding workflows where the selected container supports them. |
| CCP-B03 | 1080p & 4K Exports at 60 fps | Partial | Named source/1080p60/4K60 presets, rational-rate handling and clear conversion notices; actual CPU/native-platform 1080p60/4K60 qualification. Configurable settings are not a throughput benchmark. |
| CCP-B04 | Every Background | Partial | All licensed wallpapers, gradients, animated/custom-image backgrounds; background blur, frame presets, padding, corners and shadows. No background catalog is currently implemented. |
| CCP-B05 | Pointer & Annotation | Partial | Editable recorded pointer, styles/smoothing/idle fade/ripples/halos; image/logo/arrow/ring/shape/highlighter/underline/step-number tools; static and tracked privacy masks; correct screen-versus-frame attachment. |
| CCP-B06 | Remove Pauses & Filler Words | Missing | Audio-based VAD and disfluency detection for uh/um/er/hmm/hmmm/mm/mmm/humm; contextual oh handling; useful-wait protection; padded cuts/crossfades; Natural/Tighter strength; review, individual restore and single-action undo. |
| CCP-B07 | Watermark-Free | Implemented policy | Retain the policy and qualify every future output path; source content or required third-party attribution is a separate matter. |
| CCP-012 | Screen and window recording | Partial | Beginner display/window picker, Linux/macOS selected-window support, Windows selection exposure, native Wayland portal/PipeWire, Windows Graphics Capture and ScreenCaptureKit paths, dropped-frame/overload reporting and display/device recovery. |
| CCP-013 | Separate microphone, system audio and webcam | Partial | Independent camera/clean screen sources, explicit shared clock/start offsets/drift correction, real sample/frame preflight, source meters, automatic loopback discovery and long-take/pause synchronization qualification. |
| CCP-014 | Countdown, pause and recording controls | Partial | Visible configurable countdown, recording pause/resume, restart/discard active take, global recording/focus-marker shortcuts, rebinding/conflict handling, minimized/tray controls and capture exclusion. |
| CCP-015 | Scheduled and overnight recording | Missing | Local-time schedule UI/model, permission/device/disk preflight, missed/sleeping/blocked-run states and recoverable long/overnight recording. No bypass of OS permission prompts. |
| CCP-016 | CPU baseline and optional acceleration | Partial | Auto per-stage policy; accelerated capture/decode/composition; MLX/Whisper CPU/CUDA/Metal workers; memory/resource scheduling; representative qualification and automatic result-preserving CPU fallback. Capture currently always uses libx264. |
| CCP-017 | Offline work and local models | Partial | Offline ASR, cleanup and other analysis; consented model downloads with size/license/hash, cache/delete/offline import; optional runtime setup and enforced local-only routing after providers are introduced. |
| CCP-018 | Installers for Linux, macOS and Windows | Partial | Actual Windows EXE/MSI, Apple-silicon/Intel DMGs and Linux AppImage; clean-machine install/launch/upgrade/uninstall, runtime provisioning without manual FFmpeg/Python setup, requested signing/notarization and signed updates. |
| CCP-019 | Range-first beginner editor | Partial | Working Focus/Add impact/Add music/Captions/Clean up/Pan/Hide/Make a short outcomes; keyboard/transcript selection, frame snapping/nudging, bounded range audition, explicit scope and novice usability acceptance. |
| CCP-020 | Music, SFX, fades and ducking | Partial | Waveforms; drag/trim/delete audio; music fitting/loop crossfades; editable narration-only ducking heard in preview; cue attachments/audition, loudness normalization, snap/SFX/mood catalog and asset credits. |
| CCP-021 | Voice cleanup and level matching | Missing | Denoise, hum reduction, voice isolation/clarity, EQ and consistent level matching, per-source bypass and intelligibility/boundary checks. |
| CCP-022 | Import, splice and layer media | Partial | Insert at selection, replace picture while keeping narration, true video overlays/multiple video tracks, image/SVG/animated-graphic import, source sound policy and media drag/drop assembly. Independent-layer opacity and blend operations are not implemented. |
| CCP-023 | Transcript-based editing | Missing | Recognized transcript view/search, word/sentence range selection, nondestructive delete/restore, source/original transcript preservation and synchronized camera/cursor/caption/effect edits. |
| CCP-024 | Basic speed changes and holds | Partial | One-click speed-up-waiting, holds/freeze frames, reverse/replay, variable speed/ramp curves and full linked-source time maps. Current UI/model does not implement these additional time operations. Transition controls and reviewed jump-cut smoothing are also missing. |
| CCP-025 | Manual focus and live pan | Missing | Exportable Focus here ease/hold/return, live-video Ken Burns, A-to-B pan rectangles, a single resolved camera path, correct crop/aspect interactions and editable focus clips. |
| CCP-026 | Layouts, crop and webcam bubble | Partial | Crop/Fit-Fill modes, recording padding/corners/shadow; bubble shape/drag/resize/mirror; camera/caption/control avoidance and independent per-layout composition. |
| CCP-027 | Animated graphics, cards and chapters | Partial | Editable grouped lower thirds/headlines/topic ribbons/corner teasers/logos/arrows/split comparisons; cards/chapters; child selection, reusable templates, safe reflow and long-text handling; pop/draw/typewriter and combined motions. |
| CCP-028 | Platform presets and export formats | Partial | LinkedIn/YouTube/Shorts/Reels/chat/source-quality presets; rational rates; GIF loop/size controls; estimates, explicit conversion notices, retry/queue/resume, completed-file playback/open-folder and full platform codec validation. |
| CCP-029 | Recovery, proxies and portable projects | Partial | Recording segments/journal/repair; disk-backed history/snapshots, proxy/cache/media identity service, missing-file relinking, portable project consolidation and persistent render recovery. |
| CCP-030 | Accessibility, shortcuts and localization | Partial | Full keyboard editing/remappable shortcuts, screen-reader/high-contrast/scaling qualification, translation catalogs for 14 requested languages and supported Swiss locale variants. Custom workspaces, secondary displays and their command/focus behavior remain unimplemented. |
| CCP-031 | Nested scenes and fixed timing | Missing | Compound scenes, secondary storylines, source-event attachment versus fixed sequence time, deleted-anchor behavior and nested edit/undo/save semantics. |
| CCP-032 | Alternate takes and media organization | Partial | Alternate takes/auditions/A-B comparison, libraries/events/keywords/ratings/smart collections, metadata/unused-media search and project/source snapshots. |
| CCP-033 | Shot and beat detection | Missing | Shot/edit detection, beat/bar grids and snap, narration-safe rhythmic suggestions and individually editable cut decisions. |
| CCP-034 | Local transcript and visual search | Missing | Local transcript index, phrase/time-range search, OCR screen-text search and optional visual/semantic scene indexing with source-aware seeking. |
| CCP-035 | Multicam synchronization and switching | Missing | Waveform/timecode synchronization, drift/manual offset handling, angle browser/switches, selected master microphone, reviewable automatic directing and camera/audio independence. |
| CCP-036 | Color and lighting repair | Missing | Webcam exposure/white balance, shot matching, intensity/bypass, wheels/curves/LUTs/scopes and protection of product-interface colors. |
| CCP-037 | Advanced masks, segmentation and optical-flow tracking | Missing | Static/tracked blur, mosaic/opaque masks, person/object segmentation, background removal, keying and edge/occlusion/lost-track correction through the full edited interval. Explicit chroma/luma keying and advanced rotoscoping, surface and 3D-camera tracking are additional unimplemented compositing/parity requirements. |
| CCP-038 | End-to-end HDR and color management | Missing | Declared input/working/output spaces, 10-bit/HDR processing, tone mapping, LUT interpretation, appropriate monitoring and metadata/precision validation. |
| CCP-039 | Optical-flow retiming and motion blur | Missing | Optical-flow interpolation, motion-aware blur including retimed footage, artifact review, cache and qualified CPU/accelerated implementations. Stabilization and rolling-shutter repair are explicit additional parity subrequirements, with crop/artifact review. |
| CCP-040 | Audio roles, channels and stem exports | Partial | Separate computer-sound role, editable routing/buses/subroles/channel maps, mute/solo/pan, multichannel processing and individual stems whose recombination follows a defined mix policy. |
| CCP-041 | Editorial interchange | Missing | Versioned FCPXML/OTIO adapters, supported-feature inventory, round-trip testing and clear loss/bake reports for unsupported effects or media metadata. Qualify the current FCPXML 1.15 exchange subset rather than claiming arbitrary lossless native-library interchange. |
| CCP-042 | Professional camera and RAW media | Missing | Explicit supported camera formats/profiles, RAW/depth/Cinematic controls where feasible, metadata/timecode/orientation/color interpretation, optimized media and qualified redistribution. |
| CCP-043 | Advanced motion authoring and effect extensions | Missing | Property keyframes/curves/easing, adjustment clips, reusable parameterized 2D/3D templates/behaviors, effect ordering and isolated/versioned extension execution. |
| CCP-044 | 360-degree and spatial video | Missing | 360 projection/orientation/patching and separate stereo/spatial import/edit/preview/export, eye order and correct format metadata. |
| CCP-045 | Batch and distributed delivery | Missing | Durable multi-output batch queue, interrupted-job resume, destination variants and optional trusted distributed workers with verified output equivalence. |
| CCP-046 | Native Rust application and frontend | Architecture deviation | The prior acceptance criterion requires a Rust-rendered UI without a web shell. Native toolkit/software-GPU/accessibility qualification and the canonical Rust edit/motion services remain unmet. Iced was a candidate, not an already qualified implementation. |
| CCP-047 | Fluid liquid-gel and water UI motion | Partial | Reusable interruptible native spring/ripple/gel surface motion, adaptive decorative cost, stable timeline geometry and measured p95 input/frame/startup/scrubbing budgets during background work. |
| CCP-048 | Live picture-in-picture recording and editing | Partial | Real preflight/live PiP preview, clean synchronized screen/camera sources plus composed take, editable bubbles/placement/layouts, multiple insets, no double capture and camera/caption/focus avoidance. |
| CCP-049 | Export a readable transcript | Partial | Automatic transcript content, original versus finished scope, timestamp options, source/speaker provenance, Markdown/word-JSON and complete cut/reorder/insert/retime behavior with preserved source words. |
| CCP-050 | Reference-matched visuals and explicit action scope | Partial | Approved matched-size native visual comparisons, exact component/state implementation, accessible/scaled states and working scope-aware automation behind the controls. Latest dropdown request supersedes the old visible six-action strip placement; empty/new projects must show Nexyra branding and no pretend media. |
| CCP-051 | Enterprise capacity without artificial quotas | Partial | Virtualized/paged timelines, disk-backed indexes/history, incremental waveforms/thumbnails, proxies, bounded caches, prioritized queues, recoverable storage exhaustion and published scale/performance qualification. |
| CCP-052 | Cursor pulse and click emphasis | Missing | Hotspot-anchored enlarge/pulse/shrink following recorded movement, selectable click/range triggers, independent ripple/halo/snap, source-time remapping and honest baked-cursor fallback. |
| CCP-053 | Direct overlay placement and entrance/exit animation | Partial | All-element drag/resize/rotate/group/z-order/snapping, independent Enter/During/Exit timing, combined slide+fade, ghost poses, duration fitting/locks, frame-versus-recording attachment and property keyframes. |
| CCP-054 | Full ManimGL and Manim Community authoring | Missing | First-class pinned ManimGL and separate Manim Community adapters; arbitrary multi-file Python/assets/dependencies, editable code/manual rendering, transparent output and source-linked generated timeline assets with revision history. |
| CCP-055 | Optional OpenAI, Ollama and vLLM animation assistant | Missing | Optional OpenAI API, Ollama/Qwen and vLLM providers; model discovery/test/streaming/history, tools/vision qualification, OS credential storage, actual execution-location display, authorized context and enforced local-only routing. |
| CCP-056 | Model-callable Manim tools and render repair | Missing | Implemented Rust broker and isolated workers; exact-runtime docs, revision-checked source edits, discovery/validation/render/status/cancel/frame inspection, repair, dependency workflow and verified atomic timeline insertion/update. |

## 10. Source evidence and verification boundaries

The authoritative implementation evidence is the source bundled with this audit:

- frontend/app.js, frontend/index.html and frontend/styles.css: interaction, nested panels, frontend edit/history logic, preview and empty-state behavior.
- crates/creator-core/src/model.rs: schema, time operations, text/caption objects, validation, save and transcript/SRT generation.
- crates/creator-core/src/media.rs: import/probe behavior and the current absence of a still-image importer.
- crates/creator-core/src/export.rs: actual filters, formats, encoders, text animation, mixing and unsupported effects.
- src-tauri/src/capture.rs: platform capture arguments, camera compositing and separate audio extraction.
- src-tauri/src/commands.rs, main.rs and jobs.rs: registered native commands, explicit unavailable capabilities, checkpoints and export workers.
- src-tauri/tauri.conf.json, scripts and .github/workflows/installers.yml: build recipes and packaged resources, not proof that every platform artifact exists.
- specs/PRODUCT_SPEC.md, DESIGN_SPEC.md, AUTOMATION_MATRIX.csv, MANIM_INTEGRATION.md and MANIM_TOOLS.json: retained prior requirements; specs/README.md records newer decisions.

Historical Rust/FFmpeg and mocked-bridge checks are recorded in VALIDATION.md. They do not establish native screen capture, microphone/camera operation, GPU acceleration, long-recording synchronization, 4K/60 throughput, complete accessibility or Final Cut feature parity. The empty-state UI fix and any resulting package rebuild are the only runtime changes associated with this audit; all other missing capabilities above remain implementation work.

The updated source package contains the complete specification and this status register. The full requested product remains the target.
