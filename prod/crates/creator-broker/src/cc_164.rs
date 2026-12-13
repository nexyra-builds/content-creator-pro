//! CC-164 · manim_read_selection — Read authorized editor context
//! Assignment: planning/tickets/CC-164.md
//! Prerequisites: CC-146, CC-154

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-164 · manim_read_selection — Read authorized editor context
///
/// Read the current authorized timeline selection, selected clips, project settings and available asset metadata. No whole-library scan or source-media upload is implied.
///
/// Return the precise allowed selection and available asset metadata without attaching the entire recording.
///
/// # Implementation checklist
/// - [ ] `CC-164.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/2. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-164.02` Check host authorization and resource scope on each invocation. Required input fields include timeline_id.
/// - [ ] `CC-164.03` Resolve timeline and optional selection against live authorization.
/// - [ ] `CC-164.04` Return range, rate, shape and target settings.
/// - [ ] `CC-164.05` Limit asset details to the requested, permitted context.
/// - [ ] `CC-164.06` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Select 18–25 seconds, change timelines and reject the stale selection without leaking another project.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
#[allow(unused_variables)]
pub fn manim_read_selection(
    ctx: &TaskContext,
    call: &AuthorizedCall,
    timeline_id: &str,
) -> Result<Selection, Failure> {
    ctx.pending("CC-164")
}
