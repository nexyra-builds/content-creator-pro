> **Current amendments:** See [README.md](README.md) for later user decisions. Empty/new projects show the Nexyra logo, with no sample media. Timeline actions open nested, closable panels. The original scope below remains required; consult [the feature audit](../FEATURE_GAP_AUDIT.md) for implementation status.

# Content Creator Pro by Nexyra — interface design specification

**Authoritative visual and interaction handoff · 9 December 2026 · revision 5**

## 1. Purpose and implementation status

Content Creator Pro combines recording and editing around one beginner interaction: **select a moment, choose an outcome, preview it, and adjust or undo**. All released features belong to one free, open-source edition. There is no account requirement, watermark, subscription, or feature-unlock flow.

**Enterprise capacity contract:** no application-imposed quotas on recording or project duration, projects, media count/bytes, tracks, clips, graphics or PiP layers, effects, automation/transcription runs, exports, batches, or installations. Common frame rates, 4K60, caption styles, shapes, speeds, and sound-preview lengths are starter presets or sample content, not feature ceilings. Advanced controls expose custom values supported by the real backend. Do not show credits, remaining minutes, seat activation, upgrade locks, or a fixed Undo-step quota. Use virtualization, proxies, disk-backed indexes/history, configurable resource budgets, and persistent job queues for large projects. Hardware, storage, format, device, and operating-system constraints remain real and must be explained accurately. Resource safeguards preserve work rather than impose edition limits.

Bundle license-verified open-source components and openly licensed fonts, music, sounds, templates, and models. Include required attribution and source/license notices; verify model weights separately from inference code.

This document specifies the intended native Rust application and the required close visual reproduction of the supplied editor designs. Match the documented panel arrangement, proportions, surfaces, borders, rounded shapes, icon placement, and timeline treatment. Adapt functional labels inside the corresponding slots. The accompanying HTML interface is an interactive design prototype using sample content; working selections and sample downloads do not establish native recording, transcription, media rendering, installer readiness, or measured performance. This specification supersedes the earlier broad-inspiration direction.

### Visual revision in the accompanying prototype

This revision responds to the request to make the UI look substantially more like the supplied images. The central viewer is now a bright media surface with a thick rounded blue-gray rim. Playback controls sit on a dark gradient over the bottom of the image. The previous heading, padded miniature application, and separate summary footer have been removed from the visible viewer. The prototype remains an interactive HTML interface, not a flattened screenshot.

The header is quieter, the eight-icon rail is narrower, asset cards are image-led, and the default Tools inspector uses compact icon rows and swatch controls. The timeline has violet title pills, cyan-edged filmstrips made from the sample image, amber focus badges, and a coral voice waveform. The six range actions stay together in one small pill beneath the ruler. Empty music, webcam and caption lanes appear when their corresponding content is enabled. These conditional lanes do not limit how many tracks the native app can support.

The desktop workspace has a definite height. Its asset grid and inspector context can scroll independently, so opening a longer tool panel does not move the viewer or timeline. Below 900 px, the prototype releases that height and reflows the inspector below the viewer. Below 650 px, the viewer precedes the asset panel. Ruler labels are positioned by their actual time fraction and never redistributed when intermediate labels are hidden.

The camera starts **off**. Selecting Record exposes the optional webcam setting; selecting Picture in picture demonstrates the camera overlay. The default sample frame is an original generated illustration based on the reference's teal/cyan visual direction. It fills the viewer for this visual demonstration; alternative aspect choices demonstrate inset framing. The native renderer must preserve source geometry and display the exact export composition, with explicit Fit/Fill behavior and no silent stretch or crop.

The prototype includes its artwork and 31 official Lucide icons locally. No runtime image or icon download is needed. Standalone icon controls have native tooltips as well as accessible names; the embedded preview uses the host's tooltips. The artwork was made with the built-in image generation tool from a user-supplied visual reference: an original animated woman with flowing dark hair and a flower crown, arms open, under a rich teal/cyan swirling starry sky and layered forest. It contains no editor chrome, signature or text. Production asset releases still require an explicit asset manifest and license choice.

Behavior was checked with a lightweight DOM fixture, including playback-control state, timeline selection, all eight tools, optional PiP, zoom and pan, music fades, undo/redo, captions, and sample SRT/TXT/JSON downloads. This is not a rendered browser comparison or a measured native performance result. Visual parity remains subject to the screenshot acceptance procedure below.

## 2. Authoritative reference and reproduction boundary

The latest references are `image(20261209-112751).webp` and `image(20261209-112827).webp`; the earlier `image(9).webp` and `image(10).webp` supply complementary views. They show the same dark navy editor: framed header, tall narrow icon rail, compact asset browser, dominant viewer, Tools/Export inspector, and broad lower timeline. Preserve these visible relationships closely rather than replacing them with a generic dashboard.

The tilted view is a marketing presentation of the interface. Render the working editor **upright, rectangular, and unskewed**. Surrounding chat input, image-editing controls, black screenshot margins, gesture badges, and creator credit are outside the application. Do not reproduce them as editing controls. Preserve the reference's substantial outer rim, fine blue panel lines, rounded inset viewer, blue-gradient pill buttons, violet text strips, coral waveforms, cyan video edges, and gold effect markers.

Use the exact product name **Content Creator Pro by Nexyra**, original project content, and a new geometric CC mark in the existing brand slot. Use original sample imagery with the reference’s vivid media palette and retain the same card arrangement. Production sample media must have a verified distribution license. Do not embed the source editor screenshot or its creator’s signature.

Editable design files, original UI dimensions, font specifications, and full unoccluded screenshots are unavailable. Therefore, colors not established by the Nexyra CSS and all dimensions below are **proposed estimates**, not recovered source tokens or verified pixel-identical measurements. The implementation must nevertheless follow this concrete reproduction contract and pass visual comparison at fixed sizes.

## 3. Color, typography, and geometry

The saved official Nexyra site stylesheet supplies these brand tokens:

| Token | Official value | Editor use |
|---|---|---|
| `--navy` | `#090e19` | Application canvas |
| `--navy-2` | `#10192c` | Panel surfaces |
| `--deep` | `#050914` | Recessed viewer and timeline |
| `--blue` | `#1b5eff` | Brand accent |
| `--electric` | `#2168ff` | Active controls and primary actions |
| `--aqua` | `#43e4ef` | Focus indication and video identity |

The editor surface is adapted toward the navy/teal reference while retaining the Nexyra identity. Current prototype tokens are:

| Role | Value |
|---|---|
| Outer shell | `#071521` |
| Panel base | `#0c2030` |
| Fine outline | `#244761` |
| Text / secondary text | `#e7f0f8` / `#9bb0c3` |
| Primary pill | `#6170ff → #0fa5fa` |
| Title and graphics clips | `#a55df3 → #c47bc5` |
| Narration waveform bed | `#d58b73 → #c88270` |
| Focus/effect badge | `#bb8629 → #dfa83f` |

These are implementation choices inferred from the images, not recovered source-design tokens. Keep the publisher site's separate CTA gradient in its own brand context. Audio lanes retain text labels so color is never their only identifier.

Use subtle navy gradients and a single inset edge to suggest the reference’s framed depth. Reserve bright gradients for primary buttons and active navigation. Avoid glowing body text and expensive full-window blur. Verify actual rendered contrast for small labels, disabled explanations, selection text, and keyboard focus.

Use a 4 px spacing base with 8, 12, 16, 24, and 32 px increments. Current geometry uses a 29 px shell radius, 17 px panel radii, a 23–27 px viewer radius, 6–9 px media-card corners, and full pills for primary controls. The shell has a substantial 6–8 px dark rim, with fine 1 px blue lines inside it. Borders are normally 1 logical px; focus uses a separate 2 px aqua outline. Touch controls have at least 44 px effective hit height; precise trim handles have an expanded 12 px hit zone.

Proposed native typography is 13 px interface text, 11–12 px metadata, 14 px section headings, and 15 px product identity; use 400/500/600 weights. The compact prototype uses 11–12 px controls and a 13–15 px wordmark. Support interface scaling instead of shrinking essential labels below 11 px. Timecodes use tabular numerals. The site names Nexyra UI and Nexyra Sans fonts; bundle them only with verified open licenses. Otherwise use an open font or system fallback without changing layout metrics significantly.

## 4. Fixed visual slots and their functions

Retain the reference's region order and hierarchy. Do not add a second permanent sidebar, a dashboard card grid, or a large explanatory banner.

| Reference slot | Content Creator Pro function |
|---|---|
| Header logo and profile/project pill | CC mark, product identity, project name and project chooser; local saved state; compact Save project in the project menu |
| Header pointer, hand, undo, redo | Select, Pan view, Undo, Redo; preserve their compact grouping |
| Header quiet and bright right pills | Record and Export; Export activates the existing right Export tab |
| Left vertical eight-icon rail | Media, Text, Captions, Focus, Background, Video, Audio, Clean up |
| Asset browser title and search field | Current library name and searchable local/project assets |
| Twin small asset buttons | Add graphic and Add sound; equivalent slot-specific actions in other libraries |
| Segmented Project Assets/Workspace pill | Project and Library; Library means bundled/local reusable content |
| Two-column thumbnail grid | Image-led video, title, music and graphic cards; short title below, duration in details |
| Asset panel bottom pair | Import and Record; Record opens capture setup |
| Large framed viewer | Edited composition, optional camera bubble, focus handles and playback |
| Viewer upper-right zoom capsule | Zoom viewer in/out; does not add a video zoom effect |
| Right Tools/Export segmented pill | Editing controls and all output settings in the same inspector |
| Right Add Elements icon row | Add text, Caption style, Add graphic, Shape, Blur; labels in tooltips |
| Right Position row | Move, align, center, arrange, and reset the selected overlay |
| Right Aspect row | Actual ratios: 16:9, 9:16, 1:1, 4:5 and source; no decorative number labels |
| Right Background and Stroke rows | Background/color/opacity and selected object's outline/color/width |
| Timeline left narrow toolbar | Select range, Snap, Split, Measure duration, Link; one function per icon |
| Timeline ruler and colored tracks | Edited time, selections, source clips, narration, graphics, focus, music/SFX |

The canonical contextual strip is **Focus here · Add impact · Add music · Captions · Clean up · More**. It appears at the top of the timeline when a range exists; detailed adjustment appears in Tools. **More** and the relevant context controls expose Pan across, Picture in picture, Insert clip, Add graphic, and advanced actions. Reserve this strip's space beneath the ruler so it never covers clips. With no range, use a quiet selection hint in the same slot. The strip is a functional addition inside the timeline frame, not a new permanent panel. Clean up is also reachable from the rail's sparkles slot.

The rail preserves slim icon-first geometry. Supply plain tooltips, accessible names, selected-state labels, and an optional expanded-label setting. Always-visible verbose labels must not widen the reference rail by default. The native viewer transport retains play/pause, current/total time, mute, previous/next, scrub control, and full-screen; the current prototype demonstrates playback, previous/next and scrubbing; microphone/camera controls appear there only when relevant.

### Desktop geometry and responsive behavior

Dimensions below are logical pixels. At a **1440 × 900** native window, the target shell is 1408 × 868 with 16 px outside margins. Its 8 px border plus 15 px inner padding leaves a 1362 px content width. The four workspace columns are **52 px rail / 188 px assets / 836 px viewer / 244 px inspector**, separated by three 14 px gaps. The native vertical allocation is 64 px header, 15 px gap, 420 px workspace, 15 px gap, 284 px timeline, and 24 px status, plus 46 px of combined top/bottom rim and padding. These totals fit the target window.

At **1920 × 1080**, the target shell is 1880 × 1040 with 20 px margins. Retaining the same border and padding leaves 1834 px of inner width. Use **60 px rail / 230 px assets / 1206 px viewer / 290 px inspector**, separated by three 16 px gaps. Allocate 70 px header, 15 px gap, 505 px workspace, 15 px gap, 365 px timeline and 24 px status, plus the 46 px shell insets. The native timeline uses virtualization and scrolling when additional tracks appear. A movable workspace/timeline divider remains part of the native specification.

The HTML prototype uses those desktop workspace widths and a 420 px workspace above 1280 px; above 1650 px its workspace is 505 px. Its timeline follows its visible content rather than claiming a verified full-window height. At an inline width near **1024 px**, it keeps the four-column silhouette: 42 px rail, 144 px assets, flexible viewer, 194 px inspector, and 10 px gaps, with a 398 px workspace. The host preview reserves room for its controls in the header; the standalone file removes that reservation.

Below **900 px**, the prototype moves the inspector below the viewer and releases the desktop height. Below **650 px**, it orders the rail, viewer, assets and inspector vertically, retaining the timeline underneath. The native desktop application can use drawers when a short window or 200% interface scaling makes this necessary. Preserve selection and undo state during every layout change. Size thresholds are layout decisions, not feature or capacity limits.

The current 16:9 sample image uses a Fill presentation to emphasize the reference's large media view; the still image is cropped to the available viewport without stretching. This is a presentation choice for the design prototype. The native viewer must offer explicit Fit/Fill and must use the same composition geometry as export.
## 5. Selection-first interaction contract

Dragging on the ruler or the dedicated empty selection band creates an **edited-video time range**. Dragging a clip body moves that clip; dragging an edge trims it. These gestures must not compete. Handles remain visible, with larger invisible hit areas. Provide From/To fields, keyboard range setting, snapping, and frame nudging as alternatives.

The contextual timeline action bar always states scope, for example **“This moment · 00:18–00:25 · 7 seconds.”** With no range, it says “Select a moment” and offers a clear “Whole video” choice. Never silently promote a local action to the whole project. A playhead-only action uses a visible proposed duration.

| Action | One-click result and adjustment |
|---|---|
| **Focus here** | Adds an editable zoom/hold/return; click or drag the target, such as a sidebar, if unknown |
| **Pan across** (More/context) | Creates start/end framing; lets the user move either target |
| **Add impact** | Adds an original short sound, restrained emphasis, and optional label |
| **Add music** | Places the chosen bed under narration, with fades and automatic ducking |
| **Picture in picture** (More/context) | Offers available camera or imported video, position and shape |
| **Captions** | Generates local timed text and opens corrections and style choices |
| **Clean up** | Prepares suggested cuts, voice cleanup, captions, and focus for review |
| **Add graphic** (More/context) | Adds a headline, lower third, callout, logo, diagram, or a custom Manim animation to the selected interval |
| **Pulse pointer** (Pointer/context) | Enlarges the pointer around its actual tip, then smoothly restores its size; optional ripple and sound |

Each recipe becomes editable timeline objects and one undo transaction. Reapplying it updates its existing objects rather than stacking duplicates. Manual focus overrides an automatic suggestion; overlapping focus effects resolve to one camera path. Show “Replace existing focus here” before replacing a deliberate manual adjustment.

Cuts ripple synchronized screen, camera, narration, cursor events, captions, and attached effects through one timing map. Insertion, replacement, and overlay are separate labeled operations when adding another video. An advanced “Follow this moment / Stay at this time” control makes attachment behavior explicit.

### Direct placement in the viewer

Free placement is a required native capability. Users can drag an asset from the library onto the viewer at the desired position, or add it with one click and then drag it. This applies to text, callouts, logos, graphics, arrows, shapes, blur/highlight regions, optional webcam bubbles, and inserted video overlays. Corner presets are shortcuts; they must never restrict placement to corners. A source image with text or a camera already baked into its pixels does not expose those baked elements as separate objects.

Clicking an element selects it in both viewer and timeline. Show a clean bounding box with resize handles and a small contextual toolbar: **Position · Animate · Duplicate · Delete**, with additional options behind More. Dragging moves the element directly; corner resizing preserves image/video proportions by default. Rotation, crop, layer order, grouping and numeric coordinates remain available in expanded controls. A small element list and lock/unlock controls make overlapping objects easy to select. Provide keyboard nudging, alignment guides, optional snapping and aspect-ratio safe-area guides.

The viewer's hand/pan tool moves the viewing surface. The select tool moves the chosen element. These gestures must remain distinct. The focus rectangle is draggable and resizable as the target for a video zoom, rather than an exported graphic. Its selection outline and label are editor guides and do not appear in exported video. Overlay handles, safe-area guides and snapping marks are also excluded from output.

Display scope such as **“Selected label · 00:18–00:25.”** By default, dragging changes the element's resting position for its whole visible interval. Moving the playhead must not silently enable animation recording or add keyframes. Caption positioning offers explicitly labeled **This caption** and **All captions** scopes. Each completed drag is one undo step; Escape cancels the unfinished drag and restores its prior position. Include **Reset position**, **Remove animation**, and **Bring back into view**. Viewport scaling, HiDPI, video zoom and export resolution must not change the stored composition-space placement.

### One-click element animation

Selecting **Animate** exposes three simple groups: **Enter · During · Exit**. A live preset thumbnail previews the result, and selecting a preset applies it immediately as one reversible edit. The user does not need to create keyframes for these presets.

| Group | Starter choices | Basic controls |
|---|---|---|
| Enter | None, Fade in, Slide in, Slide + fade, Pop in, Gentle zoom | Direction where applicable; Quick / Normal / Gentle; duration |
| During | Still, Gentle drift, Pulse, Move from A to B | Amount; start/end positions for a deliberate movement |
| Exit | None, Fade out, Slide out, Slide + fade, Shrink out | Direction where applicable; speed; duration |

The placement the user drags to is the resting position: the entrance ends there and the exit begins there. A combined **Slide + fade** preset changes position and opacity together. Moving the resting position afterward carries the animation with it and recomputes an edge-based entrance as needed; it must not silently restore an obsolete endpoint. Directional slides can start outside the frame, with a ghost preview of the start. For custom movement, **Set start** and **Set end** expose two draggable poses; curves and individual keyframes remain in Advanced.

Every animated element has one timeline clip showing its start, hold and end. A selected clip exposes small entrance and exit duration handles. The interval chosen before adding the element becomes its visible interval; dragging its body moves that interval and dragging its edges changes when it appears or disappears. Entrance timing attaches to the element's start, exit timing to its end. For short intervals, the default Fit timing option proportionally shortens entrance and exit so they do not overlap; show the adjusted values, preserve any user-locked timing, and explain a conflict that cannot be fitted. Native preset lists and timing controls impose no edition quotas or arbitrary duration ceilings.

For example, selecting **00:18–00:25**, adding a label, dragging it to the upper right, choosing **Slide + fade from left · 0.4 s**, and choosing **Fade out · 0.3 s** produces an entrance from 18.0–18.4, a hold from 18.4–24.7, and an exit from 24.7–25.0. Those numbers are example settings, not fixed limits. A linked snap or other sound cue is a separate optional control and follows the entrance time when the element moves.

Expose **Stay on screen** and **Attach to recording** as plain-language attachment choices. Captions, titles and webcam overlays default to the output frame so a screen zoom does not move them. Arrows or labels pointing at a specific button can attach to the recording so they move and scale with that content. This transform attachment is separate from optional object tracking. Changing attachment preserves the element's current visible pose. Aspect-ratio changes retain the original layout and offer a reversible reflow that respects safe areas and keeps important content visible.

For optional webcam PiP during recording, live repositioning records timestamped layout changes and updates the composed take, while clean synchronized sources remain available for later adjustment. Moving its layout does not change audio timing or enable a camera that the user left off.

### Graphics, broadcast layouts, and custom animation

The existing Graphics destination opens **Templates · Create · My graphics** inside the reference asset panel. Template cards retain its two-column thumbnails, rounded edges, fine blue outlines, and gradient selected state. Selecting a graphic uses the existing right inspector; it must not introduce a competing permanent dashboard. The user can add a ready-made graphic in one click, then change its text, drag it in the viewer, resize it, and select Enter/During/Exit motion.

| Reference element | Native starting graphic | Editable result |
|---|---|---|
| Large broadcast headline across the bottom | Headline banner | Headline, background, accent strip, logo slot, padding and entrance/exit |
| Small topic ribbon above the headline | Topic label | Text, attached position, color and reveal timing |
| “Coming up” corner panel | Up next card | Heading, description, optional thumbnail and duration |
| Channel/show mark in a corner | Logo or corner label | User asset/text, size, opacity, position and optional reveal |
| Diagonal image split with rounded colored frame | Split comparison | Two chosen media sources, divider, crop, border and title |
| Marker pointing at a control | Callout or step label | Target, connector, label and timing |

These are structural references from the user's examples. Ship original templates, user-selected media and Nexyra styling; screenshots do not establish which software produced the example broadcast. Keep grouped text, shapes and media editable as native children inside one timeline graphic. A single drag moves the group. Advanced controls can select individual children. Fit long text through wrapping and measured layout; do not silently truncate it. **Fit around captions and camera** offers a reversible layout change and respects deliberate manual placement.

**Create** opens an animation workspace within the same shell. Its main control is **Describe your animation**, accompanied by **Preview**, **Add to timeline**, and an expandable **Code** view. Users can start from a blank scene, import an existing Manim project, edit complete Python source, include helper modules/plugins/assets, or turn their own scene into a reusable template. Exposed fields are optional conveniences, never a condition for using a scene. No preset whitelist or artificial scene count/duration limit defines creative scope.

The selected engine is explicit in expanded settings: **ManimGL (3b1b/manim)** is a first-class target selected by the user; Manim Community is a separate supported adapter to qualify. Their source APIs and environments must not be silently mixed. Grant identifies his own project as the version used in his video workflow; the Community project is distinct. See the [3Blue1Brown workflow](https://github.com/3b1b/videos/blob/master/README.md) and [Manim compatibility FAQ](https://docs.manim.community/en/stable/faq/installation.html).

The animation assistant can use **OpenAI API · Ollama · vLLM**, with model and endpoint selection in connection settings. Show the actual execution location: **On this computer · Your server · Cloud**. Normal editing requires none of these connections. A prompt, source change, render job and timeline insertion are distinct visible stages; cancellation keeps the last successful scene. The same animation can be refined in chat or code, with revision history and Undo. Vision-capable models may inspect authorized preview frames; a text-only model receives code and diagnostics and cannot be described as seeing the video.

Manim results enter the timeline as generated clips retaining their complete source project and exposed controls. Position, scale, crop, fades and layer order of the whole result remain native operations. Arbitrary internal Python-created objects do not automatically become separate draggable viewer objects. Authors or the assistant can expose parameter bindings and handles for deeper editing without requiring that every imported scene have them.

**Implementation status:** the current HTML prototype supports dragging a timeline range, panning the viewer, webcam corner/shape presets, and one illustrative callout entrance. Free overlay placement, configurable animation, the graphics catalog, Manim runtime, model connections and model tools are specified native requirements, not implemented capabilities of the existing prototype. The separate Manim integration handoff and JSON tool contract describe the next implementation work.

## 6. Component states and feedback

Buttons expose default, hover, pressed, keyboard focus, selected, busy, and unavailable states. Busy actions retain a readable label; avoid turning the entire application into a spinner. Unavailable actions explain the missing prerequisite beside the control.

Asset cards distinguish ready, importing, missing, and unsupported media. Missing assets offer Relink and retain the edit. Timeline objects show selected, muted, locked, pending suggestion, and committed states through icons or outlines as well as color. Suggestions use dashed edges until accepted.

The viewer distinguishes playing, paused, buffering, missing source, and target-picking mode. Buffering never makes the playhead appear to drift backward. The inspector displays mixed values for multi-selection instead of inventing a shared value. Empty music lanes invite “Add music”; empty projects offer Record or Import.

Background transcription, proxy generation, and export use a compact job tray with progress, cancellation, and recoverable errors. Results carry project revision identifiers; stale jobs cannot overwrite newer edits. Save success is quiet; failures persist with recovery choices.

## 7. Recording and optional camera

Record opens one compact setup sheet: screen/window selection, microphone, computer sound, and **Camera off/on**. Offer clear Screen only, Screen + voice, and Screen + voice + camera starting choices; each input remains independently adjustable. Show device names, microphone meter, a small camera preview only when enabled, countdown, destination, and a readiness summary. Screen-only recording is fully supported; voice and camera are independent options.

During recording, provide persistent elapsed time, pause/resume, stop, and mark-focus controls. Display actual permission or source failures. Explain a missing capability in plain language and preserve available recording options.

An optional live camera preview/PiP appears while recording when enabled, and the separately recorded camera can become an editable bubble afterward. Prevent accidental double capture of the preview overlay. A webcam bubble appears only when a camera track exists and is enabled. Offer circle, rounded square, and wide shapes; corner presets; direct dragging; and optional shrinking during a zoom. Keep camera and screen synchronized through pauses and edits. Imported videos with baked-in cameras or pointers must not be represented as independently editable layers.

When the camera is enabled, picture-in-picture is composed during the recording itself. Stop produces a playable take with the inset already present, while synchronized clean screen and camera sources remain available for later layout edits. No manual webcam insertion is required. Capture the local camera-preview overlay only once, avoiding a second inset when the compositor adds the camera. Camera off must avoid camera acquisition entirely.

## 8. Motion and precise editing

The gel/water character comes from soft easing, modest compression, and quick settling, not a fluid simulation. Propose 80–120 ms hover/press feedback, 160–220 ms drawers, and 180–260 ms card transitions. A decorative button may compress to 0.98 scale; interrupted transitions continue from their current state. No endless decorative motion while idle.

Playheads, trim edges, selection boundaries, sliders, and focus targets track input directly. They never overshoot, wobble, or wait for decorative animation. Video zoom animation is a project effect with its own easing and duration, independent from UI motion preferences.

Reduced motion removes decorative transforms and overshoot while preserving visible state changes. A software-rendered interface may simplify shadows and gradients; it must preserve controls and editing precision. Proposed targets are input feedback within 50 ms at p95 and 60 Hz UI presentation on qualified accelerated hardware; these require measurement, not a “fast” badge.

### Pointer pulse and click emphasis

**Pulse pointer** animates the cursor itself from its normal size to a larger size and back, continuously following the recorded pointer path. Scale around the cursor's actual pointing hotspot so the tip remains on the demonstrated control. An example gentle preset is 1.0× → 1.65× → 1.0× over 0.6 seconds; these are editable starting values, not limits. Easing should feel soft and controlled. A ripple expands from the click position independently of cursor scaling. Sound, glow, halo and screen zoom are independent optional additions.

Offer **At this moment**, **On clicks in this range**, and **Suggest important clicks**. Suggestions combine clicks, dwell and explicit recording markers; avoid pulsing every tiny movement. Show and permit removal of each suggested event. Support mouse movement without clicking and manually placed emphasis. Multiple nearby triggers should merge or follow a chosen repeat behavior rather than grow the cursor without bound.

Capture cursor coordinates, timestamps, visibility, shape and hotspot where the platform supports them; record click events where available. Map desktop/window coordinates through capture crop, source-to-sequence timing and the final composition transform. Cursor replacement needs a clean cursor-free capture or an equivalent qualified capture path. An imported recording with a baked-in arrow cannot be promised a clean adjustable pointer: offer a halo/spotlight or manually placed emphasis without drawing a duplicate arrow.

Pulse triggers attach to their source events through cuts and speed changes. The default pulse duration remains in output-video seconds for readability; advanced controls may choose source-relative timing. Cursor sizing follows the recording transform by default, with an explicit option to keep a steady output-screen size. Track the hotspot correctly through either policy. Native CPU rendering is required for this effect, with optional compositor acceleration; no language model or Manim render is needed.

## 9. Export and transcript behavior

The existing **Export** tab contains video settings plus adjacent **Export subtitles (.srt)** and **Export transcript (.txt)** buttons. TXT is readable prose, with an optional timestamps toggle. Both text outputs default to **Finished edit**; an explicit selector offers **Original recording**. Clearly label their different time bases. A missing transcript offers local generation instead of an empty download.

SRT contains timed text, not karaoke animation, typography, or positioning effects. Burned-in caption styles belong to video output. Deleted material is absent from edited exports; retained text timing follows cuts and speed changes. Original export preserves source order. Recording filenames and source identifiers disambiguate projects containing multiple takes.

Show resolution, frame rate, duration, selected audio roles, output destination, and expected background work. 4K/60 fps is a required initial preset and qualification target, not a resolution/frame-rate ceiling, a guarantee of original detail, genuine source frame rate, or real-time CPU performance. Expose source and custom dimensions and rational frame rates where the selected format/backend supports them, with specific capability explanations. Preview proxies never reduce final export settings silently.

## 10. Native Rust/Iced implementation contract

Use Rust for application state, command dispatch, timeline math, automation orchestration, persistence, and native worker supervision. UI captions and tooltips use editing words such as Select, Split, Fade, Focus, and Undo; backend names and internal object terminology belong in diagnostics. Iced is the leading native UI candidate, with wgpu rendering and an iced_tiny_skia software UI path. Pin a released version and qualify accessibility, text/input behavior, renderer parity, and performance before committing the production UI; availability of development documentation is not a release guarantee. The visual and interaction contract remains binding if qualification requires a different native Rust toolkit. The HTML prototype supplies design intent, not a production web runtime.

Keep media decode, inference, export, indexing, and waveform work off the UI thread. Preview requests are cancelable and latest-wins; recording and export cannot discard frames under that policy. Virtualize timeline content and cache thumbnails and waveforms.

One canonical composition model drives preview and export. Maintain explicit source time, sequence time, and effect attachment mapping. A software UI fallback does **not** establish a CPU compositor: every released video effect also needs a CPU media-rendering implementation. CPU decode, composition, audio, transcription, and encoding form the complete baseline. Optional NVIDIA paths separately probe CUDA inference, video decode, compositing, and NVENC encoding. Apple Silicon, including M1, can use Metal and VideoToolbox; MLX speech inference is an optional adapter. MLX availability is not synonymous with a working media renderer. Capability probes select supported stages independently; failures return to CPU with realistic preview-quality choices. Do not imply 6 GB VRAM or an Apple M1 guarantees every 4K60 workload.

Advanced workspace expansion must retain roles, compound scenes, auditions, adjustment clips, multicam, retiming, color/HDR, masks/tracking, interchange, and motion-template authoring. These are named workflow commitments, not capabilities proven by this prototype.

The Manim extension uses Rust orchestration with separate versioned Python runtimes. Define a provider-neutral tool broker for runtime inspection, version-matched API reference, source edits, project assets, validation, asynchronous rendering, frame inspection and revision-checked timeline insertion. API models request tools; the local app executes them and returns results. A local MCP adapter may expose the same contract to other clients, but MCP itself does not implement rendering. Keep credentials outside animation workers, and do not treat a Python virtual environment or syntax check as a security boundary. The full execution, dependency, cache, model-provider and frame-rate contracts are in `content-creator-pro-manim-integration.md` and `content-creator-pro-manim-tools.json`.

## 11. Onboarding and novice usability

First launch offers **Record a demo**, **Import a video**, or **Try the sample**. Ask about output destination only when useful; presets such as LinkedIn landscape and YouTube create editable projects. Do not front-load codec, GPU, or timeline vocabulary.

Teach three steps in context: select a moment, choose Focus/Add music/Add impact, then Preview selection. After the first edit, point out Undo once. Let users bypass guidance permanently. Model downloads explain size and purpose before consent; offline workflows remain available afterward.

Cleanup presents short before/after snippets and a count of proposed changes. Meaningful “oh,” “hmm,” and similar speech must survive unless accepted as filler; transcription alone is insufficient to detect every disfluency. Preserve originals and offer restore for each cut. Test onboarding with people who have never used a timeline, measuring unaided task completion and recovery rather than asking whether the interface looks easy.

## 12. Implementation and visual acceptance

1. Capture the default editor at **1440 × 900 and 1920 × 1080**, fixed UI scale, fixed original sample content, Tools tab selected, no hover, motion settled, and deterministic timeline/playhead state. Record these conditions with each screenshot.
2. Compare reference crops side by side with the upright implementation. Check header, rail, asset grid, viewer rim, inspector, timeline, panel edges, CTA shapes, and color hierarchy individually. Do not compare against outer chat chrome or claim whole-image pixel identity across perspective and content changes.
3. Approve an upright baseline at each fixed size. Subsequent screenshot overlays should keep major panel edges within 2 logical px of that approved baseline unless this specification changes. This tolerance is a proposed regression gate, not a measured reference-match result.
4. At 1024 width and 200% scaling, viewer, timeline, scope, and primary actions remain reachable; drawer opening never loses selection or moves edit boundaries.
5. A novice selects seconds 18–25, applies focus to a detail, previews it, and undoes it without changing another range. The artwork prototype names its regions Left detail and Main subject; real screen captures offer pointer and picked-region targets. Viewer zoom is clearly distinct from a video zoom effect.
6. Repeating a recipe does not duplicate audio, captions, or camera effects. One Undo reverses its complete transaction; manual focus wins or is explicitly replaced.
7. Trim, insert, replacement, and speed changes preserve audio/camera synchronization and correctly remap captions, pointer events, and attached effects.
8. Screen-only, voice-enabled, and camera-enabled captures produce the requested layers. Live PiP neither becomes compulsory nor accidentally appears twice. Failed permissions never produce false success.
9. Imported MP4 exposes actual available tracks; baked pointers and camera pictures are not presented as independently recoverable metadata. Music fades, ducking, mute, and role choices agree between preview and export.
10. Cleanup offers preview and restoration. Meaningful interjections and intentional pauses are not silently removed; an outdated background result cannot overwrite a new edit.
11. TXT and SRT edited exports reflect cuts and retiming; Original recording scope remains distinct. TXT timestamps are optional, and SRT never claims animated caption styling.
12. Verify keyboard access, visible focus, reduced motion, and forced software UI **and media rendering**. Qualify CPU/NVIDIA/Apple/MLX paths separately. Assert native recording, 4K60 throughput, or installer support only after the corresponding implementation passes platform tests.
13. Exceed the initial sample length, asset count, track/layer counts, and benchmark fixture without an application quota refusal. Persist long histories and pending jobs according to explicit storage settings; explain real storage/device/backend failures and preserve recoverable work. Beginner sliders and preview examples must not become hidden restrictions on advanced editing values.
14. Add a grouped headline, drag it, change its wording and slide/fade timing, then change the output aspect ratio. The graphic remains editable; safe-area reflow is reversible; it does not unexpectedly cover an enabled camera or captions.
15. Pulse a captured cursor through crop, zoom, cuts and retiming. The pointer tip remains aligned with the target; repeated suggestions do not stack duplicates; imported footage with a baked cursor never claims clean cursor replacement.
16. Describe and render a new ManimGL scene through each qualified provider, revise it through chat and source, inspect a preview, and attach it to the selected interval. Engine versions, source, assets and exposed parameters survive save/reopen. A text-only model is never reported as visually inspecting frames.
17. Cancel, fail or supersede an animation render. The previous usable preview remains; stale results cannot replace a newer edit; changing providers retains the source project. Only verified final media can replace the timeline render. Local-only mode never routes to a cloud model.

### Reference gaps resolved by implementation rules

The images supply a visual composition, not selected/empty/error/recording states. Those states must retain the same frames while following the contracts above. Cropped and tilted views leave exact geometry unknown, so use the explicit upright dimensions and baseline process. Thin icons require larger invisible hit targets and accessible tooltips. Decorative aspect labels become real ratios. Existing slots accommodate recording, range automation, and transcript export without adding competing permanent panels. These are concrete usability decisions, not permission to redesign the visual structure.

### Reference basis

All four user-supplied images were inspected locally. Brand tokens were read from `research/brand-style.css`, captured from [Nexyra’s site](https://nexyra-builds.github.io/nexyra-site/). This document derives from the previous complete design handoff while superseding its product name and broad visual interpretation. Existing prototype classes may retain historical `ccp-` identifiers; visible identity and user-facing filenames must use Content Creator Pro. Native renderer direction follows the [Iced project](https://github.com/iced-rs/iced). Proposed geometry, timings, and acceptance gates require implementation and usability validation.
