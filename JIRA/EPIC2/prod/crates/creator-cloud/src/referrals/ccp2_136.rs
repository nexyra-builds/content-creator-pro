//! CCP2-136: Aggregate referred outcomes using declared interference rules.
//! Pending runtime entrypoint; see the complete tutorial before implementation.

use creator_contracts::*;

#[derive(Clone, Debug)]
pub struct EvaluateReferralCohortInput {
    /// Frozen seed unit/cluster definition, generation/window scope, recipient policy, credit rule and allowed inference method.
    pub referral_design: Snapshot,
    /// All original assigned seed units including those with no observed share.
    pub original_seed_cohort: Snapshot,
    /// Observed scoped edges, arrival references, repeat/overlap/unknown indicators and independent recipient assignments.
    pub lineage_records: Vec<Snapshot>,
    /// Authorized deduplicated customer/payment records with effective time and maturity.
    pub verified_business_outcomes: Vec<Snapshot>,
    /// Linkage/source gaps and event-time watermarks across the declared referral horizon.
    pub observation_coverage: Snapshot,
    /// Specific qualified interference-aware design/estimator evidence; absent means descriptive output only.
    pub inference_qualification: Option<Snapshot>,
}

#[derive(Clone, Debug)]
pub struct EvaluateReferralCohortOutput {
    /// Observed attempts/arrivals/outcomes/value and yields per original seed with coverage and windows.
    pub referral_projection: Snapshot,
    /// Unique business-object credits across roots under the frozen rule.
    pub credit_ledger: Vec<Snapshot>,
    /// Overlap, known self/repeat referral, cluster/recipient contamination and incomplete network coverage.
    pub dependency_diagnostics: Snapshot,
    /// DescriptiveOnly, DesignBlocked, PendingMaturity or QualifiedDesignReady; no implicit independence grant.
    pub causal_readiness: String,
    /// Proposed writes; no persistence is performed by this skeleton.
    pub writes: Vec<PlannedWrite>,
    /// Approved effect intents; no remote action is performed by this skeleton.
    pub effects: Vec<EffectCommand>,
}

/// # Jira CCP2-136 — Aggregate referred outcomes using declared interference rules
///
/// Ticket: `prod/planning/tickets/CCP2-136.md`.
/// Parent story: `CCP2-8`; epic: `CCP2-1`.
///
/// ## Intended outcome
/// Evaluate measured referral outcomes with explicit lineage coverage, business deduplication and a declared experimental design. Produce useful observational referral yield even when network causality cannot be established, but do not analyze dependent recipients as independent original randomized units. The function keeps seed-level effects, recipient-page experiments and accounting credit separate.
///
/// ## Required implementation sequence
/// 1. Freeze the referral question and denominator.
/// 2. Validate the observed graph.
/// 3. Separate seed and recipient assignments.
/// 4. Join only authorized business outcomes.
/// 5. Apply the prespecified credit rule.
/// 6. Apply windows and maturation.
/// 7. Gate causal interpretation on actual design.
/// 8. Persist lineage, credit and evidence versions.
///
/// ## Exact acceptance criteria — match the complete Jira tutorial verbatim
/// 1. [CCP2-136-AC01] Referral yields retain every original seed unit, including units without observed share activity.
/// 2. [CCP2-136-AC02] Observed lineage is scope-checked, acyclic and explicitly incomplete where evidence is absent.
/// 3. [CCP2-136-AC03] Seed and recipient experiment assignments remain distinct and unchanged by referral credit.
/// 4. [CCP2-136-AC04] Business outcomes are deduplicated and total credit per economic outcome obeys the frozen conservation rule.
/// 5. [CCP2-136-AC05] Generation, follow-up and maturity use declared effective-time rules and source coverage.
/// 6. [CCP2-136-AC06] Direct and referral accounting are not added as independent revenue for the same sale.
/// 7. [CCP2-136-AC07] Causal referral claims require a specific supported interference-aware design and numerical qualification.
/// 8. [CCP2-136-AC08] Unsupported design, missing coverage or traversal truncation produces explicit descriptive/blocked status.
///
/// ## Dependencies and end-to-end completion
/// Prerequisites: CCP2-130, CCP2-135, CCP2-141, CCP2-142.
/// CCP2-135 supplies observed routes/edges and the business tasks supply authoritative outcomes. evaluate_referral_cohort returns source-labeled projections to CCP2-148 and permission-filtered evidence to CCP2-149; a separately supported referral inference worker is required before any causal-referral result can be released.
///
/// ## Implementation status
/// This function is intentionally pending. Do not return fabricated success.
/// Do not author tests. Implement only the ticket-authorized logic and connections.
pub fn evaluate_referral_cohort(
    _input: EvaluateReferralCohortInput,
    _context: &ExecutionContext,
) -> TaskResult<EvaluateReferralCohortOutput> {
    // CCP2 scaffold: runtime implementation pending.
    Err(TaskError::NotImplemented { ticket: "CCP2-136" })
}
