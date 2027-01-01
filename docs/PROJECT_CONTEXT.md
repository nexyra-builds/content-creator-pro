# Content Creator Pro project context

The [repository code index](code-index/README.md) maps the checkout and its archives to source lines, functions, dispatch branches, ticket outcomes and observed implementation details. Open the [offline browser](code-index/index.html) locally to search the snapshot.

Source study: 2026-12-12, repository HEAD `9103e24`. This document maps the three user-supplied project notes to the checked-out source. It is a navigation aid and recorded baseline, not a new implementation or full ticket acceptance audit. Future task reports follow [AGENTS.md](../AGENTS.md).

The subsequent [complete JIRA study](JIRA_REFERENCE.md) indexes every JIRA file and both archive levels, adds domain-specific requirement analysis, and records review concerns such as CC-43's verified-range publication requirement. Consult it and the original ticket before relying on the recorded implementation classifications below.

## Repository and source of truth

Content Creator Pro is a native Rust desktop video-creation application with an Iced interface, shared media/project libraries, separate workers, local SQLite persistence and optional compute adapters. The intended scope spans recording, editing, audio/speech, automation, animation, color, delivery and platform qualification.

The active Cargo workspace is [prod](../prod/Cargo.toml). It declares version 0.3.0, Rust 2024 and a Rust 1.100.1 toolchain pin. Run Cargo commands from `prod/`. The original source study recorded configuration without establishing native build qualification.

The user selected the former `v2` tree as the implementation baseline, authorized integration of the former `v1` File/Help/report behavior, and consolidated the active codebase into `prod/`. References to the two old workspace names in historical studies describe repository revision `9103e24`, before consolidation; they are not alternate implementation locations.

Paths below navigate the active `prod/` workspace. The source-study observations and historical measurements remain dated evidence; updated navigation does not certify later code changes.

The root [JIRA package](../JIRA/README.md) contains the original engineering backlog, searchable HTML register, source inputs and mapping/reconciliation scripts. Its ticket JSON, import CSV and individual ticket specifications match `prod/planning`. It describes original requirements and validation of their mappings; live implementation counts come from `prod/planning/progress.tsv`. This study did not modify the original JIRA package.

On 2026-12-13 the user authorized [14 researched accelerator subtickets](../JIRA/ACCELERATOR_SUBTASKS.md),
with official API references and existing function mappings. The [complete order](../JIRA/EXECUTION_ORDER.md)
now contains **293 tickets**; original IDs and requirements remain intact. The
additions all start Remaining: **32 CodeComplete / 36 Partial / 225 Remaining / 0 UAT**.
The additive manifests are mirrored in `prod/planning/trace`; index and planner
lookups merge their prerequisites and downstream gates. This changes planning
coverage, not accelerator runtime support or measured performance.

| Information | Location |
| --- | --- |
| Full requirements, prerequisites, failure cases and closure evidence | [planning/tickets](../prod/planning/tickets) |
| Original machine-readable 279-ticket specification | [planning/trace/tickets.json](../prod/planning/trace/tickets.json) |
| Authorized additive specification and combined execution order | [subtasks.json](../prod/planning/trace/subtasks.json), [execution-order.json](../prod/planning/trace/execution-order.json) |
| Original Jira import | [content-creator-pro-jira-import.csv](../prod/planning/content-creator-pro-jira-import.csv) |
| Exact ticket → Rust file → function | [planning/entrypoints.tsv](../prod/planning/entrypoints.tsv) |
| Declared implementation and evidence | [planning/progress.tsv](../prod/planning/progress.tsv) |
| Generated completion register | [TASK_COMPLETION_LIST.md](../prod/TASK_COMPLETION_LIST.md) |
| 1,763 numbered requirements: 1,673 original plus 90 additive | [planning/checklist.tsv](../prod/planning/checklist.tsv); originals have mapped Rustdoc, planned additions require it when implemented |
| Supporting-file ownership | [planning/file-to-ticket.tsv](../prod/planning/file-to-ticket.tsv) |
| Local planner and consistency checks | [tools/creator-plan/src/main.rs](../prod/tools/creator-plan/src/main.rs) |
| Broader product requirements | [planning/specifications](../prod/planning/specifications) |

The local planner can display a ticket with `cargo run --locked -p creator-plan -- CC-188` and regenerate reports with `cargo run --locked -p creator-plan -- --write`, run from the chosen workspace.

## Recorded progress baseline

At source-study revision `9103e24`, both then-existing workspaces recorded the following. This table preserves that historical baseline; read `prod/planning/progress.tsv` immediately before each task for current counts. Studying the project changed no ticket classification.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **32** | **32** | **0** |
| Partially implemented | 36 | 36 | 0 |
| Remaining | 211 | 211 | 0 |
| Human UAT completed | 0 | 0 | — |
| **Total** | **279** | **279** | **—** |

The 32 recorded code-complete tickets are CC-01, CC-02, CC-03, CC-04, CC-05, CC-08, CC-26, CC-27, CC-28, CC-29, CC-30, CC-32, CC-33, CC-34, CC-35, CC-36, CC-38, CC-39, CC-40, CC-43, CC-44, CC-45, CC-50, CC-63, CC-65, CC-66, CC-67, CC-68, CC-69, CC-77, CC-182 and CC-185.

The supplied all-ticket list records 8/41/230; the responsiveness note records 12/41/226; the Mac/proxy note records 17/39/223; the user's reporting example ends at 26/37/216. These are historical snapshots rather than counts to copy into new reports.

Inspection at source-study revision `9103e24` reconciled all 279 mappings and 1,673 checklist requirements in both then-existing trees, found every mapped function and progress evidence path, and confirmed that the two progress files agreed. There are 68 implementation records and 226 mapped files containing pending handlers. A pending handler may coexist with supporting partial functionality, so pending-function counts are not the same as Remaining-ticket counts. No pending entrypoint is recorded code complete.

Recorded CodeComplete is an existing claim to review when working on a ticket. Some media records describe completion at the library/worker-interface boundary while desktop integration remains assigned elsewhere. Do not interpret those records as proof of a complete editing/export workflow.

## Code map for the discussed work

| Area / tickets | Concrete implementation | Observed scope |
| --- | --- | --- |
| Desktop lifecycle and asynchronous actions, CC-08/47–58 | [main.rs](../prod/apps/creator-desktop/src/main.rs), [ui.rs](../prod/apps/creator-desktop/src/ui.rs), [session.rs](../prod/apps/creator-desktop/src/session.rs) | Window/messages, menus, jobs, source/project actions and viewer integration. Inspect the current desktop implementations before changing menu or window behavior. |
| Performance UI and hardware preferences, CC-45/131–145 | [performance.rs](../prod/apps/creator-desktop/src/performance.rs), [creator-resources](../prod/crates/creator-resources/src/lib.rs), [preferences.rs](../prod/crates/creator-resources/src/preferences.rs), [choose_stage_routes](../prod/crates/creator-compute/src/cc_133.rs) | Hardware discovery, saved budgets, asynchronous analysis/calibration and stage-routing policy. Device support does not establish full GPU media processing. |
| Exact clocks, CC-26 | [rescale_media_ticks](../prod/crates/creator-core/src/cc_026.rs), [time.rs](../prod/crates/creator-core/src/time.rs) | Rational source, sequence and sample timing. |
| Typed rendering and composition, CC-38/39 | [request_render_buffers](../prod/crates/creator-media/src/cc_038.rs), [compile_shared_scene](../prod/crates/creator-media/src/cc_039.rs), [render contracts](../prod/crates/creator-ipc/src/render.rs) | Immutable scene evaluation, validated requests, bounded pools/lookahead and generation checks. The render-plan path decodes windows through FFmpeg processes; it does not retain live decoders for an entire editing session. |
| Imported-source playback and transport, CC-40/52 | [advance_transport](../prod/crates/creator-media/src/cc_040.rs), [apply_viewer_navigation](../prod/crates/creator-ui/src/cc_052.rs) | A separate source-viewer path has continuous FFmpeg picture/audio streams, bounded queues and CPAL device-clock/audio handling. This does not establish edited-sequence playback or physical-device qualification. |
| Audio mix and preview/export parity, CC-41/42 | [compile_audio_mix](../prod/crates/creator-media/src/cc_041.rs), [review_preview_export_parity](../prod/crates/creator-media/src/cc_042.rs) | Substantive library processing/comparison logic; both tickets remain recorded partial. |
| Indexed proxies, CC-43 | [build_indexed_proxy](../prod/crates/creator-media/src/cc_043.rs) | Verified source/time-indexed derivatives and proxy selection support; desktop controls and progressive editor availability are separate integration work. |
| Visible timeline work, CC-44 | [query_visible_timeline_tiles](../prod/crates/creator-media/src/cc_044.rs) | Interval/viewport queries, thumbnails, waveform tiles, reuse and invalidation. The existing sampled desktop timeline is not a complete connection of this worker. |
| Cached analysis during other work, CC-44/45 | [Client::analyze](../prod/workers/creator-analysis/src/supervisor.rs) | Validated cache hits can return while another request holds the serialized analysis-worker gate. A valid cached result need not wait for unrelated analysis. |
| MMAP cache replacements, CC-43–45 | [Cache::put](../prod/crates/creator-streams/src/cache.rs) | Byte-accounted anonymous memory maps, in-place same-size updates and reuse of matching evicted mappings. This is not general file-backed mapping of editable original media. |
| UI redraw and accessibility, CC-49/51/56 | [performance_page.rs](../prod/apps/creator-desktop/src/ui/performance_page.rs), [ui.rs](../prod/apps/creator-desktop/src/ui.rs), [preview.rs](../prod/apps/creator-desktop/src/preview.rs), [accessibility.rs](../prod/apps/creator-desktop/src/accessibility.rs) | Lazy performance-chart rendering, cached media-card groups of 32 filtered indices and cached timeline geometry. Offscreen rendering is available. Font default/minimum is 80%, maximum 200%; stored preferences are respected. |
| Latency statistics, CC-59 | [summarize_ui_latency](../prod/crates/creator-ui/src/cc_059.rs) | Calculates presentation-based percentiles and refuses fewer than 1,000 presented observations. No production integration of this collector was found; native end-to-end telemetry remains open. |
| Project state and recovery, CC-30/32–36 | [snapshot_project_v2](../prod/crates/creator-core/src/cc_030.rs), [commit_reversible_edit](../prod/crates/creator-core/src/cc_033.rs), [creator-storage](../prod/crates/creator-storage/src/lib.rs) | Project snapshots, transactional persistence, jobs, relink and portable-project functions; storage regression tests live under `crates/creator-storage/tests/`. |

The binary [workers/creator-render/src/main.rs](../prod/workers/creator-render/src/main.rs) currently exposes metadata probing and self-check. Its name alone does not mean the shared render-plan library is exposed as an end-to-end desktop render service. No app/worker callers were found for `compile_shared_scene`, `build_indexed_proxy`, `query_visible_timeline_tiles` or `review_preview_export_parity` during this study.

The older [README](../prod/README.md) and [architecture guide](../prod/docs/ARCHITECTURE.md) contain stale statements such as no playback clock and project-v2 work still being open. [PERFORMANCE.md](../prod/docs/PERFORMANCE.md) also describes durable proxies as missing despite the newer CC-43 implementation. Follow concrete source, current progress evidence and actual callers when determining implemented behavior.

## Color workflow and Magic Bullet Looks assessment

The supplied assessment proposes an original native workflow under existing tickets. It does not demonstrate compatibility with the commercial Maxon plug-in or complete product parity. All six entrypoints below currently return `ctx.pending(...)` in both workspaces.

| Ticket | Function and source | Required area |
| --- | --- | --- |
| CC-188 | [match_camera_lighting](../prod/crates/creator-studio/src/cc_188.rs) | Exposure/white balance, camera/reference matching, intensity, compare/bypass, wheels, curves, looks, scopes and LUTs; protect screen-recording colors. |
| CC-189 | [plan_delivery_color](../prod/crates/creator-studio/src/cc_189.rs) | High-precision color, HDR/SDR transforms, tone mapping and delivery intent. |
| CC-197 | [review_camera_decode_profile](../prod/crates/creator-studio/src/cc_197.rs) | Camera/RAW profile qualification. |
| CC-205 | [author_motion_template](../prod/crates/creator-studio/src/cc_205.rs) | Reusable authoring, ordered effects and adjustment layers. |
| CC-206 | [run_isolated_effect](../prod/crates/creator-studio/src/cc_206.rs) | Isolated versioned effect extensions and recovery. |
| CC-271 | [review_color_delivery](../prod/crates/creator-quality/src/cc_271.rs) | End-to-end color/HDR qualification, including persistence and delivery. |

CC-39/42 provide shared-scene and parity foundations; CC-43/44 support responsive previews and timeline access. Protect recorded software, logos and captions while grading cameras independently. Large preset catalogs, specialized film emulation, halation/diffusion, a specific five-scope set, explicit ACES/OCIO integration and proprietary plug-in compatibility need additional specification beyond the supplied core assessment.

## Mac and acceleration map

The supplied Mac setup is a historical source-build guide. No native Mac build or execution was performed in this study.

- The workspace [toolchain file](../prod/rust-toolchain.toml) pins 1.100.1. The [preview profile](../prod/Cargo.toml) uses optimization level 2. The desktop's optional `gpu-ui` feature enables `iced/wgpu`; the default build uses the software renderer.
- The supplied development workflow builds workspace workers with `--locked --workspace --exclude creator-pack --profile preview`, then launches the sibling desktop executable. Installer development remains deferred.
- FFmpeg/FFprobe resolution on macOS expects actual sibling executable files and rejects symlinks; the supplied copy-with-dereference step matches that constraint. Media paths require compatible decoders and the `fd` protocol. Runtime code is distributed across the streams, render, analysis and viewer implementations.
- [creator-accelerate](../prod/crates/creator-accelerate/src/lib.rs) contains optional device/runtime bindings. Mac MLX-C and OpenMP loading expects verified libraries under a signed `.app` bundle's `Contents/Frameworks`; installing Python MLX or a standalone Homebrew library alone does not satisfy that path.
- GPU interface rendering, numerical scene analysis, hardware video decoding/encoding and GPU composition are distinct capabilities. [CC-136](../prod/crates/creator-compute/src/cc_136.rs), [CC-138](../prod/crates/creator-compute/src/cc_138.rs) and [CC-140](../prod/crates/creator-compute/src/cc_140.rs) still have pending entrypoints. Full NVDEC/VideoToolbox/composition qualification must not be inferred from `gpu-ui` or an analysis adapter.

## Performance evidence and measurement rules

The user's latest supplied comparison is preserved below as **historical reported measurements, not measurements rerun during this study**.

| Operation | Original | Updated | Time reduction |
| --- | ---: | ---: | ---: |
| 1080p streaming decode, 12 consecutive requests | 4,334 ms | 1,688 ms | 61.1% |
| 4K streaming decode, 12 consecutive requests | 11,415 ms | 6,586 ms | 42.3% |
| Cached media analysis while another video is processing | 1,659 ms | 0.415 ms | 99.97% |
| 250 fixed-size MMAP cache replacements | 17.006 ms | 1.650 ms | 90.3% |
| Performance settings redraw | 15.304 ms | 8.974 ms | 41.4% |
| Media selection redraw with 1,001 assets | 2.872 ms | 1.635 ms | 43.1% |

The supplied note describes the streaming numbers as medians from three Linux CPU worker-path runs, with 4K variability including a 5,865 ms run. UI numbers include offscreen software rendering and exclude physical display presentation. These limitations travel with the figures.

[assets/Nexyra-CC-Pro-Benchmark-Evidence.md](../assets/Nexyra-CC-Pro-Benchmark-Evidence.md) repeats the 4K 11,415 → 6,586 ms result and explicitly says its figures were transcribed from earlier engineering histories rather than independently rerun. The older attachment's eight-frame FFmpeg experiments and synthetic memory-map experiments are different workloads; do not combine them with the twelve-request comparison or claim a whole-app speedup.

No dedicated harness/raw run record reproducing all six supplied rows was identified. Existing source includes doctests, storage regression tests, offscreen preview generation and some historical measurement files. Future task-specific measurements must capture their own baseline, current results and reproducible evidence.

The overarching goal covers every user interaction and concurrent workload. [CC-59](../prod/planning/tickets/CC-59.md) proposes SSD startup ≤2 s cold / ≤1 s warm, UI update p95 ≤2 ms, input-to-present and common edit feedback ≤50 ms, 60 Hz pacing p95 ≤16.7 ms / p99 ≤33.3 ms, cached/uncached scrub ≤100/300 ms, tracking stalls over 100 ms, and at least 1,000 interactions per p99 report across three sessions per machine. These are targets, not established application results.

Application-wide near-zero perceived latency, real-time 4K editing/playback, native platform/hardware qualification and human UAT remain outstanding. This learning pass ran source/register consistency checks only; it did not build the application, execute runtime tests or produce new performance measurements.
