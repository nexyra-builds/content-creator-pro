//! CC-181 · Close the draft, repair and verified insertion loop
//! Assignment: planning/tickets/CC-181.md
//! Prerequisites: CC-147, CC-156, CC-158, CC-159, CC-160, CC-162, CC-163, CC-164, CC-165, CC-166, CC-167, CC-168, CC-169, CC-170, CC-171, CC-172, CC-173, CC-174, CC-175, CC-176, CC-177, CC-178, CC-179, CC-180

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-181 · Close the draft, repair and verified insertion loop
///
/// Manual creation and three optional assistants must operate on one versioned project.
///
/// A novice can generate custom motion, review real frames, repair an error, insert once and reopen the complete project.
///
/// # Implementation checklist
/// - [ ] `CC-181.01` Begin with a manual blank GL scene then repeat through each provider.
/// - [ ] `CC-181.02` Use the manifest workflow, version-pinned references and authorized cues.
/// - [ ] `CC-181.03` Expose writing, rendering, checking, ready and Stop.
/// - [ ] `CC-181.04` Preserve input data without inventing claims.
/// - [ ] `CC-181.05` Feed diagnostics to the next revision and stop repeated failures with user continuation.
/// - [ ] `CC-181.06` Keep text-only review distinct from delivered images.
/// - [ ] `CC-181.07` Insert as one undoable transaction only within scope.
///
/// # Required behavior and failure handling
/// Create Upload, Analyze and Report with timed arrows. Break an import, repair it, adjust via Code and chat, cancel a replacement and reopen. Verify last good output, correct scope and unaffected narration.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn review_generation_loop(
    ctx: &TaskContext,
    source: &AnimationManifest,
    output: &VerifiedScene,
    evidence: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-181")
}
