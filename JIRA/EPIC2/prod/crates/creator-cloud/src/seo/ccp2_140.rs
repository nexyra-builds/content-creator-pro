//! CCP2-140: Produce evidence-labeled search demand and topic candidates.
//! Pending runtime entrypoint; see the complete tutorial before implementation.

use creator_contracts::*;

#[derive(Clone, Debug)]
pub struct ProposeSearchTopicsInput {
    /// Compatible authorized aggregate snapshots with property/grain/window/source coverage.
    pub search_reports: Vec<Snapshot>,
    /// Versioned technical discovery findings and actual evidence from CCP2-138.
    pub page_health: Vec<Snapshot>,
    /// Creator-approved product/service, audience question, offer, buying stage and claims/proof limits.
    pub business_brief: Snapshot,
    /// Original creator videos/transcripts/features and existing customer-page references with source revisions.
    pub content_inventory: Vec<Snapshot>,
    /// Versioned relevance taxonomy, compatible cohort rules, configured priority components and practical output limits.
    pub prioritization_policy: Snapshot,
    /// Previously proposed/accepted/rejected topics and observed evaluation history.
    pub prior_candidates: Vec<Snapshot>,
}

#[derive(Clone, Debug)]
pub struct ProposeSearchTopicsOutput {
    /// Specific buyer question, proposed video outline/demo/proof/CTA, exact supporting evidence and missing evidence.
    pub topic_candidates: Vec<Snapshot>,
    /// Transparent component scores/rules and data coverage, not a causal or virality score.
    pub priority_explanations: Vec<Snapshot>,
    /// Appropriate next comparison and business outcome, keeping SEO monitoring separate from website experiments.
    pub evaluation_plans: Vec<Snapshot>,
    /// Diagnostic/Hypothesis for topic proposals; never Experimental solely from search patterns.
    pub evidence_grade: EvidenceGrade,
    /// Proposed writes; no persistence is performed by this skeleton.
    pub writes: Vec<PlannedWrite>,
    /// Approved effect intents; no remote action is performed by this skeleton.
    pub effects: Vec<EffectCommand>,
}

/// # Jira CCP2-140 — Produce evidence-labeled search demand and topic candidates
///
/// Ticket: `prod/planning/tickets/CCP2-140.md`.
/// Parent story: `CCP2-10`; epic: `CCP2-1`.
///
/// ## Intended outcome
/// Turn permitted aggregate search demand and the creator's actual offer/content inventory into specific next-video topics and discovery repairs. The output is an evidence-labeled editorial hypothesis, not proof that a query causes purchases or that a new video will rank. Use deterministic, reviewable prioritization inputs and preserve missing search coverage; the AI recommendation service may later explain or draft the candidate within the approved evidence contract.
///
/// ## Required implementation sequence
/// 1. Select compatible search evidence.
/// 2. Normalize queries without inventing users.
/// 3. Match questions to the approved business brief.
/// 4. Separate technical repair from content opportunity.
/// 5. Rank candidates transparently.
/// 6. Draft an exact content proposal.
/// 7. Attach an appropriate evaluation plan.
/// 8. Persist candidate and feedback lineage.
///
/// ## Exact acceptance criteria — match the complete Jira tutorial verbatim
/// 1. [CCP2-140-AC01] Candidates use compatible aggregate search scope/time/grain and retain incomplete-query coverage.
/// 2. [CCP2-140-AC02] Grouping and priority components are versioned and inspectable rather than opaque causal/virality scores.
/// 3. [CCP2-140-AC03] Each candidate addresses an approved product/service buyer question and supported claims.
/// 4. [CCP2-140-AC04] Technical discoverability defects are distinguished from missing or ineffective content.
/// 5. [CCP2-140-AC05] Proposed edits name real source intervals or explicitly require new material; no timecode is invented.
/// 6. [CCP2-140-AC06] Search patterns produce Diagnostic/Hypothesis evidence, not individual query-to-buyer or causal ranking claims.
/// 7. [CCP2-140-AC07] The evaluation plan distinguishes website business-outcome experiments from aggregate SEO monitoring.
/// 8. [CCP2-140-AC08] Candidate feedback and later results remain linked to the exact evidence/content revisions, including rejected or inconclusive ideas.
///
/// ## Dependencies and end-to-end completion
/// Prerequisites: CCP2-121, CCP2-138, CCP2-139.
/// The topic worker invokes propose_search_topics with authorized search/page/original-content snapshots. CCP2-149/150 may present and elaborate the evidence-labeled proposal, CCP2-151 applies approved source edits, and CCP2-152 links actual creator decisions and later evaluations. A ranked topic list alone is not evidence of increased sales.
///
/// ## Implementation status
/// This function is intentionally pending. Do not return fabricated success.
/// Do not author tests. Implement only the ticket-authorized logic and connections.
pub fn propose_search_topics(
    _input: ProposeSearchTopicsInput,
    _context: &ExecutionContext,
) -> TaskResult<ProposeSearchTopicsOutput> {
    // CCP2 scaffold: runtime implementation pending.
    Err(TaskError::NotImplemented { ticket: "CCP2-140" })
}
