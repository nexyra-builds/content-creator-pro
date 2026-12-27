# CCP2-7 — Original-assignment causal experiments and honest decisions

**Issue type:** Story · **Parent Epic:** CCP2-1

## User story

As a business creator or agency operator, I need this workflow so that a business can compare frozen treatments under declared assignment and analysis rules and make a cost-aware adoption decision with visible uncertainty.

## Implementation walkthrough

Register eligibility, unit, allocation, exact treatment change, outcome window, practical threshold, guardrails and stopping rule before exposure. Persist a stable assignment transactionally and record actual delivery independently. Assemble matured outcomes over the original assigned population, preserving pending/unknown status. Compare rates or value per assigned unit; a30/70 split cannot be judged from raw outcome totals.

Run allocation, source freshness, missingness and contamination gates before a winner interpretation. Use the declared estimator and uncertainty method; do not repeatedly peek with an ordinary fixed-sample rule or quietly introduce adaptive allocation. Display inconclusive, harmful or blocked results. Website assignment does not establish the effect of an earlier social poster or a later untested campaign.

## Implementing children in context

The following tutorials are implementation owners. Consult the global dependency order; list order here is thematic, not permission to skip prerequisites.

### [CCP2-127 — Freeze experiment eligibility, treatment and analysis specifications](../tickets/CCP2-127.md)

Register an immutable experiment contract before anyone sees treatment-dependent content. The first supported causal path uses two approved website variants, stable allocation and a prespecified fixed-horizon analysis. Registration freezes the population, unit, outcome, maturity, practical threshold and guardrails; it does not declare the experiment numerically qualified or suitable for every traffic level.

Primary function: `prod/crates/creator-cloud/src/experiments/ccp2_127.rs::register_experiment_specification`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-128 — Create transactional sticky weighted experiment assignments](../tickets/CCP2-128.md)

Assign a newly eligible website unit to one approved variant using the frozen weights, then durably reuse that assignment. This task owns the race-safe relationship between eligibility, random selection and the configuration returned to the embed. The pure core receives an approved random draw and storage snapshot; randomness generation and transactional persistence belong to established runtime ports. It must never return a treatment-dependent success before assignment is committed.

Primary function: `prod/crates/creator-cloud/src/experiments/ccp2_128.rs::assign_experiment_unit`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-129 — Record actual treatment delivery, fallback and crossover](../tickets/CCP2-129.md)

Maintain the distinction between original assignment, the configuration actually delivered and any later observed failure or crossover. The ledger is an append-only account of the assigned experience, not a mechanism for moving failed treatments into control. Its records are independent of conditional provider playback observations and must be connected to the real configuration endpoint and owned browser lifecycle.

Primary function: `prod/crates/creator-cloud/src/experiments/ccp2_129.rs::record_treatment_delivery`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-130 — Assemble original-assignment cohorts and outcome maturity](../tickets/CCP2-130.md)

Assemble a reproducible outcome cohort from the original assignment ledger and authorized business records. Every assigned unit receives an explicit outcome/ascertainment state at the declared cutoff, including failures, pending follow-up and unknown linkage. The cohort is the input to both statistical estimation and measurement-quality decisions; it must never be reduced to watchers, clickers, identified purchasers or complete cases merely for convenience.

Primary function: `prod/crates/creator-cloud/src/experiments/ccp2_130.rs::assemble_outcome_cohort`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-131 — Estimate declared treatment effects and uncertainty](../tickets/CCP2-131.md)

Calculate the prespecified two-arm treatment contrast from a frozen original-assignment cohort and an approved quality result. The initial implementation supports registered fixed-horizon methods only. Return effect, uncertainty, denominator, maturity, missingness and method qualification together; a numerical value without those conditions cannot become a winner declaration or an AI causal claim.

Primary function: `prod/crates/creator-cloud/src/experiments/ccp2_131.rs::estimate_treatment_effect`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

### [CCP2-132 — Gate experiment decisions on allocation and observation quality](../tickets/CCP2-132.md)

Evaluate whether the experiment data can support the declared interpretation before computing or announcing a winner. Allocation balance, original-unit membership, delivery integrity, ascertainment, source freshness and definition consistency are separate checks with versioned outcomes. The task produces an evidence-backed quality decision, not a statement that statistical nonsignificance proves the experiment valid.

Primary function: `prod/crates/creator-cloud/src/experiments/ccp2_132.rs::evaluate_experiment_quality`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.

## Story-level integration acceptance

- Each child implements its complete tutorial, numbered criteria and actual caller/effect integration; returned plans alone are insufficient.
- Ownership and source/capture relationships remain traceable in the generated catalog; no unknown data is silently filled with fabricated success or identity.
- Durable state and actual Save/Auto-save/snapshot/restore coverage are recorded in the persistence inventory; pending external capabilities remain visibly gated.
- Status and evidence are drawn from leaf records. A Story is not added to the58-task implementation count.
- Existing relevant checks and actual manual/provider evidence are recorded without authoring new tests or claiming human UAT from automatic checks.

## Reporting and readiness

Keep code implementation, account-specific access, measured performance and human acceptance separate. Use the source decisions when older research text conflicts with current instructions. The original 293 baseline remains external and unverified.
