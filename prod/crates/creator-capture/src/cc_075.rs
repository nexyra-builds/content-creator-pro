//! CC-75 · Implement countdown, pause and compact recording controls
//! Assignment: planning/tickets/CC-75.md
//! Prerequisites: CC-63, CC-66, CC-74

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-75 · Implement countdown, pause and compact recording controls
///
/// Give users a visible, rebindable control surface for live takes and deliberate focus marking.
///
/// Users can control an active recording while the editor is minimized and preserve synchronized marker timing.
///
/// # Implementation checklist
/// - [ ] `CC-75.01` Provide configurable countdown, start shortcut, pause, resume, stop, restart and confirmed discard.
/// - [ ] `CC-75.02` Show elapsed time and enabled device indicators.
/// - [ ] `CC-75.03` Journal actual pause boundaries across streams.
/// - [ ] `CC-75.04` Offer rebindable Ctrl+Alt+Z where available and an on-screen marker.
/// - [ ] `CC-75.05` Use the approved Wayland global shortcut and show the actual binding.
/// - [ ] `CC-75.06` Keep controls out of captured pixels where supported and explain exceptions.
/// - [ ] `CC-75.07` Preserve the active take if discard is cancelled.
///
/// # Required behavior and failure handling
/// Change the shortcut, restart the app, record while minimized, pause twice and mark focus. Deny a global binding and confirm controls remain usable and markers align after reopening.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
/// CC-75.01–03. Record a boundary against its actual owner. The recorder
/// advances only after the command is accepted. Stop never implies Ready.
pub fn apply_recording_control(
    ctx: &TaskContext,
    state: CaptureState,
    control: RecorderControl,
    now: Timestamp,
    take_id: &str,
) -> Result<CaptureEvent, Failure> {
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-75"));
    }
    if now.ticks < 0 || take_id.trim().is_empty() {
        return Err(Failure::Invalid("CC-75"));
    }
    use CaptureState::*;
    use RecorderControl::*;
    let (next, reason) = match (state, control) {
        (Preflight, StartCountdown) => (Countdown, "countdown"),
        (Recording, Pause) => (Paused, "pause"),
        (Paused, Resume) => (Recording, "resume"),
        (Recording | Paused, Stop) => (Finalizing, "stop"),
        (AwaitingConsent | Preflight | Countdown, Cancel) => (Idle, "cancel"),
        // CC-75.04. Marker and pause boundaries share the take clock.
        // Marking must not restart the stream or consume paused time.
        (Recording, MarkFocus) => (Recording, "focus"),
        _ => return Err(Failure::Invalid("CC-75")),
    };
    Ok(CaptureEvent {
        at: now,
        next,
        take_id: take_id.to_owned(),
        reason: Some(reason.into()),
    })
}
