//! CCP2-105: Validate adapter capabilities, provider schemas and access gates.
//! Pending runtime entrypoint; see the complete tutorial before implementation.

use creator_contracts::*;

#[derive(Clone, Debug)]
pub struct EvaluateDestinationCapabilityInput {
    /// Verified provider/account connection revision, granted scopes, roles and credential reference.
    pub connection: Snapshot,
    /// Reviewed adapter version, transport, schema/endpoint references, supported operations and policy evidence.
    pub adapter_manifest: Snapshot,
    /// Specific format, destination behavior, schedule mode and asset requirements requested by the approved workflow.
    pub requested_operation: Snapshot,
    /// Actual discovery/account-role/tool-schema/entitlement observations with source and freshness.
    pub provider_observations: Vec<Snapshot>,
    /// Evaluation time used for evidence freshness and expiry.
    pub observed_at_utc: i64,
}

#[derive(Clone, Debug)]
pub struct EvaluateDestinationCapabilityOutput {
    /// Supported, Unsupported, ApprovalRequired or AccountDependent; the scaffold enum is a contract, not approval evidence.
    pub capability_state: CapabilityState,
    /// Operation-specific decisions, limits, outbound route, account/schema versions and evidence references.
    pub capability_snapshot: Snapshot,
    /// Actionable access/schema/format blockers for the creator and scheduler.
    pub blocking_reasons: Vec<String>,
    /// Policy-defined revalidation deadline; absence must not mean perpetual permission.
    pub valid_until_utc: Option<String>,
    /// Proposed writes; no persistence is performed by this skeleton.
    pub writes: Vec<PlannedWrite>,
    /// Approved effect intents; no remote action is performed by this skeleton.
    pub effects: Vec<EffectCommand>,
}

/// # Jira CCP2-105 — Validate adapter capabilities, provider schemas and access gates
///
/// Ticket: `prod/planning/tickets/CCP2-105.md`.
/// Parent story: `CCP2-4`; epic: `CCP2-1`.
///
/// ## Intended outcome
/// Create the capability decision used before showing a destination as publishable. A capability is specific to a reviewed adapter version, provider account, requested operation and evidence date. Separate image publication, outbound-link location, thumbnail control, scheduling, public URL retrieval, video hosting and player-data uses. The result must explain Unsupported, ApprovalRequired and AccountDependent states instead of treating possession of credentials as universal API access. This contract supports both conventional APIs and official MCP while preventing schema drift from silently changing an approved post.
///
/// ## Required implementation sequence
/// 1. Define capability dimensions independently.
/// 2. Load reviewed schema and policy evidence.
/// 3. Evaluate the connected account.
/// 4. Evaluate the selected media and destination.
/// 5. Freeze a reviewable capability snapshot.
/// 6. Handle drift without silently widening scope.
/// 7. Connect UI, queue and effect boundaries.
///
/// ## Exact acceptance criteria — match the complete Jira tutorial verbatim
/// 1. [CCP2-105-AC01] Capability decisions are operation-, adapter-version- and account-specific.
/// 2. [CCP2-105-AC02] Image publication never implies a verified clickable customer-page route.
/// 3. [CCP2-105-AC03] Missing approval, schema or account entitlement is surfaced without fabricated support.
/// 4. [CCP2-105-AC04] API and MCP routes use reviewed actual schema evidence rather than guessed provider operations.
/// 5. [CCP2-105-AC05] Every approval manifest records the capability/connection revision used for preflight.
/// 6. [CCP2-105-AC06] Execution revalidates changed or stale access and blocks incompatible mutations.
/// 7. [CCP2-105-AC07] Destination UI and scheduler consume the same machine-readable capability decision.
/// 8. [CCP2-105-AC08] Native social audience analytics remain outside the adapter capability set.
///
/// ## Dependencies and end-to-end completion
/// Prerequisites: CCP2-104.
/// The connection registry supplies account evidence; publication preview and scheduler consume the result; the executor performs reviewed discovery reads and rejects stale mutations. This ticket is complete only when those paths share the same persisted capability decision and show real unresolved gates honestly.
///
/// ## Implementation status
/// This function is intentionally pending. Do not return fabricated success.
/// Do not author tests. Implement only the ticket-authorized logic and connections.
pub fn evaluate_destination_capability(
    _input: EvaluateDestinationCapabilityInput,
    _context: &ExecutionContext,
) -> TaskResult<EvaluateDestinationCapabilityOutput> {
    // CCP2 scaffold: runtime implementation pending.
    Err(TaskError::NotImplemented { ticket: "CCP2-105" })
}
