//! CC-160 · Connect a self-hosted vLLM endpoint
//! Assignment: planning/tickets/CC-160.md
//! Prerequisites: CC-157

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-160 · Connect a self-hosted vLLM endpoint
///
/// A compatible API alone cannot prove the selected chat template, model and parser produce supported calls.
///
/// Model discovery, generation and typed tool calls work against a qualified server configuration.
///
/// # Implementation checklist
/// - [ ] `CC-160.01` Configure endpoint, credential and model.
/// - [ ] `CC-160.02` Probe template and tool parser behavior.
/// - [ ] `CC-160.03` Normalize streaming and validated structured arguments.
/// - [ ] `CC-160.04` Qualify a structured-action fallback or expose code-only support.
/// - [ ] `CC-160.05` Enforce server scope and context policy.
/// - [ ] `CC-160.06` Cancel stale requests and preserve revisions.
///
/// # Required behavior and failure handling
/// Exercise valid and invalid parser configurations and a server disconnect during tool generation. Only valid calls may reach the broker.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn request_vllm_scene_turn(
    ctx: &TaskContext,
    profile: &ConnectionProfile,
    shared: &SharedContext,
) -> Result<ProviderTurn, Failure> {
    ctx.pending("CC-160")
}
