//! CC-76 · Run local scheduled and overnight recordings with explicit consent
//! Assignment: planning/tickets/CC-76.md
//! Prerequisites: CC-34, CC-64, CC-75

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-76 · Run local scheduled and overnight recordings with explicit consent
///
/// Persist the planned time and preflight state so unattended starts succeed only under genuine desktop availability.
///
/// A user sees the local start time and an accurate started, missed or permission-required outcome.
///
/// # Implementation checklist
/// - [ ] `CC-76.01` Persist local date, time zone, planned duration, chosen sources and permission state.
/// - [ ] `CC-76.02` Resolve ambiguous and nonexistent daylight-saving times visibly.
/// - [ ] `CC-76.03` Recheck devices, disk and access before the start.
/// - [ ] `CC-76.04` Prevent duplicate starts across restart or clock changes.
/// - [ ] `CC-76.05` Report missed runs on sleep or lock and expose outstanding sharing prompts.
/// - [ ] `CC-76.06` Never bypass permission dialogs or claim unavailable media was recorded.
///
/// # Required behavior and failure handling
/// Run a ready schedule and repeat while asleep, with a disconnected camera and an outstanding Wayland picker. Verify one take for a valid run and explicit blocked outcomes for unavailable ones.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn schedule_local_capture(
    ctx: &TaskContext,
    request: &CaptureConfig,
    start: SystemTime,
    stop: Option<SystemTime>,
    zone: &str,
) -> Result<ScheduledTake, Failure> {
    ctx.pending("CC-76")
}
