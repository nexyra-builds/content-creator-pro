//! CC-64 · Preflight the selected sources and recording destination
//! Assignment: planning/tickets/CC-64.md
//! Prerequisites: CC-63

use creator_contracts::{Failure, TaskContext, domain::*};
use std::{io, num::NonZeroU64};

/// CC-64.01–02. Picker memory alone never enables a source.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub struct Inputs {
    pub microphone: bool,
    pub system: bool,
    pub camera: bool,
}

/// CC-64.01. The setup sheet applies these as a starting point only.
pub const STARTING_CHOICES: [(&str, Inputs); 3] = [
    (
        "Screen only",
        Inputs {
            microphone: false,
            system: false,
            camera: false,
        },
    ),
    (
        "Screen + voice",
        Inputs {
            microphone: true,
            system: false,
            camera: false,
        },
    ),
    (
        "Screen + voice + camera",
        Inputs {
            microphone: true,
            system: false,
            camera: true,
        },
    ),
];

/// CC-64.03–06. Dimensions and sustainable rates confirmed by the worker
/// for this selection. The rate estimate covers this independent writer.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CaptureMode {
    pub size: [u32; 2],
    pub fps: Rate,
}

pub struct LiveProbe {
    pub stream: StreamDescriptor,
    pub sample: PacketData,
    pub modes: Vec<CaptureMode>,
    pub bytes_per_second: NonZeroU64,
}

/// CC-64.03–04. A picture can be shown without opening the device again.
/// Counts are per channel. A zero peak on a nonempty buffer means silence.
pub enum Preview {
    Picture(VideoFrame),
    Meter {
        frames: usize,
        channels: u16,
        sample_rate: NonZeroU32,
        peak: f32,
        rms: f64,
        silent: bool,
        confirmed: Option<bool>,
    },
}

pub struct SourceCheck {
    pub device: DeviceChoice,
    pub modes: Vec<CaptureMode>,
    pub preview: Preview,
}

/// CC-64.01–07. Only user-selected sounds may play, one at a time. The composed
/// camera take costs space in addition to the independent writers.
pub struct Preparation<'a> {
    pub enabled: Inputs,
    pub auditions: &'a [DeviceChoice],
    pub script: Option<String>,
    pub planned_duration: Option<Duration>,
    pub finalization_bytes: NonZeroU64,
    pub composed_bytes_per_second: Option<NonZeroU64>,
}

/// CC-64.03–07. Private setup data stays outside the take and edit graph.
/// The recorder must require an empty blocker list and recheck live grants.
pub struct Setup {
    pub readiness: CaptureReadiness,
    pub sources: Vec<SourceCheck>,
    pub available_bytes: Option<u64>,
    pub bytes_per_second: Option<u64>,
    pub required_bytes: Option<u64>,
    pub finalization_bytes: u64,
    pub script: Option<String>,
    pub reminders: [&'static str; 3],
}

/// CC-64 · Preflight the selected sources and recording destination
///
/// Replace device availability flags with live sample validation, clear consent and a short demonstration checklist.
///
/// A presenter knows what will be recorded, whether inputs work and how much storage is available before starting.
///
/// # Implementation checklist
/// - [ ] `CC-64.01` Offer screen only, screen with voice and screen with voice and camera, with independent mic and system toggles.
/// - [ ] `CC-64.02` Keep webcam off by default and request only enabled devices.
/// - [ ] `CC-64.03` Check real frames, audio counts and meters with separate mic and output audition.
/// - [ ] `CC-64.04` Distinguish silence from a missing sample stream.
/// - [ ] `CC-64.05` Verify writable destination, free bytes, expected rate and finalization reserve.
/// - [ ] `CC-64.06` Expose frame size, 30 and 60 fps and other sustainable source settings.
/// - [ ] `CC-64.07` Provide optional script notes and reminders about demo data, notifications and chosen window.
///
/// # Required behavior and failure handling
/// Test camera off with zero capture opens, a silent but delivering mic, missing loopback, blocked camera and unwritable volume. Verify accurate readiness and explicit recovery choices.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// CC-64. Run on the capture worker. `destination` is the authorized
/// directory for the take. The adapter requests or reuses scoped grants,
/// reads a fresh decoded sample, and plays only a requested audition.
/// Native handles remain worker-owned. Check cancellation inside OS waits.
/// Map a cancelled picker to `io::ErrorKind::Interrupted`. The audition
/// callback returns the presenter's explicit confirmation.
pub fn preflight_capture(
    ctx: &TaskContext,
    request: &CaptureConfig,
    destination: &Path,
    plan: Preparation<'_>,
    mut authorize: impl FnMut(&DeviceChoice) -> io::Result<CaptureGrant>,
    mut probe: impl FnMut(&CaptureGrant) -> io::Result<LiveProbe>,
    mut audition: impl FnMut(&CaptureGrant, &AudioBuffer) -> io::Result<bool>,
) -> Result<Setup, Failure> {
    use DeviceChoice::*;
    use io::{ErrorKind, Write};
    use std::sync::atomic::Ordering;

    const INVALID: Failure = Failure::Invalid("CC-64");
    let checkpoint = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-64"))
        } else {
            Ok(())
        }
    };
    checkpoint()?;
    let span = plan.planned_duration.unwrap_or(Duration::from_secs(2));
    let profile = &request.profile;
    if span.is_zero()
        || profile.width == 0
        || profile.height == 0
        || !destination.is_absolute()
        || destination.as_os_str() != request.destination.as_os_str()
        || !matches!(&request.target, Display(id) | Window(id) if !id.trim().is_empty())
    {
        return Err(INVALID);
    }

    let mut setup = Setup {
        readiness: CaptureReadiness {
            grants: vec![],
            samples: vec![],
            blockers: vec![],
        },
        sources: vec![],
        available_bytes: None,
        bytes_per_second: None,
        required_bytes: None,
        finalization_bytes: plan.finalization_bytes.get(),
        script: plan.script,
        reminders: [
            "Use demonstration data.",
            "Silence notifications.",
            "Check the selected window or display.",
        ],
    };
    let CaptureReadiness {
        grants,
        samples,
        blockers,
    } = &mut setup.readiness;
    // CC-64.01–02. Resolve all switches before requesting any permission.
    let enabled = plan.enabled;
    let mut selected = vec![&request.target];
    let mut found = Inputs::default();
    for source in &request.extra_devices {
        let (id, active, switch) = match source {
            Microphone(id) => (id, enabled.microphone, &mut found.microphone),
            SystemAudio(id) => (id, enabled.system, &mut found.system),
            Camera(id) => (id, enabled.camera, &mut found.camera),
            _ => return Err(INVALID),
        };
        if !active {
            continue;
        }
        // Each switch controls its single picker selection. Never open a
        // second device under the same user action.
        if id.trim().is_empty() || *switch {
            return Err(INVALID);
        }
        selected.push(source);
        *switch = true;
    }
    for (i, source) in plan.auditions.iter().enumerate() {
        if !matches!(source, Microphone(_) | SystemAudio(_))
            || !selected.contains(&source)
            || plan.auditions[..i].contains(source)
        {
            return Err(INVALID);
        }
    }
    for (missing, help) in [
        (
            enabled.microphone && !found.microphone,
            "Choose a microphone or turn voice off.",
        ),
        (
            enabled.system && !found.system,
            "Choose an output monitor or turn computer sound off.",
        ),
        (
            enabled.camera && !found.camera,
            "Choose a camera or turn it off.",
        ),
    ] {
        if missing {
            blockers.push(help.into());
        }
    }
    if !blockers.is_empty() {
        return Ok(setup);
    }

    // CC-64.05. Never open a take for writing during preflight. This
    // temporary file is removed even after an error or cancellation.
    use creator_platform::cc_006::{evaluate_local_access, LocalRequirement};
    let folder = destination.canonicalize();
    let available = folder.as_deref().map_err(io::Error::kind).map_err(io::Error::from)
        .and_then(|dir| {
            let mut file = tempfile::tempfile_in(dir)?;
            file.write_all(&[0])?;
            file.sync_data()?;
            drop(file);
            fs4::available_space(dir)
        });
    let folder = folder.ok();
    setup.available_bytes = available.as_ref().ok().copied();
    match evaluate_local_access(ctx, "Recording", LocalRequirement::Storage {
        available, required: setup.finalization_bytes.saturating_add(1),
    })? {
        AccessDecision::Available => {}
        AccessDecision::NeedsPermission(reason) | AccessDecision::Deferred(reason)
        | AccessDecision::NeedsDevice(reason) | AccessDecision::Unavailable(reason) => blockers.push(reason),
    }
    if !blockers.is_empty() {
        return Ok(setup);
    }

    let valid = |grant: &CaptureGrant| {
        !grant.scope_id.trim().is_empty() && grant.expiry.is_none_or(|t| t > SystemTime::now())
    };
    let same_rate = |a: Rate, b: Rate| {
        u64::from(a.numerator.get()) * u64::from(b.denominator.get())
            == u64::from(b.numerator.get()) * u64::from(a.denominator.get())
    };
    let mut rate = if enabled.camera {
        plan.composed_bytes_per_second.map(NonZeroU64::get)
    } else {
        Some(0)
    };
    for &source in &selected {
        checkpoint()?;
        let (label, help) = match source {
            Display(_) => ("Display", "Select the display again."),
            Window(_) => ("Window", "Choose an open window."),
            Camera(_) => ("Camera", "Choose another camera or turn it off."),
            Microphone(_) => ("Microphone", "Choose another microphone or turn voice off."),
            SystemAudio(_) => (
                "Computer sound",
                "Choose an output monitor or turn computer sound off.",
            ),
        };
        let problem = |kind: ErrorKind| match kind {
            ErrorKind::PermissionDenied => "permission was denied",
            ErrorKind::TimedOut | ErrorKind::UnexpectedEof => "received no live samples",
            ErrorKind::InvalidData => "received an invalid sample",
            _ => "is unavailable",
        };
        // CC-64.02–04. Gate the read on the exact live grant. A stale
        // picker callback must not authorize a different source.
        let observation = (|| -> io::Result<_> {
            let grant = authorize(source)?;
            if !valid(&grant) || &grant.source != source {
                return Err(ErrorKind::PermissionDenied.into());
            }
            if ctx.cancelled.load(Ordering::Acquire) {
                return Err(ErrorKind::Interrupted.into());
            }
            let reading = probe(&grant)?;
            if !valid(&grant) {
                return Err(ErrorKind::PermissionDenied.into());
            }
            Ok((grant, reading))
        })();
        checkpoint()?;
        let (
            grant,
            LiveProbe {
                stream,
                sample,
                mut modes,
                bytes_per_second,
            },
        ) = match observation {
            Ok(v) => v,
            Err(e) if e.kind() == ErrorKind::Interrupted => {
                return Err(Failure::Cancelled("CC-64"));
            }
            Err(e) => {
                blockers.push(format!("{label} {}. {help}", problem(e.kind())));
                // A rejected screen selection cannot start a take.
                if matches!(source, Display(_) | Window(_)) {
                    break;
                }
                continue;
            }
        };
        if stream.device.as_ref() != Some(source)
            || stream.codec.trim().is_empty()
            || samples.iter().any(|s| s.index == stream.index)
        {
            blockers.push(format!(
                "{label} returned a different or duplicate stream. {help}"
            ));
            if matches!(source, Display(_) | Window(_)) {
                break;
            }
            continue;
        }
        let preview = match (source, sample) {
            (Display(_) | Window(_) | Camera(_), PacketData::Image(frame)) => {
                // CC-64.03, .06. Packed decoded previews may have row
                // padding. A black screen is still a valid delivered image.
                let [w, h] = frame.size;
                if w == 0
                    || h == 0
                    || frame.pts.ticks == i64::MIN
                    || frame.pts.rate != stream.time_base
                    || frame.color_space.trim().is_empty()
                    || !matches!(frame.format.as_str(), "rgba8" | "bgra8")
                    || (w as usize).checked_mul(4).is_none_or(|n| n > frame.stride)
                    || frame.stride.checked_mul(h as usize) != Some(frame.pixels.len())
                {
                    blockers.push(format!("{label} returned an incomplete picture. {help}"));
                    if matches!(source, Display(_) | Window(_)) {
                        break;
                    }
                    continue;
                }
                modes.retain(|m| !m.size.contains(&0));
                modes.sort_by_key(|m| {
                    let n = u64::from(m.fps.numerator.get());
                    let d = u64::from(m.fps.denominator.get());
                    if n == 30 * d {
                        0
                    } else if n == 60 * d {
                        1
                    } else {
                        2
                    }
                });
                if matches!(source, Display(_) | Window(_))
                    && (frame.size != [profile.width, profile.height]
                        || !modes
                            .iter()
                            .any(|m| m.size == frame.size && same_rate(m.fps, profile.fps)))
                {
                    blockers.push(format!("{label} cannot sustain the selected size and frame rate. Choose an available setting."));
                }
                Preview::Picture(frame)
            }
            (Microphone(_) | SystemAudio(_), PacketData::Sound(sound)) => {
                if sound.samples.is_empty() {
                    blockers.push(format!("{label} received no live samples. {help}"));
                    continue;
                }
                let channels = usize::from(sound.channels);
                if channels == 0
                    || !sound.samples.len().is_multiple_of(channels)
                    || sound.pts.ticks == i64::MIN
                    || sound.pts.rate != stream.time_base
                {
                    blockers.push(format!(
                        "{label} returned an incomplete audio block. {help}"
                    ));
                    continue;
                }
                let mut peak = 0f32;
                let mut energy = 0f64;
                for block in sound.samples.chunks(4096) {
                    checkpoint()?;
                    for &sample in block {
                        let value = f64::from(sample);
                        energy += value * value;
                        peak = peak.max(sample.abs());
                    }
                }
                if !energy.is_finite() {
                    blockers.push(format!("{label} returned invalid audio. {help}"));
                    continue;
                }
                let confirmed = if plan.auditions.contains(source) {
                    checkpoint()?;
                    if !valid(&grant) {
                        blockers.push(format!("{label} permission expired. {help}"));
                        continue;
                    }
                    let heard = match audition(&grant, &sound) {
                        Err(e) if e.kind() == ErrorKind::Interrupted => {
                            return Err(Failure::Cancelled("CC-64"));
                        }
                        result => result.unwrap_or(false),
                    };
                    checkpoint()?;
                    if !heard {
                        blockers.push(format!(
                            "{label} audition was not confirmed. Listen again or turn it off."
                        ));
                    }
                    Some(heard)
                } else {
                    None
                };
                modes.clear();
                Preview::Meter {
                    frames: sound.samples.len() / channels,
                    channels: sound.channels,
                    sample_rate: sound.sample_rate,
                    peak,
                    rms: (energy / sound.samples.len() as f64).sqrt(),
                    silent: peak == 0.,
                    confirmed,
                }
            }
            _ => {
                blockers.push(format!("{label} returned the wrong sample type. {help}"));
                if matches!(source, Display(_) | Window(_)) {
                    break;
                }
                continue;
            }
        };
        // Budget uncompressed tap traffic at the delivered device rate.
        // A fixed 48 kHz estimate undercounts high-rate loopback devices.
        let mut demand = bytes_per_second.get();
        if let Preview::Meter {sample_rate, channels, ..} = &preview {
            demand = demand.max(u64::from(sample_rate.get()) * u64::from(*channels) * 4);
        }
        rate = rate.and_then(|v| v.checked_add(demand));
        setup.sources.push(SourceCheck {
            device: grant.source.clone(),
            modes,
            preview,
        });
        samples.push(stream);
        grants.push(grant);
    }
    checkpoint()?;
    // CC-64.05. Include clean sources and the additional camera encode.
    // For an open-ended take budget the first two-second fragment. Round
    // fractional bytes upward and keep the finalization reserve separate.
    if samples.len() == selected.len() {
        setup.bytes_per_second = rate;
        setup.required_bytes = rate.and_then(|bps| {
            let fraction =
                (u128::from(bps) * u128::from(span.subsec_nanos())).div_ceil(1_000_000_000) as u64;
            bps.checked_mul(span.as_secs())?
                .checked_add(fraction)?
                .checked_add(setup.finalization_bytes)
        });
        setup.available_bytes = destination
            .canonicalize()
            .ok()
            .filter(|p| Some(p) == folder.as_ref())
            .and_then(|dir| fs4::available_space(dir).ok());
        match (setup.required_bytes, setup.available_bytes) {
            (_, None) => blockers.push(
                "Recording folder changed or became unavailable. Select it again.".into(),
            ),
            (None, _) => blockers.push(
                "Cannot budget all recording streams. Check the output settings and duration.".into(),
            ),
            (Some(need), Some(free)) if need > free => blockers.push(
                "Not enough space for the take and finalization. Free space or choose another folder.".into(),
            ),
            _ => {}
        }
    }
    checkpoint()?;
    if grants.iter().any(|g| !valid(g)) {
        blockers.push("Capture permission expired. Select the affected source again.".into());
        setup.sources.clear();
        samples.clear();
    }
    if !blockers.is_empty() {
        grants.clear();
    }
    Ok(setup)
}
