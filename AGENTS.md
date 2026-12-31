# Content Creator Pro working instructions

Read [docs/PROJECT_CONTEXT.md](docs/PROJECT_CONTEXT.md) for the project map and the source-study baseline recorded on 2026-12-12.

## Current execution directive — 2026-12-28

Follow the user's [standing JIRA implementation directive](PROMPT.md) for future work in this repository. Read the assigned ticket and its mapped Rustdoc together. Keep implementation inside the existing mapped functions and use only directly relevant existing checks.

- Use the existing codebase in this repository root as the implementation baseline. No supplied ZIP is needed; do not replace the working codebase with an archived version.
- Focus on actual implementation toward **Code completed to JIRA spec/req.** Work only on assigned JIRA tickets and follow both the complete ticket instructions and the mapped function's comments, intended outcome and checklist together.
- Write the functional logic inside the existing JIRA-mapped skeleton functions. Do not introduce new functions, change unrelated code, restructure implementations or add features unless the assigned ticket explicitly requires that change. Every code change must be directly traceable to the assigned requirement.
- **Never write new tests or add test cases.** This explicit user direction overrides older suggestions to author tests in the study notes. Use existing task-relevant checks when needed; do not expand verification into unrelated investigations. Report actual verification limits without inventing evidence.
- Apply HPC methods where relevant to the assigned implementation: concurrency, parallelization, streaming, OpenMP, MMAP and advanced caching. Keep their use within the ticket's scope and existing architecture, with correct resource ownership, bounded work and hardware-aware CPU/platform behavior.
- Do not pursue speculative improvements, unrelated refactoring, broad research, new acceptance criteria or other detours. Resolve documented implementation choices from the ticket and function comments without unnecessary questions. Keep real blockers visible instead of fabricating completion.
- Defer all installer work, builds and publication on every platform, including Linux and Debian, until implementation is 100% complete. This supersedes the 2026-12-13 installer authorization.
- For local Ubuntu desktop UAT, refresh the preview executable after UI changes with `(cd prod && cargo build --locked --profile preview -p creator-desktop --target-dir target)`. Always launch from the repository root with `(cd prod && ./target/preview/creator-desktop --dev-unlimited-reports)`. Verify the executable is current before reporting it ready.
- Preserve existing features, commands and working runtime files during UI changes. Compare the affected controls and their handlers before and after edits. Do not remove features unless explicitly requested.
- Treat installed runtime packs as read-only. Use the app's isolated renderer for demos or a disposable copy with Python `-IB` and writable output and cache paths outside the pack. Never run standalone scripts in the installed pack, bypass verification or regenerate its approved hashes to accommodate a change.
- Retain the per-ticket status-delta, implementation description and honest performance reporting below. Performance numbers must come from actual measurements; do not create tests or expand scope to manufacture a comparison.
- For every feature that introduces or changes project-owned state, update [docs/PROJECT_STATE_PERSISTENCE.md](docs/PROJECT_STATE_PERSISTENCE.md) with all required files and metadata, their serialization/schema and migration path, and actual Save, Auto-save, historical-snapshot and restore coverage. Record omissions explicitly; do not claim complete restoration while authored fields or required assets remain session-only or untracked.

## Consult JIRA before every task

The user requires thoughtful consultation of the complete JIRA reference material before every task. Read [docs/JIRA_REFERENCE.md](docs/JIRA_REFERENCE.md), use [the complete catalog](docs/jira-index/CATALOG.md), and consult the relevant [domain study](docs/jira-study).

- Run `python3 tools/jira_index.py check` to confirm the index still covers every current JIRA file and nested archive member. When it reports added/changed/missing sources, inspect those changes and run `python3 tools/jira_index.py build` before relying on the regenerated index.
- For ticket work, run `python3 tools/jira_index.py task CC-xx --workspace prod`. The active workspace is `prod/`; the tool also defaults to it. This prints the full requirements, prerequisites, downstream impact, live recorded status, mapped implementation and exact source references. Use `--all-sources` and `read` to inspect the relevant original statements and resolve ambiguity.
- For work without an identified ticket, start with `python3 tools/jira_index.py find "topic"`, identify the owning requirements and read their complete tickets. Do not infer scope from a title or keyword match alone.
- Read dependency contracts, relevant production gates, actual callers and current evidence. Explain unresolved requirement/implementation conflicts; do not silently narrow a checklist to fit an existing completion label.
- Keep original JIRA files and archives intact during catalog maintenance. The user-authorized hardware extension lives in `JIRA/trace/subtasks.json` and `JIRA/trace/subtask-dependencies.json`; consult [the additive scope guide](JIRA/ACCELERATOR_SUBTASKS.md) and [the complete execution order](JIRA/EXECUTION_ORDER.md). Original requirements, authorized additions, current code and verified evidence are distinct.

## User's standing reporting requirement

After every JIRA task, describe the actual behavior implemented, the ticket IDs and relevant files, verification performed, and any implementation or qualification still outstanding. Include this table, populated from the selected workspace's progress register immediately before and after the task:

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **…** | **…** | **…** |
| Partially implemented | … | … | … |
| Remaining | … | … | … |
| Human UAT completed | … | … | … |
| **Total** | **…** | **…** | **…** |

Use actual deltas, including zero when a task remains partial. Count each original or additive ticket once according to the planner's status categories; the authorized plan currently has 279 original tickets plus 14 subtickets, totaling 293. Human UAT requires a human's recorded acceptance; tests and source inspection do not provide it. The user's example 24 → 26 is a historical reporting example, not the current baseline.

Include a measured-performance report after each task:

| Operation | Original | Updated | Time reduction |
| --- | ---: | ---: | ---: |
| Affected operation | measured baseline | measured result | calculated reduction |

Only populate numeric performance results from actual comparable measurements. If no benchmark was run or the change has no runtime impact, say so explicitly instead of inventing a result. Label supplied historical results as historical. For measurements, retain the compared revisions, exact command/harness, fixtures, build profile, hardware/backend, cache state, sample count and aggregation method, and raw results. Compute reduction as `(original - updated) / original × 100%`. Distinguish offscreen redraw, backend processing and physical input-to-present latency. Do not generalize a cache hit or isolated kernel benchmark to whole-application performance.

## Ticket workflow

1. Use the active Cargo workspace in `prod/` and capture its starting status counts. It retains the selected v2 implementation baseline with the authorized v1 File/Help/report integration. The former source directories are historical references, not alternate working trees. Inspect the existing feature and surrounding changes before editing.
2. Read `planning/tickets/CC-xx.md`, dependencies, `planning/entrypoints.tsv`, the mapped function's numbered Rustdoc requirements, and `planning/progress.tsv`. Supporting behavior may live outside the mapped function.
   Additive IDs such as `CC-139-sub-1` use the same workflow. Their planned checklists live in the complete ticket and additive manifest until implementation. Add those exact numbered instructions to the mapped function documentation before recording implementation progress, preserving the original owner requirements. Do not create empty runtime stubs for planning.
3. Implement the required behavior in the mapped functions within the ticket's scope. Modify supporting code or connections only when explicitly required by that ticket. A pending handler, a successful build, or an isolated helper is not proof of an end-to-end feature. Preserve explicit unsupported/pending behavior until functionality exists.
4. Use existing relevant checks and retain actual evidence; never author new tests. Declare code complete only when the full documented implementation is satisfied; keep remaining integration or qualification visible. Do not infer code completion from a historical report or add undocumented acceptance requirements.
5. Update the selected workspace's headerless `planning/progress.tsv` with real tab separators: ticket, delivered behavior, remaining implementation, workspace-relative evidence path, optional status. `CodeComplete` and `UAT` require `None` for remaining implementation; UAT also requires human sign-off evidence. Update `entrypoints.tsv` when a mapped location changes.
6. From that workspace, run `cargo run --locked -p creator-plan -- --write` after progress/mapping changes and review the generated register, checklist and ownership map. The planner validates local records; it neither certifies behavior nor updates a remote Jira instance.
7. Deliver the description, status-delta table and performance report above after each task, even when several tasks are handled in one work session.

## Required checklist after each ticket

Complete this checklist immediately after implementing one ticket and before starting another. Record the outcome for each item in the ticket report. Fix implementation gaps before marking the ticket code complete. Identify any outstanding native qualification separately.

- [ ] Trace the changed paths for repeated computation, decoding, copies and I/O. Reuse valid results and indexes, including across preview and export, with correct revision and cache invalidation.
- [ ] Check responsiveness under the existing hardware and Performance budgets. Keep expensive work off the UI thread, bound memory and concurrency, and apply sharding, parallel execution, streaming, memory mapping or caching where useful. Check cancellation and CPU fallback. Report measured latency only when comparable measurements exist.
- [ ] Reconcile the affected commands and shortcuts with Settings → How-to Guide. Check portable runtime dependencies, locks, bundled libraries, helpers and capabilities on every supported platform. Review cumulative changes over the latest ten tickets for missed requirements.
- [ ] Check the latest official platform and vendor documentation for any affected APIs or SDKs, including those introduced in the latest ten tickets. Verify Ubuntu and Windows with optional NVIDIA or AMD acceleration, and Apple silicon with optional MLX. Review macOS App Sandbox access and helper inheritance, Microsoft Store packaging constraints and Snap confinement where applicable. Record relevant sources and unresolved native checks. Keep installer builds and publication deferred.

## Product direction retained from the supplied project notes

- Evaluate responsiveness across all features and user actions: controls, transitions, editing, recording, background processing and export. Keep expensive work away from the UI thread; use bounded queues, cancellation and generation/revision checks to reject obsolete results.
- Protect recording/audio delivery and interactive work when scheduling background analysis, proxy generation and exports. Preserve committed edits and required recording/export data.
- Preserve hardware detection, CPU fallback and explicit Performance settings. Fresh CPU/RAM budgets and the accessibility font default are 80%; saved user choices remain respected.
- Preserve unrestricted local features, no publisher watermark or artificial quotas, optional webcam capture and free local manual animation when external services are unavailable, as specified by the original backlog.
- Preserve the original 279 tickets and numbered requirements while including explicitly authorized additive subtickets in execution order, dependency gates and progress totals.
- The proposed color workflow must improve camera footage while protecting screen-recording and brand colors, with reversible edits and consistent preview/export intent. Extensive preset libraries, specialized film effects, explicit ACES/OCIO integration and proprietary plug-in compatibility are not established by the current color tickets.
- Real-time 4K and application-wide near-zero perceived latency remain goals requiring measurements. Do not claim them from source inspection, CPU-only experiments or offscreen UI rendering.
- Continuosly update the How-to Guide with any short cut keys that are newly created.

## Mandatory Cross-Platform and Hardware-Aware Engineering Directive

Strictly adhere to the following requirements throughout implementation:

- **Cross-platform compatibility:** All code must support Ubuntu 22.04 LTS and newer on x86-64, Windows 10/11 on x86-64, and macOS 14+ on Apple Silicon (M1 or newer).
- **Vendor-specific research:** Proactively research the latest official vendor documentation, SDKs, APIs, drivers, and compatibility requirements whenever functionality may require platform-specific or hardware-specific implementation. Never assume compatibility.
- **Hardware awareness:** Automatically detect available hardware, processor architecture, instruction sets, memory, accelerators, and runtime capabilities.
- **Adaptive acceleration:** Automatically select the optimal supported execution backend:
  - NVIDIA GPU: CUDA and compatible accelerated libraries.
  - Apple Silicon: Apple MLX for supported workloads.
  - CPU fallback: Architecture-optimized HPC methods for x86-64 and ARM64.
- **HPC optimization:** Where applicable, leverage SIMD, BLAS, OpenMP, memory mapping, parallelization, concurrency, vectorization, and advanced caching.
- **Automatic configuration:** Optimize execution, resource allocation, and performance settings based on detected hardware without requiring manual configuration.
- **User overrides:** Respect explicit hardware and execution preferences configured under **Settings > Performance**.
- **Graceful fallback:** Accelerator dependencies must remain optional. All core functionality must work without dedicated GPU acceleration.
- **Architectural consistency:** Encapsulate platform-specific and vendor-specific implementations behind common interfaces to maintain portability and avoid unnecessary code duplication.
- Choose Rayon for independent Rust tasks that take different amounts of time, like processing video chunks. Idle workers can pick up extra work.
- Choose OpenMP for CPU-heavy loops in C or C++, like applying a filter across image rows. Use static scheduling for even work and dynamic scheduling when costs vary.

**These are non-negotiable engineering requirements. Persist them in `AGENTS.md`, reread them when resuming work or recovering from context compaction, and enforce them against every implementation task. Do not introduce platform-specific dependencies or functionality that violates these requirements.**
