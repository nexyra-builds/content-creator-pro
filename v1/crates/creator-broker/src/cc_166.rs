//! CC-166 · manim_read_files — Read authorized project files
//! Assignment: planning/tickets/CC-166.md
//! Prerequisites: CC-154, CC-165

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-166 · manim_read_files — Read authorized project files
///
/// Read source/configuration text or return host-managed binary references from an immutable project revision. Address existing files by host-issued file IDs.
///
/// Read chosen text or binary references from a known revision without exposing unrelated paths.
///
/// # Implementation checklist
/// - [ ] `CC-166.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/4. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-166.02` Check host authorization and resource scope on each invocation. Required input fields include project_id, revision, files.
/// - [ ] `CC-166.03` Bind file IDs to the requested revision.
/// - [ ] `CC-166.04` Honor text selection and binary reference semantics.
/// - [ ] `CC-166.05` Preserve Unicode and reject mismatched hashes or unauthorized resources.
/// - [ ] `CC-166.06` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Try one allowed module and one sibling-project file. The forbidden file must never appear in the response.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
#[allow(unused_variables)]
pub fn manim_read_files(
    ctx: &TaskContext,
    call: &AuthorizedCall,
    source: &AnimationRevision,
    files: &[SceneFileId],
) -> Result<Vec<SceneFile>, Failure> {
    ctx.pending("CC-166")
}
