//! CC-165 · manim_inspect_project — Inspect an animation project
//! Assignment: planning/tickets/CC-165.md
//! Prerequisites: CC-146, CC-154

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-165 · manim_inspect_project — Inspect an animation project
///
/// Read the animation project manifest and file inventory at an immutable revision, including engine pin, asset bindings and hashes. Imported Python is not executed.
///
/// Make an immutable project inventory available to the selected assistant.
///
/// # Implementation checklist
/// - [ ] `CC-165.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/3. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-165.02` Check host authorization and resource scope on each invocation. Required input fields include project_id.
/// - [ ] `CC-165.03` Return source revision, runtime and asset bindings.
/// - [ ] `CC-165.04` Expose file identities and hashes with the correct page behavior.
/// - [ ] `CC-165.05` Separate reading a manifest from importing a Python scene.
/// - [ ] `CC-165.06` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Inspect a project with import side effects and verify none run. Deny foreign project IDs.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
#[allow(unused_variables)]
pub fn manim_inspect_project(
    ctx: &TaskContext,
    call: &AuthorizedCall,
    project_id: &str,
    revision: Option<Revision>,
) -> Result<AnimationManifest, Failure> {
    ctx.pending("CC-165")
}
