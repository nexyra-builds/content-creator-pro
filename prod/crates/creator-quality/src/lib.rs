//! CC-01, CC-02, CC-03, CC-05, CC-25, CC-46, CC-60, CC-80, CC-181, CC-192, CC-209, CC-210, CC-212, CC-215, CC-219, CC-222, CC-223, CC-225, CC-228, CC-229, CC-230, CC-231, CC-232, CC-233, CC-235, CC-236, CC-237, CC-238, CC-239, CC-240, CC-241, CC-242, CC-243, CC-244, CC-245, CC-246, CC-247, CC-248, CC-249, CC-250, CC-251, CC-252, CC-253, CC-254, CC-255, CC-256, CC-257, CC-258, CC-259, CC-260, CC-261, CC-262, CC-263, CC-264, CC-265, CC-266, CC-267, CC-268, CC-269, CC-270, CC-271, CC-272, CC-273, CC-274, CC-275, CC-276, CC-277, CC-278, CC-279
//! Typed quality operations. Each module owns a single Jira contract.
#![forbid(unsafe_code)]
/// CC-01 · Freeze and reproduce the 0.1.0 development baseline
pub mod cc_001;
/// CC-02 · Bind release decisions to the requirements register
pub mod cc_002;
/// CC-03 · Keep the engineering acceptance guide usable and auditable
pub mod cc_003;
/// CC-05 · Reproduce the HD and UHD timing fixtures
pub mod cc_005;
/// CC-25 · Install the first native shell on all targets
pub mod cc_025;
/// CC-46 · Measure long-project behavior and offline cache recovery
pub mod cc_046;
/// CC-60 · Create deterministic upright visual regression checks
pub mod cc_060;
/// CC-80 · Run real-device capture, drift and recovery acceptance
pub mod cc_080;
/// CC-181 · Close the draft, repair and verified insertion loop
pub mod cc_181;
/// CC-192 · Validate the editable narrated-demo recipe with first-time creators
pub mod cc_192;
/// CC-209 · Verify professional coverage and beginner completion with real users
pub mod cc_209;
/// CC-210 · Qualify desktop live-angle capture and timed drawing
pub mod cc_210;
/// CC-212 · Generate, repair and replace an editable animation
pub mod cc_212;
/// CC-215 · Automate the nine-second edit acceptance scenario
pub mod cc_215;
/// CC-219 · Reconcile edited transcripts and subtitles after retiming
pub mod cc_219;
/// CC-222 · Polish, review, undo and export a narrated take
pub mod cc_222;
/// CC-223 · Combine a moving headline and snap on a selected slice
pub mod cc_223;
/// CC-225 · Recover a long 4K project and finish a multi-output batch
pub mod cc_225;
/// CC-228 · Run the installed offline creator acceptance suite
pub mod cc_228;
/// CC-229 · Install, record, edit and finish a window demo
pub mod cc_229;
/// CC-230 · Certify DEB, RPM and AppImage on real Linux desktops
pub mod cc_230;
/// CC-231 · Certify EXE and MSI on clean Windows x64
pub mod cc_231;
/// CC-232 · Certify DMG and PKG on M1 and newer Macs
pub mod cc_232;
/// CC-233 · Certify Intel DMG and PKG without MLX
pub mod cc_233;
/// CC-235 · Verify PROD-01 — Native Rust interface, gel/water motion and measured responsiveness
pub mod cc_235;
/// CC-236 · Verify PROD-02 — Common preview/export rendering and audio behavior
pub mod cc_236;
/// CC-237 · Verify PROD-03 — Proxies, virtualized timelines, bounded caches and incremental media analysis
pub mod cc_237;
/// CC-238 · Verify PROD-04 — Disk-backed history, durable jobs, relinking and portable projects
pub mod cc_238;
/// CC-239 · Verify PROD-05 — Complete keyboard editing, accessibility, localization and workspace control
pub mod cc_239;
/// CC-240 · Verify PROD-06 — Windows/macOS/AppImage releases and clean-machine acceptance
pub mod cc_240;
/// CC-241 · Verify PROD-07 — Project-owned settings, canonical timing and edit consistency
pub mod cc_241;
/// CC-242 · Verify PROD-08 — Native whole-screen/window capture on all three platforms
pub mod cc_242;
/// CC-243 · Verify PROD-09 — Device preflight, independent audio and synchronized source acquisition
pub mod cc_243;
/// CC-244 · Verify PROD-10 — Countdown, pause/resume, take controls and recording shortcuts
pub mod cc_244;
/// CC-245 · Verify PROD-11 — Scheduled, overnight and interruption-recoverable recording
pub mod cc_245;
/// CC-246 · Verify PROD-12 — Optional live webcam PiP with independent editing
pub mod cc_246;
/// CC-247 · Verify PROD-13 — Pointer telemetry, editable cursor and pulse/ripple effects
pub mod cc_247;
/// CC-248 · Verify PROD-14 — Manual focus, sidebar zoom and live-video Ken Burns/pan
pub mod cc_248;
/// CC-249 · Verify PROD-15 — Automatic zoom suggestions and pointer-follow framing
pub mod cc_249;
/// CC-250 · Verify PROD-16 — Offline speech recognition and model lifecycle
pub mod cc_250;
/// CC-251 · Verify PROD-17 — Editable captions, eight styles and subtitle delivery
pub mod cc_251;
/// CC-252 · Verify PROD-18 — Transcript export and editing the video through its transcript
pub mod cc_252;
/// CC-253 · Verify PROD-19 — Automatic pause and filler-sound removal
pub mod cc_253;
/// CC-254 · Verify PROD-20 — Voice denoise, hum removal, clarity and level matching
pub mod cc_254;
/// CC-255 · Verify PROD-21 — Drag-based and precision timeline editing
pub mod cc_255;
/// CC-256 · Verify PROD-22 — Importing, splicing and layering videos, images and graphics
pub mod cc_256;
/// CC-257 · Verify PROD-23 — Connected elements, grouped demo steps and nested scenes
pub mod cc_257;
/// CC-258 · Verify PROD-24 — Advanced speed changes, holds, reverse and transitions
pub mod cc_258;
/// CC-259 · Verify PROD-25 — Broadcast graphics, annotations, title cards and chapters
pub mod cc_259;
/// CC-260 · Verify PROD-26 — Direct placement and combined Enter/During/Exit animation
pub mod cc_260;
/// CC-261 · Verify PROD-27 — Backgrounds, frames, crop and multi-aspect layouts
pub mod cc_261;
/// CC-262 · Verify PROD-28 — Audio timeline editing, music fit, fades, ducking and stems
pub mod cc_262;
/// CC-263 · Verify PROD-29 — Licensed sound/music catalog, attention cues and beat/shot analysis
pub mod cc_263;
/// CC-264 · Verify PROD-30 — One-click polish and range-scoped automation
pub mod cc_264;
/// CC-265 · Verify PROD-31 — Full Manim authoring and managed rendering runtimes
pub mod cc_265;
/// CC-266 · Verify PROD-32 — OpenAI API, Ollama/Qwen and vLLM connections
pub mod cc_266;
/// CC-267 · Verify PROD-33 — Manim tools, generation/repair loop and safe timeline insertion
pub mod cc_267;
/// CC-268 · Verify PROD-34 — Complete CPU operation and optional NVIDIA/Apple/MLX acceleration
pub mod cc_268;
/// CC-269 · Verify PROD-35 — Media organization, alternative takes and content search
pub mod cc_269;
/// CC-270 · Verify PROD-36 — Multicam synchronization and angle switching
pub mod cc_270;
/// CC-271 · Verify PROD-37 — Color correction, matching and end-to-end HDR
pub mod cc_271;
/// CC-272 · Verify PROD-38 — Privacy masks, keying, background removal and object tracking
pub mod cc_272;
/// CC-273 · Verify PROD-39 — Stabilization, rolling-shutter repair and motion blur
pub mod cc_273;
/// CC-274 · Verify PROD-40 — Professional camera/RAW, depth/Cinematic, 360 and spatial media
pub mod cc_274;
/// CC-275 · Verify PROD-41 — Advanced motion authoring, effect extensions and ecosystem equivalents
pub mod cc_275;
/// CC-276 · Verify PROD-42 — Qualified 1080p/4K60 exports and destination-specific finishing
pub mod cc_276;
/// CC-277 · Verify PROD-43 — FCPXML/OTIO editorial interchange
pub mod cc_277;
/// CC-278 · Verify PROD-44 — Batch variants, mastering and durable/distributed delivery
pub mod cc_278;
/// CC-279 · Decide readiness against every mapped obligation
pub mod cc_279;
