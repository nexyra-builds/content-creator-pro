//! CC-167 · manim_create_project — Create an authored Manim project
//! Assignment: planning/tickets/CC-167.md
//! Prerequisites: CC-146, CC-154, CC-162

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-167 · manim_create_project — Create an authored Manim project
///
/// Create a versioned project for an explicitly pinned runtime. Accept arbitrary user/model-authored Python within the project. Templates and exposed parameter forms are optional. Saving code never runs it.
///
/// Create one editable, versioned scene project per authorized creation request.
///
/// # Implementation checklist
/// - [ ] `CC-167.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/5. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-167.02` Check host authorization and resource scope on each invocation. Required input fields include name, runtime_pin_id, idempotency_key.
/// - [ ] `CC-167.03` Resolve the requested runtime and validate supplied bindings.
/// - [ ] `CC-167.04` Allow blank and custom multi-file source.
/// - [ ] `CC-167.05` Initialize a recoverable immutable revision.
/// - [ ] `CC-167.06` Handle retries without cloning the project.
/// - [ ] `CC-167.07` No prescribed scene-template count or feature whitelist. Execution remains subject to declared runtime capabilities and genuine isolation.
/// - [ ] `CC-167.08` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Replay an identical creation, then change the payload under its key. Only the first creation may persist.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
#[allow(unused_variables)]
pub fn manim_create_project(
    ctx: &TaskContext,
    call: &AuthorizedCall,
    name: &str,
    pin: &RuntimePin,
    key: &IdempotencyKey,
) -> Result<AnimationManifest, Failure> {
    ctx.pending("CC-167")
}
