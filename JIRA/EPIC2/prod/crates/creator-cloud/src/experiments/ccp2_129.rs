//! CCP2-129: Record actual treatment delivery, fallback and crossover.
//! Pending runtime entrypoint; see the complete tutorial before implementation.

use creator_contracts::*;

#[derive(Clone, Debug)]
pub struct RecordTreatmentDeliveryInput {
    /// Committed assignment or absent for an explicitly unassigned fallback.
    pub original_assignment: Option<Snapshot>,
    /// Request/mount/failure/recovery action with actual content/configuration, occurrence/receipt times and SDK generation.
    pub delivery_observation: Snapshot,
    /// Append-only scoped delivery facts and event identities.
    pub prior_delivery_ledger: Vec<Snapshot>,
    /// Existing supported identity associations used only to identify known conflicts.
    pub authorized_identity_context: Option<Snapshot>,
    /// Approved fallback behavior and availability/CTA rules attached to the frozen configuration.
    pub fallback_policy: Snapshot,
}

#[derive(Clone, Debug)]
pub struct RecordTreatmentDeliveryOutput {
    /// New normalized delivery fact without modification of original assignment.
    pub delivery_record: Snapshot,
    /// Requested/mounted/failed/recovered/unknown state with versioned evidence references.
    pub current_delivery_projection: Snapshot,
    /// Known configuration mismatches or crossovers with declared handling status.
    pub conflict_records: Vec<Snapshot>,
    /// OriginalAssigned or ExplicitlyUnassigned; never inferred from playback.
    pub denominator_membership: String,
    /// Proposed writes; no persistence is performed by this skeleton.
    pub writes: Vec<PlannedWrite>,
    /// Approved effect intents; no remote action is performed by this skeleton.
    pub effects: Vec<EffectCommand>,
}

/// # Jira CCP2-129 — Record actual treatment delivery, fallback and crossover
///
/// Ticket: `prod/planning/tickets/CCP2-129.md`.
/// Parent story: `CCP2-7`; epic: `CCP2-1`.
///
/// ## Intended outcome
/// Maintain the distinction between original assignment, the configuration actually delivered and any later observed failure or crossover. The ledger is an append-only account of the assigned experience, not a mechanism for moving failed treatments into control. Its records are independent of conditional provider playback observations and must be connected to the real configuration endpoint and owned browser lifecycle.
///
/// ## Required implementation sequence
/// 1. Resolve assignment before interpreting delivery.
/// 2. Normalize distinct delivery facts.
/// 3. Compare actual with assigned configuration.
/// 4. Handle repeats and out-of-order reports.
/// 5. Record known crossover without inventing identity.
/// 6. Keep the buying action usable.
/// 7. Persist projections transactionally with evidence.
/// 8. Restore and expose the operational history.
///
/// ## Exact acceptance criteria — match the complete Jira tutorial verbatim
/// 1. [CCP2-129-AC01] Assignment and actual delivery are separate records with immutable original-arm identity.
/// 2. [CCP2-129-AC02] Pre-assignment fallback is unassigned and post-assignment failure remains in its original arm.
/// 3. [CCP2-129-AC03] Container mounting is never labeled provider playback or a completed video view.
/// 4. [CCP2-129-AC04] Actual-versus-assigned configuration mismatches and authorized crossovers are explicit.
/// 5. [CCP2-129-AC05] Repeated and out-of-order callbacks do not duplicate ledger facts or erase prior failure history.
/// 6. [CCP2-129-AC06] The ordinary customer CTA remains available through the configured fallback path.
/// 7. [CCP2-129-AC07] Projection updates and evidence references are durable and version-guarded.
/// 8. [CCP2-129-AC08] The live endpoint/browser binding supplies actual delivery events and desktop diagnostics expose their limits.
///
/// ## Dependencies and end-to-end completion
/// Prerequisites: CCP2-123, CCP2-128.
/// The assignment endpoint and owned browser callback binding supply delivery facts to record_treatment_delivery through durable ingestion. CCP2-130 preserves the original population, CCP2-132 evaluates operational imbalance and CCP2-148 displays delivery diagnostics independently of conversion results.
///
/// ## Implementation status
/// This function is intentionally pending. Do not return fabricated success.
/// Do not author tests. Implement only the ticket-authorized logic and connections.
pub fn record_treatment_delivery(
    _input: RecordTreatmentDeliveryInput,
    _context: &ExecutionContext,
) -> TaskResult<RecordTreatmentDeliveryOutput> {
    // CCP2 scaffold: runtime implementation pending.
    Err(TaskError::NotImplemented { ticket: "CCP2-129" })
}
