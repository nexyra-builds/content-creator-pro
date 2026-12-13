//! CC-176 · manim_propose_dependencies — Propose app-managed dependency changes
//! Assignment: planning/tickets/CC-176.md
//! Prerequisites: CC-148, CC-154, CC-165

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-176 · manim_propose_dependencies — Propose app-managed dependency changes
///
/// Record a dependency request and proposed pinned lockfile change. Never install packages, run a shell, fetch a user-supplied URL, or modify a runtime implicitly. Existing authorization may cover the proposal. The host decides the next app-managed step.
///
/// Produce a reviewable dependency proposal separate from installation.
///
/// # Implementation checklist
/// - [ ] `CC-176.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/14. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-176.02` Check host authorization and resource scope on each invocation. Required input fields include project_id, revision, requests, idempotency_key.
/// - [ ] `CC-176.03` Resolve the immutable project and request set.
/// - [ ] `CC-176.04` Describe pinned lock changes with source and hashes.
/// - [ ] `CC-176.05` Preserve the current runtime while the host manager evaluates the request.
/// - [ ] `CC-176.06` Reject implicit fetching or shell execution.
/// - [ ] `CC-176.07` The separate host dependency manager must enforce exact pins, hashes, provenance and applicable authorization before installing. It creates a new runtime pin. It never changes the pin used by a running job.
/// - [ ] `CC-176.08` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Propose an untrusted dependency and verify no network call, package installation or active pin mutation occurs.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
#[allow(unused_variables)]
pub fn manim_propose_dependencies(
    ctx: &TaskContext,
    call: &AuthorizedCall,
    source: &AnimationRevision,
    requests: &[DependencyRequest],
    key: &IdempotencyKey,
) -> Result<DependencyProposal, Failure> {
    ctx.pending("CC-176")
}
