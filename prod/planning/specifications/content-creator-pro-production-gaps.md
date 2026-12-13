# Content Creator Pro by Nexyra — functionality not complete end to end for production

## Basis and interpretation

This checklist is based on the latest delivered 0.1.0 source, including the Nexyra empty-state revision, its full specification audit and its retained validation evidence. The recovered source archive matches SHA-256 ec3f5d756108617c9181ee39cfe4e1d587c1220a5a1a19cb93940c2ff9a7b5ca. No new implementation, platform build, native capture run or performance benchmark was performed for this checklist.

**The application is not ready for the complete production workflow requested.** A feature qualifies end to end only when a user can install/setup the app, create or import real media, perform the edit, review its real output, export it correctly, save/reopen it and handle relevant failures on a supported production platform.

Status terms:

- **Missing:** no working implementation of the required workflow was found.
- **Partial:** some real functionality exists, but required steps or integration are absent or incorrect.
- **Unverified:** implementation or an artifact exists, but production acceptance on the required OS/hardware/workload is not established. This does not mean it has been proven broken.
- **Architecture unmet:** the delivered implementation does not meet an explicit architecture requirement.

The 44 workflow groups below start with the user's six areas and cover all 54 non-policy capability records in the retained 56-record matrix. Grouping and status are not a completion percentage. The existing no-paywall/open-source and no-watermark policies are intentionally not mislabeled as missing functionality. All requested scope remains in place; build sequencing does not remove an obligation.


## A. The six starting areas

### 1. Native Rust interface, gel/water motion and measured responsiveness

**Status:** Partial; architecture unmet.

**Current evidence:** Rust host/core and reference-style webview UI exist, with short CSS transitions and reduced-motion behavior.

**What prevents completion:** The explicit Rust-rendered/no-web-shell requirement is unmet. The native interruptible gel motion system, exact native visual acceptance and measured input/frame/startup/scrubbing budgets under media load are absent or unverified.

**Production acceptance:** Run the required native UI on all targets; interrupt animations and scrub/edit during rendering without blocked input, unstable hit targets or timeline movement. Meet the agreed performance budgets on named hardware, including reduced-motion and software-rendering cases.

**Traceability:** CCP-046; CCP-047; CCP-050.
### 2. Common preview/export rendering and audio behavior

**Status:** Partial.

**Current evidence:** Browser preview and an FFmpeg exporter exist; representative CPU export graphs have real integration evidence.

**What prevents completion:** Separate renderers disagree on text/subtitle appearance and audio processing. Preview gain stops at 100%; ducking/limiting are export-only. Export ducking includes non-music audio rather than an explicit selected-narration-only policy. Some exportable formats cannot play in the system webview; complete viewer navigation and bounded selection playback are unimplemented.

**Production acceptance:** Preview and export the same edited ranges with matching timing, framing, typography, captions, alpha and audible mix behavior across supported formats/backends. Use declared visual/audio tolerances rather than claiming every encoder produces identical pixels.

**Traceability:** CCP-002; CCP-028.
### 3. Proxies, virtualized timelines, bounded caches and incremental media analysis

**Status:** Missing for the required workflow.

**Current evidence:** Direct media playback and in-memory timeline rendering exist.

**What prevents completion:** No complete proxy/original switching, paged timeline, bounded decoded-frame cache or incremental thumbnail/waveform service exists. Timeline rendering rebuilds all nodes; history clones the full project; created audio players are retained. Representative long-project memory, scrub and interaction performance has not been qualified.

**Production acceptance:** Open and edit representative long/high-resolution projects while background analysis runs; keep memory and interaction within agreed budgets. Regenerate caches safely and render from originals without quality loss or broken source links.

**Traceability:** CCP-029; CCP-051.
### 4. Disk-backed history, durable jobs, relinking and portable projects

**Status:** Partial.

**Current evidence:** Session undo, atomic project saves, one recovery checkpoint and cancellable in-memory export jobs exist.

**What prevents completion:** History is not a durable disk-backed journal; jobs do not resume after restart. Media identity, relink, consolidation, portable packaging and full crash-recovery workflows are missing.

**Production acceptance:** Save/restart/crash-recover a complex project, restore its supported history, relink moved media and transfer it to another machine. Resume or safely restart interrupted jobs while preserving existing destination files.

**Traceability:** CCP-003; CCP-029; CCP-045; CCP-051.
### 5. Complete keyboard editing, accessibility, localization and workspace control

**Status:** Partial.

**Current evidence:** Some accessible labels, numeric controls, Save/Undo/Escape behavior and reduced-motion CSS exist.

**What prevents completion:** Complete keyboard editing, shortcut rebinding/conflict handling, native screen-reader/high-contrast/200%-scale acceptance, custom workspaces/secondary displays and localization are incomplete. The requested language catalogs are absent.

**Production acceptance:** Complete record-to-export tasks with keyboard and supported assistive technologies on every target. Verify translation coverage and layout for English, German, Spanish, French, Italian, Japanese, Dutch, Brazilian Portuguese, Turkish, Swedish, Icelandic, Estonian, Lithuanian and Slovak, plus the agreed Swiss locale variants.

**Traceability:** CCP-030; CCP-050.
### 6. Windows/macOS/AppImage releases and clean-machine acceptance

**Status:** Partial; platform acceptance unverified.

**Current evidence:** Actual Linux DEB/RPM packages were built and inspected. Native --version/--self-check work. Windows/macOS/AppImage build recipes exist.

**What prevents completion:** Actual Windows EXE/MSI, Apple-silicon/Intel Mac DMG and Linux AppImage deliveries remain missing. Clean-machine install/launch/record/export/upgrade/uninstall, signing/notarization, signed updates and beginner-friendly runtime provisioning remain unqualified or absent.

**Production acceptance:** Install real release artifacts on each supported clean OS/architecture without developer tools; grant normal OS permissions, record/edit/export, upgrade without project loss and uninstall cleanly. Validate the actual shipped dependencies and signatures.

**Traceability:** CCP-018.

## B. Project integrity and recording

### 7. Project-owned settings, canonical timing and edit consistency

**Status:** Partial.

**Current evidence:** Versioned JSON, simple timeline transforms and validation exist; time is represented with floating-point seconds.

**What prevents completion:** Dimensions, frame rate, background, encoder, burn-in and ducking are global frontend preferences rather than project data/undo. Canonical rational/integer time, original source timestamps, full attachment mappings, schema migrations and one Rust editing authority remain missing.

**Production acceptance:** Reopen two projects with different settings and preserve each exactly. Edit mixed-rate/variable-rate footage without drift, migrate older projects and apply all related time changes atomically through undo/redo.

**Traceability:** CCP-001; CCP-003.
### 8. Native whole-screen/window capture on all three platforms

**Status:** Partial; native capture unverified.

**Current evidence:** FFmpeg X11, Windows GDI/DirectShow and macOS AVFoundation command adapters exist.

**What prevents completion:** Wayland capture is explicitly rejected. Native portal/PipeWire, Windows Graphics Capture and ScreenCaptureKit workflows are missing, along with complete display/window selection, mixed-DPI coordinates and display/source-change recovery.

**Production acceptance:** Choose a real screen/window and capture it on qualified X11/Wayland/Windows/macOS desktops; move/resize windows or change displays and preserve intended framing, correct permission behavior and usable saved footage.

**Traceability:** CCP-012.
### 9. Device preflight, independent audio and synchronized source acquisition

**Status:** Partial; hardware behavior unverified.

**Current evidence:** Adapters can map microphone/system audio separately and extract independent lossless tracks after recording.

**What prevents completion:** Capability flags identify input backends rather than verified samples/frames/permissions. Novice device/loopback discovery, live meters, shared monotonic clocks, source offsets and drift/reconnect behavior are incomplete.

**Production acceptance:** Verify actual mic and computer-sound samples before recording, capture them separately, edit their levels independently and retain synchronization over long recordings and source interruptions. Avoid silently duplicating or dropping audio.

**Traceability:** CCP-013.
### 10. Countdown, pause/resume, take controls and recording shortcuts

**Status:** Partial.

**Current evidence:** Start/stop recording and an in-window elapsed timer exist.

**What prevents completion:** Visible countdown, true recording pause/resume, restart/discard active take, global remappable controls, focus markers, tray/minimized controls and capture exclusion of those controls are missing.

**Production acceptance:** Operate recording from the keyboard or minimized controls, pause/resume without timestamp discontinuity, mark a focus point and restart/discard a take deliberately. Keep controller/camera-preview windows out of the recorded picture where supported.

**Traceability:** CCP-014.
### 11. Scheduled, overnight and interruption-recoverable recording

**Status:** Missing for the required workflow.

**Current evidence:** Capture writes one Matroska file and can report a recovery path after failure.

**What prevents completion:** No scheduler, local-time/missed-run state, capture segment journal, low-disk preflight, repair/reopen workflow or qualified long-recording device/storage recovery exists.

**Production acceptance:** Schedule a take, handle a sleeping/blocked machine honestly, and recover usable synchronized segments after process failure, storage exhaustion or device loss. Normal OS permission requirements must remain respected.

**Traceability:** CCP-015; CCP-029.
### 12. Optional live webcam PiP with independent editing

**Status:** Partial; hardware behavior unverified.

**Current evidence:** Camera is off by default; enabling it can bake a fixed lower-right inset into the saved screen video.

**What prevents completion:** Live preflight/recording preview and separate clean-screen/camera sources are missing. The inset cannot be freely moved, resized, cropped, mirrored, reshaped, hidden, swapped or automatically kept away from zoom targets/captions after recording.

**Production acceptance:** Record with or without a camera, then reposition/reshape/remove its independent synchronized layer; save/reopen and export the same composition. Support agreed screen/presenter/both/side-by-side layouts and imported-video insets.

**Traceability:** CCP-013; CCP-026; CCP-048.

## C. Pointer and camera movement

### 13. Pointer telemetry, editable cursor and pulse/ripple effects

**Status:** Missing.

**Current evidence:** The system cursor is baked into captured pixels. Hidden markup and unused pulse CSS do not create an exported cursor effect.

**What prevents completion:** Timestamped pointer/click/shape/hotspot metadata, cursor-free capture, DPI/crop transforms, editable styles/smoothing/idle fade and hotspot-anchored enlarge-pulse-shrink/ripple/halo rendering are absent.

**Production acceptance:** Record a pointer action, cut/retime/move its clip and preserve the event on the right frame and location. Change pointer size/style and export without a duplicate baked cursor or a jumping click target; label unsupported capture cases clearly.

**Traceability:** CCP-B05; CCP-052.
### 14. Manual focus, sidebar zoom and live-video Ken Burns/pan

**Status:** Missing.

**Current evidence:** Viewer magnification exists for inspection; the hand toggle does not apply a viewer translation.

**What prevents completion:** No exportable Focus here interval, zoom-in/hold/zoom-out, A-to-B pan, live-video Ken Burns path or editable camera-path object exists.

**Production acceptance:** Select a time slice, point to the sidebar and apply a readable ease/hold/return zoom or pan. Refine it, undo it, save/reopen and export the same move without hiding the demonstrated control.

**Traceability:** CCP-025.
### 15. Automatic zoom suggestions and pointer-follow framing

**Status:** Missing.

**Current evidence:** The interface reports the capability unavailable.

**What prevents completion:** Click/dwell/marker analysis, target clustering, dead zones, readable hold periods, a unified focus path, smooth nearby transitions and manual-override/idempotence rules are absent.

**Production acceptance:** Generate sensible focus moves from a real recording, review/adjust them, rerun without duplicates and preserve manual decisions. Cuts and retiming must keep the focus on the action shown in the finished video.

**Traceability:** CCP-B01.

## D. Speech, captions, transcripts and cleanup

### 16. Offline speech recognition and model lifecycle

**Status:** Missing.

**Current evidence:** No speech worker or model inference is connected.

**What prevents completion:** Whisper CPU/CUDA/Metal/MLX execution, language detection/selection, narration-source selection, word alignment and model download/hash/license/cache/offline-import/delete workflows are missing.

**Production acceptance:** Install or import a model, disconnect the network, transcribe the intended source and produce usable timed words. Cancel/resume safely, handle model errors and keep CPU operation available without requiring a cloud account.

**Traceability:** CCP-017; CCP-B02; CCP-016.
### 17. Editable captions, eight styles and subtitle delivery

**Status:** Partial.

**Current evidence:** Users can add manual timed captions, burn them into export and write SRT.

**What prevents completion:** The GUI lacks full update/delete/timing correction. Automatic words, eight presets/karaoke, wrapping/safe-area placement, imported or multiple-language captions and qualified additional subtitle formats are missing.

**Production acceptance:** Generate/import captions, correct/delete/retime words, choose a style and verify preview, burned output and sidecars after editing and reopening. Qualify VTT and broader iTT/CEA-608 workflows against the supported containers.

**Traceability:** CCP-B02.
### 18. Transcript export and editing the video through its transcript

**Status:** Partial.

**Current evidence:** TXT export concatenates manually entered caption text in edited order; SRT uses caption intervals.

**What prevents completion:** No recognized transcript editor, sentence-based delete/restore, original-versus-finished scope, timestamps/speaker/source options or Markdown/timed JSON output exists. Manual captions have empty word arrays, so a cut through a sentence cannot remove just its deleted words from the exported text.

**Production acceptance:** Transcribe, delete or restore a sentence, splice/retime the video, then export original and finished transcripts that accurately reflect their respective media. Preserve the source words and timing across save/reopen.

**Traceability:** CCP-023; CCP-049.
### 19. Automatic pause and filler-sound removal

**Status:** Missing.

**Current evidence:** Manual time-range deletion exists.

**What prevents completion:** Audio-based pause/disfluency detection, contextual handling of uh/um/hmm/mmm/humm and meaningful oh, useful-wait protection, Natural/Tighter strength, padded/crossfaded boundaries and review/restore are missing.

**Production acceptance:** Clean a real narrated demo without truncating words or deleting necessary reading/loading/action time. Preview proposed cuts, restore individual ones and undo the whole pass while retaining synchronization with picture, camera, captions and focus.

**Traceability:** CCP-B06.
### 20. Voice denoise, hum removal, clarity and level matching

**Status:** Missing.

**Current evidence:** Volume controls and final export limiting exist.

**What prevents completion:** A coherent per-source cleanup chain with denoise/hum removal, voice isolation/EQ, level matching and bypass is absent; peak limiting alone does not clean speech.

**Production acceptance:** Apply cleanup to the chosen narration, audition before/after and preserve intelligibility, natural pauses and sync. Hear the same cleanup in preview and export, with reversible per-source settings.

**Traceability:** CCP-021.

## E. Timeline, graphics, audio and one-click editing

### 21. Drag-based and precision timeline editing

**Status:** Partial.

**Current evidence:** Ruler range selection, numeric timing, split and ripple-delete exist for the simple model.

**What prevents completion:** Clip-body move/reorder, trim handles, duplicate, real snapping, frame nudges, trim-before/after and roll/slip/slide/J-L/three-point workflows are incomplete or absent.

**Production acceptance:** Move/trim/insert clips with pointer and keyboard at frame precision, without selection/trim gesture conflicts. Keep connected content in sync and preserve edits through undo, save/reopen and export.

**Traceability:** CCP-003; CCP-019.
### 22. Importing, splicing and layering videos, images and graphics

**Status:** Partial.

**Current evidence:** Video imports append to one nonoverlapping primary sequence; audio imports become independent layers.

**What prevents completion:** Insert-at-selection, replace-picture-keep-narration, multiple video overlays, alpha/blend handling, still-image/SVG/logo import and full drag/drop assembly are missing. A graphics-importer error message does not correspond to an implemented importer.

**Production acceptance:** Insert or replace a chosen interval and overlay an image/video while retaining intended narration. Verify duration, crop, alpha, source sound, save/reopen and final compositing.

**Traceability:** CCP-022.
### 23. Connected elements, grouped demo steps and nested scenes

**Status:** Missing for the required model.

**Current evidence:** Simple time remapping handles current primary video/audio/text/caption objects.

**What prevents completion:** No explicit attachment graph for camera/cursor/zoom/graphics/cues, compound scenes, secondary storylines, pinned independent timing or deleted-anchor handling exists.

**Production acceptance:** Move or retime a demo step and have its narration, focus, camera, captions and cues follow according to their attachment policy. Edit a nested scene, restore it and preserve fixed events deliberately.

**Traceability:** CCP-003; CCP-031.
### 24. Advanced speed changes, holds, reverse and transitions

**Status:** Partial.

**Current evidence:** Constant positive speed and pitch-preserving exported audio retiming exist, with representative historical core/render tests.

**What prevents completion:** Freeze/hold, reverse/replay, variable ramps, one-click waiting removal, transition controls, reviewed jump-cut smoothing and optical-flow slow motion remain missing.

**Production acceptance:** Retime or hold a selected action while preserving linked source mappings and intelligible audio. Preview artifacts, adjust/revert and obtain the same timing and transitions in the exported file.

**Traceability:** CCP-024; CCP-039.
### 25. Broadcast graphics, annotations, title cards and chapters

**Status:** Partial.

**Current evidence:** Simple timed text overlays are implemented.

**What prevents completion:** Editable lower thirds, headlines, topic ribbons, corner cards, metric/step cards, logos/split comparisons, arrows/shapes/highlighters, reusable templates and real title/end/chapter objects are missing.

**Production acceptance:** Choose a graphic for the selected slice, edit its text/style, position it, handle long text and reuse it. Preserve editable children, chapter metadata, timing and correct output after reopen.

**Traceability:** CCP-B05; CCP-027.
### 26. Direct placement and combined Enter/During/Exit animation

**Status:** Partial.

**Current evidence:** Text position can be dragged; text has one fade OR slide entrance/exit and a shared transition duration.

**What prevents completion:** All-element resize/rotate/group/z-order/lock/nudge, independent timings, combined slide-and-fade, During motion, pop/draw/typewriter, ghost poses and full easing/keyframes are missing. Current transition duration fitting is silently clamped.

**Production acceptance:** Drag any supported element into place, select independent entry/hold/exit behavior and adjust it visibly. Frame- versus recording-attached transforms must behave correctly through zooms, cuts, aspect changes and export.

**Traceability:** CCP-053; CCP-043.
### 27. Backgrounds, frames, crop and multi-aspect layouts

**Status:** Partial.

**Current evidence:** Solid background color, dimensions and basic fit/padding exist.

**What prevents completion:** Wallpapers, gradients, custom/animated backgrounds, blur, frame/corner/shadow controls, full crop/Fit-Fill and reusable readable 16:9/9:16/1:1/4:5 layouts are incomplete.

**Production acceptance:** Change an edit between landscape and social layouts while keeping screen text, camera, captions and graphics readable. Save each layout independently and export the intended framing/background.

**Traceability:** CCP-B04; CCP-026.
### 28. Audio timeline editing, music fit, fades, ducking and stems

**Status:** Partial.

**Current evidence:** User-imported audio, numeric placement/gain/fades, simple roles and export-side ducking exist.

**What prevents completion:** Waveform-driven drag/trim/delete, music fitting/loop crossfades, source-event cues, narration-only preview-consistent ducking, mute/solo/pan, buses/subroles/channels and separate stems remain incomplete.

**Production acceptance:** Place music and effects on the selected range, fit and fade them, hear the true mix in preview and export without clipping or unexpected ducking. Export selected stems with an explicit recombination policy.

**Traceability:** CCP-020; CCP-040.
### 29. Licensed sound/music catalog, attention cues and beat/shot analysis

**Status:** Missing.

**Current evidence:** Users can import their own audio; there is no integrated reusable asset/analysis system.

**What prevents completion:** Snap/pop/whoosh/impact/riser packs, serious-tension/calm/confident music choices, license/credit records, cue audition/normalization, beat grids and shot/edit detection are missing.

**Production acceptance:** Select an appropriate reusable asset, audition it, attach it to the intended event and retain its provenance. Analyze beats/shots locally and make reviewable rhythm suggestions without damaging narration or promising engagement results.

**Traceability:** CCP-020; CCP-027; CCP-033.
### 30. One-click polish and range-scoped automation

**Status:** Missing for the promised outcomes.

**Current evidence:** Timeline chooser and closable nested panels work in the frontend; many automation panels explain unavailable capabilities.

**What prevents completion:** Polish recording, Focus/Follow/Pan, Add impact, automatic music, Hide this, Make a short and destination finishing lack complete analysis-to-edit pipelines. Scope, review, manual-edit preservation and duplicate-free reapplication are not implemented across these recipes.

**Production acceptance:** Select a slice or project, run an action, inspect its changes, adjust ordinary timeline objects and undo once. Closing/reopening a panel must preserve selection, and repeating an action must not duplicate or overwrite newer manual work.

**Traceability:** CCP-019; CCP-050; CCP-B01; CCP-B06.

## F. Manim, models and hardware

### 31. Full Manim authoring and managed rendering runtimes

**Status:** Missing.

**Current evidence:** An already rendered animation can be imported as ordinary video.

**What prevents completion:** First-class pinned ManimGL and separate Manim Community adapters, arbitrary multi-file Python/assets/fonts/TeX/plugins, editable source, manual/no-model rendering, managed dependencies and source-linked clips are absent. Internal Python objects do not automatically become separately draggable native elements; that requires exposed bindings.

**Production acceptance:** Create or import a custom project, choose the exact engine, render and refine it without a model, then insert an alpha-capable result and reopen its source from the timeline. Preserve runtime and asset versions for reproducibility.

**Traceability:** CCP-054.
### 32. OpenAI API, Ollama/Qwen and vLLM connections

**Status:** Missing.

**Current evidence:** No provider requests, model connections or model credential store are implemented.

**What prevents completion:** Connection/model discovery, testing, streaming, conversation history, tool/vision capability checks, secure credentials, selected-context routing, user-controlled Stop/resource controls and accurate local/server/cloud labels are absent. An enforced local-only policy is not implemented for future provider operations.

**Production acceptance:** Connect each qualified provider, generate/refine the same animation task and handle errors/cancellation. Keep keys out of projects/logs/workers and ensure local-only never switches to cloud; text-only models must not claim frame inspection.

**Traceability:** CCP-055; CCP-017.
### 33. Manim tools, generation/repair loop and safe timeline insertion

**Status:** Missing.

**Current evidence:** Nineteen tool contracts exist as specifications; no working Manim broker registers them.

**What prevents completion:** Runtime/docs lookup, revisioned source operations, static/runtime scene discovery, validation/render/status/cancel, frame inspection, dependency/control workflows and atomic insert/update/restore are missing. Schemas are not an executable or isolated tool system.

**Production acceptance:** Generate code, diagnose/fix a failed render, inspect verified frames, cancel safely and insert/update the intended range. Preserve last good output and reject stale completions; verify actual frame rate, duration, color and alpha before insertion.

**Traceability:** CCP-056.
### 34. Complete CPU operation and optional NVIDIA/Apple/MLX acceleration

**Status:** Partial; hardware acceptance unverified.

**Current evidence:** CPU encoding works for the implemented subset; NVENC/VideoToolbox export adapters and small probes exist. Recording uses software libx264.

**What prevents completion:** GPU capture/decode/composition, inference workers including MLX, per-stage Auto selection, memory/resource scheduling and robust CPU fallback are missing or unqualified. Export encoder support does not establish those other stages.

**Production acceptance:** Run every released feature on the qualified CPU baseline, then qualify optional acceleration per stage on real hardware. Handle low memory or backend failure without changing the requested result or blocking recording/playback.

**Traceability:** CCP-016; CCP-017.

## G. Professional workflows and delivery

### 35. Media organization, alternative takes and content search

**Status:** Partial.

**Current evidence:** Imported files can be displayed and filtered by filename/display text.

**What prevents completion:** Libraries/events, keywords/ratings/smart collections, take auditions/A-B versions, timeline/source indexing, transcript/OCR/visual search and useful source-aware navigation are missing. The Workspace tab changes selection styling but does not provide a separate collection workflow.

**Production acceptance:** Find a spoken phrase or screen, compare takes, organize reusable media and seek to the correct source/sequence interval after cuts and relinking. Preserve organization and alternatives after reopening.

**Traceability:** CCP-032; CCP-034.
### 36. Multicam synchronization and angle switching

**Status:** Missing.

**Current evidence:** There is no multicamera/angle project or render model.

**What prevents completion:** Waveform/timecode sync, manual offset/drift correction, angle view/switches, independent master audio and reviewable automatic directing are absent.

**Production acceptance:** Import several cameras and a master microphone, synchronize, switch angles, edit/retime the result and preserve sync and chosen audio through save/reopen/export.

**Traceability:** CCP-035.
### 37. Color correction, matching and end-to-end HDR

**Status:** Missing.

**Current evidence:** No color-editing pipeline exists; ordinary output normalizes to yuv420p.

**What prevents completion:** Webcam exposure/white balance, shot matching, wheels/curves/LUTs/scopes, declared input/working/output spaces, 10-bit/HDR, tone mapping and metadata validation are missing.

**Production acceptance:** Correct and match supported footage without distorting product-interface colors, preview in a declared display pipeline and deliver correctly tagged SDR/HDR at the promised precision. Save/reopen must preserve the grade.

**Traceability:** CCP-036; CCP-038.
### 38. Privacy masks, keying, background removal and object tracking

**Status:** Missing.

**Current evidence:** No functional mask/segmentation/tracker model or exporter is present.

**What prevents completion:** Static/tracked blur/mosaic/opaque masks, chroma/luma keying, segmentation, background replacement, label/effect attachment, occlusion/lost-track correction and advanced surface/3D-camera tracking are unimplemented.

**Production acceptance:** Hide or isolate the selected target for the entire edited interval, correct tracking failures and verify no sensitive frame is exposed by cuts, transitions, motion or export. Preserve layer/alpha behavior and reversible controls.

**Traceability:** CCP-037; CCP-B05.
### 39. Stabilization, rolling-shutter repair and motion blur

**Status:** Missing.

**Current evidence:** No qualifying stabilization or motion-aware processing path exists.

**What prevents completion:** Shake correction, rolling-shutter repair, crop preview, natural motion blur and qualified CPU/accelerated artifact handling are absent.

**Production acceptance:** Analyze representative footage, show the framing/artifact tradeoff, allow strength/bypass changes and export the same reviewed result, including retimed footage.

**Traceability:** CCP-039.
### 40. Professional camera/RAW, depth/Cinematic, 360 and spatial media

**Status:** Missing as qualified workflows.

**Current evidence:** Generic FFprobe/FFmpeg import can handle some media; this is not qualification of specialized editing.

**What prevents completion:** Declared camera/profile support, RAW/depth/focus controls where feasible, camera metadata/color/timecode interpretation, 360 projection/orientation and paired-eye spatial composition/metadata are absent.

**Production acceptance:** Publish and test an explicit supported-format matrix. Import, edit, preview and export each supported format with correct metadata and controls; identify unsupported formats without promising universal proprietary-format compatibility.

**Traceability:** CCP-042; CCP-044.
### 41. Advanced motion authoring, effect extensions and ecosystem equivalents

**Status:** Missing.

**Current evidence:** Simple text animation is available; there is no advanced motion/effect authoring system.

**What prevents completion:** Property curves/keyframes/easing, adjustment clips, effect ordering, reusable parameterized 2D/3D motion and isolated/versioned extensions are absent. Separately scoped equivalents to broader Motion/Creator Studio/iPad workflows are also unfinished, including advanced template/particle authoring, asset/image tools, live drawing/multicam and automated montage/adaptive music.

**Production acceptance:** Author and reuse an effect/template, refine generated animation and reproduce it after reopen. Qualify extension failures and versioning. Treat ecosystem equivalents as independently implemented desktop capabilities, not access to another product’s proprietary assets.

**Traceability:** CCP-043; CCP-027.
### 42. Qualified 1080p/4K60 exports and destination-specific finishing

**Status:** Partial; target throughput unverified.

**Current evidence:** MP4/MOV/WebM/GIF/MP3/WAV graphs, configurable dimensions/fps, progress and cancellation exist; small CPU MP4/WAV cases were rendered and inspected.

**What prevents completion:** Full platform codec qualification, named source/1080p/1440p/4K and LinkedIn/YouTube/Shorts/Reels/chat presets, rational rates/VFR conform, explicit upscaling notices, GIF loop controls, estimates and finished-file/folder actions remain incomplete. Sustained 4K60 performance has not been established.

**Production acceptance:** Export representative real projects at the promised dimensions/rates on qualified hardware, verify duration/sync/frames/audio and play the result in target players. Correctly apply captions/layouts and report conversion or unsupported output choices.

**Traceability:** CCP-B03; CCP-028.
### 43. FCPXML/OTIO editorial interchange

**Status:** Missing.

**Current evidence:** Current project exchange is the app’s own JSON.

**What prevents completion:** Versioned FCPXML/OTIO adapters, a qualified FCPXML 1.15 subset, round-trip tests and loss/bake reports are absent.

**Production acceptance:** Exchange a declared supported edit subset, verify source/timing/layout metadata and expose unsupported effects or fonts explicitly. Arbitrary lossless native-project interchange must not be inferred from XML parsing.

**Traceability:** CCP-041.
### 44. Batch variants, mastering and durable/distributed delivery

**Status:** Missing for the required workflow.

**Current evidence:** In-memory export workers exist and the interface follows one current job.

**What prevents completion:** Persistent multi-output queues, landscape/vertical/social variants, independent destination settings, retry/resume, broader mastering/still/image-sequence outputs and optional trusted distributed rendering are missing.

**Production acceptance:** Queue multiple versions, restart or interrupt workers and recover without losing settings or overwriting good output. Verify every result, preserve job provenance and qualify any optional remote worker against the local render contract.

**Traceability:** CCP-045; CCP-028; CCP-040.

## Concrete workflows that still fail the complete-product requirement

1. **Install on a clean supported machine → grant permissions → record a window with voice and optional editable webcam → stop → edit → export.** Missing native platform integration, unavailable target installers, incomplete device setup and baked webcam video break this full journey; actual native capture acceptance is also absent.
2. **Record → one-click Polish → review pause/filler removals, captions and automatic focus → adjust → undo → export.** Recognition, cleanup, pointer telemetry, focus paths and the coordinated automation transaction do not exist.
3. **Select a timeline slice → add an animated graphic and snap → drag/resize it → preview → export → reopen and refine.** Simple text/audio subsets exist, but image/template import, all-element transforms, cue attachments and full motion/preview consistency are incomplete.
4. **Correct or remove spoken words → cut/retime the footage → export an accurate finished transcript and subtitles.** There is no recognized transcript editor; manually created captions lack word timing, so partial-sentence cuts cannot automatically repair their text.
5. **Describe any Manim scene → selected local/API model writes code → render/repair → inspect → insert/update an editable animation.** The provider, runtime, broker, isolated worker, verification and source-linked clip path are all absent.
6. **Edit a long 4K project → save → restart after interruption → relink moved media → render several delivery versions.** Proxies/virtualization, durable history/jobs, relinking/portability and the multi-output pipeline are incomplete.

## What should not be reported as broken

The current source contains useful manual functionality: project save/load, split/ripple-delete, constant-speed edits, imported audio with numeric gains/fades, draggable timed text with simple fade/slide animation, manually entered captions and TXT/SRT export, and several FFmpeg output paths. The original validation includes real Rust/FFmpeg component and export-worker tests. Failed/cancelled export destination preservation has real test evidence.

The Nexyra empty/new-project state, File → New Video behavior and unsaved-project protection passed focused frontend checks; Linux DEB/RPM packages were built and inspected. Those facts remain valid. The frontend checks used a mocked native bridge, and native version/capability commands do not prove installed GUI, capture, device or GPU behavior. None of those narrower checks establish the complete recording-to-finished-demo journey or Final Cut feature parity.

## Release-level acceptance rule

For each promised workflow, retain evidence of: a real supported installer; required runtime setup; representative real media/devices; correct editing and cancellation/undo; faithful preview/export behavior; save/reopen and relevant recovery; and measured behavior on the declared platform/hardware/workload. Source code, a control, a schema, a mock, a package recipe or a tiny encoder probe is insufficient by itself.

Do not impose artificial duration, track, project, undo or output-quality gates to conceal scale problems. Resource limits need clear recoverable behavior and published qualification, while optional accelerators and model connections retain the required CPU/local routes.

## Evidence used

- FEATURE_GAP_AUDIT.md and FEATURE_GAP_MATRIX.csv: full retained scope, statuses and source symbols.
- specs/PRODUCT_SPEC.md, DESIGN_SPEC.md and AUTOMATION_MATRIX.csv: original requirements and acceptance criteria; specs/README.md: latest decisions.
- specs/MANIM_INTEGRATION.md and MANIM_TOOLS.json: complete authoring/provider/runtime scope and all 19 unimplemented tools.
- VALIDATION.md and validation/empty-state-ui.json: historical and focused verification boundaries.
- validation/linux-revised-ui-packaging.json and associated build records: actual Linux artifacts and payload inspection.
- frontend/app.js and crates/creator-core/src/model.rs: direct confirmation of global export preferences, manual captions with empty word arrays, range deletion and transcript generation.

The accompanying CSV carries a current-evidence description, production gap, acceptance gate, original requirement IDs and code/spec evidence for every group. This is an implementation and acceptance backlog; it does not claim a new production deployment was observed.
