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
pub fn schedule_local_capture(
    ctx: &TaskContext,
    request: &CaptureConfig,
    start: SystemTime,
    stop: Option<SystemTime>,
    zone: &str,
) -> Result<ScheduledTake, Failure> {
    let bad = Failure::Invalid("CC-76");
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-76"));
    }
    if zone.trim().is_empty()
        || zone.len() > 128
        || zone.chars().any(char::is_control)
        || start <= SystemTime::now()
        || stop.is_some_and(|end| end <= start)
        || !request.destination.is_absolute()
        || !matches!(&request.target,DeviceChoice::Display(id)|DeviceChoice::Window(id) if !id.trim().is_empty())
    {
        return Err(bad);
    }
    let mut devices = std::collections::BTreeMap::new();
    for source in &request.extra_devices {
        let (kind, id) = match source {
            DeviceChoice::Microphone(id) => ("microphone", id),
            DeviceChoice::SystemAudio(id) => ("system", id),
            DeviceChoice::Camera(id) => ("camera", id),
            _ => return Err(bad),
        };
        if id.trim().is_empty() || devices.insert(kind, id).is_some() {
            return Err(bad);
        }
    }
    let (kind, id) = match &request.target {
        DeviceChoice::Window(id) => ("window", id),
        DeviceChoice::Display(id) => ("display", id),
        _ => return Err(bad),
    };
    // The already-preflighted worker owns a private take directory. The
    // record describes intent, never a reusable permission or start token.
    let record = serde_json::json!({"schema":1,"zone":zone,"start":start,"stop":stop,
        "duration_seconds":stop.and_then(|t|t.duration_since(start).ok()).map(|v|v.as_secs()),
        "source":kind,"id":id,"devices":devices,"fps":request.profile.fps,
        "pointer_metadata":request.pointer_metadata,"permission":"live-preview-only",
        "preflight":"authorized-preview","requires_fresh_start":true});
    let mut file = tempfile::NamedTempFile::new_in(&request.destination)
        .map_err(|_| Failure::Unavailable("CC-76"))?;
    serde_json::to_writer(&mut file, &record).map_err(|_| Failure::Unavailable("CC-76"))?;
    file.as_file()
        .sync_all()
        .map_err(|_| Failure::Unavailable("CC-76"))?;
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-76"));
    }
    file.persist_noclobber(request.destination.join("schedule-v1.json"))
        .map_err(|_| Failure::Unavailable("CC-76"))?;
    Ok(ScheduledTake {
        config: request.clone(),
        start,
        stop,
        zone: zone.into(),
    })
}
