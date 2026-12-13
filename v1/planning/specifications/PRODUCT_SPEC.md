> **Current amendments:** See [README.md](README.md) for later user decisions. Empty/new projects show the Nexyra logo, with no sample media. Timeline actions open nested, closable panels. The original scope below remains required; consult [the feature audit](../FEATURE_GAP_AUDIT.md) for implementation status.

# Content Creator Pro by Nexyra

## Product, interface, automation, and Rust engineering plan

**Research and planning date: December 9, 2026. Updated product name and reference-design decision: December 9, 2026.** The user selected **Content Creator Pro by Nexyra** and requested the supplied editor design be implemented 1:1, with the agreed recording and automation functionality fitted into it. This document is the specification and implementation plan; the accompanying interactive interface implements the UI concept with sample content. Native recording, media processing, and installers are not implemented by that concept.

## 1. Product definition

Content Creator Pro by Nexyra is free, open-source **screen recording and editing software in one desktop application** for Linux, macOS, and Windows. Its main workflow is to record the screen with optional narration, computer sound, and webcam, then clean up and edit that take without changing programs. When webcam is enabled, the presenter appears in live picture-in-picture during recording and in the saved take. The application is built in Rust, with native desktop rendering, optional acceleration, and local media processing.

**Core interaction: select a moment → choose an outcome → preview → adjust or undo.**

**December 9 expansion — graphics and Manim:** native editable broadcast graphics and cursor pulses are part of the core demo workflow. Full custom Manim authoring is also in scope, including the user's selected `3b1b/manim` (ManimGL), a separate Manim Community adapter, optional OpenAI API/Ollama/vLLM assistance, and model-callable tools that write, render, inspect and revise scenes. Templates are optional starting points. The detailed contract is in **content-creator-pro-manim-integration.md** and the proposed machine-readable **content-creator-pro-manim-tools.json**; these are implementation handoffs, not an installed runtime.

The full scope retains every original requirement and adds the editing workflow families represented by Final Cut Pro. Feature availability never forces its use: narration, webcam, captions, music, zooms, and cleanup are user choices, with automation handling the selected outcome. Implementation phases describe delivery order, not paid editions or abandoned requirements. “Pro” is part of the product name. There is one free feature set, with no watermark, trial expiration, export unlock, account requirement, or paid cloud dependency.

The latest supplied desktop images are the binding visual implementation reference: retain their geometry, panel arrangement, density, navy/teal surfaces, fine blue outlines, inset rounded viewer, gradient pills, two-column asset cards, and distinctive timeline treatment. Beginner simplicity comes from the meaning of the controls and their selection context, with advanced settings revealed in the existing inspector. It must not become a different dashboard or a generic blue editor. Product copy, sample projects, effects, and branding are original to Content Creator Pro. Nexyra is the publisher; its unrelated consulting or research workflows do not become editor features.

### Seven mandatory release capabilities

| Requirement | Product contract |
|---|---|
| Auto zoom following the pointer | Suggest useful focus moves from recorded cursor/click/dwell data; allow a target override; smooth motion and preserve manually approved edits. |
| Captions and .srt subtitles | Local transcription, correction, eight initial styling families, direct SRT export, and final-timeline timing. |
| 1080p and 4K at 60 fps | Explicit output presets available on CPU as well as accelerated systems; processing may be slower on modest hardware. |
| Every background | All supplied backgrounds, frames, gradients, animations, and user imports are included. |
| Pointer and annotation | All supplied cursor styles, smoothing, click effects, text, shapes, highlights, images, and masks are included. |
| Remove pauses and fillers | Audio-informed detection of uh, um, er, hmm, hmmm, mmm, humm and related sounds; preserve meaningful uses of oh and deliberate reactions. |
| Watermark-free | No application watermark, forced intro/outro, or license-dependent export marking. |

Picture-in-picture, music/SFX editing, animated graphics, imported clips, and recoverable projects are also requirements for the demo-focused release. Appendix A retains the detailed original inventory.

### Enterprise requirement: no artificial product limits

There is one complete, free, open-source product. Do not impose application quotas on recording length, project duration, project count, imported media count or bytes, tracks, clips, graphics layers, effects, available camera/PiP layers, automation runs, transcription runs, text exports, rendered exports, export batches, or installations. No seat activation, usage credits, watermarks, catalog unlocks, account requirement, trial expiry, or paid upgrade gates belong in the product. All included backgrounds, templates, pointer styles, caption styles, and annotations remain available.

Treat 1080p/4K60, the eight starter caption styles, common aspect ratios, GIF sizes, and beginner speed controls as supported presets or qualification targets, not commercial or arbitrary technical ceilings. Provide custom dimensions, rational frame rates, styles, animation durations, fades, and retiming parameters wherever the actual processing backend and file format support them. The interface must explain a specific unsupported codec/device setting instead of inventing an edition restriction. A lower-resolution preview never silently changes the requested export.

Large projects use paged/virtual timelines, disk-backed project indexes and history, incremental waveforms, proxies, bounded caches, recoverable segmented recording, and queued background work. A resource scheduler can limit simultaneous execution to keep the machine responsive while retaining all pending work. Cache budgets, active-worker counts, audio peak protection, input validation, and user-controlled history-retention settings are resource/quality controls; they are not project quotas. Never silently drop older edits because an arbitrary 40-step Undo count has been reached. Offer a recoverable storage warning before exhausting disk.

Capacity and throughput still depend on the actual machine, operating system, camera/capture interfaces, media formats, and processing backends. Measure and publish tested scale without presenting a tested sample as a maximum. The interactive UI's 45-second project, small sample asset collection, brief synthetic audio audition, and illustrative effects are demonstration content, not product limits. Enterprise reliability requires honest capability detection and recoverable failures rather than promising infinite hardware capacity.

## 2. Brand and visual design

### Verified Nexyra foundation

The published Nexyra stylesheet defines navy, electric blue, and aqua tokens, locally named “Nexyra UI” and “Nexyra Sans” font families, and blue gradient primary buttons. These are observations from the actual website source. The font names are CSS aliases; their underlying font identities and redistribution licenses must be verified before bundling. [S1]

| Role | Color | Status |
|---|---|---|
| Main canvas | #090E19 | Existing Nexyra navy |
| Raised panel | #10192C | Existing Nexyra secondary navy |
| Preview surround | #050914 | Existing Nexyra deep tone |
| Primary action | #1B5EFF | Existing Nexyra blue |
| Active accent | #2168FF | Existing Nexyra electric blue |
| Selected range / playhead | #43E4EF | Existing Nexyra aqua |
| Publisher gradient | #1656EA → #296DFF | Existing Nexyra CTA treatment |
| Editor active-pill gradient | #536BFF → #119FF5 | Proposed reproduction of the supplied violet-blue → cyan-blue pills |
| Primary text | #F0F5FF | Proposed editor token |
| Secondary text | #A9B8D0 | Proposed editor token |
| Panel separator | #263B60 | Proposed editor token |
| Video / voice and music / titles / effects | Cyan borders / coral waveforms / violet-to-pink pills / gold badges | Preserve the supplied timeline appearance; labels distinguish voice from music |

Use color with labels and distinct clip shapes. Role colors are functional accents, not competing brand colors. Dark text colors from Nexyra’s light website sections must not be reused on dark editor panels.

### Layout: reproduce the reference, fit the automation into it

The authoritative images for this revision are **image(20261209-112751).webp** and **image(20261209-112827).webp**. The second provides the upright shell, narrow rail, asset library, viewer edge, and tall timeline. The first supplies the large preview, playback controls, right-hand inspector, and full timeline styling. Earlier right-side close-ups can clarify details cropped out of these two images. Perspective in a presentation image does not become a skewed operating surface: implement the actual editor upright. The surrounding chat prompt and image-viewer markup toolbar are not application controls.

The target is 1:1 reproduction of the editor's design, adapted only where the agreed functionality or usable input requires it. The supplied images are raster crops, not source design files. Document recovered proportions and proposed pixel values separately; do not call a visual match pixel-verified until matched-viewport screenshots have been compared. Source footage inside the viewer and asset thumbnails is replaceable project content, not part of the application chrome.

| Region | Contents | Simplification |
|---|---|---|
| Top bar | Content Creator Pro, small “by Nexyra,” project selector pill, compact selection/history controls, Record and Export | Preserve the inset header and quiet horizontal grouping. |
| Slim rail | Eight compact destinations for assets, text, captions, focus, graphics, recording/media, audio, and automation | Preserve the reference's narrow silhouette and circular active icon; expose plain names on focus/hover and in the active panel. |
| Left panel | Search, two small creation actions, Project/Library segmented pill, two-column preview cards, import and record actions | Preserve the exact vertical arrangement; use original media, templates, and sound choices in the cards. |
| Main preview | The actual composition inside a thick rounded frame, compact transport row, safe areas, target rectangles, PiP handles | Keep the viewer dominant; direct manipulation supplies targets for one-click actions. |
| Right inspector | Tools/Export segmented pill, selected interval, compact action strip, context-specific controls, Details | Retain the reference panel and control hierarchy; do not add a second automation dashboard. |
| Bottom timeline | Continuous ruler, compact tool strip, cyan-framed footage thumbnails, coral audio waveforms, violet/pink title pills, small gold effect badges | Preserve the wide, tall timeline; linked tracks and explicit scope make the familiar visual form easier to operate. |
| Lower status area | Autosave, actual job progress, processing mode, errors that need action | No decorative statistics, fake progress, or permanent implementation dashboard. |

The default experience has three stages: Record, Edit, Export. A novice stays in Edit for cleanup, captions, sound, graphics, and framing; these do not become separate application modes with different editing rules. Desktop reference widths retain the full rail/library/viewer/inspector arrangement. At constrained widths, collapse the asset browser or use the inspector as a contextual drawer before shrinking labels. The inline concept may stack panels below the desktop breakpoint; that is an accommodation to the conversation preview, not a change to the desktop target.

### What changes inside the reference controls

Selecting a time slice activates a compact, contextual strip: **Focus here · Add impact · Add music · Captions · Clean up · More**. More and the corresponding tool context expose Pan across, Picture in picture, Insert clip, Add graphic, and advanced actions. A click adds normal editable timeline objects and one Undo entry. The right panel exposes the few useful choices for that action: target and zoom strength, cleanup review, music fades/ducking, or caption style. The reference's broad multi-lane timeline remains the primary work surface. A command field can be an optional advanced entry point, but never a required substitute for direct selection and visible actions.

The recorded screen and optional live webcam take occupy the same viewer. Transcript TXT and subtitle SRT are adjacent options in the existing Export tab. All previous feature requirements—including the Final Cut Pro workflow inventory—remain in scope. Visual reproduction does not remove those capabilities or imply that they are already implemented in the UI concept.

### Liquid and gel motion

The desired material is a soft, elastic surface with stable content. A selected pill flows to its next position. Panels stretch slightly into their new size and settle. Buttons compress on press and recover. A focus ring follows the selected target smoothly. The animation communicates what changed and where the next control lives.

**Proposed starting motion settings, to tune with real users and reference hardware:**

| Interaction | Motion | Starting duration |
|---|---|---|
| Button press | Small compression, quick release; label remains sharp | 90–140 ms |
| Selection change | Shared highlight moves and changes radius | 160–220 ms |
| Inspector change | Retain context; resize and reveal the relevant controls | 180–260 ms |
| Panel open/close | Short glide with a lightly damped settle | 220–300 ms |
| Drag feedback | Immediate object movement; elastic outline only | Follow input immediately |
| Undo | Visibly restore the prior state without delaying the command | 140–220 ms |

Animations are interruptible: a second click redirects the current transition rather than waiting in a queue. Timeline ruler ticks, numeric values, clip boundaries, and selection times do not wobble. Elasticity belongs to the surrounding control surface, not the meaning of the edit. Text and video must never visibly distort to simulate liquid.

Use bounded transforms, opacity, rounded geometry, and small cached highlights. Avoid continuous full-window blur, idle particle systems, or a fluid simulation behind every panel. A reduced-motion option retains immediate state changes and color feedback. The CPU renderer must support the essential interface; decorative richness can adapt to measured frame time without changing video-editing features.

Interface motion and exported video motion are separate settings. A gel-like button must not automatically make the presenter’s face or product footage wobble.

## 3. Beginner interaction model

### Record → Polish → Finish

Recording setup offers Screen only, Screen + voice, or Screen + voice + optional webcam. Microphone, computer sound, and camera are explicit choices. A first-use camera is off until enabled; any remembered choice is clearly visible before recording. Enable Camera to place the presenter in a live picture-in-picture inset before pressing Record. Screen, microphone, camera, and optional computer audio are then recorded simultaneously. Resolution and hardware default to Auto, with actual preflight meters and permission checks. Stop opens an editable project with the PiP layout already in place and all original sources preserved.

**Polish video** applies a chosen recipe: clean narration, generate captions, shorten obvious wasted pauses, suggest useful focus moves, apply framing, and fit selected music under speech. Show a compact change summary, Compare original, Undo polish, and a review queue for uncertain suggestions. The recipe produces normal editable timeline objects.

Finishing presents destination, shape, quality, and captions. LinkedIn, YouTube, Shorts/Reels, and Custom presets populate settings; the user can still choose dimensions and frame rate. Estimated time comes from actual work and is allowed to update. A completed export is reported only after the output file has been finalized successfully.

### Scope is always visible

The same action may apply to Selected 00:18–00:25, This clip, At playhead, or Whole video. Display that scope beside the action and never silently change a range operation into a project-wide edit. Support drag selection, numeric start/end, keyboard shortcuts, and transcript selection.

The main action strip offers **Focus here, Add impact, Add music, Captions, Clean up, and More**. More and the corresponding context expose Pan across, Picture in picture, Insert clip, Add graphic, and advanced actions. The inspector shows the relevant controls for the chosen action. Less frequent operations stay discoverable through labeled categories and an optional command search.

| User action | What the app creates | Minimum extra input |
|---|---|---|
| Focus here | Ease in, readable hold, ease out | Select a target if it is ambiguous. |
| Follow pointer | A smoothed focus path with dead zones and pauses | Choose strength; recorded metadata or a reviewed estimate is needed. |
| Pan to this | A continuous camera move across live footage | Start and destination areas. |
| Add impact | A coordinated focus move, short label, and optional snap/impact cue | Choose style; edit the label. |
| Add music | Fit/loop, fades, speech ducking, and gain envelope | Pick a track or mood. |
| Picture in picture | A synchronized inset with appropriate crop, frame, and audio policy | Pick the inset source. |
| Insert and continue | A new clip that moves later material forward | Pick a clip. |
| Show over my narration | A picture replacement or overlay while the existing voice continues | Pick a clip. |
| Clean up speech | Voice processing and conservative filler/pause edits | Review uncertain candidates. |
| Hide this | A mask attached to content through the selected interval | Box the area; inspect tracking where needed. |
| Make a short | A suggested compact sequence with reframing and caption layout | Choose a purpose and review the story. |
| Match this look | Color, framing, and selected graphic styles applied consistently | Choose a reference; preserve screen UI colors by default. |

If a valid target is already selected, the action should apply immediately and remain undoable. If a necessary target is missing, ask for that target directly in the preview. Do not replace one click with a long wizard.

### Optional picture-in-picture is part of screen recording

When the user chooses a webcam, the PiP workflow is **Screen + microphone + webcam → Record**. The presenter appears in a live inset while the screen and narration are recorded. The resulting take already contains that composition. The user must not insert or synchronize the webcam manually afterward.

The capture service acquires each source once, timestamps it on the common recording clock, and feeds both a live compositor and the independent source writers. Save a recoverable composed take for immediate playback alongside clean screen/camera sources and separate narration/system audio. The editable project references the independent sources, so moving the inset later does not leave an old burned-in face underneath it. Preflight must budget the additional encode and storage work honestly.

Before recording, offer circle/rounded rectangle/square/wide shape, size, corner placement, and a real microphone/camera check. Show the recording timer, pause/stop, and whether camera and microphone are active. Keep recording controls and the local camera-preview window out of captured content where the platform permits it; do not capture the local preview and then composite a second copy. Validate this behavior for full-monitor and window capture separately on every supported desktop.

After recording, the same take opens with the camera already positioned. The user can resize, crop, move, hide, or reframe it, select Shrink while zooming, and use Avoid captions. “Show screen,” “Show presenter,” “Show both,” and “Swap main and inset” become simple editable composition choices. Placement should avoid the demonstrated control where known. Offer side-by-side if an inset would obscure the action. Reframe separately for portrait and square output.

Imported-video PiP, two simultaneous demos, and side-by-side comparisons are additional editing capabilities. These clips have an explicit start offset, trim range, duration, and audio choice; they are not automatically assumed to be synchronized. Main narration remains selected by default, avoiding duplicate voice from an inset. The project model supports multiple insets without an artificial application count limit; hardware determines sustainable playback.


## 4. Turning professional editing into understandable actions

Final Cut Pro already automates several tasks. Content Creator Pro should combine related operations around a selected moment, present them in everyday language, and keep the resulting edits accessible. The goal is complete workflow coverage with fewer required decisions, not a claim that every editorial judgment can be inferred perfectly.

Apple’s current release notes list Final Cut Pro 13.0, released November 18, 2026. Recent additions include finer easing, optical-flow motion blur, more caption/transcript languages, and FCPXML 1.15. The notes separately identify Creator Studio features, including MotionVFX integration and Content Hub. Apple’s landing page also discusses the separate Motion and Compressor applications and the iPad product. These must remain distinct in the capability inventory. [S2–S3]

### Capability-to-action map

The right-hand columns are proposed Content Creator Pro behaviors. Release labels are implementation milestones, not payment tiers. The companion CSV provides the implementation backlog and pass conditions.

| Professional capability | Beginner action | Automation / exposed control | Delivery group |
|---|---|---|---|
| Magnetic-style connected editing | Move this scene / Remove this part | Ripple the story and carry attached voice, camera, titles, zooms, and sounds with their moment. | Foundation + demo |
| Fixed placement and intentional gaps | Keep this at this time | Pin an element to sequence time; distinguish it from an attached element. | Creator expansion |
| Ripple, roll, slip, slide, J/L edits | Shorten this / Keep voice flowing | Choose a meaningful trim strategy; advanced handles remain under Details. | Core trims in demo; full trim set in expansion |
| Compound clips and alternate takes | Group as a scene / Try another take | Preserve a reusable scene and offer A/B versions without replacing sources. | Creator expansion |
| Snapshots and media management | Save this version / Move project | Snapshot dependencies, consolidate media, relink by identity, and retain recoverable originals. | Foundation + expansion |
| Libraries, keywords, ratings, index | Find a clip / Show unused | Auto-organize takes and expose simple search, favorites, and missing-media states. | Demo + expansion |
| Transcript and visual search | Find where I explain this / Find this screen | Local speech index; later OCR and visual embeddings return matching source ranges. | Transcript in demo; visual expansion |
| Edit and beat detection | Split into shots / Cut to music | Suggest boundaries; preserve sentences and meaningful screen actions. | Creator expansion |
| Multicam synchronization | Sync these recordings | Align by timestamp/waveform, allow correction, and keep the chosen master microphone. | Creator expansion |
| Multicam angle selection | Show this angle / Suggest camera cuts | Place editable angle switches; offer an approved directing style. | Creator expansion |
| Roles, buses, audio stems | Voice / Music / SFX / Export separate audio | Route by function, control gain/mute/solo, and export declared channel layouts. | Simple roles in demo; buses/stems expansion |
| Voice enhancement | Clean my voice | Gentle denoise, leveling, hum reduction, EQ, and peak control with comparison. | Demo |
| Caption generation and styling | Caption this | Local transcription, timing corrections, readable placement, burned-in styling and SRT. | Demo |
| Reframing, transform, pan/zoom | Focus here / Make vertical | Resolve one camera path, fit readable regions, and adapt title/PiP layout. | Demo |
| Color balance and shot matching | Fix lighting / Match cameras | Match camera footage with intensity and before/after; protect screen colors. | Basic repair in demo; matching expansion |
| Wheels, curves, LUTs, scopes | Apply a look / Adjust precisely | Start from a chosen look, then reveal curves/scopes only when requested. | Creator expansion |
| Color-managed HDR/SDR | Make colors look right everywhere | Explicit input/working/output transforms, tone mapping, monitoring, and metadata. | Advanced parity |
| Shape masks, green/luma key | Remove background / Hide this | Start from a selected color/shape; show edge and coverage correction. | Basic masks demo; keying expansion |
| Segmentation and tracked masks | Follow this / Keep this hidden | Analyze a subject, correct the track, retain occlusion/lost-track states. | Advanced parity |
| Titles, transitions, generators | Add a title / Add impact | Fit original templates to duration, safe areas, style, and aspect ratio. | Demo |
| Adjustment clips | Apply this look to these scenes | Apply scoped effects over lower layers with explicit ordering. | Creator expansion |
| Keyframes and animation curves | Animate this | Choose entrance/hold/exit or a movement; expose the generated curve on request. | Presets demo; full curves expansion |
| Speed ramps, reverse, holds | Speed through this / Freeze here | Change time maps and preserve pitch and linked-source synchronization. | Basic retime demo; ramps expansion |
| Optical-flow slow motion and blur | Smooth this movement | Analyze/cache intermediate frames; provide an artifact review and simpler fallback. | Advanced parity |
| Proxies and optimized media | Make editing smoother | Generate proxies, cache only what is needed, and export from originals. | Foundation |
| Batch delivery and mastering | Export versions | Prepare landscape/portrait/square outputs, captions, thumbnails, and queued jobs. | Common exports demo; full queue expansion |
| XML/interchange | Continue in another editor | Translate a documented subset and produce a precise unsupported-feature report. | Advanced parity |
| Professional camera formats | Import camera footage | Qualify actual codecs, profiles, bit depth, metadata, and decode paths. | Advanced parity |
| Cinematic/depth-aware focus | Change focus | Use available depth/focus metadata; investigate platform-specific formats separately. | Advanced parity; feasibility gate |
| 360°, stereo, and spatial editing | Choose a view / Create spatial output | Separate projection and two-eye workflows, metadata, preview, and delivery. | Advanced parity |
| Motion-style 2D/3D authoring | Animate a graphic / Build an animation | Original templates first; later behavior, particle, vector, and 3D authoring. | Templates demo; general authoring advanced |
| Stock and generated content | Add an asset / Create a background | Openly redistributable catalog; optional local generation with audited models. | Catalog demo; generation advanced |

FCP’s timeline, roles, audio, retiming, masking, and color-management documentation support these workflow categories. Our proposed grouping, labels, implementation order, and automation behavior are design decisions. [S4–S10]

The full roadmap includes the difficult entries rather than silently omitting them. Some platform-specific formats, closed model behavior, Apple services, and proprietary plugin binaries cannot be assumed to have a portable open implementation. The feature record must identify a buildable equivalent, an interoperability subset, or an unresolved dependency. Recreating a workflow does not grant rights to distribute Apple/MotionVFX graphics, stock media, effects code, or proprietary assets.

### The five most valuable automation recipes

**Focus here.** Resolve the selected range; identify or ask for the target rectangle; respect an existing crop; create one ease-in/hold/ease-out path; place captions and PiP away from the target. For a sidebar demonstration, focus the whole relevant panel and enough surrounding context, not just the cursor tip. The video remains live throughout the move. A manually approved target takes precedence over inferred pointer-following.

**Polish my recording.** Analyze separate narration, generate the transcript, locate candidate fillers/pauses, apply conservative high-confidence corrections, create useful focus suggestions, and apply the chosen style. Each change belongs to one reversible transaction. Repeating the pass updates its managed edits instead of stacking duplicate zooms, music, or captions. A user-edited result is protected unless explicitly selected for replacement.

**Add impact.** Couple a short punch-in, an animated label, and an optional snap or soft impact to the same selected event. Make the label editable and sound optional. A single Strength control adjusts the coordinated motion and audio within bounded limits. A rapid zoom should not make interface labels unreadable. This action is deliberate emphasis, not a sound on every mouse click.

**Make a short.** Propose a compact selection from the user’s recording, keep a useful result or message early, and produce a portrait or square draft with readable captions and a repositioned camera. Display the chosen ranges before final acceptance. No local model should silently invent a claim, replace the presenter’s meaning, or treat a detected interesting phrase as permission to publish.

**Finish for LinkedIn / YouTube.** Reframe the approved edit, fit graphics and PiP into safe areas, check subtitles, set a delivery preset, and export the selected variants. This is file creation; posting to an account would be a separate, explicitly requested integration.

## 5. Speech, sound, motion, and attention

### Local speech cleanup

Use three signals: speech recognition for words/context, acoustic analysis for pauses/vocalizations, and screen activity for useful viewing time. A recognizer can omit a hesitation sound; transcript-only deletion therefore does not satisfy the filler requirement. whisper.cpp also labels its word timestamp facility experimental, so boundaries need correction and review rather than assumed precision. [S11]

Natural is the default cleanup strength; Tighter proposes more cuts. Keep meaningful “oh,” deliberate thinking, demonstration examples, and quoted fillers. Protect enough audio around consonants and add appropriate short crossfades. A long silence during a visible operation can be retained, shortened, or accelerated; the screen and camera must follow the approved time edit.

Every candidate has a source interval, a reason, a confidence state, and a short before/after audition. Allow Restore this cut and Undo cleanup. Captions, pointer events, camera, music, and graphics are regenerated through the same final timing map. Plain SRT carries timed text; animated karaoke belongs in the rendered video.

### Sound design that a beginner can control

Keep Voice, Computer sound, Music, and Sound effects separate. The useful controls are Voice clarity, Music level, Fade in, Fade out, and Keep music below my voice. Ducking creates an editable volume envelope and is recalculated when speech or timing changes. A simple volume reduction for the entire track is not equivalent to speech-aware ducking.

Offer a small initial palette of moods: Calm focus, Serious tension, Confident progress, and Punchy launch. Serious tension can use a low pulse, restrained ticking, and a brief rise into a reveal, then relax beneath the explanation. The preset should support the message rather than imitate an emergency alarm. The user can preview its sound before applying it.

The snap cue belongs on a transition, a reveal, or the exact word being emphasized. Normalize assets, preserve narration headroom, and limit peaks. A proposed starting style for a 45-second product demo might use two or three attention sounds, not dozens; this is a tuning hypothesis to test, not a retention guarantee.

### What creator research supports

LinkedIn’s official video-ad guidance emphasizes communicating key content early and making the story understandable with graphics/subtitles. Applying that to organic product demos is a recommendation, not proof of an identical result. YouTube advises studying early retention and compelling moments; replay spikes can also signal confusion. Its creative-maximalism research documents dense audiovisual styles among emerging creators, not a universal reason to maximize effects. [S12–S14]

Build presets around understandable outcomes: a strong opening, readable action, deliberate emphasis, an obvious result, and a concise ending. Avoid a “make viral” promise. Measure comprehension and actual retention on published examples if the user chooses to collect that feedback.

### Example 45-second recording-to-demo structure

| Time | Screen / camera treatment | Sound / graphic treatment |
|---|---|---|
| 0–4 s | Show the useful result; presenter inset already present | One clear title; optional restrained snap on the reveal. |
| 4–10 s | Show the problem or task in context | Quiet tension bed; captions remain readable without sound. |
| 10–25 s | Focus the sidebar, perform the action, pan to its result | Callout follows the action; music ducks under explanation. |
| 25–36 s | Hold the result or compare before/after | Release tension; give viewers enough time to understand the change. |
| 36–45 s | Return to a clean wide view; presenter can enlarge | Short closing message, music fade, clean end card. |

This is an original editable template, not a rule that every video must use these durations.

### Open media catalog

Prefer commissioned/original sounds and music released under CC0 or another appropriate redistributable license. Store title, author, source URL, license, hash, duration, loudness, and any attribution text. “Free to use in a video” is not the same as permission to bundle the raw asset in an editor; Mixkit’s SFX terms provide a concrete example of that distinction. [S15]

Prior research identified an OwlStorm CC0 finger snap and Kevin MacLeod’s CC BY tracks The Complex and Cipher as candidate references. They have not been auditioned or bundled in this concept. Audit each downloaded asset and license before inclusion; include required credits in a copyable description/companion file rather than an application watermark. [S16–S19]


### Broadcast graphics and an expressive pointer

Add original native graphic groups for headline banners, topic ribbons, lower thirds, corner teaser cards, logos, step labels, arrows and split comparisons. Each becomes a timeline item with editable child text/shapes/media, direct viewer placement, safe-area layout, and Enter/During/Exit presets. Fit long text rather than silently truncate it. Caption/camera avoidance is an explicit reversible action that preserves deliberate placement. These graphics remain useful without an AI connection.

**Pulse pointer** temporarily enlarges the captured cursor around its pointing hotspot and returns it smoothly to normal size while following its recorded path. Offer a single trigger, clicks in a selected range, and suggestions based on meaningful activity. Keep ripple, halo, snap sound and focus zoom independently selectable. Source-event attachment survives cuts and speed changes; the default pulse uses output-time duration. Accurate replacement depends on clean capture and cursor metadata, with honest halo/manual alternatives for baked-in pointers.

### Full Manim authoring with an animation assistant

The user may describe an arbitrary animation, begin with a blank scene, import a project, write Python, use custom modules/plugins/assets, or expose useful fields as a reusable template. Preserve complete source and dependency information with the generated clip. Rust owns the UI, timeline and tool dispatch; an optional Python worker runs the selected Manim engine. Grant states that almost all of his animations use Manim, and his video repository identifies his own `3b1b/manim` workflow. ManimGL and Manim Community are distinct projects with different APIs. [S35–S37]

Offer OpenAI API with the user's key, Ollama with a selected installed model such as Qwen, and a configurable vLLM endpoint. The assistant receives the selected interval, engine/version, intended output, source, chosen assets, and only the context authorized for that connection. It can inspect version-matched docs, write/revise source, validate, render a draft, inspect outputs, fix errors and insert the result as one undoable edit. Optional image review requires a vision-capable model; code generation alone does not establish visual correctness. [S40–S43]

The normal view shows Describe, Preview, Add to timeline and expandable Code. Source editing, chat refinement and exposed controls act on the same versioned animation project. Native placement/fades operate on the generated clip immediately; changing its internal scene requires a render. Arbitrary Python-created objects do not automatically become independent native viewer objects. Templates and explicit parameter/handle bindings provide that deeper editing where authored.

For portability, retain pinned engine and dependency versions, fonts/assets, seed, source revisions and render settings. Cache verified drafts/finals and preserve the last successful preview during a failed or cancelled replacement. Record actual frame count, dimensions, timing and alpha. ManimGL CLI details differ from ManimCE, so the engine adapter must probe the installed version instead of reusing flags blindly. [S38–S39]

## 6. Rust application and media architecture

### Recommended application stack

**Rust owns the application:** native UI, project data, timeline editing, selection scope, automation, background scheduling, persistence, recovery, and platform coordination. Use Iced as the leading UI candidate, with its wgpu renderer and tiny-skia software alternative. Its official project lists Windows/macOS/Linux, an MIT license, and both rendering paths. The released documentation still calls Iced experimental; pin a released version and qualify accessibility, input, text, and performance before committing the production UI. [S20–S22]

Create a small reusable motion layer in Rust, independent of the business model. It tracks animation position/velocity, redirects interrupted transitions, and redraws only while an animation or media preview needs a frame. The video clock and the interface animation clock remain independent.

The supplied HTML concept is a way to inspect the proposed behavior and appearance. It is not the production technology choice, a web wrapper requirement, or a claim that the Rust application already exists.

### Media-engine decision

Evaluate MLT as the leading underlying composition engine in an isolated media worker. Its documented building blocks include tracks, playlists, filters, transitions, animated parameters, preview scaling, and FFmpeg integration. GStreamer Editing Services is an alternative to qualify if MLT’s measured integration, effect path, or platform performance is unsuitable. Choose one engine after the evaluation; do not maintain two competing complete pipelines at launch. [S23–S24]

MLT’s October 2026 release includes adjustment clips, float audio, a libplacebo GPU module, and native mix ducking. These reduce implementation work but do not establish a universal Metal renderer or automatic GPU processing for every effect. Its time-remap module documents nearest/blend interpolation and pitch compensation; high-quality optical-flow retiming remains a separate capability. [S25–S27]

MLT is a native C/C++ dependency behind a narrow Rust interface, not the product’s UI or project schema. FFmpeg and whisper.cpp likewise remain identified native dependencies. Rust application code does not imply that every third-party codec or operating-system API is written in Rust. Any Qt-dependent media plugins must be inventoried and deliberately included or replaced; they do not require a Qt application shell.

Use a constrained, audited FFI boundary inside the worker, with explicit ownership, thread rules, error translation, and process lifetime. Do not store media-engine pointers in UI state. Prefer typed commands and bounded IPC; unsafe code receives dedicated review and is kept out of ordinary editing logic.

### Durable project model

The canonical Rust document represents original media identities, clip instances, source ranges, sequence ranges, transformations, explicit time maps, nested scenes, linked camera/audio, cursor events, captions, graphics, masks, motion templates, and audio roles. It also stores automation provenance, reviewed decisions, pinned edits, effect versions, model/asset identities, and the chosen color spaces.

Use rational frame rates and integer sample/timestamp units. Preserve source presentation timestamps, including variable-frame-rate inputs. A screen-space point is separate from an output-frame point: a pointer follows the zoomed screen, while captions normally remain attached to the output frame.

The execution representation passed to MLT or another engine is compiled from this document. Engine-specific XML is not the only saved description of the user’s intent. Migration tests must preserve prior projects as the schema evolves.

### Worker boundaries

| Component | Responsibility |
|---|---|
| Rust UI | Input, selection, feedback, preview presentation, contextual controls, liquid motion. |
| Rust edit service | Validate commands, resolve scope, maintain timeline mappings and dependencies, transact undo/redo. |
| Capture workers | Native screen/mic/system/camera acquisition, common timestamps, live PiP composition, source recording. |
| Analysis workers | Speech, filler candidates, focus suggestions, shot/beat detection, tracking, search indexes. |
| Render worker | Evaluate the canonical composition for preview and export; audio mix; codecs. |
| Project/media service | Atomic save, journal, snapshots, media identities, proxies, cache, relocation and recovery. |

### Correctness rules behind the simple controls

1. **One time mapping.** Every cut, insert, speed change, hold, and reverse operation maps source events into final sequence time. Captions, camera, cursor, SFX, and masks use this same mapping.
2. **One resolved camera path.** Manual focus, auto zoom, pan, and destination reframing share precedence rules. Overlapping recipes cannot accidentally multiply the zoom.
3. **One transaction per action.** Polish, Add impact, and similar recipes create ordinary edit operations grouped into one undoable change. Individual generated items remain editable.
4. **Preview/export agreement.** Both evaluate the same composition, effects, text shaping, timing, and audio automation. Proxy resolution can differ; meaning and placement cannot.
5. **Revision-aware background results.** Jobs carry project/source/revision IDs. Late transcription or tracking cannot overwrite a newer edit or a different project.
6. **Idempotent automation.** Re-running an action updates its own managed result and preserves manual changes; it does not duplicate sounds or layer another camera transform.
7. **Explicit attachment semantics.** Follow this moment differs from Stay at this time. Define what happens when an anchor is deleted, trimmed, or moved.
8. **Recoverable writes.** Save recording fragments and project journals continuously. A stopped worker leaves valid previous fragments and a readable project revision.

Flattened imports remain fully editable media but generally lack original click telemetry, separate webcam imagery, and isolated narration. Detect the metadata actually available. Do not fabricate clicks or draw a replacement pointer over a baked-in one. Manual focus, captions, music, overlays, and clip editing remain useful without telemetry.

## 7. Snappy operation and hardware modes

### Measurable interface targets

These are proposed acceptance budgets, not benchmark results. Measure release builds on named Linux, Windows, Intel Mac, and M1 reference systems, including forced software rendering. Test a representative project such as a 30-minute recording with 1,000 clip/effect objects, and report cold and cached behavior separately.

| Area | Proposed target | What must be measured |
|---|---|---|
| Input feedback | 95th percentile ≤50 ms | Input event to the first corresponding visual response. |
| UI state update | 95th percentile ≤2 ms | Work on the UI thread, excluding asynchronously scheduled media work. |
| 60 Hz animation | 95th percentile frame time ≤16.7 ms; 99th percentile ≤33.3 ms | Dragging, timeline scrolling, selected-pill motion, and inspector transitions. |
| 120 Hz mode | ≤8.3 ms frame target on qualified hardware | Optional high-refresh behavior, not a universal claim. |
| Proxy scrubbing | Cached preview ≤100 ms; uncached target ≤300 ms | Correctly timestamped useful preview, with immediate playhead movement. |
| Common editing commands | Timeline feedback ≤50 ms | Trim, move, apply a preset, and undo. |
| Startup | Usable shell ≤2 s cold / ≤1 s warm on reference SSD machines | Do not load speech models or index a whole library before showing Record. |
| Background work | No interface stall >100 ms in the qualification run | Export/transcription concurrent with navigation, plus audio underrun counters. |

Set a measured minimum for the lowest supported CPU-only machine rather than promising universal 60 fps interface rendering. Software drawing must retain all controls, effects, and export capabilities. Lower preview resolution or simpler decorative highlights are acceptable; silently dropping video effects or reducing the requested final quality is not.

### How to achieve those targets

- Never decode video, infer speech, hash files, serialize projects, or wait on workers on the UI thread.
- Virtualize the timeline by the visible interval; use cached waveform levels and thumbnail tiles rather than rendering every source frame or clip label.
- Coalesce scrubbing requests: the latest target wins. Cancel stale preview jobs and prevent an old frame appearing after a newer seek.
- Keep preview queues bounded, initially about two or three frames. Capture and export have different policies: they must preserve required timestamps and report overload rather than silently discard work.
- Keep audio callbacks free from allocation, disk I/O, and blocking locks. Mix into preallocated buffers.
- Prioritize recording and playback over analysis, proxies, and exports. Bound CPU threads, GPU memory, decoded frames, and cache growth.
- Invalidate the affected scene or range after an edit rather than recomputing the complete project.
- Stop animation ticks when idle. Read actual frame time and adapt decorative work before it interferes with editing.

### CPU, NVIDIA, Apple Silicon, and MLX

Use Auto as the default. CPU only is a complete fallback. Advanced settings can select a preferred backend for each stage; the main screen should not require users to understand CUDA, codecs, or tensor runtimes.

| Stage | CPU baseline | Optional NVIDIA | Optional Apple Silicon, including M1 |
|---|---|---|---|
| Interface drawing | Iced tiny-skia | wgpu via a qualified platform backend | wgpu/Metal |
| Video decode | FFmpeg software | NVDEC where the codec/device supports it | VideoToolbox where supported |
| Video composition | Complete software effect path | Qualified GPU filters / Rust rendering adapters | Qualified engine GPU path; a direct Metal media path is a separate integration gate |
| Video encode | Software H.264 and other qualified encoders | NVENC where supported | VideoToolbox where supported |
| Transcription | whisper.cpp CPU | whisper.cpp CUDA or a qualified supported GPU backend | whisper.cpp Metal; optional MLX Whisper adapter |
| Audio, fades, ducking | CPU | Usually no GPU needed | CPU |
| Advanced local ML | A qualified CPU implementation for released features | Optional model/backend acceleration | Optional Metal/MLX implementation where the model is supported |

whisper.cpp documents CPU, NVIDIA, and Apple Silicon inference. NVIDIA’s codec engines are separate from CUDA compute; MLX is an inference framework, not an MP4 encoder. Apple VideoToolbox provides video-processing interfaces independent of MLX. [S11, S28–S30]

The initial MLX option targets supported Apple Silicon systems, including M1. Current installation documentation also describes Linux CPU/CUDA packages; those can be qualified separately. Do not assume a Windows MLX distribution. Bundle or manage any optional runtime so the user does not assemble a Python development environment. Models are downloaded only after a clear choice, cached locally, and can be imported for offline setup. [S29]

Detect capabilities with real startup probes and a short representative workload. A GPU name alone does not prove that a codec, model, memory budget, or shared-texture path works. If a backend fails, preserve the project and retry on CPU when possible. Explain that fallback affects speed.

**4K60 output does not mean universal real-time 4K60 capture, preview, or export.** Record at a sustainable chosen setting, distinguish preview quality from source quality, and show upscaling/frame-rate conversion accurately. A 2× crop from a 4K source can fill 1080p without enlarging source pixels; a 2× crop exported at 4K requires scaling. That is useful for readable sidebar demos.


## 8. Native capture and installers

### Platform implementation

| Platform | Capture strategy to qualify | Important gate |
|---|---|---|
| Windows | Native screen/window capture, separate microphone and system-loopback audio, camera capture | Permission handling, mixed DPI, lost devices, independent audio, and live optional PiP. |
| macOS | ScreenCaptureKit for supported screen/system capture; appropriate microphone/camera paths | Screen Recording, microphone, and camera permissions; M1 and Intel builds; external-display changes. |
| Linux Wayland | XDG screen-sharing portal and PipeWire; ordinary system picker | Desktop-specific cursor/click capabilities, persistent permission limits, camera/audio routing, and no double-captured preview. |
| Linux X11 | Native display/window capture with cursor metadata and independent audio/camera | Window movement, scaling, multiple displays, pause/resume, and separate cursor composition. |

The Wayland ScreenCast portal explicitly distinguishes hidden, embedded, and metadata cursor modes. Cursor metadata does not by itself provide a passive global click stream. Test what each desktop actually supplies; use pointer dwell and explicit focus markers where clicks are unavailable. Any richer optional input integration must be separately scoped and permissioned. Do not make broad raw-input access or a terminal command the beginner default. [S31]

Scheduled recording must preflight devices, disk, and permission state, and show local date/time. A sleeping computer, disconnected camera, or new sharing prompt can prevent recording; the scheduler must report that state and never imply it can bypass the desktop’s permission flow. A countdown and recording indicator remain visible where appropriate.

### Installer outputs

| Target | Planned deliverable | Qualification |
|---|---|---|
| Ubuntu/Debian family | .deb | Clean installation, runtime dependencies, portal/audio integration, uninstall. |
| Fedora family | .rpm | Same capture/edit/export gates on the selected supported distro. |
| Other supported Linux desktops | AppImage | Published compatibility baseline and X11/Wayland testing. |
| macOS Apple Silicon, including M1 | Signed/notarized arm64 .dmg | Correct entitlements, native libraries, optional model helpers, permission reset/recovery. |
| macOS Intel | Signed/notarized x86_64 .dmg | CPU baseline and available host acceleration; no MLX requirement. |
| Windows x86_64 | Signed .exe installer | Native capture, camera/audio permissions, runtime dependencies, clean upgrade/uninstall. |
| Additional architectures | Separate release targets after qualification | Do not label an ARM build supported merely because compilation succeeds. |

Initial proposed qualification targets are Windows 11 x86_64, macOS 14+ on M1 and Intel, Ubuntu 24.04 LTS, and a supported Fedora release selected at build freeze. These are intended test baselines, not a claim that packages have been produced or that older/newer systems already pass.

Use pinned Rust toolchains and dependencies, native CI runners, reproducible build instructions, dependency/license manifests, checksums, and signed update metadata. Bundle permitted runtimes so a novice does not install Cargo, compiler tools, FFmpeg commands, or Python manually. Build the native media dependencies and optional helpers for each target; cross-compilation alone is not an installation test. Signing infrastructure is a publisher responsibility and does not create a paid product tier.

## 9. Open-source and local-processing policy

Propose GPL-3.0-or-later for the new application, subject to compatibility with the exact dependency set. Preserve every upstream notice and do not relabel third-party code. Publish the Rust source, native adapters, effect definitions, build scripts, test assets with permitted licenses, packaging instructions, and corresponding source where required.

Inventory software, model weights, fonts, icons, music, sound effects, motion templates, LUTs, and stock media separately. A repository license does not automatically cover every downloaded model or bundled asset. MLT’s framework and optional modules have different licensing boundaries; FFmpeg’s build options can also change the applicable obligations. Select compatible components and document the actual shipped build. [S32–S33]

Recording, editing, captions, core analysis, and exports operate locally after selected models/assets are installed. No mandatory login, online license check, paid API, or cloud inference. Provide model size, license, download state, integrity verification, offline import, and deletion controls. Telemetry is off by default; optional diagnostics must be separate from media upload.

The animation assistant adds an explicitly optional cloud connection. OpenAI API usage is separate from ChatGPT subscription billing; Content Creator Pro adds no render credits or paid feature gate. Keep keys in OS credential storage, outside project files, generated source, logs and render workers. Display the selected model's actual execution location, including when an Ollama localhost server uses a cloud model. Local-only mode permits local/self-hosted inference and must never silently fail over to a paid/cloud endpoint. Only prompts, source and specifically chosen context are sent to the selected provider; recordings and transcripts are not automatically attached. [S41, S44–S45]

Application openness should be described accurately: the application and supplied open-source components are published; optional acceleration uses the host’s operating-system frameworks and vendor drivers. Do not claim macOS, Apple frameworks, or NVIDIA’s external drivers are themselves open-source parts of the application. Keep a fully functional CPU path and audit any optional runtime redistribution independently.

## 10. Gap register and implementation order

The breadth is substantial. All requested capabilities remain in the master scope, but they require different technical proofs. A button is not considered complete because its panel exists: it must create a correct edit, survive save/reopen/undo, and render the same result on supported paths.

| Gap | Required proof before calling it supported |
|---|---|
| Fast Rust UI with liquid motion | Measured native response/frame pacing; keyboard/accessibility behavior; CPU renderer has usable controls. |
| Optional live PiP recording | Camera off means no camera acquisition; enabled camera appears in the saved take; clean sources remain synchronized and editable. |
| Complete timeline model | Overlap, gaps, nested scenes, attachment/pinning, transitions, and source/sequence timing survive round trips. |
| Automatic camera moves | Manual targets win; repeated suggestions do not duplicate; crop, cursor, PiP, captions, and privacy masks agree. |
| Filler removal | Audio-derived candidate quality across accents/languages; meaningful reactions preserved; no chopped speech; individual restore. |
| CPU completeness | Every released effect can decode, compose, mix, transcribe where applicable, and export with acceleration disabled. |
| Preview/export parity | Identical object placement, text, cuts, audio events, and timing using the same composition definition. |
| Multicam | Measured alignment, drift correction, chosen master audio, and predictable angle switching. |
| HDR and color | Declared color transforms and tags, compatible effect bit depth, test ramps, and qualified output. |
| Masking/optical flow | Edge/occlusion correction, track-loss behavior, interpolation-artifact review, and CPU operation. |
| Interchange | Versioned supported subsets and loss reports; no blanket lossless round-trip claim. OTIO’s adapter matrix illustrates real format differences. [S34] |
| Model-assisted Manim | Version-pinned ManimGL/Community adapters; qualified tool calling for each provider/model; isolated execution; render inspection; revision-safe retry and insertion. |
| Graphics and pointer pulse | Native editable groups; hotspot alignment through transforms; correct source-event timing; no duplicate cursor on imported baked-in footage. |
| Platforms and delivery | Clean installers, permission recovery, long-take recovery, codec profiles, update signatures, and offline completion. |

### Delivery stages

1. **Architecture and visual qualification.** Implement the actual Rust editor shell, a virtual timeline, the motion system, and software/GPU drawing. Compare the same reference composition in the candidate media engine(s), then choose one. Validate live optional PiP capture on all three OS families early.
2. **Durable recorder/editor core.** Finish independent-source capture, composed take, common clocks, recoverable media, canonical project schema, timeline commands, media management, proxies, save/reopen, and undo.
3. **Complete demo workflow.** Deliver all seven mandatory capabilities, local speech and cleanup, direct SRT/transcript export, focus/pan, pointer pulse, optional PiP editing, music/SFX fades/ducking, editable broadcast graphics/backgrounds, clip splicing, and 1080p/4K60 outputs. In parallel, qualify the ManimGL runtime and tool broker, then add provider connections and custom animation authoring before marking that module complete. The interface remains outcome-based.
4. **Hardened cross-platform release.** Qualify long recordings, memory limits, variable frame rates, mixed DPI, accessibility/localization, native packages, offline behavior, upgrades, and crash recovery. Every included catalog item remains free.
5. **Creator expansion.** Add multicam, alternate takes, compound scenes, advanced trims, richer audio routing/stems, adjustment layers, deeper color controls, local visual search, beat/shot workflows, and batch delivery.
6. **Advanced parity workstreams.** Complete qualified HDR, robust segmentation/tracking, optical flow, general motion/3D authoring, specialized acquisition, versioned interchange, spatial/360 workflows, and optional local generative content. Track unresolved proprietary format dependencies explicitly.

The first demonstrable vertical workflow is: install → choose screen and optional mic/camera → record → stop with the chosen PiP composition → clean speech → focus a sidebar → add ducked music → splice a clip → export video, SRT, and transcript → reopen and undo. This is the shortest useful proof of the product.

For planning only, an experienced team of roughly 3–5 engineers plus design and cross-platform QA might target a usable demo alpha in 4–6 months and a hardened creator release in 6–9 months, after an initial 2–4-week qualification. Broad professional coverage is a 12–24+ month ongoing program, with specialist workstreams and a larger team likely needed. These are assumptions for budgeting, not commitments or claims that reusing libraries removes the difficult work. Gate progress by working scenarios, not dates alone.

## 11. Transcript export and delivery behavior

Add **Export transcript** beside Export subtitles. Default to a readable UTF-8 .txt transcript of the finished edit. Offer Include timestamps and Original recording / Finished edit; Finished edit is the default. Optional Markdown with chapter headings and word-timed JSON can appear under additional formats.

The edited transcript follows approved cuts, inserts, reordered clips, and retiming. It does not retain a removed sentence unless the user selects the original transcript. Added titles or music do not become fabricated spoken words. Imported media with speech can contribute its own transcript; speech-free footage simply adds no spoken text. For speed changes, the words stay the same while timestamps follow the output mapping.

SRT remains a separate timed subtitle format. Styled captions remain part of video rendering. Transcript-only export should not require rendering a video. Include Unicode, punctuation, requested language support, optional speaker labels when available, and clearly marked low-confidence words rather than silent invented corrections.

## 12. Acceptance and usability gates

These are proposed release checks, not executed tests of a completed native app. The full design specification and CSV expand them into implementation tasks.

| Scenario | Pass condition |
|---|---|
| No artificial quotas | Recording, editing, analysis, project size/count, asset/track/layer counts, exports, and installations have no paid or arbitrary quota gates; custom settings are checked against real backend support and resource conditions. |
| Large project and history | Exceed the published benchmark fixture without a hard-count refusal; keep the interface responsive through virtualization/proxies and preserve undo through the disk-backed journal according to explicit retention settings. |
| Reference design fidelity | At fixed 1440×900 and 1920×1080 comparison views, the shell, rail, library, viewer, inspector, and timeline retain the reference proportions, spacing, colors, radii, borders, and clip treatments; differences are recorded rather than described as a verified pixel match without comparison. |
| Product naming | App title, publisher byline, project metadata, help, filenames, and future installer labels use Content Creator Pro by Nexyra consistently. |
| First recording | A novice can choose screen only, voice, and optional webcam and can identify what is being captured. |
| Live optional PiP | The enabled webcam appears during capture and in the composed saved take; disabling it avoids camera acquisition. |
| PiP revision | Repositioning the camera after Stop works from clean synchronized sources without a duplicate burned-in inset. |
| Timeline selection | Drag, keyboard, transcript, and numeric selection resolve to the same visible interval. |
| Sidebar focus | One action creates a useful entrance, hold, and return, with captions and camera placed readably. |
| Sound and music | A snap aligns to its intended moment; fades and ducking remain correct after cuts and retiming. |
| Safe speech cleanup | Uh/um and untranscribed vocalizations are reviewable; meaningful oh/hmm and useful screen activity survive. |
| Insert modes | Insert extends time; Replace respects its declared span; Show over narration preserves the selected voice. |
| Linked edits | Screen, camera, voice, cursor, captions, masks, and sound cues retain their intended relationship after edits. |
| Repeated automation | A repeated pass produces no duplicate effects and preserves approved manual changes. |
| Caption and transcript outputs | SRT parses and matches the finished timeline; the TXT transcript matches the chosen original/edited version. |
| Imported flattened video | Normal editing works, while unavailable click/camera/audio metadata is stated accurately. |
| Recovery | Interrupted recording/save/export leaves valid media fragments and the last valid project state. |
| Performance | Qualified hardware meets published budgets; background work does not stall the interface or break recording audio. |
| CPU and acceleration | The same released feature set completes in CPU mode and in qualified NVIDIA/Apple configurations. |
| Offline and installers | Clean machines need no developer tools; core work completes without network after declared downloads. |
| Advanced families | Each professional capability has a visible entry point, a measured pass condition, and a truthful release status. |

Use novice task observation as well as technical tests. Success means a person can produce a clear demo without being taught keyframes, codecs, track routing, or animation curves. Observe where they hesitate, whether they understand scope, and whether they can recover an unwanted change. Do not replace these observations with an invented “ease of use” score.


## Appendix A — detailed original feature inventory

These requirements are retained from the supplied plan and clarified by the recording-first, optional-camera, Rust, transcript-export, and professional workflow sections above. They describe the intended application, not completed native functionality.

### A. Recording

- Record an entire screen or selected window; support post-capture crop and an optional native region mode when reliable.
- Linux support includes X11 and Wayland; use the normal desktop permission flow.
- Include 30 and 60 fps capture presets as initial qualification targets; expose other source-supported frame rates and dimensions when sustainable. These presets do not define an application ceiling. Retain source dimensions and frame timestamps.
- Record screen and pointer metadata with optional microphone, system audio, and webcam as independent synchronized sources. When enabled, the webcam appears in live PiP and the composed saved take; screen-only recording remains a first-class choice.
- Give microphone and system sound separate playback volume, mute, processing, and export controls.
- Synchronize every source to one monotonic project clock; compensate for device-clock drift.
- Offer a configurable countdown, pause/resume, stop, restart take, and cancel.
- Provide a configurable recording shortcut and a configurable “Focus here” marker shortcut, with Ctrl+Alt+Z as a suggested default where available.
- Add scheduled recording with a visible local date/time, preflight, and explicit handling of OS permission prompts or an unavailable/sleeping computer. Scheduling must never imply that the app can bypass a Wayland sharing prompt.
- Check actual microphone samples, system-audio samples, camera frames, free disk space, and capture permission before a long take.
- Save recoverable recording segments and a journal continuously. Do not wait until Stop to create the only usable media index.
- Minimize to a recording control; clearly show whether the microphone and camera are active. Keep controls out of the captured picture where the OS permits it.
- Offer a script/notes panel and short checklist for demo data, notifications, and target window setup.

### B. Focus, zoom, and camera movement

- Generate suggestions from click clusters, pointer dwell, deliberate focus markers, and manually selected targets.
- Support fixed focus, smoothed pointer following, and pan between selected targets.
- Implement “Focus here”: ease in, hold the live video, ease out within the selected interval.
- Implement “Move focus”: select a start and destination rectangle, then pan smoothly while the underlying video continues.
- Use a dead zone and hysteresis so a small cursor movement does not shake the camera.
- Avoid a zoom on every click; merge related interactions and preserve a readable wide view between scenes.
- Keep controls, labels, and expected results inside the crop. Treat a full sidebar or dialog as a target region rather than only the cursor tip.
- Keep manually created zooms when re-running automatic suggestions; prevent duplicate suggestions.
- Bound motion blur and disable it for settings that would make small interface text unreadable.
- Provide editable duration, strength, target, and entrance/exit controls under a compact “Adjust” panel.
- Keep zooms attached to their source clip when clips move or are trimmed.

### C. Pointer rendering

- Capture without a baked-in pointer when the platform supports this, then composite the pointer from metadata.
- Include original shape, clean arrow, large arrow, dot, halo, click ripple, click bounce, and idle fade.
- Smooth pointer motion while preserving the location and timing of meaningful clicks.
- Transform the pointer with the screen image so it remains on the clicked control during zooms.
- Handle capture-window movement, mixed monitor scales, coordinate offsets, and cropping explicitly.
- If the pointer is already baked into imported footage, show that replacement is unavailable. Keep focus and annotations available; do not draw a second pointer on top of it.

### D. Captions and transcript editing

- Local speech recognition with one recommended model and optional Faster / Balanced / More accurate choices.
- Let users select a language or request detection. Show model download size and allow a local model file for offline installation.
- Transcribe narration separately from music and computer sounds where original tracks exist.
- Support word-level correction, phrase replacement, timing adjustment, search, and selecting text to select the corresponding video range.
- Deleting a sentence creates a nondestructive cut; show the removed text and allow restoration.
- Include eight initial style families: Plain, Dark plate, High contrast, Minimal, Large social, Phrase emphasis, Word highlight, and Karaoke.
- Avoid covering the active interface control; support safe areas and repositioning for each aspect ratio.
- Export burned-in captions, plain SRT, or both; support WebVTT as an additional interchange format.
- Ordinary SRT carries timed text, not the full animation, position, fonts, or karaoke styling. The rendered video preserves those effects.
- Rebuild subtitle timing after cuts, speed changes, clip reordering, or inserts. The finished-edit transcript follows the same approved sequence; original-recording transcript export remains available.
- Distinguish interface language, spoken language, and subtitle language. Translation is an optional local feature with separately evaluated quality; core captions must not depend on it.

### E. Pause and filler cleanup

- Detect speech activity and pauses from audio, not only from transcript punctuation.
- Find candidate disfluencies even when speech recognition omits or normalizes them. This requires an acoustic detector or a disfluency-preserving recognition pass in addition to transcript rules.
- Treat variants such as uh, um, er, hmm, hmmm, mm, mmm, and humm as candidates, with context-sensitive handling of oh.
- Preserve meaningful speech: “oh, that is the cause,” an intentional thoughtful response, an acronym, or quoted example must not be blindly erased.
- Preserve useful silence while the viewer reads the interface, waits for a visible operation, or follows a pointer action.
- Provide Natural and Tighter cleanup strengths; Natural is the default.
- Add short audio crossfades and boundary padding so cuts do not clip phonemes or click.
- Collapse removed time across the screen, webcam, narration, system sound, pointer, captions, and attached effects together.
- Present uncertain suggestions separately, with a short before/after playback.
- Keep an unchanged source and make the entire automatic pass one Undo operation.

### F. Timeline and media assembly

- Drag to select a time slice; also support numeric start/end, keyboard range selection, transcript selection, and clip handles.
- Trim, split, delete range, cut before/after playhead, ripple-close gaps, duplicate, reorder, and join clips.
- Import common videos, audio, images, and animated graphics supported by the bundled media stack.
- Offer two clear insert modes: “Insert and continue” adds time; “Show over my narration” replaces the picture for the selected span while keeping the current voice.
- Include original clip sound on request; normalize frame size and timebase without discarding the original.
- Include beginner presets from 0.25× to 4× with pitch-preserving voice processing, and custom positive speeds supported by the engine; this range is not a product cap. Offer a one-click “Speed up waiting” action and identify optical-flow or pitch-preservation constraints accurately.
- Add title/end cards and chapters; export a chapter list suitable for the selected publishing workflow.
- Make every recipe editable, copyable, reorderable, and undoable; provide undo/redo across the session and persistent autosave history.
- Allow every application shortcut to be rebound, with conflict detection for OS-reserved shortcuts.
- Save a portable project folder or bundle containing media, metadata, effects, transcripts, and asset credits. Include relinking for moved media.

### G. Audio, music, and sound effects

- Maintain independent narration, system sound, music, and SFX streams internally.
- Show simple controls first: Voice clarity, Music level, Fade in, Fade out, and Keep music below my voice.
- Automatically duck music during speech; recalculate the gain envelope when the timeline changes.
- Use gentle noise reduction, voice leveling, and peak limiting with an original/processed comparison.
- Add music to a selected span or whole video. Fit, trim, loop with a crossfade, and fade at boundaries.
- Add a short sound at the playhead or a meaningful event: finger snap, pop, whoosh, soft impact, confirmation, or rising cue.
- Normalize imported SFX and constrain transients so a short effect does not overwhelm narration.
- Let the user drag SFX timing and audition a few seconds around the event.
- Provide three compact music moods: Calm focus, Serious tension, and Confident progress.
- Build the included catalog from original or openly redistributable assets. Track title, creator, URL, license, version/hash, and required credit.
- Keep required attribution available as a copyable description and companion text file, without an application watermark.

### H. Graphics, annotations, and privacy

- Include text, image/logo, arrow, ring, shape, highlighter, underline, and step number.
- Add animated callouts, lower thirds, feature labels, result cards, before/after cards, chapter cards, and end cards.
- Provide a small set of consistent entrances: fade, rise, pop, slide, draw, and typewriter. Each must have a CPU implementation and GPU parity.
- Attach annotations either to the screen content or to the output frame, chosen by the recipe. A privacy mask normally follows the content; a subtitle normally follows the output frame.
- Support rectangle/oval blur, mosaic, and opaque masks. Verify that masks cover the full sensitive interval during crop, zoom, and transitions.
- Optional private-data suggestions are review aids, not guarantees that every secret was found.
- Expose Subtle / Normal / Strong for animation intensity; keep curves and keyframe details under advanced controls.

### I. Backgrounds, framing, and webcam

- All bundled wallpapers, gradients, colors, animated backgrounds, and custom images are included.
- Expose padding, corner radius, shadow, crop, background blur, and frame presets.
- Include 16:9, 9:16, 1:1, 4:5, 4:3, original, and custom output shapes.
- Support circular, square, rounded, and wide webcam layouts, free dragging, corner snapping, mirroring, and resizing.
- Provide “Shrink camera when zoomed” and automatic avoidance of the focused control.
- Retain webcam video separately so layout changes do not require recording again.
- Make camera background blur or removal an optional local processing feature, with a clean fallback when it is too expensive.

### J. Export and delivery

- MP4/H.264 as the default delivery format; source size, 720p, 1080p, 1440p, and explicit 4K presets, plus custom dimensions supported by the chosen codec/backend. 4K is an initial required qualification target, not an application-imposed resolution ceiling.
- Frame-rate presets of 24, 30, and 60 fps, including required 1080p60 and 4K60, plus supported custom rational rates. Distinguish source rate from requested output and interpolation; 60 fps is not an entitlement cap.
- WebM and MOV as additional format choices, with compatible codecs verified in each release build.
- GIF presets from 360p to 1080p, plus custom dimensions supported by the format/encoder, with length, frame-rate, size, and loop controls. Preset sizes do not cap GIF export; show realistic size estimates.
- Audio-only MP3 and WAV.
- Direct SRT and optional VTT export alongside the video. Export readable UTF-8 TXT transcripts separately, with optional timestamps and original/finished-edit scope; Markdown and timed JSON are additional advanced formats.
- Destination presets: LinkedIn feed, YouTube landscape, YouTube Shorts/Reels, square social, and lightweight chat.
- Show output dimensions, estimated size/time, selected acceleration, and any upscaling or frame-rate conversion in plain language.
- Use the same scene/timing description for preview and export. Render workers run outside the UI process.
- Support cancel, retry, queued jobs, completed-file playback, and open-in-folder. A failed export must leave the editable project intact.
- No watermark or license checks at any export setting.

### K. Localization and accessibility

- Separate translation catalogs from business logic and ship fallback English strings.
- Requested language coverage maps to English, German, Spanish, French, Italian, Japanese, Dutch, Brazilian Portuguese, Turkish, Swedish, Icelandic, Estonian, Lithuanian, and Slovak.
- “Switzerland” is a locale request rather than one language. Provide Swiss variants for supported German, French, and Italian catalogs; additional Swiss-language coverage requires a real translation/quality plan.
- Use readable text, high contrast, labeled controls, keyboard navigation, reduced-motion support, and non-color indicators.
- Never require a precise drag as the only way to select a range or position an effect.


## Sources and research notes

Primary sources were checked for this refinement on December 9, 2026, or retained from the supplied research with the same planning date. Product behaviors, performance budgets, proposed architecture, schedules, and acceptance criteria in this plan are recommendations, not features already implemented by these sources or by the interface concept.

- **S1 — Nexyra brand:** [Published site](https://nexyra-builds.github.io/nexyra-site/) and [published stylesheet](https://nexyra-builds.github.io/nexyra-site/assets/css/style.css). HTML/CSS were retrieved directly; the site was not accessible through the search tool’s page opener.
- **S2 — Current Final Cut Pro releases:** [Apple release notes](https://support.apple.com/en-us/102825).
- **S3 — Apple product scope and companion apps:** [Final Cut Pro](https://www.apple.com/final-cut-pro/).
- **S4 — Timeline behavior:** [Intro to the Magnetic Timeline](https://support.apple.com/guide/final-cut-pro/intro-to-the-magnetic-timeline-verb8fcfc133/12.4/mac/26.6).
- **S5 — Roles and stems:** [Intro to roles](https://support.apple.com/guide/final-cut-pro/intro-to-roles-verb71cbcbe/12.4/mac/26.6).
- **S6 — Audio enhancement:** [Enhance audio](https://support.apple.com/en-tm/guide/final-cut-pro/verc1fab873/mac).
- **S7 — Retiming:** [Change clip speed](https://support.apple.com/en-lamr/guide/final-cut-pro/ver40b00150/mac) and [Intro to retiming](https://support.apple.com/guide/final-cut-pro/intro-to-retiming-clips-ver15f86b6a/12.3/mac/15.6).
- **S8 — Segmentation/masks:** [Add a Magnetic Mask to an effect](https://support.apple.com/guide/final-cut-pro/add-a-magnetic-mask-to-a-video-effect-verb8cd56d13/12.4/mac/26.6).
- **S9 — Color management:** [Automatic color management and Color Conform](https://support.apple.com/guide/final-cut-pro/automatic-color-management-conform-ver808063493/mac).
- **S10 — Professional workflow inventory:** [Final Cut Pro Mac user guide](https://support.apple.com/guide/final-cut-pro/welcome/mac) and [multicam workflow](https://support.apple.com/en-tj/guide/final-cut-pro/ver10e087fd/mac).
- **S11 — Portable speech inference and timestamp limits:** [whisper.cpp](https://github.com/ggml-org/whisper.cpp).
- **S12 — LinkedIn video guidance:** [Video ad tips](https://business.linkedin.com/advertise/ads/sponsored-content/video-ads/tips). Ad guidance is not a measured organic-content guarantee.
- **S13 — YouTube retention:** [Measure key moments for audience retention](https://support.google.com/youtube/answer/9314415?hl=en).
- **S14 — Creator style research:** [YouTube: Next-gen creativity](https://blog.youtube/culture-and-trends/next-gen-creativity/).
- **S15 — Stock redistribution restriction example:** [Mixkit sound-effects license](https://mixkit.co/license/modal/sfxFree/).
- **S16 — Candidate snap reference:** [OwlStorm finger snap](https://freesound.org/people/OwlStorm/sounds/151214/).
- **S17 — Candidate serious music reference:** [Kevin MacLeod, The Complex](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1300025).
- **S18 — Candidate music reference:** [Kevin MacLeod, Cipher](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1100844).
- **S19 — Attribution license:** [Creative Commons Attribution 4.0](https://creativecommons.org/licenses/by/4.0/).
- **S20 — Native Rust UI:** [Iced repository](https://github.com/iced-rs/iced), including renderer and license descriptions.
- **S21 — Released Iced API and maturity statement:** [Iced crate documentation](https://docs.rs/iced/latest/iced/). Pin a released version rather than assuming development documentation is a stable API.
- **S22 — Software UI renderer:** [iced_tiny_skia](https://docs.rs/iced_tiny_skia/latest/iced_tiny_skia/).
- **S23 — Media engine capabilities:** [MLT features](https://www.mltframework.org/features/).
- **S24 — Alternative engine:** [GStreamer Editing Services](https://gstreamer.freedesktop.org/documentation/gst-editing-services/).
- **S25 — MLT current additions:** [MLT 7.42.0 release notes](https://www.mltframework.org/blog/v7.42.0_released/).
- **S26 — Ducking/mixing:** [MLT mix transition](https://www.mltframework.org/plugins/TransitionMix/).
- **S27 — Retiming boundaries:** [MLT timeremap](https://www.mltframework.org/plugins/LinkTimeremap/).
- **S28 — NVIDIA video acceleration:** [Video Codec SDK](https://developer.nvidia.com/video-codec-sdk).
- **S29 — Optional MLX:** [Installation and supported backends](https://ml-explore.github.io/mlx/build/html/install.html) and [MLX Whisper example](https://github.com/ml-explore/mlx-examples/blob/main/whisper/README.md).
- **S30 — Apple video interfaces:** [VideoToolbox documentation](https://developer.apple.com/documentation/videotoolbox.md).
- **S31 — Wayland capture/cursor modes:** [XDG Desktop Portal ScreenCast](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.ScreenCast.html).
- **S32 — Codec build licensing:** [FFmpeg license and legal considerations](https://ffmpeg.org/legal.html).
- **S33 — Engine licensing:** [MLT copyright policy](https://www.mltframework.org/docs/copyrightpolicy/).
- **S34 — Interchange limitations:** [OpenTimelineIO adapter feature matrix](https://opentimelineio.readthedocs.io/en/latest/tutorials/feature-matrix.html).
- **S35 — 3Blue1Brown animation software:** [Grant Sanderson's About/FAQ](https://www.3blue1brown.com/about/).
- **S36 — Grant's own Manim workflow:** [3b1b/videos README](https://github.com/3b1b/videos/blob/master/README.md); distinguishes the MIT engine from separately licensed video assets.
- **S37 — Manim variants:** [Community installation/compatibility FAQ](https://docs.manim.community/en/stable/faq/installation.html).
- **S38 — ManimGL CLI and runtime configuration:** [Official configuration guide](https://3b1b.github.io/manim/getting_started/configuration.html) and [configuration source](https://github.com/3b1b/manim/blob/master/manimlib/config.py). Probe the pinned installed runtime.
- **S39 — Community output formats:** [Manim output settings](https://docs.manim.community/en/stable/tutorials/output_and_config.html).
- **S40 — Model tools:** [OpenAI function calling](https://developers.openai.com/api/docs/guides/function-calling).
- **S41 — OpenAI connection:** [Developer quickstart](https://developers.openai.com/api/docs/quickstart) and [streaming responses](https://developers.openai.com/api/docs/guides/streaming-responses).
- **S42 — Ollama connections:** [OpenAI compatibility](https://docs.ollama.com/api/openai-compatibility) and [native chat API](https://docs.ollama.com/api/chat).
- **S43 — vLLM connections:** [OpenAI-compatible server](https://docs.vllm.ai/en/stable/serving/online_serving/openai_compatible_server/).
- **S44 — Local versus cloud inference:** [Ollama cloud documentation](https://docs.ollama.com/cloud); localhost does not by itself establish local model execution.
- **S45 — Optional API billing:** [ChatGPT and API billing distinction](https://help.openai.com/en/articles/9039756-managing-billing-for-chatgpt-and-the-api-platform).

### Supplied design references

The latest images **image(20261209-112751).webp** and **image(20261209-112827).webp** are the direct visual implementation reference. Preserve the editor's shell, panel proportions, rounded viewer, asset-card arrangement, compact tools, fine blue outlines, gradient pills, and colored timeline. Earlier supplied close-ups clarify cropped portions. The image-viewer/chat chrome, perspective skew, creator signature, stock imagery, and character artwork are presentation or project content. The recreated interface uses original sample content and a camera placeholder, with no live capture or uploaded user media. The companion **content-creator-pro-design-spec.md** defines the component contract and visual acceptance checks, and **content-creator-pro-automation-matrix.csv** keeps the full functionality backlog attached to that design.

