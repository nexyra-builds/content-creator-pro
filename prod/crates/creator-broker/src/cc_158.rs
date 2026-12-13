//! CC-158 · Connect the OpenAI API to the local animation broker
//! Assignment: planning/tickets/CC-158.md
//! Prerequisites: CC-157

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-158 · Connect the OpenAI API to the local animation broker
///
/// Users can optionally supply their own API key for scene generation and refinement.
///
/// A compatible Responses API model can receive authorized inputs and return typed tool calls without key exposure.
///
/// # Implementation checklist
/// - [ ] `CC-158.01` Explain external API billing.
/// - [ ] `CC-158.02` Send only approved context.
/// - [ ] `CC-158.03` Map supported schemas, streamed call IDs and tool results.
/// - [ ] `CC-158.04` Validate all arguments through the Rust broker.
/// - [ ] `CC-158.05` Retain edit history after timeout, rate limit and cancellation.
/// - [ ] `CC-158.06` Disable image review without negotiated vision.
///
/// # Required behavior and failure handling
/// Generate a draft, force a malformed tool call and simulate an expired key. Verify zero partial file writes and successful manual continuation.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn request_openai_scene_turn(
    ctx: &TaskContext,
    profile: &ConnectionProfile,
    shared: &SharedContext,
) -> Result<ProviderTurn, Failure> {
    ctx.pending("CC-158")
}
