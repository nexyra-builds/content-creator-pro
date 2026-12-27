# Phase 2 architecture and executable boundaries

This is an implementation scaffold. Rust domain entrypoints intentionally return a typed pending error. The working index/planning tools organize requirements; no HTTP server, publisher, browser SDK, model call or payment integration is operating in this artifact.

## Workspace responsibilities

| Crate | Responsibility | Actual scaffold behavior |
|---|---|---|
| `creator-contracts` | Immutable context, provenance, record references, monetary values, write/effect plans and explicit errors | Types and pending-result contract only. |
| `creator-cloud` | Workspace/connection decisions, publication, links, events, experiments, business outcomes, reports and governance | Mapped pending functions. No listeners or provider calls. |
| `creator-desktop-bridge` | Frozen local revisions, direct YouTube upload planning, report cache and reversible edit integration | Mapped pending functions. Existing desktop app is not included. |
| `creator-web-sdk` | Consent/configuration and owned-DOM/player/share/poll state decisions | Rust state-core skeleton; real DOM/WASM bindings and script delivery remain part of owning tutorials. |
| `creator-plan` | Validate local progress/mapping metadata and render a register/checklist/ownership map | Functional preparation tooling; it is not a runtime feature or a remote Jira connector. |

Rust-only state cores do not themselves install browser JavaScript, publish a post or apply a desktop edit. Each owning task's handoff specifies its real caller and effect boundary. The effect executor must perform approved I/O with durable records; a returned command is not a success receipt.

## Data and effect flow

```mermaid
flowchart TD
  Desktop["Desktop revision and approval"] --> Upload["Direct YouTube upload"]
  Desktop --> Cloud["Cloud plans and durable outbox"]
  Cloud --> Social["Supported image/link publication"]
  Social --> Site["Customer page and official embed"]
  Upload --> Site
  Site --> Events["Independent event ledger"]
  Business["Existing authorized business records"] --> Outcomes["Mature outcome cohorts"]
  Events --> Outcomes
  Outcomes --> Decision["Experiment and exact edit proposal"]
  Decision --> Desktop
```

No video bytes pass through the cloud's static-image staging or analytics stores. Provider upload authorization must respect the actual supported model; this design does not assume a special upload-only token exists.

## Functional core and durable effects

Each task receives an immutable input snapshot and `ExecutionContext`. Its eventual result describes typed output, writes with expected revisions and approved external effects. The runtime commits intent before a provider request, records its outcome and reconciles uncertain success. A version conflict is distinct from a retryable transport failure; a timed-out publish may already exist remotely. See CCP2-110/111/156.

The generic `Snapshot` value preserves schema and revision while this package avoids committing to unverified provider-specific structs. Every tutorial defines the fields and semantics it consumes. During implementation, strengthen domain records according to the owning tutorial and record schema migration; do not replace meaningful fields with arbitrary unvalidated JSON. Money uses signed integral minor units plus currency/scale, not floating-point currency arithmetic.

Source class and permitted-use context survive ingestion, derivation and projection. Independent website outcomes, search aggregates, provider observations and creator source material are not interchangeable. Permissions apply before a join or model export, not only at the UI.

## Persistence and service components

Use a durable transactional control store for workspace, configuration, assignment, outbox and business ledger state; an object store may hold static posters and evidence artifacts. The tutorials define logical records and transaction boundaries. A particular database, queue, HTTP runtime or secret manager must be integrated under its owning task with versioned configuration. No unused external dependencies are preselected in this source-only scaffold.

Indexes and cached reports must be rebuildable from versioned authoritative records. Preserve assignment at creation, record actual delivery separately, and never turn a missing outcome into zero. Original source files and paid desktop state must be recoverable by the documented save/restore paths.

## Resource and latency behavior

Bound batch bytes, queue length, in-flight effects, retry budget, per-tenant work and CPU workers. Stream source files and batches where relevant; use revision-keyed caches and cancellation. Expensive source analysis, statistical aggregation and model calls belong off the interaction path. Parallelize independent work only when ownership and ordering permit it.

The source proposes p95 under 100 ms for the service's own redirect processing and under 10 s from accepted independent event to refreshed report at declared load. These are proposed budgets excluding network/customer-page/provider delays. This package has no achieved performance measurements. See the original blueprint section12 and CCP2-158 for the evidence required before a claim.

