//! CC-80 · Run real-device capture, drift and recovery acceptance
//! Assignment: planning/tickets/CC-80.md
//! Prerequisites: CC-67, CC-68, CC-70, CC-72, CC-74, CC-75, CC-76, CC-77, CC-78, CC-79

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-80 · Run real-device capture, drift and recovery acceptance
///
/// Exercise the installed recorder on physical desktops under sustained load and recoverable faults.
///
/// Evidence shows which OS, source, device and rate combinations genuinely stay synchronized and recover correctly.
///
/// # Implementation checklist
/// - [ ] `CC-80.01` Cover 30 and 60 fps for displays and windows with every mic, system and camera combination.
/// - [ ] `CC-80.02` Run GNOME and KDE Wayland, X11, Windows, M1 and Intel sessions.
/// - [ ] `CC-80.03` Capture two-hour and overnight runs with flash and tone markers at start, every minute and end.
/// - [ ] `CC-80.04` Interrupt devices and permissions, suspend, resize, pause twice, exhaust test storage and terminate the recorder.
/// - [ ] `CC-80.05` Measure marker residuals, frame loss, gaps, recovered duration and missing tail.
/// - [ ] `CC-80.06` Report against the proposed 40 ms long-take target independently from the 20 ms edit fixture.
/// - [ ] `CC-80.07` Archive host and actual capability records.
///
/// # Required behavior and failure handling
/// Review first and last sync plus all intermediate markers. A missed device interruption or unreported drop must fail acceptance even when the file decodes.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
#[allow(unused_variables)]
pub fn review_device_drift(
    ctx: &TaskContext,
    take: &TakeManifest,
    observations: &[ClockObservation],
    evidence: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-80")
}
