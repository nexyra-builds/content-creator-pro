//! CCP2-128: Create transactional sticky weighted experiment assignments.
//! Pending runtime entrypoint; see the complete tutorial before implementation.

use creator_contracts::*;

#[derive(Clone, Debug)]
pub struct AssignExperimentUnitInput {
    /// Committed ReadyForAssignment configuration with basis-point weights and eligible population.
    pub frozen_specification: Snapshot,
    /// Common initialization/consent status, permitted unit reference and pre-treatment strata.
    pub eligibility_context: Snapshot,
    /// Scoped persisted assignment for experiment/unit or the current transaction snapshot.
    pub existing_assignment: Option<Snapshot>,
    /// One unbiased integer in 0..10000 supplied by the approved randomness port only when a new eligible assignment is needed.
    pub uniform_draw: u32,
    /// Stable scoped assignment request identity.
    pub request_reference: RecordRef,
    /// Optimistic version/transaction precondition used by the executor.
    pub expected_store_revision: u64,
}

#[derive(Clone, Debug)]
pub struct AssignExperimentUnitOutput {
    /// Original unit/arm/probability/configuration/epoch/time record; effective only after commit.
    pub assignment_record: Option<Snapshot>,
    /// Approved rendition/page/CTA configuration and opaque assignment ID without private credentials.
    pub selected_public_configuration: Option<Snapshot>,
    /// Reuse, CreatePendingCommit, Ineligible or UnassignedFallback with explicit reason.
    pub assignment_disposition: String,
    /// Private/no-shared-cache assignment response policy distinct from immutable public asset caching.
    pub response_cache_policy: String,
    /// Proposed writes; no persistence is performed by this skeleton.
    pub writes: Vec<PlannedWrite>,
    /// Approved effect intents; no remote action is performed by this skeleton.
    pub effects: Vec<EffectCommand>,
}

/// # Jira CCP2-128 — Create transactional sticky weighted experiment assignments
///
/// Ticket: `prod/planning/tickets/CCP2-128.md`.
/// Parent story: `CCP2-7`; epic: `CCP2-1`.
///
/// ## Intended outcome
/// Assign a newly eligible website unit to one approved variant using the frozen weights, then durably reuse that assignment. This task owns the race-safe relationship between eligibility, random selection and the configuration returned to the embed. The pure core receives an approved random draw and storage snapshot; randomness generation and transactional persistence belong to established runtime ports. It must never return a treatment-dependent success before assignment is committed.
///
/// ## Required implementation sequence
/// 1. Evaluate eligibility before selecting a version.
/// 2. Look up the original assignment first.
/// 3. Make a weighted draw only for a new unit.
/// 4. Plan the assignment transaction.
/// 5. Return the correct configuration after commit.
/// 6. Preserve failure semantics.
/// 7. Respect return visits and permission changes.
/// 8. Connect the service and actual embed.
///
/// ## Exact acceptance criteria — match the complete Jira tutorial verbatim
/// 1. [CCP2-128-AC01] Eligibility completes before any new random selection or treatment-dependent rendering.
/// 2. [CCP2-128-AC02] The 30/70 configuration uses stored exact weights and probabilities, with an unbiased draw from the approved runtime port.
/// 3. [CCP2-128-AC03] Repeated and concurrent requests for the same declared unit resolve to one durable original assignment.
/// 4. [CCP2-128-AC04] Changing allocation does not reassign existing units or overwrite their original probabilities.
/// 5. [CCP2-128-AC05] No treatment-success response is returned before commit or reconciliation of an uncertain commit.
/// 6. [CCP2-128-AC06] Pre-assignment fallback remains explicitly unassigned; post-assignment delivery failures retain their original arm.
/// 7. [CCP2-128-AC07] Private assignment responses cannot be shared across visitors by public caching.
/// 8. [CCP2-128-AC08] The actual embed loads the committed selected rendition without first displaying an unassigned control.
///
/// ## Dependencies and end-to-end completion
/// Prerequisites: CCP2-122, CCP2-127.
/// The live embed configuration endpoint invokes assign_experiment_unit, CCP2-156 executes its atomic storage plan and the browser binding consumes only committed configuration. CCP2-129 records later rendering/fallback independently; CCP2-132 checks population allocation health without changing assignments.
///
/// ## Implementation status
/// This function is intentionally pending. Do not return fabricated success.
/// Do not author tests. Implement only the ticket-authorized logic and connections.
pub fn assign_experiment_unit(
    _input: AssignExperimentUnitInput,
    _context: &ExecutionContext,
) -> TaskResult<AssignExperimentUnitOutput> {
    // CCP2 scaffold: runtime implementation pending.
    Err(TaskError::NotImplemented { ticket: "CCP2-128" })
}
