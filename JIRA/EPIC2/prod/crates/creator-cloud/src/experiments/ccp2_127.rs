//! CCP2-127: Freeze experiment eligibility, treatment and analysis specifications.
//! Pending runtime entrypoint; see the complete tutorial before implementation.

use creator_contracts::*;

#[derive(Clone, Debug)]
pub struct RegisterExperimentSpecificationInput {
    /// Hypothesis, exact treatment diff, population/unit, two variants, allocation basis points, primary outcome, horizon and stopping plan.
    pub draft_specification: Snapshot,
    /// Scoped immutable creative/rendition/page/CTA versions and required host availability states.
    pub approved_revisions: Vec<Snapshot>,
    /// Versioned qualifying event, authority, identity scope, currency/value rules and observation window.
    pub outcome_definitions: Vec<Snapshot>,
    /// Supported fixed-horizon binary/value estimators, prerequisites, multiplicity and qualification status.
    pub method_registry: Snapshot,
    /// Prior experiment version and whether any unit has already been assigned.
    pub existing_specification: Option<Snapshot>,
    /// Creator approval of the exact experiment and business objective.
    pub approval_reference: RecordRef,
}

#[derive(Clone, Debug)]
pub struct RegisterExperimentSpecificationOutput {
    /// Immutable configuration including allocation, policy/method versions and deterministic digest.
    pub frozen_specification: Snapshot,
    /// Draft, ReadyForAssignment or Blocked with explicit unmet gates.
    pub registration_state: String,
    /// Concrete missing rendition, outcome, authority, power or analysis-contract requirements.
    pub blocking_reasons: Vec<String>,
    /// New immutable experiment configuration identity.
    pub configuration_reference: RecordRef,
    /// Proposed writes; no persistence is performed by this skeleton.
    pub writes: Vec<PlannedWrite>,
    /// Approved effect intents; no remote action is performed by this skeleton.
    pub effects: Vec<EffectCommand>,
}

/// # Jira CCP2-127 — Freeze experiment eligibility, treatment and analysis specifications
///
/// Ticket: `prod/planning/tickets/CCP2-127.md`.
/// Parent story: `CCP2-7`; epic: `CCP2-1`.
///
/// ## Intended outcome
/// Register an immutable experiment contract before anyone sees treatment-dependent content. The first supported causal path uses two approved website variants, stable allocation and a prespecified fixed-horizon analysis. Registration freezes the population, unit, outcome, maturity, practical threshold and guardrails; it does not declare the experiment numerically qualified or suitable for every traffic level.
///
/// ## Required implementation sequence
/// 1. Define the question and estimand.
/// 2. Freeze the exact treatments.
/// 3. Validate allocation using exact weights.
/// 4. Declare outcomes and ascertainment.
/// 5. Select a supported analysis and stopping plan.
/// 6. Prespecify exclusions and interactions.
/// 7. Commit the reviewed configuration immutably.
/// 8. Expose feasibility and qualification honestly.
///
/// ## Exact acceptance criteria — match the complete Jira tutorial verbatim
/// 1. [CCP2-127-AC01] The experiment freezes a business question, target population, randomization unit and exact treatment difference before assignment.
/// 2. [CCP2-127-AC02] Two positive allocation weights sum to 10000 and retain their configuration/epoch identity.
/// 3. [CCP2-127-AC03] One primary outcome, its authoritative source, maturity window and missingness semantics are explicitly bound.
/// 4. [CCP2-127-AC04] A supported fixed-horizon method, practical threshold, guardrails and power assumptions are recorded before exposure.
/// 5. [CCP2-127-AC05] Post-treatment behavior cannot define primary eligibility.
/// 6. [CCP2-127-AC06] An assigned configuration cannot be edited in place; changed treatment/analysis produces an explicit new version.
/// 7. [CCP2-127-AC07] Unsupported statistical designs and unqualified numerical methods remain visible blockers.
/// 8. [CCP2-127-AC08] Assignment readiness is published only after durable reviewed configuration and required rendition availability.
///
/// ## Dependencies and end-to-end completion
/// Prerequisites: CCP2-106, CCP2-109, CCP2-124.
/// The desktop experiment editor submits the reviewed specification and displays readiness/blockers. CCP2-128 reads only committed configurations, CCP2-130 assembles the declared outcome population, and CCP2-132/131 apply the frozen quality/analysis contracts. Optional referral/player/SEO capabilities are not prerequisites for the ordinary independent website paid-outcome path.
///
/// ## Implementation status
/// This function is intentionally pending. Do not return fabricated success.
/// Do not author tests. Implement only the ticket-authorized logic and connections.
pub fn register_experiment_specification(
    _input: RegisterExperimentSpecificationInput,
    _context: &ExecutionContext,
) -> TaskResult<RegisterExperimentSpecificationOutput> {
    // CCP2 scaffold: runtime implementation pending.
    Err(TaskError::NotImplemented { ticket: "CCP2-127" })
}
