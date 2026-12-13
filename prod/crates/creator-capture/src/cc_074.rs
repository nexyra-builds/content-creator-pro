//! CC-74 · Record consent-scoped pointer metadata and fallback capabilities
//! Assignment: planning/tickets/CC-74.md
//! Prerequisites: CC-67, CC-68, CC-70, CC-72

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-74 · Record consent-scoped pointer metadata and fallback capabilities
///
/// Collect cursor positions, shapes, hotspots and available clicks independently from video for downstream pointer effects.
///
/// Each take accurately states whether the cursor is replaceable and which emphasis events are available.
///
/// # Implementation checklist
/// - [ ] `CC-74.01` Timestamp positions, visibility, shape, hotspot and permitted buttons using the take geometry and clock.
/// - [ ] `CC-74.02` Use Wayland metadata mode 4 when offered, otherwise embedded 2 or supported hidden 1 with a working alternative.
/// - [ ] `CC-74.03` Use XFixes and permitted XInput2 on X11.
/// - [ ] `CC-74.04` Limit Windows input to the granted region and current interval.
/// - [ ] `CC-74.05` Use a permitted mouse-only source on macOS and release it at Stop.
/// - [ ] `CC-74.06` Expose dwell and manual focus markers when click telemetry is absent.
/// - [ ] `CC-74.07` Never collect unrestricted raw input or redraw over a baked arrow.
///
/// # Required behavior and failure handling
/// Move and crop a window on mixed-DPI monitors, deny click permission and record with embedded cursor. Check no events outside the take, no fabricated clicks and exactly one arrow.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn collect_pointer_samples(
    ctx: &TaskContext,
    grant: &CaptureGrant,
    geometry: Rect,
    packets: &[CapturePacket],
) -> Result<Vec<PointerSample>, Failure> {
    ctx.pending("CC-74")
}
