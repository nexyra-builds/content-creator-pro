# Domain study: Provenance-aware ingestion and conditional player evidence

## Outcome and source interpretation

The service receives bounded, attributable observations and prevents data from being reused beyond its actual collection and analysis permissions.

Validate a canonical envelope before accepting a batch, deduplicate by stable event/source identities, and retain correction lineage without counting replays twice. Schema evolution requires explicit migration and quarantine, with source and consent classifications preserved. Provider-player collection additionally requires a precise approved use profile before raw capture, derivation, joining or export.

Independent website observations remain lower-trust than authorized business outcomes. Store occurrence time and receipt time separately. For conditional media-position mapping, carry sample age, rate, discontinuity and alignment uncertainty into any source interval; reject unsupported precision. A matching sentence and click remain an observation that can motivate an experiment.

## Detailed requirement owners

| Owner | Function | Dependencies |
|---|---|---|
| [CCP2-124](../../prod/planning/tickets/CCP2-124.md) | `normalize_event_envelope` | CCP2-101 |
| [CCP2-125](../../prod/planning/tickets/CCP2-125.md) | `admit_event_batch` | CCP2-124 |
| [CCP2-126](../../prod/planning/tickets/CCP2-126.md) | `reconcile_event_schema` | CCP2-124 |
| [CCP2-133](../../prod/planning/tickets/CCP2-133.md) | `evaluate_player_collection_permission` | CCP2-104, CCP2-105, CCP2-157 |
| [CCP2-134](../../prod/planning/tickets/CCP2-134.md) | `map_permitted_player_observation` | CCP2-121, CCP2-129, CCP2-133 |

## Durable-state and failure boundaries

### CCP2-124

Planned state: canonical_schema_registry. Actual persistence is unimplemented in this scaffold.

- Browser claims a collected payment or privileged source class: Reject the authority mismatch; retain only a non-sensitive admission diagnostic.
- Unknown or future schema: Return QuarantineRequired with registry/version references and no guessed normalization.

### CCP2-125

Planned state: event_admission_ledger. Actual persistence is unimplemented in this scaffold.

- Concurrent duplicate arrives after snapshot read: Database unique constraint selects the existing receipt; executor reloads and resolves equivalence before responding.
- Store commit times out: Report uncertain/retryable status; query the stable request/event receipts before replaying effects.

### CCP2-126

Planned state: schema_correction_quarantine. Actual persistence is unimplemented in this scaffold.

- Unknown migration path: Keep the record quarantined; never infer compatible field meanings.
- Correction points across tenant/client or creates a cycle: Reject the correction edge and retain a scoped diagnostic.

### CCP2-133

Planned state: player_use_permission. Actual persistence is unimplemented in this scaffold.

- Permission profile absent or expired: Keep the capability disabled and return a concrete evidence requirement.
- Collection is allowed but CRM/LLM join is not: Permit only the named collection use; deny the combined query/export without repackaging the data.

### CCP2-134

Planned state: permitted_player_interval. Actual persistence is unimplemented in this scaffold.

- Sample crosses seeking/buffering/background gap: Break continuity and keep missing coverage; never extrapolate through it.
- Rendition or transcript version mismatch: Return mapping unavailable until the exact frozen map is supplied.

## Original sources to consult

- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-001: Canonical record contract for all capture families.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-035: Permission evidence, exact use and expiry.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-038: No causal responsibility from nearby words.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-071: Purpose-specific enforcement before downstream use.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-073: Delivery deduplication preserves genuinely distinct events.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-073: Replay and correction identities.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-075: Schema and referential integrity diagnostics.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — Common event envelope: Identity, time, scope, provenance, quality and unknown references.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — Common event envelope: Schema/source object versions and correction history.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — Common event envelope: Stable identity and source object versions.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — D. Video playback and transcript proximity — CONDITIONAL: Provider-origin collection, derivation and joins remain separately gated.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — D. Video playback and transcript proximity — CONDITIONAL: Signal/mapping permission and combined timing budget.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — G. Buying and customer lifecycle — P0 for the selected paid path; P1 for additional paths: Corrections and multiple financial adjustments remain distinct.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — J. Measurement health — P0: Duplicates, gaps, late events and quality.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — J. Measurement health — P0: Schema and relationship validation.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — Conditional ±2-second mapping: Freshness, continuity and exact published revision.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — One SDK and adapter contract across destinations: Conditional interval maps with missing coverage.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — One SDK and adapter contract across destinations: Owned-page baseline versus selected provider data.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — Service responsiveness and resilience: Bounded queues, durable ingestion and honest freshness.

## Completion boundary

The mapped Rust function is only the primary owner. The tutorial handoff identifies actual server, browser, desktop or provider wiring. Every acceptance criterion must be satisfied with actual implementation and relevant existing-check evidence; a source stub, plan or build is not the user outcome. Keep account approvals and human qualification honest.
