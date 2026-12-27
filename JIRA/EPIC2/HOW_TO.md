**Completed — the full project package is ready:**

### :chatgpt-content-reference{index="0"}[Nexyra_EPIC2_Engineering_Package.zip](sandbox:/workspace/scratch/512dd63d7d92/outputs/Nexyra_EPIC2_Engineering_Package.zip)

**1.5 MB · 345 files**

The package contains the indexed study, detailed Jira tutorials, mapped Rust skeletons, and adapted working instructions.

## What’s included

| Artifact | Contents |
|---|---|
| **Source catalog and evaluation** | Original ZIP and extracted documents preserved, section indexes, source hashes, analysis, and documented resolutions of conflicting requirements |
| **One Epic** | `CCP2-1` — Paid Cloud Distribution and Causal Business Optimization |
| **12 Stories** | `CCP2-2` through `CCP2-13`, covering the complete workflow |
| **58 implementation tasks** | `CCP2-101` through `CCP2-158`, written as detailed engineering tutorials |
| **58 mapped Rust entrypoints** | Typed inputs and outputs, intended behavior, implementation sequence, owning task, dependencies, and acceptance criteria |
| **466 numbered acceptance criteria** | Exact matching text in the tutorial tickets and Rustdoc comments |
| **Analytics traceability** | All 90 capture definitions mapped to owning or contributing tasks |
| **Execution plan** | Validated dependency graph, implementation order, and parallel-ready dependency layers |
| **Persistence inventory** | Required records, migrations, retention, Save/Auto-save/snapshot/restore obligations, and explicit implementation status |
| **Planning tools and registers** | Source lookup, requirement search, mapping checks, progress records, evidence templates, and a Jira import worksheet |
| **Adapted `AGENTS.md`** | Instructions tailored to this Phase 2 scaffold, retaining the no-new-tests rule and truthful completion reporting |

## The tickets are implementation tutorials

Each implementation ticket is approximately **1,410–1,715 words** and includes:

- The intended user outcome and scope.
- Prerequisites and original source references.
- Concrete input and output contracts.
- Step-by-step implementation instructions.
- Algorithms or state-transition pseudocode.
- Transaction boundaries and external-effect ordering.
- Failure, retry, reconciliation, and recovery behavior.
- Persistence, migration, and restore requirements.
- Numbered acceptance criteria.
- Actual server, desktop, browser, or provider integration requirements.
- Permitted verification and evidence requirements.

For example, a publishing task covers persisting the approved operation, making the actual provider request, recording the remote result, reconciling uncertain success, and returning truthful status to the desktop. Returning a publication plan alone does not satisfy its acceptance criteria.

## Rust project structure

The Cargo workspace contains five crates:

| Crate | Responsibility |
|---|---|
| `creator-contracts` | Shared context, provenance, record references, monetary values, effect plans, and errors |
| `creator-cloud` | Workspaces, publishing, links, ingestion, experiments, outcomes, reporting, and governance |
| `creator-desktop-bridge` | Source revisions, direct uploads, report caching, cloud access, and reversible edits |
| `creator-web-sdk` | Rust state contracts for website initialization, interactions, sharing, conditional player observations, and optional questions |
| `creator-plan` | Local progress and mapping validation and report generation |

Every mapped runtime skeleton returns an explicit **`TaskError::NotImplemented` containing its task ID**. The browser tutorials also require the actual browser bindings and script delivery; a Rust state helper alone cannot count as an installed SDK.

## Verification and current status

The completed checks confirmed:

- All three extracted source documents match the original archive bytes.
- All 466 acceptance criteria match their mapped Rustdoc comments.
- All 90 analytics definitions have task coverage.
- The dependency graph has no cycles.
- Generated Markdown links resolve.
- Python indexing, task lookup, source lookup, search, and planning-report commands work.
- The final ZIP passes archive integrity and member-hash verification.

**Rust compilation and rustfmt verification were not performed:** this environment has no Rust toolchain, and installation was unavailable. That limitation is recorded in the verification report.

| Runtime implementation status | Tasks |
|---|---:|
| Code complete | 0 |
| Partial | 0 |
| Remaining | 58 |
| Human UAT completed | 0 |

The original **293 tickets remain a separate, unverified external gate**. No remote Jira issues, production deployments, installer publications, or application performance results are claimed.

After extracting the ZIP, start with the root README and source catalog. To inspect a complete implementation tutorial from the package root:

```bash
python3 tools/jira_index.py check
python3 tools/jira_index.py task CCP2-128 --workspace prod
```