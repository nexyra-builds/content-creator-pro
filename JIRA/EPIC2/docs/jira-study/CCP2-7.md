# Domain study: Original-assignment causal experiments and honest decisions

## Outcome and source interpretation

A business can compare frozen treatments under declared assignment and analysis rules and make a cost-aware adoption decision with visible uncertainty.

Register eligibility, unit, allocation, exact treatment change, outcome window, practical threshold, guardrails and stopping rule before exposure. Persist a stable assignment transactionally and record actual delivery independently. Assemble matured outcomes over the original assigned population, preserving pending/unknown status. Compare rates or value per assigned unit; a30/70 split cannot be judged from raw outcome totals.

Run allocation, source freshness, missingness and contamination gates before a winner interpretation. Use the declared estimator and uncertainty method; do not repeatedly peek with an ordinary fixed-sample rule or quietly introduce adaptive allocation. Display inconclusive, harmful or blocked results. Website assignment does not establish the effect of an earlier social poster or a later untested campaign.

## Detailed requirement owners

| Owner | Function | Dependencies |
|---|---|---|
| [CCP2-127](../../prod/planning/tickets/CCP2-127.md) | `register_experiment_specification` | CCP2-106, CCP2-109, CCP2-124 |
| [CCP2-128](../../prod/planning/tickets/CCP2-128.md) | `assign_experiment_unit` | CCP2-122, CCP2-127 |
| [CCP2-129](../../prod/planning/tickets/CCP2-129.md) | `record_treatment_delivery` | CCP2-123, CCP2-128 |
| [CCP2-130](../../prod/planning/tickets/CCP2-130.md) | `assemble_outcome_cohort` | CCP2-128, CCP2-129, CCP2-141, CCP2-142 |
| [CCP2-131](../../prod/planning/tickets/CCP2-131.md) | `estimate_treatment_effect` | CCP2-127, CCP2-130, CCP2-132 |
| [CCP2-132](../../prod/planning/tickets/CCP2-132.md) | `evaluate_experiment_quality` | CCP2-127, CCP2-128, CCP2-129, CCP2-130 |

## Durable-state and failure boundaries

### CCP2-127

Planned state: experiment_specification. Actual persistence is unimplemented in this scaffold.

- Active experiment content or analysis definition changes: Require a new configuration/experiment version and explicit cohort transition; preserve original assignments.
- Unsupported adaptive/sequential/network analysis requested: Return an unsupported-method blocker, not a mislabeled ordinary A/B result.

### CCP2-128

Planned state: experiment_assignment_ledger. Actual persistence is unimplemented in this scaffold.

- Concurrent refreshes assign the same unit: Unique storage constraint chooses one original record; all successful responses reuse it.
- Randomness port unavailable or draw invalid: Do not select a default treatment; return unassigned fallback with a diagnostic.

### CCP2-129

Planned state: treatment_delivery_ledger. Actual persistence is unimplemented in this scaffold.

- Client reports content different from assigned revision: Record mismatch and actual observed configuration; keep the original arm.
- Late or repeated failure callback: Deduplicate the event and apply versioned projection rules without losing historical evidence.

### CCP2-130

Planned state: original_assignment_outcome_cohort. Actual persistence is unimplemented in this scaffold.

- Business record cannot be linked to an original unit: Keep it in authorized unmatched-outcome reporting; do not force it into an arm.
- Connector is stale after the nominal outcome end: Mark pending/unknown ascertainment and prevent a mature claim.

### CCP2-131

Planned state: experiment_effect_result. Actual persistence is unimplemented in this scaffold.

- An arm has zero assigned units: Return insufficient-data status with undefined rate/effect interval.
- Control outcome is zero: Report absolute effect and relative effect unavailable; no infinite uplift headline.

### CCP2-132

Planned state: experiment_quality_snapshot. Actual persistence is unimplemented in this scaffold.

- Expected probability or allocation epoch is missing: Block allocation interpretation; do not infer the intended ratio from observed counts.
- Mismatch procedure lacks numerical qualification: Return Unavailable/qualification blocker rather than treating absence of a computed alert as a pass.

## Original sources to consult

- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-023: Analysis specification fields.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-025: Sticky weighted assignment.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-028: Rendered configuration is not playback proof.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-031: Outcome windows and event-time maturity.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-033: Versioned result fields.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-076: Sample-ratio mismatch against configured probabilities.
- `Nexyra_Analytics_Capture_Catalog.csv` — ANA-077: Instrumentation balance distinct from behavioral equality.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — 5. KPI dictionary: denominators and interpretation: Original assigned N and explicit outcome definitions.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — 5. KPI dictionary: denominators and interpretation: Rates/value per original assigned unit and treatment-minus-control effect.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — C. Experiment records — P0: Assignment, delivery, fallback and conflicts are separate records.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — C. Experiment records — P0: Eligibility and assignment ledger.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — C. Experiment records — P0: Frozen experiment specification and allocation.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — Experiment rules: Allocation, missingness and invalid-result handling.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — Experiment rules: Population, unit, outcomes, stopping and guardrails.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — Experiment rules: Prespecified horizon, multiplicity, guardrails and cost-aware adoption.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — Incomplete outcomes: Binary unknown-outcome bounds and maturity.
- `Nexyra_Analytics_and_Causal_Measurement_Specification.md` — J. Measurement health — P0: Coverage, telemetry balance and source freshness.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — Server-assigned video variants and weighted allocation: All-assigned analysis and preserved missingness.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — Server-assigned video variants and weighted allocation: Persist before rendering, stable units, exact configured probabilities and fallback semantics.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — Server-assigned video variants and weighted allocation: Stable assignment and immutable rendition configuration.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — Server-assigned video variants and weighted allocation: Unassigned fallback and post-assignment failure have different denominator treatment.
- `Nexyra_Premium_Video_Research_and_Product_Blueprint.md` — Server-assigned video variants and weighted allocation: Unequal allocation, sample planning and sequential limits.

## Completion boundary

The mapped Rust function is only the primary owner. The tutorial handoff identifies actual server, browser, desktop or provider wiring. Every acceptance criterion must be satisfied with actual implementation and relevant existing-check evidence; a source stub, plan or build is not the user outcome. Keep account approvals and human qualification honest.
