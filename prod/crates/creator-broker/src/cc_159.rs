//! CC-159 · Connect Ollama and an installed Qwen model
//! Assignment: planning/tickets/CC-159.md
//! Prerequisites: CC-157

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-159 · Connect Ollama and an installed Qwen model
///
/// A local endpoint can offer multiple inference locations and models with different tool support.
///
/// A user can select a compatible installed model and refine scenes offline with preserved history.
///
/// # Implementation checklist
/// - [ ] `CC-159.01` Discover models at the selected endpoint.
/// - [ ] `CC-159.02` Qualify native chat or supported compatible requests.
/// - [ ] `CC-159.03` Retain multi-turn context locally.
/// - [ ] `CC-159.04` Detect cloud execution even through a local service.
/// - [ ] `CC-159.05` Validate tool arguments and fall back to manual preview for unsupported actions.
/// - [ ] `CC-159.06` Report actual memory and loading failures.
///
/// # Required behavior and failure handling
/// Run a supported local model with network disconnected. Attempt a cloud-backed alias under local-only policy and confirm rejection without source loss.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn request_ollama_scene_turn(
    ctx: &TaskContext,
    profile: &ConnectionProfile,
    shared: &SharedContext,
) -> Result<ProviderTurn, Failure> {
    ctx.pending("CC-159")
}
