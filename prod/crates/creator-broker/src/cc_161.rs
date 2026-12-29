//! CC-161 · Define the optional local MCP adapter boundary
//! Assignment: planning/tickets/CC-161.md
//! Prerequisites: CC-154

use crate::cc_154::{Host, authorize_animation_call};
use creator_contracts::{Failure, TaskContext, domain::ToolInvocation};
use serde_json::Value;

/// CC-161. Supplied only by an authenticated local transport. A model or
/// connection profile cannot enable MCP or claim a peer identity.
pub struct LocalSession<'a> {
    pub peer: &'a str,
    pub negotiated: &'a [String],
    pub grant_id: &'a str,
}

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
///
/// Shipping decision for 0.3: no MCP listener or automatic start. None is
/// disabled. A future local wrapper may only narrow the existing grant.
pub fn resolve_local_mcp_call(
    ctx: &TaskContext,
    host: &Host<'_>,
    session: Option<&LocalSession<'_>>,
    request: Option<(&ToolInvocation, &Value)>,
) -> Result<Value, Failure> {
    let local = session.ok_or(Failure::Unavailable("Local MCP transport is disabled"))?;
    if local.peer.is_empty()
        || local.peer != host.principal
        || local.grant_id != host.scope.grant_id
    {
        return Err(Failure::Invalid("Unauthenticated local session"));
    }
    let scope = creator_contracts::domain::ToolScope {
        grant_id: host.scope.grant_id.clone(),
        expiry: host.scope.expiry,
        allowed_tools: host
            .scope
            .allowed_tools
            .iter()
            .filter(|name| local.negotiated.contains(name))
            .cloned()
            .collect(),
        files: host
            .scope
            .files
            .iter()
            .map(|file| creator_contracts::domain::SceneFileId(file.0.clone()))
            .collect(),
    };
    authorize_animation_call(
        ctx,
        &Host {
            scope: &scope,
            ..*host
        },
        request,
    )
}
