# Content Creator Pro by Nexyra — Manim and animation assistant

**Implementation handoff · 9 December 2026 · revision 1**

**Status:** researched design and proposed tool contracts. The current HTML editor does not run Manim, call a model provider, or render final video. This document does not claim a working Rust tool server or qualified installer. Its companion JSON file defines the interfaces to implement and validate.

## 1. Product decision

Content Creator Pro will support full Manim creation inside its existing editor. The user's selected [3b1b/manim](https://github.com/3b1b/manim), normally called **ManimGL**, is a first-class engine. **Manim Community** is a separate optional engine. Record the exact engine, version/commit and environment for every animation project; never silently substitute one for the other.

Grant Sanderson says almost all 3Blue1Brown animations use his custom Manim library. His video-source repository explicitly describes using `3b1b/manim`, rather than Community Edition. Those are verified facts about his workflow; the product behavior below is our proposed integration. [M1–M3]

The creative scope includes blank scenes, complete imported projects, editable Python, helper modules, custom animation classes, plugins, fonts, SVGs, images, charts, diagrams, mathematical notation and 3D scenes supported by the selected runtime. Templates are useful starting points. Users may create and save their own; the app must not force arbitrary source into a fixed template vocabulary.

Rust remains responsible for the application, UI, project model, timeline, tools, scheduling and recovery. Manim is an optional Python runtime supervised by Rust. Describe this honestly as a Rust application with an optional Python animation engine. A Manim worker is separate from the CPU/NVIDIA/Apple/MLX inference options and from native video encoding.

## 2. Beginner workflow with full creative access

The existing Graphics panel contains **Templates · Create · My graphics**. Keep the supplied navy/teal shell, compact asset grid, rounded viewer, inspector and timeline. Do not create a second visually unrelated application.

### Describe

Select an interval and choose **Create animation**. The prompt can be as simple as:

> Draw three stages called Upload, Analyze and Report. Connect them with arrows. Reveal each stage as I mention it. Use my project colors and a transparent background.

The assistant obtains the selected interval, output shape, engine/version, chosen assets and permitted transcript cues through tools. It writes actual editable Python, renders a draft and places the result in the existing viewer. A small status area distinguishes **Writing scene**, **Rendering preview**, **Checking output**, and **Ready**. Keep Stop available. Display existing usable media while an update runs.

Users can refine the same scene: “make the arrows pulse,” “slow the first reveal,” “move the title up,” “use this logo,” or “turn this into a circular process.” Each accepted change preserves a source revision and can be undone. Do not invent chart values, product claims or spoken content; request or use the user's supplied data.

### Adjust and use

The inspector displays exposed text, colors, data, timing and layout controls when available. The user can always position, resize, crop, fade and layer the resulting clip in the native viewer. **Add to timeline** uses the selected interval and an explicitly chosen operation: overlay, insert scene, or replace selection. The same insertion tool can execute automatically when the user's request already includes insertion.

The generated animation keeps its source, environment reference, assets and parameter bindings. Reopen it from the timeline to change the scene. Altering internal scene content requires a new render; moving or fading the already-rendered clip does not.

### Full source access

Expand **Code** for a complete Python editor with files, scene selector, diagnostics, revision history and render controls. Allow importing custom projects and managing their dependencies without forcing a beginner to use a terminal. Parameter controls are optional. Full source remains accessible even when the model cannot explain or expose every object.

Arbitrary Python code does not automatically supply independent native draggable objects. Authors can expose bindings and handles to make selected objects directly adjustable. These bindings must identify the source revision they target; do not silently overwrite manual code edits or pretend unsupported round-trip editing is available.

## 3. Model connections

| Connection | Intended use | Adapter contract |
|---|---|---|
| OpenAI API | Use the user's own API key for scene generation and iterative refinement | Responses API/tool calls where supported; streaming; explicit context attachments |
| Ollama | Run an installed compatible model, such as a chosen Qwen model, or connect to a user-selected Ollama server | Native chat/model discovery or tested OpenAI-compatible endpoints; preserve conversation history locally |
| vLLM | Connect to a self-hosted model server | Configurable URL, model and credential; qualify endpoint, chat template and tool parser capabilities |
| No model connection | Create and render Manim manually or from templates | Full source, parameters and rendering remain usable |

OpenAI documents a tool-calling loop in which the application executes requested functions and supplies their results. Ollama and vLLM document OpenAI-compatible endpoints, but compatibility is not a guarantee that every parameter, model, tool parser or multimodal input works identically. Test the selected server/model combination and adapt supported fields. Ollama's current Responses implementation is stateless; the editor must retain its own conversation state. [M6–M9]

Settings contain provider, base URL, model, credential when needed, execution location and **Test connection**. Capabilities include streaming, structured arguments, tool calls, vision, supported context size and usage reporting where available. A code-capable Qwen model is a selectable model, not a hard-coded dependency. Do not claim that any arbitrary model will reliably write correct Manim scenes. If native tool calling is unavailable, a validated structured-action adapter may be qualified; otherwise retain code-generation/manual-preview mode and explain the unavailable automation accurately.

Show **On this computer**, **Your server**, or **Cloud** based on actual model execution, not merely the hostname. Ollama can access cloud models through its local service. Local-only mode uses local/self-hosted models and never silently falls back to a cloud provider. [M10]

The OpenAI option uses an **OpenAI API key**. API billing is separate from ChatGPT subscription billing. The app remains free and adds no usage credits, paid unlocks or artificial generation quotas. Provider charges, context windows, rate limits, model availability and machine resources remain real external constraints. [M11]

Store credentials through OS credential services. References to connections may live in project metadata, but keys must not enter saved scenes, project exports, model prompts, process arguments, render workers or logs. Send only the prompt, scene source and chosen context to the configured provider. Full recordings, transcripts, screenshots and local files are not automatic attachments. Render previews can also contain user content, so image inspection follows the same connection/context selection.

## 4. Model-callable Manim tools

The companion **content-creator-pro-manim-tools.json** is the machine-readable, provider-neutral contract. Tool names belong to Content Creator Pro; these are not APIs already supplied by the upstream Manim project.

The model needs capabilities in the following groups:

| Tools | Why they exist |
|---|---|
| `manim_get_runtime`, `manim_search_reference` | Discover the installed engine, version/commit, dependencies and renderer; retrieve matching signatures, docstrings, examples and source |
| `manim_read_selection` | Obtain the user-selected interval, project shape, frame rate and authorized asset/context references |
| `manim_create_project`, `manim_inspect_project`, `manim_read_files` | Create and inspect full source projects and their chosen asset bindings |
| `manim_apply_files`, `manim_restore_revision` | Apply revision-checked source changes or restore a previous version without losing history |
| `manim_list_scenes`, `manim_discover_scenes`, `manim_validate_scene` | Distinguish static listing/syntax checks from isolated dynamic discovery and runtime validation |
| `manim_render`, `manim_job_status`, `manim_cancel_job` | Start draft/final jobs, query progress/logs/verified output facts and cancel without blocking the editor |
| `manim_preview_frames` | Extract actual frames from a verified render for human or vision-capable model review |
| `manim_propose_dependencies`, `manim_expose_controls` | Manage dependency proposals and optional parameter bindings without restricting arbitrary source to templates |
| `manim_insert_timeline`, `manim_update_timeline` | Insert or update the verified result at the intended scope as one undoable edit |

The contract has 19 tools. Static discovery may miss dynamically created scenes, so isolated runtime discovery must register those scenes and retain the information needed to construct them again. Syntax validation can run before a scene ID exists. Importing modules, discovering dynamic factories or constructing scenes is executable Python work, not a read-only inspection.

Expose these through provider-specific function definitions. An optional local **MCP server** can wrap the same Rust dispatcher so other compatible clients can use it. MCP is an interface, not a replacement for the renderer, project store or validation. An API model need not connect to the user's computer directly: the desktop app relays tool requests and executes them locally.

Send only the relevant tool descriptions and input schemas to a model. Normalize them for the selected provider's supported schema subset and retain complete output validation on the host. Do not inject the full implementation manifest, all source files or the entire API reference into every prompt. Fetch source/reference excerpts as needed, with revision and provenance information.

Tools receive host-issued project/runtime/asset/job identifiers and revision tokens. File mutations are atomic within the animation project. Paths are project-relative and validated; original screen recordings and unrelated projects are outside a scene worker's scope. Timeline changes require the current sequence revision and preserve other edits. Tool results distinguish requested, running, cancelled, failed, verified and inserted states. Never report a completed render simply because a subprocess started.

## 5. Generation, render and repair loop

1. Resolve the intended operation and selected interval. Fetch runtime facts and version-matched reference; do not assume ManimCE imports or flags apply to ManimGL.
2. Create or revise the animation source in a new project revision. Preserve the previous usable source and render.
3. Run syntax checks. Perform import/scene-discovery checks only in the execution worker because importing Python can execute code.
4. Render a draft with a qualified low-cost preview profile. Return a job identifier immediately; the editor remains responsive.
5. Inspect the output and diagnostics. Verify dimensions, timing, frame count and intended alpha. Sample multiple frames when motion matters; a single last-frame image cannot establish animation correctness.
6. Feed errors back to the model for a source patch. A vision-capable selected model can inspect permitted frames; text-only models use diagnostics and human feedback. Visual review remains useful even after code executes successfully.
7. Re-render the corrected scene and, when requested, render final quality. Verify the final media before insertion or replacement. Attach source and provenance to the resulting clip.

The loop supports user-controlled time, resource and API-spend budgets and a Stop control. It must not retry indefinitely or silently consume a paid API. These execution controls do not create lifetime feature quotas, render credits or scene-count restrictions. Do not silently switch providers or loosen execution boundaries to force a failed scene to run.

The assistant can also invoke ordinary editor actions for native headline graphics, fades, cursor pulse, focus and sound. It should use those immediate native effects for the corresponding edits. Manim remains available for custom scenes and more elaborate explanatory animation.

## 6. Runtime, dependency and execution design

Each animation project references a pinned engine/runtime plus its source/assets and dependency manifest. Include relevant font and TeX availability. Default text and simple diagrams should avoid making a full TeX installation mandatory; mathematical scenes may declare that requirement. Support user-selected plugins and dependencies through a recoverable environment manager, with a change summary and compatible source/license information.

Offer a managed optional runtime pack from the app, showing download size and installation progress, plus offline import and an advanced existing-runtime option. A beginner should not need to install Python, run pip or configure a terminal manually. Qualify the pack and dependency manager separately for each OS/architecture, preserve upstream notices, and make the build recipe available. Updating a runtime creates a new pin; existing scenes keep their working environment until explicitly migrated.

ManimGL uses `manimlib`; Community Edition uses `manim`. Their APIs, command-line options and rendering behaviors differ. Build separate engine adapters. Version-matched docs and source search prevent the model from relying solely on potentially stale training examples. Current upstream source is a research reference, not a release pin. [M2–M5]

Run scene Python in a separate worker process with an OS-enforced execution boundary appropriate to each supported platform. A virtual environment isolates dependencies; it does not isolate filesystem access, network or subprocesses. AST checks and JSON schemas also do not establish that boundary. Workers receive only the project inputs they need and no model-provider credentials. Network and extra filesystem access are deliberate project/runtime capabilities, not actions silently granted by generated code. Importing a project should not execute its setup files automatically.

These boundaries protect the user's machine and original media without reducing Python authoring to a preset whitelist. Advanced users can configure project dependencies and explicit capabilities. Qualification must show that the isolation and cleanup actually work on Linux, macOS and Windows; do not label a process secure merely because it runs in a separate directory.

Use subprocess argument arrays and a job-specific working directory/configuration. Avoid shell interpolation and inherited arbitrary project configuration. Explicitly choose the scene so no interactive command-line chooser blocks a render. Controlled cancellation terminates the job and descendants, leaves logs/recovery state and keeps the last usable render.

## 7. ManimGL-specific adapter requirements

Official command-line documentation and source provide useful automation controls, including writing output, transparent output, resolution, frame rate, selected scene and output destination. These were researched, not executed in this handoff. Probe the installed pinned runtime before using them. [M4]

- **Writing output:** ManimGL's `-w` selects file output and disables its interactive window. A windowless render still needs a working backend; it does not establish CPU-only compatibility.
- **Transparency:** current configuration maps `-t` to a zero-opacity background and a MOV/ProRes encoding path. Validate actual alpha and codec behavior; a MOV extension alone proves nothing about transparency.
- **Still frames:** `-s` saves a last-frame still. Do not describe it as a frame-sequence option. Preview sampling can decode the rendered movie; a specialized frame export adapter needs separate implementation.
- **Frame rate:** the researched CLI parses `--fps` as an integer. Preserve rational sequence timing in the app, report the actual render rate, and use an explicit qualified conform strategy when the engine cannot render a requested rate directly. Do not silently claim native fractional-rate output.
- **Animation selection:** `-n` refers to animation indices, not a timestamp range. Time-range rendering requires an adapter strategy instead of passing seconds into that option.
- **Backend:** identify the actual runtime backend. The ManimGL name does not establish that every supported revision uses the same graphics implementation.

For Community Edition, its own output documentation includes transparent output and image sequences. Keep that format negotiation inside its adapter rather than assuming equivalent ManimGL flags. [M5]

## 8. Media, cache and timeline contract

Use a generated-clip record containing animation-project ID, engine/runtime ID, source revision/hash, parameter values, asset/font hashes, dependency lock, requested output and verified artifacts. Preserve deterministic seeds where the scene uses randomness. Cache keys include all of these plus renderer, dimensions, frame rate, color/alpha settings and draft/final profile. A matching key establishes job identity; do not promise bit-identical results across arbitrary drivers and environments.

The project clock stores rational time and integer frame indices where applicable. Verify actual output timestamps/duration rather than trusting the requested duration alone. A scene may produce a different length. **Fit selection** can adjust authored timing and rerender, or use an explicitly selected retiming/hold/trim operation. It must not silently cut away the ending or desynchronize narration.

Provide transparent overlay and full-frame scene output. Qualify an alpha-preserving codec or image format and its decode/composition path. Track straight versus premultiplied alpha and color interpretation to avoid dark edges. Native screen zoom, frame anchoring and final composition remain controlled by the editor. Voice, music and sound cues stay separate on the main timeline unless the user deliberately imports scene-generated audio.

Source events and transcript cues map through the existing edit timing map. Cutting or speeding the recording remaps linked cues. Regeneration uses the new mapping and preserves manual locks. A user choosing a fixed-time graphic gets that behavior explicitly.

Jobs carry project/sequence revision identifiers. A stale completion never overwrites newer code or timeline placement. Keep the previous good render until its replacement passes verification; atomically update its reference. Cache eviction removes regenerable artifacts, not the only copy of source or user assets. Archive/export can include the scene source and environment manifest.

## 9. CPU, NVIDIA and Apple modes

Treat four workloads independently: model inference, Manim rendering, native composition, and video encoding. A graphics card detected for encoding does not automatically accelerate scene generation or inference. MLX is an optional inference path; it is not a general Manim renderer switch.

The native app and built-in released effects retain their CPU baseline. Qualify a CPU-capable Manim Community path for supported scenes; do not promise every arbitrary imported ManimGL scene runs without a graphics backend. Keep the user's exact engine available and report a real unmet runtime requirement rather than silently changing its semantics.

The desktop client can connect to Ollama/vLLM from any supported app OS. Managing those model servers locally is a separate platform qualification problem; endpoint support does not prove that every server/backend can be bundled on every OS. Select a model that fits the actual RAM/VRAM and show measured loading/rendering behavior. Local model availability and licenses must be checked for the exact model distributed or selected.

## 10. Acceptance gates and implementation order

### Vertical slice

First implement a pinned ManimGL runtime, source project storage and the Rust broker. Complete one path: blank scene → source edit → draft render → diagnostic/frame inspection → final render → overlay insertion → save/reopen. Then connect OpenAI, Ollama and vLLM adapters to that same path. Add broad template libraries and deeper visual bindings after the round trip works; templates must not become the only supported authoring path.

### Required proofs

- A compatible model can request the defined tools, receive results and revise a failing scene without modifying unrelated files or edits.
- A user can import a custom multi-file scene, edit complete source, declare its dependencies, render it and reopen it from a timeline clip.
- Engine/runtime switching is explicit; incompatible code produces useful diagnostics rather than a false automatic-conversion claim.
- Cancelled, crashed and superseded jobs preserve the previous good source/render. Provider outages do not destroy local work.
- A transparent overlay remains clean over both light and dark backgrounds; output dimensions, timestamps and alpha match verified settings.
- Text-only and vision-capable model paths report their actual review abilities. Optional image upload follows the selected connection's context scope.
- Local-only mode performs generation and rendering without cloud fallback after required dependencies are available.
- Provider keys never appear in exported projects, logs, worker environments or source.
- The chosen time interval is the only affected region unless the user requests a broader operation; insertion is undoable.
- No feature quota is inferred from a starter template count, retry suggestion, preview profile or benchmark fixture.

## Sources

Checked on 9 December 2026. Product contracts above are design decisions; references establish upstream behavior and compatibility.

- **M1:** [3Blue1Brown About / animation FAQ](https://www.3blue1brown.com/about/).
- **M2:** [3Blue1Brown video-source workflow and license distinction](https://github.com/3b1b/videos/blob/master/README.md). The engine's MIT license does not turn the channel's separate video/source assets into unrestricted stock content. Ship original graphics and appropriately licensed user/template assets.
- **M3:** [Manim Community installation/compatibility FAQ](https://docs.manim.community/en/stable/faq/installation.html).
- **M4:** [ManimGL configuration guide](https://3b1b.github.io/manim/getting_started/configuration.html), [argument/config source](https://github.com/3b1b/manim/blob/master/manimlib/config.py), [scene extraction](https://github.com/3b1b/manim/blob/master/manimlib/extract_scene.py), [camera implementation](https://github.com/3b1b/manim/blob/master/manimlib/camera/camera.py).
- **M5:** [Manim Community output settings](https://docs.manim.community/en/stable/tutorials/output_and_config.html), [renderer choices](https://docs.manim.community/en/stable/reference/manim.constants.RendererType.html).
- **M6:** [OpenAI function calling](https://developers.openai.com/api/docs/guides/function-calling).
- **M7:** [OpenAI developer quickstart](https://developers.openai.com/api/docs/quickstart), [streaming responses](https://developers.openai.com/api/docs/guides/streaming-responses).
- **M8:** [Ollama OpenAI compatibility](https://docs.ollama.com/api/openai-compatibility), [chat API](https://docs.ollama.com/api/chat), [streaming](https://docs.ollama.com/api/streaming).
- **M9:** [vLLM OpenAI-compatible server](https://docs.vllm.ai/en/stable/serving/online_serving/openai_compatible_server/).
- **M10:** [Ollama cloud and local-only operation](https://docs.ollama.com/cloud).
- **M11:** [OpenAI ChatGPT/API billing distinction](https://help.openai.com/en/articles/9039756-managing-billing-for-chatgpt-and-the-api-platform).
