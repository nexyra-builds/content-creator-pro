//! CC-73 · Synchronize AVFoundation camera and microphone samples
//! Assignment: planning/tickets/CC-73.md
//! Prerequisites: CC-64, CC-66

#[cfg(target_os = "macos")]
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
/// CC-73.01/.02/.04. Configure the worker's owned AVFoundation pipe with
/// exactly one selected stream. Never let AVFoundation pick a second input.
#[cfg(target_os = "macos")]
pub fn open_avfoundation_devices(
    ctx: &TaskContext,
    grant: &CaptureGrant,
    cmd: &mut std::process::Command,
) -> Result<(), Failure> {
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire)
        || grant.scope_id.is_empty()
        || grant
            .expiry
            .is_some_and(|t| t <= std::time::SystemTime::now())
    {
        return Err(Failure::Cancelled("CC-73"));
    }
    match &grant.source {
        DeviceChoice::Microphone(id) | DeviceChoice::Camera(id) if id.starts_with("avname:") => {
            let name = &id["avname:".len()..];
            if name.contains([':', '\0'])
                || name.starts_with("none")
                || name.starts_with("default")
                || !name
                    .trim_start()
                    .chars()
                    .next()
                    .is_some_and(char::is_alphabetic)
            {
                return Err(Failure::Invalid("CC-73"));
            }
            // Indices can move when a camera or microphone disconnects.
            // The picker supplies a name only for unambiguous prefixes.
            if matches!(grant.source, DeviceChoice::Camera(_)) {
                cmd.args([
                    "-f",
                    "avfoundation",
                    "-framerate",
                    "30",
                    "-i",
                    &format!("{name}:none"),
                ]);
            } else {
                cmd.args(["-f", "avfoundation", "-i", &format!("none:{name}")]);
            }
        }
        DeviceChoice::Microphone(id) if id.parse::<u32>().is_ok() => {
            cmd.args(["-f", "avfoundation", "-i", &format!("none:{id}")]);
        }
        DeviceChoice::Camera(id) if id.parse::<u32>().is_ok() => {
            cmd.args([
                "-f",
                "avfoundation",
                "-framerate",
                "30",
                "-i",
                &format!("{id}:none"),
            ]);
        }
        _ => return Err(Failure::Invalid("CC-73")),
    }
    Ok(())
}
