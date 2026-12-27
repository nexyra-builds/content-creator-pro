# Content Creator Pro — Phase 2 working instructions

## Current execution directive — 2026-12-26

This package is the user-authorized **new Phase 2 planning and Rust scaffold**, prepared from the supplied EPIC2 archive. The archive contains research and analytics specifications, not the existing desktop codebase. The user explicitly requested indexed study, tutorial-style Jira tickets and pending Rust functions; those requests supersede the older “no supplied ZIP needed,” “no planning stubs,” and “before Jira” statements for this preparation task.

The active Cargo workspace is `prod/`. When integrating into the actual Content Creator Pro repository, preserve its existing implementation as the baseline. Do not replace working code with this scaffold. The original 279 tickets plus 14 additive tickets, totaling 293, remain a separate external register. Their completion and human acceptance have **not** been verified by this package. Runtime Phase 2 implementation begins only after that gate is recorded as satisfied by its owners. Preparing this package does not satisfy the gate.

Once assigned an implementation task, work toward **Code completed to the complete Phase 2 Jira requirements**. Read the complete ticket, prerequisites, source references, mapped function comments, intended outcome and numbered acceptance criteria together. A skeleton, effect plan, successful build or planner report is not an end-to-end feature.

- Implement inside the mapped function and the support/integration points explicitly authorized by its tutorial. Do not introduce unrelated functions, features, refactoring or a different architecture. Necessary support functions must have an owning task and be recorded in the mapping before completion.
- **Never write new tests or add test cases.** Do not create fixtures, benchmark suites or a new test harness to evade this direction. Use existing relevant checks and existing measurement mechanisms; record unavailable evidence honestly. Compile, formatting, index and planning-integrity checks are allowed. No test files or test functions are included in this package.
- Use immutable inputs and pure, composable transformations for domain decisions. Return explicit durable-write/effect plans; execute actual I/O through the separately owned effect boundary. Do not confuse planned effects with completed remote actions.
- Apply HPC techniques where the task and measured work justify them: bounded concurrency, streaming, parallel independent work, caching with revision keys, memory mapping for suitable local inputs, and established numerical kernels where relevant. OpenMP, BLAS and MMAP are options, not mandatory dependencies. Keep resource ownership, cancellation and hardware fallback explicit. Never put model calls or expensive analysis on the redirect, page-interaction or checkout critical path.
- Do not invent missing provider permissions, live account schemas, remote state, throughput or completion evidence. Keep unsupported, permission-required, uncertain and pending states visible.
- The user's original authorization for Windows x64 EXE, Debian amd64 DEB and Apple silicon DMG installer CI/CD remains applicable to the original repository's authorized workflow on main, publishing complete sets to `nexyra-builds/content-creator`. That repository, CI workflow, credentials and signing assets are not supplied here. This package does not claim to execute that workflow, change its qualification gates or authorize automatic production deployment of the new paid cloud service.
- For every feature introducing or changing state, update [docs/PROJECT_STATE_PERSISTENCE.md](docs/PROJECT_STATE_PERSISTENCE.md). Record schema/version, migration, ownership, retention, durable write, desktop Save/Auto-save/historical-snapshot and restore coverage. “Planned” is not “implemented.” Keep omissions explicit.

## Consult the full indexed requirements before every task

1. Read [docs/JIRA_REFERENCE.md](docs/JIRA_REFERENCE.md), [the source and ticket catalog](docs/jira-index/CATALOG.md), and the applicable [domain studies](docs/jira-study/README.md).
2. From the package root, run `python3 tools/jira_index.py check`. If requirement sources or tickets changed, inspect the change, update the correct canonical planning record and run `python3 tools/jira_index.py build`. Never rewrite original source files or archived bytes during indexing.
3. Run `python3 tools/jira_index.py task CCP2-101 --workspace prod`, substituting the assigned ID. This prints the complete tutorial, prerequisites, downstream dependencies, current status, mapped entrypoint and source references. Use `--all-sources` to include the referenced original sections, or `read` for a complete indexed source.
4. For an unassigned topic, start with `python3 tools/jira_index.py find "topic"`. Identify the owner and read the whole ticket. A keyword match is not authority to implement extra scope.
5. Read [docs/SOURCE_DECISIONS.md](docs/SOURCE_DECISIONS.md), [execution order](JIRA/EXECUTION_ORDER.md), [gates](prod/planning/gates.json), callers and actual evidence. Source requirements, later user decisions, proposed design contracts and verified behavior are separate.

## Ticket workflow

1. Capture current counts from `prod/planning/progress.tsv` and the generated register. This package counts **58 leaf implementation tasks**. The epic and 12 stories are hierarchy records and are not added again to implementation totals. The original 293 are not included.
2. Read `prod/planning/tickets/CCP2-xxx.md`, its dependencies, `prod/planning/entrypoints.tsv`, the function's Rustdoc and `prod/planning/progress.tsv`.
3. Implement the complete behavior, actual callers/effect execution and persistence authorized by that tutorial. Input validation or a returned command list alone does not satisfy a real upload, installed SDK, published post, payment integration or desktop edit.
4. Keep the acceptance criteria byte-for-byte aligned with their canonical planning record and Rustdoc. A requirement change must be explicit and sourced; never weaken a checklist to justify a status label.
5. Use only relevant existing checks and retain actual evidence. Do not claim API access, numerical qualification, production performance or UAT from compilation.
6. Update headerless `prod/planning/progress.tsv` using real tabs: `ticket`, `delivered behavior`, `remaining implementation`, `workspace-relative evidence path`, `status`. Status is one of `Remaining`, `Partial`, `CodeComplete`, `UAT`. `CodeComplete` and `UAT` require the literal `None` in remaining implementation. UAT requires an actual human acceptance record.
7. Update `prod/planning/entrypoints.tsv` if mapped locations change. From `prod/`, run `cargo run --locked -p creator-plan -- --write`. The planner checks local bookkeeping and renders the register, checklist and ownership map. It cannot certify behavior or update a remote Jira service.
8. Run the index check again. Report behavior, ticket IDs/files, actual verification and every remaining limitation. Avoid unrelated investigations.

Do not regenerate skeleton source over implemented code. `tools/render_package.py` only initializes missing source files unless their exact original scaffold content is still present; source generation is preparation tooling, not an implementation workflow. Updating an index never overwrites Rust implementations.

## Standing status and performance reporting

After each implemented Jira task, report the selected workspace's actual before/after counts. Categories are mutually exclusive; each leaf task is counted once.

| Status | Previous | Current | Change |
|---|---:|---:|---:|
| **Code completed to Jira specification** | actual | actual | actual delta |
| Partially implemented | actual | actual | actual delta |
| Remaining | actual | actual | actual delta |
| Human UAT completed | actual | actual | actual delta |
| **Total** | actual | actual | actual delta |

Use zero deltas when implementation remains partial. UAT requires a human's recorded acceptance; source review and automatic checks do not provide it. This new plan's starting baseline is 0 complete, 0 partial, 58 remaining and 0 UAT.

| Operation | Original | Updated | Time reduction |
|---|---|---|---|
| Affected operation | actual comparable baseline or “not measured” | actual result or “not measured” | calculated only when comparable measurements exist |

Retain revisions, exact existing command/harness, build profile, hardware/backend, cache state, sample count, aggregation and raw results. Reduction is `(original - updated) / original * 100%`. Keep source-processing, offscreen drawing and physical input-to-present latency distinct. Preparation of this scaffold has no measured application runtime improvement.

## Product direction and non-negotiable boundaries

- Free recording, editing and local export stay unrestricted and work offline. Paid entitlement gates cloud capabilities, not access to a user's local projects.
- Full videos upload directly from desktop to YouTube. Nexyra may stage approved static posters but does not host, proxy or stream video and does not add DRM.
- Supported promotional routes use the approved image, title, description and CTA to the customer page. Account/API capabilities govern the actual format. Product Hunt uses official MCP with a direct product URL and exact-change approval.
- Measure independent website events and authorized business outcomes. No native social audience-performance collectors, visitor identity inference, cookie sniffing, fingerprinting or anonymous subscriber creation.
- Default YouTube question UI is adjacent, optional and nonblocking. No iframe DOM hacks, obscuring overlays, required answers or exit-proof player claims.
- Enforce provider-data collection, derivation, retention and use restrictions before joins, exports and AI requests. Conditional player data is not automatically unrestricted first-party data.
- Persist original assignment and probabilities. Compare rates/value per assigned unit. Missing outcomes remain unknown; acquisition attribution and transcript proximity are not causal proof.
- AI recommendations identify evidence, exact source edits, uncertainty and the next valid comparison. No promise every video will improve.
- Preserve original desktop responsiveness, recording/audio priority, cancellation, hardware fallback and user settings during later integration. Existing 80% fresh CPU/RAM and accessibility defaults belong to the original product requirements; this cloud scaffold does not reimplement or override them.
- Real-time 4K, near-zero perceived latency and enterprise production qualification remain measured original-product goals. The blueprint's cloud latency budgets are proposals, not benchmarks.

