# CCP2-6 — Provenance-aware ingestion and conditional player evidence

**Issue type:** Story · **Parent Epic:** CCP2-1

## User story

As a business creator or agency operator, I need this workflow so that the service receives bounded, attributable observations and prevents data from being reused beyond its actual collection and analysis permissions.

## Implementation walkthrough

Validate a canonical envelope before accepting a batch, deduplicate by stable event/source identities, and retain correction lineage without counting replays twice. Schema evolution requires explicit migration and quarantine, with source and consent classifications preserved. Provider-player collection additionally requires a precise approved use profile before raw capture, derivation, joining or export.

Independent website observations remain lower-trust than authorized business outcomes. Store occurrence time and receipt time separately. For conditional media-position mapping, carry sample age, rate, discontinuity and alignment uncertainty into any source interval; reject unsupported precision. A matching sentence and click remain an observation that can motivate an experiment.

## Implementing children in context

The following tutorials are implementation owners. Consult the global dependency order; list order here is thematic, not permission to skip prerequisites.

### [CCP2-124 — Normalize canonical event envelopes and source classifications](../tickets/CCP2-124.md)

Create the canonical admission contract shared by independent website events, publication records, authorized business outcomes and separately restricted provider observations. The core validates one source record against a versioned schema and authenticated source context, minimizes its data and returns a typed normalized envelope or explicit rejection. It establishes provenance and scope but does not substitute for downstream permission decisions, durable batch admission or provider verification.

Primary function: `prod/crates/creator-cloud/src/events/ccp2_124.rs::normalize_event_envelope`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-125 — Ingest bounded event batches with durable deduplication](../tickets/CCP2-125.md)

Implement durable, bounded admission of already classified event batches. Return a per-record result only after the database transaction establishes accepted, replayed, conflicted or rejected state. Network delivery is at least once; the unique source/event contract prevents a retry from producing another accepted fact. Keep browser observations distinct from authoritative business events and protect customer page responsiveness when the analytics service is overloaded.

Primary function: `prod/crates/creator-cloud/src/events/ccp2_125.rs::admit_event_batch`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-126 — Enforce schema evolution, correction lineage and quarantine](../tickets/CCP2-126.md)

Implement explicit schema evolution and correction lineage for the event ledger. A changed interpretation must remain traceable to the original source record and schema; invalid or unknown inputs enter a scoped quarantine with bounded retention. Reprocessing is an authorized, versioned operation, not an opportunity to change experimental denominators or overwrite inconvenient outcomes.

Primary function: `prod/crates/creator-cloud/src/events/ccp2_126.rs::reconcile_event_schema`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-133 — Enforce exact player-data collection and use permissions](../tickets/CCP2-133.md)

Enforce a separate exact-purpose permission decision for provider-player data. Technical availability of a YouTube callback is not authorization to store it, derive retention, join it to business outcomes or export it to an AI service. The SDK and cloud consumers must evaluate the same versioned permission profile, defaulting to disabled when evidence is absent, expired or incompatible. Independent owned-page CTA measurement remains a separate data path.

Primary function: `prod/crates/creator-web-sdk/src/player/ccp2_133.rs::evaluate_player_collection_permission`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-134 — Map permitted player observations to source intervals with uncertainty](../tickets/CCP2-134.md)

Translate permitted official player observations into an uncertainty-aware relationship with the exact source rendition. Support interval coverage for a conditional video watch/rewatch/skip visualization only where the exact derivation is authorized. Keep gaps, sampled-time limitations and mapping ambiguity visible, and never infer attention or sentence-level causation. The browser binding must supply verified player-instance callbacks; the delivered skeleton performs none of this at runtime.

Primary function: `prod/crates/creator-web-sdk/src/player/ccp2_134.rs::map_permitted_player_observation`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

## Story-level integration acceptance

- Each child implements its complete tutorial, numbered criteria and actual caller/effect integration; returned plans alone are insufficient.
- Ownership and source/capture relationships remain traceable in the generated catalog; no unknown data is silently filled with fabricated success or identity.
- Durable state and actual Save/Auto-save/snapshot/restore coverage are recorded in the persistence inventory; pending external capabilities remain visibly gated.
- Status and evidence are drawn from leaf records. A Story is not added to the58-task implementation count.
- Existing relevant checks and actual manual/provider evidence are recorded without authoring new tests or claiming human UAT from automatic checks.

## Reporting and readiness

Keep code implementation, account-specific access, measured performance and human acceptance separate. Use the source decisions when older research text conflicts with current instructions. The original 293 baseline remains external and unverified.
