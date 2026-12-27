# Nexyra Content Creator Pro — Phase 2 engineering package

**Prepared 2026-12-26.** Indexed study, local Jira tutorial hierarchy and Rust implementation scaffold for the optional paid cloud distribution / causal business-optimization service.

## What is delivered

- Original EPIC2 archive and its 3 exact extracted research/specification files.
- One Epic (`CCP2-1`),12 Stories (`CCP2-2` through `CCP2-13`) and 58 detailed implementation Sub-tasks (`CCP2-101` through `CCP2-158`).
- 466 numbered leaf acceptance criteria copied exactly into their mapped Rustdoc comments.
- 58 pending primary Rust functions across cloud, desktop-bridge and browser-state crates, plus shared contracts and a local planning utility.
- Complete source/section/analytics catalog, all 90 capture definitions mapped to owners, dependency order, domain studies, persistence inventory, progress/evidence templates and import worksheet.
- Adapted `AGENTS.md`, explicit source-conflict decisions and qualification gates.

The tutorial files contain 1,410–1,715 words each in this delivered revision. Each specifies inputs, outputs, step-by-step logic, algorithm/state progression, failures, durable state, acceptance and actual integration handoff. These are implementation instructions, not claims that the behavior exists.

## Start here

1. Read [AGENTS.md](AGENTS.md), [analysis/evaluation](docs/ANALYSIS_AND_EVALUATION.md) and [source decisions](docs/SOURCE_DECISIONS.md).
2. Open [the complete catalog](docs/jira-index/CATALOG.md), [Epic](prod/planning/epics/CCP2-1.md) and [execution order](JIRA/EXECUTION_ORDER.md).
3. Read [architecture](docs/ARCHITECTURE.md), [integration handoff](docs/INTEGRATION_HANDOFF.md), [domain studies](docs/jira-study/README.md) and [persistence requirements](docs/PROJECT_STATE_PERSISTENCE.md).
4. Inspect [the actual verification report](docs/VERIFICATION.md) before treating any check as performed.

## Index and inspect a task

```bash
python3 tools/jira_index.py check
python3 tools/jira_index.py task CCP2-128 --workspace prod
python3 tools/jira_index.py task CCP2-117 --workspace prod --all-sources
python3 tools/jira_index.py find "outcome unknown"
```

## Rust checks when a toolchain is available

```bash
cd prod
cargo check --locked --workspace
cargo fmt --all -- --check
cargo run --locked -p creator-plan -- --write
```

The workspace declares Rust 2021 and minimum Rust 1.75 and currently uses only the standard library and local path dependencies. This is a portability choice for the scaffold, not a selection of production networking/database/crypto libraries. Those belong to the owning implementation tutorials. No test suite is authored or invoked.

The portable metadata command `python3 tools/plan_status.py --write` is available from the package root. It validates local planning state; it does not replace Rust compilation or runtime qualification.

## Current implementation status

| Status | Leaf tasks |
|---|---:|
| Code complete | 0 |
| Partial | 0 |
| Remaining | 58 |
| Human UAT | 0 |

Every runtime entrypoint returns `TaskError::NotImplemented` with its task ID. The original 293 tickets are a separate unverified external gate and are not counted here. The existing desktop source repository, production accounts and installer pipeline are not present. Do not replace that repository with this scaffold.

## Jira and artifact maintenance

Local IDs are planning identifiers; no remote Jira issues were created. See [the import guide](docs/JIRA_IMPORT.md). Preserve local-to-remote mappings and exact acceptance text if the destination server assigns new keys.

`planning/authoring/` holds the detailed authoring records. `tools/render_package.py` renders them and protects modified Rust files from overwrite. `tools/jira_index.py build` only rebuilds catalogs after a reviewed requirement change. Existing progress is never silently reset by rendering. The delivery file manifest describes this ZIP's bytes; later engineering changes naturally change those hashes.
