//! CCP2-119: Register verified domains and versioned customer destinations.
//! Pending runtime entrypoint; see the complete tutorial before implementation.

use creator_contracts::*;

#[derive(Clone, Debug)]
pub struct PlanDestinationRegistrationInput {
    /// Authorized workspace/client administrator for the customer site.
    pub actor: Snapshot,
    /// Register/update/revoke site/domain/path, canonical URL, intended embed locations and direct-route requirements.
    pub destination_intent: Snapshot,
    /// Existing site/public ID, verified domain, allowed destination rules, lifecycle and revision.
    pub current_registration: Option<Snapshot>,
    /// Actual supported domain-control verification result and evidence time from the trusted executor.
    pub verification_observation: Option<Snapshot>,
    /// Allowed URL schemes/origins/ports, path/tag policy, verification freshness and disabled-route behavior.
    pub routing_policy: Snapshot,
}

#[derive(Clone, Debug)]
pub struct PlanDestinationRegistrationOutput {
    /// PendingVerification, Verified, Conflict, Rejected, Expired or Revoked.
    pub registration_state: String,
    /// Stable workspace/client site identity; public site ID is nonprivileged.
    pub site_reference: RecordRef,
    /// Normalized canonical target and explicit route constraints with verification provenance.
    pub destination_version: Snapshot,
    /// Exact reviewed customer origins for SDK/player configuration, not a universal wildcard.
    pub allowed_embed_origins: Vec<String>,
    /// Proposed writes; no persistence is performed by this skeleton.
    pub writes: Vec<PlannedWrite>,
    /// Approved effect intents; no remote action is performed by this skeleton.
    pub effects: Vec<EffectCommand>,
}

/// # Jira CCP2-119 — Register verified domains and versioned customer destinations
///
/// Ticket: `prod/planning/tickets/CCP2-119.md`.
/// Parent story: `CCP2-5`; epic: `CCP2-1`.
///
/// ## Intended outcome
/// Register customer-controlled domains and versioned destinations used by promotional links and website embeds. A shortlink must resolve to an approved customer page, not an arbitrary redirect supplied by a requester. Domain ownership/control evidence, allowed scheme/host/path behavior, site identity and lifecycle are distinct from publication approval. The pure function evaluates the registration intent and verification observations; the real executor performs supported ownership checks and the settings UI exposes unresolved state. Preserve a direct-destination route for providers such as Product Hunt.
///
/// ## Required implementation sequence
/// 1. Normalize the destination with a URL parser.
/// 2. Bind the site to the correct tenant/client.
/// 3. Perform supported control verification.
/// 4. Define allowed routing and query behavior.
/// 5. Bind embed configuration to allowed origins.
/// 6. Version updates and revocations.
/// 7. Wire settings, resolver and restore.
///
/// ## Exact acceptance criteria — match the complete Jira tutorial verbatim
/// 1. [CCP2-119-AC01] Only authorized workspace/client actors can register or change a customer destination.
/// 2. [CCP2-119-AC02] URL validation uses exact normalized origin/path rules and prevents arbitrary requester-selected redirects.
/// 3. [CCP2-119-AC03] Domain control is established by actual supported verification evidence, not URL possession alone.
/// 4. [CCP2-119-AC04] Public site IDs are separate from private device/provider credentials.
/// 5. [CCP2-119-AC05] Destination changes create immutable versions with explicit historical linkage.
/// 6. [CCP2-119-AC06] Direct-product destinations remain available without forced shortening.
/// 7. [CCP2-119-AC07] SDK/embed configuration uses the verified origin and never claims automatic page injection or iframe DOM control.
/// 8. [CCP2-119-AC08] Settings, resolver and restore consume committed verification/lifecycle state and expose unresolved gates.
///
/// ## Dependencies and end-to-end completion
/// Prerequisites: CCP2-101.
/// Connect ownership verification effects, customer settings, approved manifest creation, link resolution and SDK configuration. Completion requires actual verification-state wiring and honest install/readiness states; a URL allowlist DTO is not a verified customer-site integration.
///
/// ## Implementation status
/// This function is intentionally pending. Do not return fabricated success.
/// Do not author tests. Implement only the ticket-authorized logic and connections.
pub fn plan_destination_registration(
    _input: PlanDestinationRegistrationInput,
    _context: &ExecutionContext,
) -> TaskResult<PlanDestinationRegistrationOutput> {
    // CCP2 scaffold: runtime implementation pending.
    Err(TaskError::NotImplemented { ticket: "CCP2-119" })
}
