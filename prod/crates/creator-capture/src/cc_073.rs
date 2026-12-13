//! CC-73 · Synchronize AVFoundation camera and microphone samples
//! Assignment: planning/tickets/CC-73.md
//! Prerequisites: CC-64, CC-66

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-73 · Synchronize AVFoundation camera and microphone samples
///
/// Bridge AVFoundation device timing to the screen and host clocks for the planned Mac baseline.
///
/// A Mac take retains separate voice and camera tracks with no duplicate microphone source.
///
/// # Implementation checklist
/// - [ ] `CC-73.01` Use AVFoundation mic and camera capture on the proposed macOS 14 baseline.
/// - [ ] `CC-73.02` Gate newer microphone APIs by availability and choose exactly one mic path.
/// - [ ] `CC-73.03` Convert session synchronization times to the Core Media host clock.
/// - [ ] `CC-73.04` Open enabled devices on consent only.
/// - [ ] `CC-73.05` Publish gaps on loss and reacquire calibration on return.
/// - [ ] `CC-73.06` Stop and release observers and sessions deterministically.
///
/// # Required behavior and failure handling
/// Test microphone alone, camera alone, both and neither on Intel and Apple silicon. Deny and regrant access, interrupt the session and confirm no double audio or camera activation when disabled.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn open_avfoundation_devices(
    ctx: &TaskContext,
    devices: &[DeviceChoice],
    grants: &[CaptureGrant],
) -> Result<Vec<StreamDescriptor>, Failure> {
    ctx.pending("CC-73")
}
