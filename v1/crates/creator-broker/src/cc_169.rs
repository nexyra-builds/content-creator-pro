//! CC-169 · manim_list_scenes — Discover scene candidates without execution
//! Assignment: planning/tickets/CC-169.md
//! Prerequisites: CC-154, CC-165

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-169 · manim_list_scenes — Discover scene candidates without execution
///
/// Scan project syntax and registered scene metadata without importing Python modules. Static discovery may be incomplete. Unresolved inheritance or dynamic factories require isolated runtime validation.
///
/// List static scene candidates without executing imports or factories.
///
/// # Implementation checklist
/// - [ ] `CC-169.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/7. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-169.02` Check host authorization and resource scope on each invocation. Required input fields include project_id, revision.
/// - [ ] `CC-169.03` Parse the requested revision statically.
/// - [ ] `CC-169.04` Read registered metadata and flag incomplete discovery.
/// - [ ] `CC-169.05` Return structured syntax locations without loading modules.
/// - [ ] `CC-169.06` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Scan a scene containing import side effects and a factory. The static candidate list must never claim to be exhaustive or run the factory.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
#[allow(unused_variables)]
pub fn manim_list_scenes(
    ctx: &TaskContext,
    call: &AuthorizedCall,
    source: &AnimationRevision,
) -> Result<SceneInventory, Failure> {
    ctx.pending("CC-169")
}
