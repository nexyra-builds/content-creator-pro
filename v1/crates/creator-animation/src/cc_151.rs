//! CC-151 · Confine authored scenes in a signed macOS helper
//! Assignment: planning/tickets/CC-151.md
//! Prerequisites: CC-148

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-151 · Confine authored scenes in a signed macOS helper
///
/// Both Intel and Apple silicon need independent isolation from the editor and its user grants.
///
/// A signed helper can render the selected project while unselected personal media stays inaccessible.
///
/// # Implementation checklist
/// - [ ] `CC-151.01` Use a dedicated sandboxed helper and minimal entitlements.
/// - [ ] `CC-151.02` Pass only scoped authorized inputs.
/// - [ ] `CC-151.03` Disallow undeclared network and inherited secrets.
/// - [ ] `CC-151.04` Control child lifetime and budgets.
/// - [ ] `CC-151.05` Verify nested signatures and native architecture.
/// - [ ] `CC-151.06` Prevent execution if controls are unavailable.
///
/// # Required behavior and failure handling
/// Try a denied path and network from the packaged helper on Intel and M1. Cancel an active render and verify all descendants stop.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn confine_macos_scene(
    ctx: &TaskContext,
    request: &SceneRequest,
    policy: &IsolationPolicy,
    helper: &FileRecord,
) -> Result<IsolatedSession, Failure> {
    ctx.pending("CC-151")
}
