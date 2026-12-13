//! CC-71 · Separate WASAPI recording and Media Foundation camera sources
//! Assignment: planning/tickets/CC-71.md
//! Prerequisites: CC-64, CC-66

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-71 · Separate WASAPI recording and Media Foundation camera sources
///
/// Capture microphone, system loopback and user-enabled webcam through their native Windows APIs.
///
/// Mic, system audio and webcam remain independent, synchronized and permission-aware.
///
/// # Implementation checklist
/// - [ ] `CC-71.01` Select a WASAPI capture endpoint and distinct shared-mode render loopback.
/// - [ ] `CC-71.02` Interpret GetBuffer QPC packet positions once in 100 ns units.
/// - [ ] `CC-71.03` Acquire camera samples through Media Foundation on consent.
/// - [ ] `CC-71.04` Use valid device timestamps and calibrate relative times when missing.
/// - [ ] `CC-71.05` Handle silent, discontinuous and disconnected buffers explicitly.
/// - [ ] `CC-71.06` Ensure release on denial or take termination.
///
/// # Required behavior and failure handling
/// Compare QPC and frame markers against known packet offsets. Revoke camera permission, change the render device and verify distinct audio survives without double conversion or duplication.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn open_wasapi_and_camera(
    ctx: &TaskContext,
    devices: &[DeviceChoice],
    grants: &[CaptureGrant],
) -> Result<Vec<StreamDescriptor>, Failure> {
    ctx.pending("CC-71")
}
