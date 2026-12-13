//! CC-202 · Implement and validate OpenTimelineIO exchange
//! Assignment: planning/tickets/CC-202.md
//! Prerequisites: CC-28, CC-30, CC-36, CC-39

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-202 · Implement and validate OpenTimelineIO exchange
///
/// Build a versioned OTIO adapter using the same timing and loss semantics as the documented interchange scope.
///
/// A supported edit can move between tools without silently dropping timing, tracks or effects.
///
/// # Implementation checklist
/// - [ ] `CC-202.01` Map OTIO media references, source ranges, rational rates, tracks, gaps, markers and supported transforms.
/// - [ ] `CC-202.02` Preserve handles, audio roles and layout facts where representable.
/// - [ ] `CC-202.03` Report element-level exceptions and offer Bake, Omit or Cancel.
/// - [ ] `CC-202.04` Import into a separate validated project while retaining originals.
/// - [ ] `CC-202.05` Publish the supported adapter versions and round-trip matrix.
///
/// # Required behavior and failure handling
/// Round-trip through an independent OTIO consumer with mixed-rate clips, missing footage and an unsupported retime. Verify frame positions and a visible loss report, then cancel without modifying the source.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn exchange_opentimelineio(
    ctx: &TaskContext,
    transfer: InterchangeRequest,
    adapter_version: &str,
) -> Result<InterchangeReport, Failure> {
    ctx.pending("CC-202")
}
