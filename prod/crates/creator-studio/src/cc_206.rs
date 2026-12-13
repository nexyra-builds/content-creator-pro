//! CC-206 · Run versioned effect extensions outside the editor
//! Assignment: planning/tickets/CC-206.md
//! Prerequisites: CC-34, CC-38, CC-205

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-206 · Run versioned effect extensions outside the editor
///
/// Protect the native project and playback process from unavailable, stalled or crashing third-party effects.
///
/// A project opens with a verified prior render when an extension is unavailable and can restore the original pin later.
///
/// # Implementation checklist
/// - [ ] `CC-206.01` Record extension identities, compatible versions and required capabilities.
/// - [ ] `CC-206.02` Load code in a separate constrained worker with explicit resource access.
/// - [ ] `CC-206.03` Validate data at the host boundary and support cancellation.
/// - [ ] `CC-206.04` Cache the last verified render keyed to exact inputs.
/// - [ ] `CC-206.05` Identify stale fallback media and require review before final use.
/// - [ ] `CC-206.06` Keep project source intact through failure and dependency restoration.
/// - [ ] `CC-206.07` Expose versioned workflow commands separately from effect processing. Restrict extension access to approved media, revisions and operations.
///
/// # Required behavior and failure handling
/// Remove an extension, reopen and inspect the fallback. Restore its pinned version, then force a crash and a stall. Verify editable source, responsive UI and no silent substitution of stale frames.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn run_isolated_effect(
    ctx: &TaskContext,
    extension: &FileRecord,
    policy: &IsolationPolicy,
    input: &VideoFrame,
) -> Result<VideoFrame, Failure> {
    ctx.pending("CC-206")
}
