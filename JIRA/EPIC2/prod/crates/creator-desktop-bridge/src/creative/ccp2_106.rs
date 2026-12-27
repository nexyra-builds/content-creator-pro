//! CCP2-106: Register immutable approved creative and campaign revisions.
//! Pending runtime entrypoint; see the complete tutorial before implementation.

use creator_contracts::*;

#[derive(Clone, Debug)]
pub struct PrepareCreativeRegistrationInput {
    /// Frozen local project identity, revision, source assets and export manifest references.
    pub project_revision: Snapshot,
    /// Business product/service, intended audience, buyer question, offer/pricing version, desired outcome and destination reference.
    pub campaign_intent: Snapshot,
    /// Poster/crop/icon, headline, description, CTA, alt description and rendition references selected by the creator.
    pub creative_fields: Snapshot,
    /// Previously registered campaign/creative revisions and cloud IDs for replay/version decisions.
    pub existing_registration: Option<Snapshot>,
    /// Stable registration intent ID tied to the frozen local revision.
    pub operation_id: String,
}

#[derive(Clone, Debug)]
pub struct PrepareCreativeRegistrationOutput {
    /// Immutable normalized business context and version.
    pub campaign_revision: Snapshot,
    /// Immutable four-element creative package with source/rendition relationships.
    pub creative_revision: Snapshot,
    /// Static/source assets that Save/history must retain to reproduce the approved package.
    pub required_asset_references: Vec<RecordRef>,
    /// Prepared, Registered, Conflict or MissingAsset; cloud registration is not implied by preparation.
    pub registration_state: String,
    /// Proposed writes; no persistence is performed by this skeleton.
    pub writes: Vec<PlannedWrite>,
    /// Approved effect intents; no remote action is performed by this skeleton.
    pub effects: Vec<EffectCommand>,
}

/// # Jira CCP2-106 — Register immutable approved creative and campaign revisions
///
/// Ticket: `prod/planning/tickets/CCP2-106.md`.
/// Parent story: `CCP2-3`; epic: `CCP2-1`.
///
/// ## Intended outcome
/// Register immutable campaign, offer and creative revisions from the desktop so publication and experimentation can refer to exact authored content. The campaign names the business goal and destination; the creative revision records the poster, title, description, CTA and full-video rendition separately. Preserve source-to-render lineage rather than treating a video GUID as the entire campaign. The pure bridge prepares cloud registration and local persistence plans, while the existing project Save/Auto-save/history path must retain the authored fields and required static assets.
///
/// ## Required implementation sequence
/// 1. Freeze the local authored state.
/// 2. Normalize business context.
/// 3. Version the four promotional components.
/// 4. Preserve source and export lineage.
/// 5. Prepare idempotent cloud registration.
/// 6. Integrate project persistence.
/// 7. Wire review and downstream consumers.
///
/// ## Exact acceptance criteria — match the complete Jira tutorial verbatim
/// 1. [CCP2-106-AC01] Campaign business context, video rendition and promotional creative have separate stable identities.
/// 2. [CCP2-106-AC02] Poster, title, description and CTA changes create immutable component/combination revisions.
/// 3. [CCP2-106-AC03] A registration uses a frozen committed project/export revision.
/// 4. [CCP2-106-AC04] Identical retries cannot create duplicate cloud registrations.
/// 5. [CCP2-106-AC05] All authored fields and required static assets participate in documented Save, Auto-save, history and restore paths.
/// 6. [CCP2-106-AC06] Missing assets and stale exports block publication readiness with actionable reasons.
/// 7. [CCP2-106-AC07] Desktop review and downstream approval reference the exact registered creative revision.
/// 8. [CCP2-106-AC08] No audience annotation is interpreted as a discovered visitor identity.
///
/// ## Dependencies and end-to-end completion
/// Prerequisites: CCP2-101.
/// Connect the existing project persistence, export manifest and Creative view through the desktop bridge; use the shared cloud executor for registration acknowledgement. Publication and experiment callers must consume the immutable references. A serialized DTO alone is not end-to-end completion.
///
/// ## Implementation status
/// This function is intentionally pending. Do not return fabricated success.
/// Do not author tests. Implement only the ticket-authorized logic and connections.
pub fn prepare_creative_registration(
    _input: PrepareCreativeRegistrationInput,
    _context: &ExecutionContext,
) -> TaskResult<PrepareCreativeRegistrationOutput> {
    // CCP2 scaffold: runtime implementation pending.
    Err(TaskError::NotImplemented { ticket: "CCP2-106" })
}
