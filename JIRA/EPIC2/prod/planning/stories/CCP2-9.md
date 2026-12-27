# CCP2-9 — Verified customer outcomes, contribution and existing CRM nurture

**Issue type:** Story · **Parent Epic:** CCP2-1

## User story

As a business creator or agency operator, I need this workflow so that the creator sees whether interest became useful demand, collected payment and durable customer value through existing authorized business systems.

## Implementation walkthrough

Normalize authoritative source records with stable business IDs and append/correction semantics. Link existing identity only through authorized deterministic references; preserve unknown linkage and first-payer history. Keep booking, activation, deal-won, payment, renewal and refund definitions distinct. Compute receipts and contribution with explicit currency, cost, period and adjustment rules.

HubSpot mappings use actual object and association access, and one deal is not counted once for every contact. Mailchimp events target existing eligible members and preserve suppression; anonymous website activity never creates subscribers. Connector reconciliation, lag and outcome maturity must remain visible in causal cohorts and reports.

## Implementing children in context

The following tutorials are implementation owners. Consult the global dependency order; list order here is thematic, not permission to skip prerequisites.

### [CCP2-141 — Normalize authoritative business outcomes and financial corrections](../tickets/CCP2-141.md)

Turn authenticated provider business records into an append-only canonical outcome ledger and a corrected current projection. Preserve payment, booked-deal and lifecycle meanings so repeated delivery, late updates and financial reversals cannot manufacture sales. This function plans transactional writes; actual provider authentication, reads and commits must be wired through the effect executor before the feature is complete.

Primary function: `prod/crates/creator-cloud/src/outcomes/ccp2_141.rs::reconcile_business_outcome`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-142 — Link existing authorized identities to original assignments](../tickets/CCP2-142.md)

Associate existing authorized customer/account identities with the original experiment assignment through deterministic business-flow references. Keep journey attribution separate from randomized treatment identity, and retain unresolved or conflicting linkage without fingerprinting or retrospective reassignment.

Primary function: `prod/crates/creator-cloud/src/outcomes/ccp2_142.rs::link_authorized_business_identity`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-143 — Classify first-time paying customers without duplicating buyers](../tickets/CCP2-143.md)

Classify a paid outcome as belonging to a verified first-time payer, an existing payer or a customer whose prior history is unknown. The classification must count one acquired customer once while preserving separate orders, payment attempts, renewals and financial corrections.

Primary function: `prod/crates/creator-cloud/src/outcomes/ccp2_143.rs::classify_payer_history`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-144 — Track booking, trial, activation and subscription lifecycles](../tickets/CCP2-144.md)

Normalize the customer’s existing booking, trial, activation, qualification and subscription lifecycle into versioned states. Preserve the distinction between intermediate progress and paid value, and permit direct paths that skip watching or other funnel stages.

Primary function: `prod/crates/creator-cloud/src/outcomes/ccp2_144.rs::advance_customer_lifecycle`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-145 — Compute receipts, contribution and explicit campaign costs](../tickets/CCP2-145.md)

Compute reproducible net receipts, contribution and explicit campaign cost from canonical financial records. Keep observed accounting values separate from estimated incremental business effects, and preserve unknown cost, currency and observation coverage instead of presenting an invented ROI.

Primary function: `prod/crates/creator-cloud/src/outcomes/ccp2_145.rs::calculate_business_value`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-146 — Synchronize HubSpot objects, associations and approved changes](../tickets/CCP2-146.md)

Connect authorized existing HubSpot objects and associations to Nexyra’s canonical business ledger, with bounded synchronization, source reconciliation and narrowly approved property writes. Maintain customer-owned lifecycle fields and deduplicate deals across contacts rather than using CRM presence as proof of revenue.

Primary function: `prod/crates/creator-cloud/src/connectors/ccp2_146.rs::reconcile_hubspot_records`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-147 — Deliver Mailchimp events for existing eligible audience members](../tickets/CCP2-147.md)

Send narrowly approved business events to existing eligible Mailchimp audience members through a durable outbox. Preserve unsubscribe/suppression and real automation behavior; an anonymous website session, poll answer or missing member cannot create a contact or trigger acquisition outreach.

Primary function: `prod/crates/creator-cloud/src/connectors/ccp2_147.rs::advance_mailchimp_member_event`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

## Story-level integration acceptance

- Each child implements its complete tutorial, numbered criteria and actual caller/effect integration; returned plans alone are insufficient.
- Ownership and source/capture relationships remain traceable in the generated catalog; no unknown data is silently filled with fabricated success or identity.
- Durable state and actual Save/Auto-save/snapshot/restore coverage are recorded in the persistence inventory; pending external capabilities remain visibly gated.
- Status and evidence are drawn from leaf records. A Story is not added to the58-task implementation count.
- Existing relevant checks and actual manual/provider evidence are recorded without authoring new tests or claiming human UAT from automatic checks.

## Reporting and readiness

Keep code implementation, account-specific access, measured performance and human acceptance separate. Use the source decisions when older research text conflicts with current instructions. The original 293 baseline remains external and unverified.
