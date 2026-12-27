# Domain study: Measured sharing, referrals and optional nonblocking questions

## Outcome and source interpretation

Creators can measure observable referral value and learn from an optional question without fabricating completed shares or forcing visitors through a gate.

Separate share intent, copied link, browser handoff and later referred arrival. Preserve opaque root/parent link lineage and independent recipient assignment; deduplicate business credit. Referral dependence affects both the experiment design and uncertainty, so record the declared cluster/credit/window rules before claiming incremental downstream value.

The one-question panel is disabled by default, adjacent to the official player, dismissible and nonblocking. Its trigger identifies page elapsed time, media position or accumulated observed playback explicitly. Capture eligible, shown, answered, skipped and suppressed states. Evaluate poll-versus-none over all assigned units, not only responders.

## Detailed requirement owners

| Owner | Function | Dependencies |
|---|---|---|
| [CCP2-135](../../prod/planning/tickets/CCP2-135.md) | `plan_share_observation` | CCP2-119, CCP2-120, CCP2-122, CCP2-123 |
| [CCP2-136](../../prod/planning/tickets/CCP2-136.md) | `evaluate_referral_cohort` | CCP2-130, CCP2-135, CCP2-141, CCP2-142 |
| [CCP2-137](../../prod/planning/tickets/CCP2-137.md) | `advance_optional_question` | CCP2-122, CCP2-123, CCP2-127 |

## Durable-state and failure boundaries

### CCP2-135

Planned state: share_attempt_and_lineage. Actual persistence is unimplemented in this scaffold.

- Web Share unavailable or user activation expired: Return a supported fresh-gesture/copy fallback; do not record a successful handoff.
- Browser reports generic AbortError: Record the actual error category without assuming recipient choice or confirmed cancellation.

### CCP2-136

Planned state: referral_outcome_credit. Actual persistence is unimplemented in this scaffold.

- One outcome appears under several roots: Apply the frozen allocation/conservation rule and preserve ambiguity; never award the full sale repeatedly.
- Recipient identities or graph edges are missing: Keep incomplete coverage and descriptive yield; do not infer a complete network.

### CCP2-137

Planned state: optional_question_state. Actual persistence is unimplemented in this scaffold.

- Required playback clock unavailable or unapproved: Return UnknownClock/suppression with reason; never substitute page elapsed time.
- Adjacent mount point missing: Record failure and leave video/CTA operation unaffected.

## Original sources to consult

- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-042: Opaque lineage link without recipient assignment.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-043: Recipient eligibility and assignment are independent.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-045: Lineage does not remove network interference.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-045: Recipient assignment and overlap rules.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-089: Unique business-outcome credit and maturity.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-090: Eligibility and suppression with exact clock purpose gate.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — 5. KPI dictionary: denominators and interpretation: Referral yields use original assigned seed population.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — E. Sharing and measured referrals — P1: Intent, copy, handoff and arrivals are distinct.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — E. Sharing and measured referrals — P1: Measured lineage and interference-aware causal scope.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — F. Optional question — P1: Question/choice versions and respondent selection.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — 8. Optional single-question interaction: Nonblocking placement, exact clocks, immediate CTA and suppression rules.

## Completion boundary

The mapped Rust function is only the primary owner. The tutorial handoff identifies actual server, browser, desktop or provider wiring. Every acceptance criterion must be satisfied with actual implementation and relevant existing-check evidence; a source stub, plan or build is not the user outcome. Keep account approvals and human qualification honest.
