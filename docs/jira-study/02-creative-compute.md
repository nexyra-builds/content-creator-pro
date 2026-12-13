# Study notes: graphics, speech, automation, compute and animation

Study date: 2026-12-12. Coverage: **all 87 ticket files CC-95 through CC-181, read in full (3,927 lines)**. Also reviewed all 19 records in [manim-tools.json](../../JIRA/trace/manim-tools.json), all 21 records in [professional-comparison.json](../../JIRA/trace/professional-comparison.json), relevant records in [capabilities.json](../../JIRA/trace/capabilities.json) and [workflows.json](../../JIRA/trace/workflows.json), and the shared protocol plus every tool's required fields in [manim-schema.json](../../JIRA/trace/manim-schema.json). The schema index has 4,620 terminal JSON-pointer records; it is a trace of the design contract, not a running tool implementation.

These are conclusions drawn from the supplied specifications. No application task was implemented or accepted, and no runtime performance was measured. On the study date, the workspace progress register marks CC-119, CC-131–135, CC-139 and CC-142–144 partial; the other 77 tickets in this range have no implementation status recorded. Those classifications were read from the register rather than established by a new code audit.

## How the work areas connect

| Tickets studied | Responsibility | Prerequisite or downstream connection that matters |
| --- | --- | --- |
| CC-95–100 | Direct placement, attachment spaces, motion phases, editable groups and chapters | Shared scene evaluation, selected occurrences and reversible timeline edits come first. Chapters and groups must survive time-map changes. |
| CC-101–105 | Backgrounds, independent layouts, live/imported PiP and collision avoidance | Layout is authored project state. Camera/audio identity and caption/focus placement must remain independent. |
| CC-106–114 | Local models, source-word alignment, transcript edits and subtitle delivery | Verified offline models → source words → correction/occurrence maps → caption and text outputs. Format support needs independent qualification. |
| CC-115–117 | Acoustic hesitation detection, conservative classification and reviewed cleanup | Recognition output is insufficient for acoustic fillers; protected examples and synchronized transactions are separate obligations. |
| CC-118–123 | Voice DSP, waveform editing, beat/shot proposals, ducking, stems and licensed assets | Shared sample evaluation and timing compensation underpin both preview and export. Asset provenance must survive use and delivery. |
| CC-124–130 | Stable recipe identity, reviewed commits and beginner automations | The transaction layer precedes orchestration. Repeated actions update their managed objects without overwriting manual work. |
| CC-131–145 | CPU completeness, measured stage routing, resource protection and optional devices | Per-profile probes, stage independence, real host evidence and typed recovery; no optional device may redefine output intent. |
| CC-146–156 | Versioned animation source, runtime packs, OS isolation, separate engines and verification | Preserve authored source/pins; execute only through qualified isolation; verify derivatives before timeline use. |
| CC-157–161 | Optional provider connections and MCP boundary | Existing host authorization controls context and operations. Provider capability discovery does not create authority or runtime support. |
| CC-162–180 | Nineteen exact Manim contracts | Read, mutate, execute, verify, preview and insert are distinct operations with different side effects and acceptance conditions. |
| CC-181 | Manual/provider generation, repair and insertion workflow | Requires the authoring path and the contracts to work together, including cancellation, reopening and ordinary manual editing. |

## Graphics are editable structure, not flattened appearances

[CC-95](../../JIRA/tickets/CC-95.md) requires one committed drag over the visible interval, Escape cancellation, proportional corner resizing and delivery without editor guides. A seek must not silently add keyframes. [CC-96](../../JIRA/tickets/CC-96.md) separates a composition-space rest pose from recording attachment, viewer magnification and object tracking. Switching attachment must preserve the visible pose; tracking a moving object is a different feature from following a recording's coordinate transform.

[CC-97](../../JIRA/tickets/CC-97.md) expresses Enter, During and Exit relative to that rest pose. Removing motion should preserve placement, and UI reduced-motion preferences must not remove authored export animation. [CC-98](../../JIRA/tickets/CC-98.md) permits proportional fitting only for unlocked phases, with displayed adjusted values. An impossible fit of locked phases is a conflict to explain, not a value to silently clamp.

[CC-99](../../JIRA/tickets/CC-99.md) and [CC-100](../../JIRA/tickets/CC-100.md) require editable child text/shapes/media and source-linked or fixed chapter positions. A rendered headline image alone cannot satisfy the group requirement. Long text, Unicode, reflow and missing anchors are concrete acceptance cases.

For [CC-101–105](../../JIRA/tickets/CC-101.md), background source identity, source aspect, output layout and viewer/proxy quality remain separate. A portrait crop must not overwrite landscape composition. The editable live PiP stack uses clean screen and camera sources and excludes the already-flattened take to prevent duplicate faces. Camera placement does not choose narration. Imported insets retain independent clocks and opt-in sound. Collision avoidance must respect manual pins and show unresolved conflicts instead of concealing a demonstrated control.

## Speech requires immutable source words and explicit uncertainty

[CC-106](../../JIRA/tickets/CC-106.md) treats model installation as verified, recoverable state: signed manifest, license, hashes, compatibility, offline import and retention of the previous working model. [CC-107](../../JIRA/tickets/CC-107.md) selects the actual narration stream, analyzes a mono 16 kHz copy with offsets back to original samples, and preserves an existing transcript until a complete verified replacement exists. UI locale, spoken language and subtitle-track language are independent.

[CC-108–111](../../JIRA/tickets/CC-108.md) require immutable source-word IDs plus correction layers and occurrence-aware mapping into the current edit. A repeated sentence in two timeline instances is not one editable object. Cutting one occurrence must not delete another. Empty legacy word arrays must remain explicitly unresolved when a cue is partly cut; inventing word timing or retaining the whole stale sentence would violate the intended behavior. Original transcript scope preserves source order, while Finished edit reconstructs retained spoken occurrences after inserts, cuts, repeats and retimes. TXT export is independent of a video encoder.

[CC-112–114](../../JIRA/tickets/CC-112.md) distinguish visual caption styles, aligned karaoke, selectable language tracks, sidecars and professional embedding formats. Manual caption entry is not transcription; a successful SRT write does not qualify iTT or CEA-608. Each declared format/container combination needs actual encoding rules, independent validation and honest loss reporting.

[CC-115–117](../../JIRA/tickets/CC-115.md) form three separate steps: detect acoustic events, qualify their meaning, then preview/commit synchronized cuts. An ASR transcript can omit the very hesitation being sought. A quiet interval may contain necessary loading or reading time. CC-116 requires **zero deletions in its protected regression set before automatic acceptance is enabled**, while uncertain or unqualified languages remain review-only. The cut stage must protect phoneme boundaries, compensate transitions, update all attached streams and reject obsolete revision results. This requirement is stronger than reducing average transcription error.

## Audio correctness includes routing and reconstruction

[CC-118](../../JIRA/tickets/CC-118.md) requires reversible per-source processing and measured algorithm delay; comparing an amplified output against a quieter bypass is not a valid intelligibility comparison. [CC-119](../../JIRA/tickets/CC-119.md) preserves precise sample positions, gain above unity, fade envelopes and the same evaluation in preview/export.

[CC-120](../../JIRA/tickets/CC-120.md) produces advisory rhythm/shot markers and reviewed edits, not automatic speech-cutting. [CC-121](../../JIRA/tickets/CC-121.md) keys ducking from chosen narration; a sound-effect snap or system audio must not trigger the default envelope. Reanalysis preserves manual envelope changes.

[CC-122](../../JIRA/tickets/CC-122.md) requires explicit bus/channel routing, prevention of loops and duplicate sends, aligned pre-master stems and a published recombination policy. Nonlinear master limiting and ducking mean naive summation of arbitrarily processed stems does not establish equivalent output. [CC-123](../../JIRA/tickets/CC-123.md) separately requires raw-asset redistribution rights, verified provenance and exportable attribution. Permission to use a sound in a finished video does not establish permission to bundle that source sound.

## Automation identity must survive parameter and revision changes

[CC-124](../../JIRA/tickets/CC-124.md) gives a recipe a stable identity from recipe kind, target occurrence, source anchors and layout variant. Input revision, model version and parameter digest are stored separately. If the identity includes a mutable strength slider or revision number, reruns will create duplicates rather than update the same managed result.

[CC-125](../../JIRA/tickets/CC-125.md) then compares managed objects, preserves pins/rejections/muted cues, validates the proposed edit and commits one undo group. A no-op must not add history. An empty selection never authorizes a whole-project mutation. Cancellation and a stale result from another project preserve the previous draft.

[CC-126](../../JIRA/tickets/CC-126.md) depends on the completed time map before caption reflow and focus placement. [CC-127](../../JIRA/tickets/CC-127.md) coordinates impact children around one source event without reviving a muted snap. [CC-128](../../JIRA/tickets/CC-128.md) restricts added music to the explicit interval. [CC-129](../../JIRA/tickets/CC-129.md) protects the speaker's qualifications when proposing a short and retains the original layout. [CC-130](../../JIRA/tickets/CC-130.md) stages independent destination outputs against the approved revision; one unwritable destination must not corrupt the others. None of these actions implicitly publishes online.

## CPU completeness and acceleration are separate acceptance claims

[CC-131](../../JIRA/tickets/CC-131.md) requires all released effects, dimensions and rates on the supported CPU path, even when processing is slower. It does not promise real-time CPU 4K60 processing. [CC-132](../../JIRA/tickets/CC-132.md) binds capability evidence to stage, host, driver, device, worker digest, codec/profile, pixel format, dimensions and rational rate. A tiny successful probe is not a 4K qualification.

[CC-133](../../JIRA/tickets/CC-133.md) makes routing per-stage: failed NVDEC does not disable otherwise valid NVENC; MLX is never a codec. Auto requires a matching successful probe, memory headroom and a real advantage after initialization/copies. [CC-134](../../JIRA/tickets/CC-134.md) preserves capture/playback headroom and queued work rather than lowering output settings. [CC-135](../../JIRA/tickets/CC-135.md) permits one eligible CPU retry with identical input/settings and fresh staging; cancellation, corrupt input and disk exhaustion are not device failures to retry blindly.

[CC-136–141](../../JIRA/tickets/CC-136.md) keep decode, encode, composition and inference independently qualified on each required platform. A VideoToolbox API success may be software-assisted and cannot be reported as a hardware pass. Metal speech and VideoToolbox media must work independently of MLX. Hardware manifests, real driver/device evidence, raw timings including transfers, fallback observations and reproducible commands are required to close these tickets.

[CC-142](../../JIRA/tickets/CC-142.md) defines the CPU shot-score reference: consistent 160×90 full-range luma, batches of 32 new frames with predecessor overlap, float subtraction and scores at the newer PTS. Flash/scroll suppression and equal-luma misses remain part of quality, not merely throughput. [CC-143–145](../../JIRA/tickets/CC-143.md) keep optional arm64 MLX ownership and failures outside base-app startup. MLX score comparison starts at tolerance 0.00001, forces lazy evaluation before timing/readback, and sends borderline decisions through CPU. Speech fallback needs a compatible installed local model; it cannot silently download or switch to cloud.

## Animation source, runtime and derivative are distinct durable identities

[CC-146–148](../../JIRA/tickets/CC-146.md) retain arbitrary editable source, exact engine/adapter/dependency pins, fonts, assets, seed and controls. Only derived artifacts are evictable. Upgrading a runtime creates a new pin without mutating a running job or making old projects unreplayable. Manual authoring must work without providers, keys or a preset template.

[CC-149–151](../../JIRA/tickets/CC-149.md) require actual OS-enforced isolation before arbitrary Python execution. Read-only mounts, private outputs, scrubbed secrets, declared budgets and descendant cancellation are behavior requirements, not labels. A plain subprocess, AST parser or valid JSON input is insufficient. When isolation is unavailable, source inspection/syntax checking can remain available but execution returns `ISOLATION_UNAVAILABLE`.

[CC-152–153](../../JIRA/tickets/CC-152.md) describe two independently pinned adapters: first-class ManimGL and separate Manim Community. Their namespaces, CLI flags, renderers and capabilities are not interchangeable. Integer native FPS and rational delivery FPS must be reported separately; conforming is an explicit policy. A last-frame still cannot satisfy a frame-sequence request.

[CC-154–156](../../JIRA/tickets/CC-154.md) combine host-authorized dispatch, independent output verification and deliberate timeline fitting. Full schema validation is necessary but does not prove source containment, authority, hash provenance or semantic timing. A zero process exit is not a verification receipt. At 60 fps, a three-second example must decode to exactly 180 frames; frame indices are 0–179. Draft receipts and final delivery receipts remain distinct. Fitting offers rerender/retime/hold/trim explicitly, with optional scene sound and retention of the last good output.

## Provider authority and the 19 Manim contracts

[CC-157–161](../../JIRA/tickets/CC-157.md) keep credentials in OS stores, history local and context sharing explicit within existing task authorization. A localhost endpoint can proxy to the cloud; endpoint spelling alone does not establish local execution. The host negotiates tools and vision. A text-only model receiving frame IDs or captions has not seen the images. An optional MCP wrapper must reuse the same broker and remain off by default, not create another privileged execution route.

The exact per-tool schemas are located through [manim-tools.json](../../JIRA/trace/manim-tools.json) and zero-based pointers in [manim-schema.json](../../JIRA/trace/manim-schema.json):

| Tickets / schema indexes | Contract family | Important boundary |
| --- | --- | --- |
| CC-162–166 / 0–4 | Runtime/reference/selection/project/file reads | Local pinned references, immutable revision/file IDs and authorized scope; no installations, imports or whole-library scans. |
| CC-167–168 / 5–6 | Project creation and atomic file changes | Idempotency, expected revisions and file hashes; stage all mutations and publish one revision; saving code never executes it. |
| CC-169 / 7 | Static scene discovery | May be incomplete; no imports or factory execution. |
| CC-170 / 8 | Dynamic discovery | An isolated asynchronous execution job; persist file/revision/factory/parameter/scene-key replay identity. Changed resolution requires rediscovery. |
| CC-171 / 9 | Syntax/runtime validation | Syntax can inspect all files without a scene ID; runtime requires a registered scene and execution budget. Neither proves final visual correctness. |
| CC-172–174 / 10–12 | Render, status and cancel | Immutable requested contract, independent verification, typed terminal state and process-tree cleanup; cancellation races must not publish partial output. |
| CC-175 / 13 | Verified frame previews | Extract actual frames from verified media; check indices and negotiated vision; extraction never reruns Python. |
| CC-176–177 / 14–15 | Dependency proposals and optional controls | Proposing dependencies is not installing them; values remain data, not interpolated Python; unknown widgets retain editable JSON. |
| CC-178–179 / 16–17 | Timeline insertion/update | Verified receipt, source/runtime digests, host scope, current timeline/clip revisions, idempotency and one undo transaction. Preserve placement and prior output. |
| CC-180 / 18 | Restore source revision | Create a new source revision while retaining history; no implicit execution or timeline replacement. |

[CC-181](../../JIRA/tickets/CC-181.md) proves the combined loop: manual creation and each qualified provider, real frame review, diagnostic repair, source refinement, cancellation of replacement, insertion once and successful reopening with unaffected narration. Passing 19 schema tests alone does not close this workflow.

## Before implementing a task in this range

Read its complete Markdown ticket, prerequisites and linked shared-capability/production gate. Locate the selected workspace's actual function through `planning/entrypoints.tsv`, read current `progress.tsv` and inspect real callers. Trace the source requirement through `JIRA/trace/ticket-to-source.csv` and the original source locator before resolving ambiguous scope. For a Manim task, read the exact input **and output** schema plus shared protocol and the runtime's pinned local references; a summary is insufficient for implementation.

Name which identities are immutable, which user decisions survive reruns, which operations can execute code/network access, and what invalidates a pending result. Design the positive and specified failure scenario together. Distinguish an implementation helper, a connected feature, a declared supported profile, an observed hardware run, a production workflow gate and human acceptance. The professional-comparison records define scoped obligations; they do not certify complete parity with any external product.
