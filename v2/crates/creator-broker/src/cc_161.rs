//! CC-161 · Define the optional local MCP adapter boundary
//! Assignment: planning/tickets/CC-161.md
//! Prerequisites: CC-154

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-161 · Define the optional local MCP adapter boundary
///
/// The retained specification permits other clients to use the same local dispatcher.
///
/// A documented optional wrapper can reuse the exact authorized broker without a second privileged execution path.
///
/// # Implementation checklist
/// - [ ] `CC-161.01` Record whether to ship the optional adapter.
/// - [ ] `CC-161.02` If enabled expose only negotiated tool schemas and authenticated local transport.
/// - [ ] `CC-161.03` Validate tool results and scopes through the same registry.
/// - [ ] `CC-161.04` Keep it off by default and independent of model connections.
/// - [ ] `CC-161.05` Test absence without impact on ordinary editing.
///
/// # Required behavior and failure handling
/// With the adapter disabled confirm all desktop flows still work. If enabled, reject an out-of-scope request and compare the error with a direct broker call.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn resolve_local_mcp_call(
    ctx: &TaskContext,
    client_id: &str,
    invocation: &ToolInvocation,
    scope: &ToolScope,
) -> Result<AuthorizedCall, Failure> {
    ctx.pending("CC-161")
}
