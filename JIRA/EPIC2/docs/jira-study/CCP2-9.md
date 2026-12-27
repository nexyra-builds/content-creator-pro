# Domain study: Verified customer outcomes, contribution and existing CRM nurture

## Outcome and source interpretation

The creator sees whether interest became useful demand, collected payment and durable customer value through existing authorized business systems.

Normalize authoritative source records with stable business IDs and append/correction semantics. Link existing identity only through authorized deterministic references; preserve unknown linkage and first-payer history. Keep booking, activation, deal-won, payment, renewal and refund definitions distinct. Compute receipts and contribution with explicit currency, cost, period and adjustment rules.

HubSpot mappings use actual object and association access, and one deal is not counted once for every contact. Mailchimp events target existing eligible members and preserve suppression; anonymous website activity never creates subscribers. Connector reconciliation, lag and outcome maturity must remain visible in causal cohorts and reports.

## Detailed requirement owners

| Owner | Function | Dependencies |
|---|---|---|
| [CCP2-141](../../prod/planning/tickets/CCP2-141.md) | `reconcile_business_outcome` | CCP2-101, CCP2-104, CCP2-124, CCP2-126 |
| [CCP2-142](../../prod/planning/tickets/CCP2-142.md) | `link_authorized_business_identity` | CCP2-101, CCP2-128, CCP2-141 |
| [CCP2-143](../../prod/planning/tickets/CCP2-143.md) | `classify_payer_history` | CCP2-141, CCP2-142 |
| [CCP2-144](../../prod/planning/tickets/CCP2-144.md) | `advance_customer_lifecycle` | CCP2-141, CCP2-142 |
| [CCP2-145](../../prod/planning/tickets/CCP2-145.md) | `calculate_business_value` | CCP2-141, CCP2-143, CCP2-144 |
| [CCP2-146](../../prod/planning/tickets/CCP2-146.md) | `reconcile_hubspot_records` | CCP2-104, CCP2-105, CCP2-141, CCP2-142 |
| [CCP2-147](../../prod/planning/tickets/CCP2-147.md) | `advance_mailchimp_member_event` | CCP2-104, CCP2-105, CCP2-141, CCP2-142, CCP2-144 |

## Durable-state and failure boundaries

### CCP2-141

Planned state: business_outcome_event and business_outcome_projection. Actual persistence is unimplemented in this scaffold.

- Provider event repeats after acknowledgement loss: Return the existing accepted identity and schedule no second financial effect.
- Refund arrives before its payment: Retain it unresolved and request the parent; do not fabricate the original receipt.

### CCP2-142

Planned state: authorized_identity_assertion and assignment_outcome_link. Actual persistence is unimplemented in this scaffold.

- No deterministic correlation reference: Keep the record anonymous or pending; count outcome totals independently without inventing a treatment link.
- One account appears under conflicting visitor assignments: Record contamination/ambiguity under the declared policy; never attribute the purchase to whichever arm appears favorable.

### CCP2-143

Planned state: payer_classification_history. Actual persistence is unimplemented in this scaffold.

- Connector import begins after the customer may have paid: Mark history incomplete and classification Unknown; never equate earliest imported with first-ever.
- Multiple account references point to one business customer: Use only the supported canonical mapping; preserve unresolved merges for review instead of summing duplicate acquisitions.

### CCP2-144

Planned state: lifecycle_assertion, lifecycle_projection and milestone_history. Actual persistence is unimplemented in this scaffold.

- Attended event lacks qualification evidence: Report attended and qualification unknown; do not invent a qualified meeting.
- Cancellation is requested for a future date: Preserve requested and effective states separately and derive paid-active only from the declared rule.

### CCP2-145

Planned state: financial_reporting_policy, cost_ledger and value_projection. Actual persistence is unimplemented in this scaffold.

- FX rate or currency scale is unavailable: Keep native-currency totals and mark the converted measure incomplete.
- A refund is represented by multiple connector messages: Count the economic adjustment once while retaining delivery/revision history.

### CCP2-146

Planned state: hubspot_connection_mapping, sync_checkpoint and object_revision. Actual persistence is unimplemented in this scaffold.

- Required scope/property/plan capability is unavailable: Mark the affected mapping blocked, retain completed coverage and ask the creator to reconnect or choose supported scope.
- Write response is lost after possible success: Reconcile the actual object before resending; surface uncertainty when remote state cannot be determined.

### CCP2-147

Planned state: mailchimp_member_event_outbox and nurture_state. Actual persistence is unimplemented in this scaffold.

- Member is unknown, unsubscribed or suppressed: Do not create/subscribe/send; retain a scoped ineligible reason.
- Connection expires before dispatch: Pause and request supported reconnection without dropping the logical operation record.

## Original sources to consult

- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ## 5. KPI dictionary: denominators and interpretation: New-paying-customer metric and original experiment population.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ## 5. KPI dictionary: denominators and interpretation: Value per original assigned unit, acquisition cost and causal effect boundaries.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### Common event envelope: Scoped identifiers and null-with-reason relationships.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### Experiment rules: Original assignment preservation and cross-device handling.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### G. Buying and customer lifecycle — P0 for the selected paid path; P1 for additional paths: Authoritative outcome states, corrections, monetary identity and deduplication.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### G. Buying and customer lifecycle — P0 for the selected paid path; P1 for additional paths: Business-specific lifecycle states and evidence.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### G. Buying and customer lifecycle — P0 for the selected paid path; P1 for additional paths: Currency, adjustments, cost allocation and first-payer evidence.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### G. Buying and customer lifecycle — P0 for the selected paid path; P1 for additional paths: New/existing/unknown classification and history coverage.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### H. CRM and existing nurture — P1: Authorized nurture-state mapping and separate follow-up experiments.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — ### H. CRM and existing nurture — P1: Authorized records and capability-dependent canonical mapping.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 11. Existing CRM and nurture, without new capture forms: Connector verification and authoritative reconciliation.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 11. Existing CRM and nurture, without new capture forms: Queues, provider-specific callback validation, deduplication and scope checks.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 13. Premium economics are hypotheses to test: Measured cost/value, actual versus forecast economics.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ## 2. Whose work should improve?: Different service, software and product customer jobs.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### HubSpot: Ordinary objects, stages, associations and approved property mapping.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### Identity without new capture flows: Supported existing backend identity only; anonymous traffic remains anonymous.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — ### Mailchimp: Existing eligible audience members, actual automation entitlements and suppression.

## Completion boundary

The mapped Rust function is only the primary owner. The tutorial handoff identifies actual server, browser, desktop or provider wiring. Every acceptance criterion must be satisfied with actual implementation and relevant existing-check evidence; a source stub, plan or build is not the user outcome. Keep account approvals and human qualification honest.
