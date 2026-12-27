# Domain study: Immutable source creative, transcript mapping and direct video hosting

## Outcome and source interpretation

A creator approves a frozen local revision, maps its transcript/features to exported renditions, and uploads video directly to the selected YouTube account.

Treat source files, export revisions, promotional images and uploaded rendition references as different objects. Preserve source-to-export interval mapping across trims, cuts and rate changes. The direct upload flow records acknowledged progress and resumes from authoritative provider state. Upload acceptance is distinct from provider processing and actual embed availability. The cloud may hold metadata and poster assets, never the full video stream.

Trace a desktop revision from approval through export metadata, resumable transfer, processing reconciliation and the hosted reference used by an experiment. Preserve earlier revisions and explicitly handle replaced, unavailable or rejected hosted assets. The source feature registry supports exact future edits without assuming any derived feature caused a sale.

## Detailed requirement owners

| Owner | Function | Dependencies |
|---|---|---|
| [CCP2-106](../../prod/planning/tickets/CCP2-106.md) | `prepare_creative_registration` | CCP2-101 |
| [CCP2-108](../../prod/planning/tickets/CCP2-108.md) | `advance_youtube_upload` | CCP2-103, CCP2-104, CCP2-105, CCP2-106 |
| [CCP2-109](../../prod/planning/tickets/CCP2-109.md) | `reconcile_youtube_rendition` | CCP2-108 |
| [CCP2-121](../../prod/planning/tickets/CCP2-121.md) | `map_source_features` | CCP2-106 |

## Durable-state and failure boundaries

### CCP2-106

Planned state: campaign_creative_revision_v1. Actual persistence is unimplemented in this scaffold.

- Referenced poster or source asset is missing: Return MissingAsset and block publication preparation while preserving authored text.
- Local project changes during registration: Keep the frozen intent stable; offer a new revision for subsequent edits.

### CCP2-108

Planned state: desktop_youtube_upload_v1. Actual persistence is unimplemented in this scaffold.

- Local export changes during transfer: Stop and require a new rendition/session decision; never splice incompatible bytes.
- Connection drops after a chunk was sent: Query acknowledged progress before retrying the chunk.

### CCP2-109

Planned state: hosted_rendition_availability_v1. Actual persistence is unimplemented in this scaffold.

- Provider processing remains pending: Keep waiting with bounded reconciliation and a visible observation time.
- Video becomes private, restricted or removed: Disable readiness and present the appropriate unavailable reason without deleting history.

### CCP2-121

Planned state: rendition_source_map. Actual persistence is unimplemented in this scaffold.

- Source/export revision disagreement: Return RevisionMismatch and no planned writes; require the caller to reload the frozen export.
- Unsupported transition or timing curve: Preserve the interval as unmapped/ambiguous while allowing valid neighboring spans to remain identified.

## Original sources to consult

- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-005: Original transcript timing and corrections.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-006: Source-to-output edit manifest.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### Creative and business-context registry — P0: Immutable offer, creative and source context
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — Creative and business-context registry — P0: Source timing, content structure and treatment provenance.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 12. Where Rust and local computation earn their place: Bounded local media orchestration
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 12. Where Rust and local computation earn their place: Source revisions and edit manifests
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 5. Publication and scheduling without a media server: Direct desktop upload and resumable transfer
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 5. Publication and scheduling without a media server: Processing and availability before promotion
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### First end-to-end demonstration: A/B renditions uploaded to creator account
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### First end-to-end demonstration: Verified hosted A/B variants
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### Lifecycle and failure handling: Replacement and removal semantics
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### The website is the destination: Four promotional elements and separate origin/embed identities
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — Conditional ±2-second mapping: Mapping must bind to the exact rendition and preserve uncertainty.

## Completion boundary

The mapped Rust function is only the primary owner. The tutorial handoff identifies actual server, browser, desktop or provider wiring. Every acceptance criterion must be satisfied with actual implementation and relevant existing-check evidence; a source stub, plan or build is not the user outcome. Keep account approvals and human qualification honest.
