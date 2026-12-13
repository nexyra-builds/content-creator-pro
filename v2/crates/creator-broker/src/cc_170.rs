//! CC-170 · manim_discover_scenes — Discover dynamic scenes in an isolated worker
//! Assignment: planning/tickets/CC-170.md
//! Prerequisites: CC-149, CC-150, CC-151, CC-154, CC-169

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-170 · manim_discover_scenes — Discover dynamic scenes in an isolated worker
///
/// Run explicitly requested project-module imports or scene factories in an isolated worker and register renderable scene IDs. This supports imported/generated scene classes that static discovery cannot resolve. It executes Python and is never a read-only inspection.
///
/// Register executable or factory-generated scenes within a pinned isolated worker.
///
/// # Implementation checklist
/// - [ ] `CC-170.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/8. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-170.02` Check host authorization and resource scope on each invocation. Required input fields include project_id, revision, entrypoints, resource_budget_profile_id, idempotency_key.
/// - [ ] `CC-170.03` Use explicit entrypoints and a resource profile.
/// - [ ] `CC-170.04` Track asynchronous discovery by job ID.
/// - [ ] `CC-170.05` Persist a replay locator containing file, factory, parameters and scene key.
/// - [ ] `CC-170.06` Re-resolve at the same pin without passing Python objects to the host.
/// - [ ] `CC-170.07` Module-export discovery may return imported or dynamically created scene classes. Factory discovery calls the named project function with JSON data and accepts its mapping of stable scene keys to supported scene classes/factories. Validate engine compatibility in the worker.
/// - [ ] `CC-170.08` Persist a host-owned replay locator containing the entrypoint file ID, source revision, export/factory name, factory parameters/hash and stable returned scene key. The render worker resolves that locator again under the same pin. Never serialize executable Python objects into the host process.
/// - [ ] `CC-170.09` If the source/runtime changes or replay no longer resolves the registered scene key, reject the render and require rediscovery instead of silently selecting another scene.
/// - [ ] `CC-170.10` Poll manim_job_status for the completed discovery receipt and registered scene IDs. Genuine OS isolation and declared resource budgets are mandatory. Static scanning is not an execution sandbox.
/// - [ ] `CC-170.11` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Change a factory output or its pin and require rediscovery. Ensure no fallback to a different class.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
#[allow(unused_variables)]
pub fn manim_discover_scenes(
    ctx: &TaskContext,
    call: &AuthorizedCall,
    source: &AnimationRevision,
    entrypoints: &[SceneFileId],
    budget_id: &str,
    key: &IdempotencyKey,
) -> Result<JobHandle, Failure> {
    ctx.pending("CC-170")
}
