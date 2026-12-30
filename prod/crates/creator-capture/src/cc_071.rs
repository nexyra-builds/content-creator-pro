//! CC-71 · Separate WASAPI recording and Media Foundation camera sources
//! Assignment: planning/tickets/CC-71.md
//! Prerequisites: CC-64, CC-66

#[cfg(windows)]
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
/// CC-71.01/.05–06. Run one independent, consent-bound stream per
/// acquisition thread. DirectShow camera and microphone inputs remain
/// compatibility routes until the Media Foundation implementation is ready.
#[cfg(windows)]
pub fn open_wasapi_and_camera(
    ctx: &TaskContext,
    grant: &CaptureGrant,
    cmd: &mut std::process::Command,
    mut receive: impl FnMut(AudioBuffer, std::time::Instant) -> Result<(), Failure> + Send + 'static,
    disconnected: impl FnMut() + Send + 'static,
) -> Result<Option<cpal::Stream>, Failure> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire)
        || grant.scope_id.is_empty()
        || grant
            .expiry
            .is_some_and(|t| t <= std::time::SystemTime::now())
    {
        return Err(Failure::Cancelled("CC-71"));
    }
    let failed = Failure::Unavailable("CC-71");
    match &grant.source {
        DeviceChoice::SystemAudio(id) | DeviceChoice::Microphone(id)
            if matches!(grant.source, DeviceChoice::SystemAudio(_))
                || id.starts_with("endpoint:") =>
        {
            let mic = matches!(grant.source, DeviceChoice::Microphone(_));
            let host = cpal::default_host();
            let key = if mic {
                &id["endpoint:".len()..]
            } else {
                id.as_str()
            };
            let selected = |d: &cpal::Device| d.id().is_ok_and(|s| s.to_string() == key);
            let d = if mic {
                host.input_devices()
                    .map_err(|_| failed.clone())?
                    .find(selected)
            } else {
                host.output_devices()
                    .map_err(|_| failed.clone())?
                    .find(selected)
            }
            .ok_or(failed.clone())?;
            let config = if mic {
                d.default_input_config()
            } else {
                d.default_output_config()
            }
            .map_err(|_| failed.clone())?;
            use cpal::SampleFormat as Format;
            use std::time::{Duration, Instant};
            let source_hz = config.sample_rate();
            let format = config.sample_format();
            let channels = usize::from(config.channels());
            if channels == 0
                || source_hz == 0
                || (mic && !matches!(source_hz, 44100 | 48000))
                || !matches!(
                    format,
                    Format::U8
                        | Format::I16
                        | Format::I24
                        | Format::I32
                        | Format::I64
                        | Format::F32
                        | Format::F64
                )
            {
                return Err(failed);
            }
            // Microphone cleanup uses 48 kHz. Keep the independent render
            // endpoint at its native rate, including loopback at 44.1 kHz.
            let hz = std::num::NonZeroU32::new(if mic { 48000 } else { source_hz })
                .ok_or(failed.clone())?;
            let rate = Rate {
                numerator: hz,
                denominator: std::num::NonZeroU32::MIN,
            };
            let mut ticks = 0i64;
            let mut previous: Option<[f32; 2]> = None;
            let mut phase = 0u32;
            let expiry = grant.expiry;
            // Only touch the shared error sink on a terminal fault.
            let fault = std::sync::Arc::new(std::sync::Mutex::new(Some(disconnected)));
            let errors = fault.clone();
            let mut stopped = false;
            let stream = d
                .build_input_stream_raw(
                    config.config(),
                    format,
                    move |data, info| {
                        if stopped || data.len() == 0 {
                            return;
                        }
                        let now = Instant::now();
                        let frames = data.len() / channels;
                        // CC-71.02. CPAL already converted GetBuffer's 100 ns
                        // QPC value. The take clock expects the packet END.
                        let stamp = info.timestamp();
                        let span = Duration::from_secs_f64(frames as f64 / f64::from(source_hz));
                        let host = stamp
                            .callback
                            .checked_duration_since(stamp.capture)
                            .filter(|_| stamp.capture.as_nanos() != 0)
                            .and_then(|age| now.checked_sub(age.saturating_sub(span)))
                            .unwrap_or(now);
                        let valid = data.len() % channels == 0
                            && !expiry.is_some_and(|t| t <= std::time::SystemTime::now());
                        let mut samples = Vec::with_capacity(if source_hz == hz.get() {
                            frames * 2
                        } else {
                            (frames * 160).div_ceil(147) * 2
                        });
                        macro_rules! unpack {
                            ($ty:ty) => {
                                if let Some(packet) = data.as_slice::<$ty>() {
                                    for frame in packet.chunks_exact(channels) {
                                        let next = [0, 1.min(channels - 1)].map(|i| {
                                            <f32 as cpal::FromSample<$ty>>::from_sample_(frame[i])
                                        });
                                        if source_hz == hz.get() {
                                            samples.extend_from_slice(&next);
                                        } else if let Some(last) = previous.replace(next) {
                                            // Carry the exact 147/160 phase across callbacks.
                                            while phase <= hz.get() {
                                                let mix = phase as f32 / hz.get() as f32;
                                                samples.extend(
                                                    [0, 1].map(|i| {
                                                        last[i] + (next[i] - last[i]) * mix
                                                    }),
                                                );
                                                phase += source_hz;
                                            }
                                            phase -= hz.get();
                                        } else {
                                            samples.extend_from_slice(&next);
                                            phase = source_hz;
                                        }
                                    }
                                }
                            };
                        }
                        if valid {
                            match format {
                                Format::U8 => unpack!(u8),
                                Format::I16 => unpack!(i16),
                                Format::I24 => unpack!(cpal::I24),
                                Format::I32 => unpack!(i32),
                                Format::I64 => unpack!(i64),
                                Format::F32 => unpack!(f32),
                                Format::F64 => unpack!(f64),
                                _ => {}
                            }
                        }
                        if samples.is_empty() || samples.iter().any(|v| !v.is_finite()) {
                            stopped = true;
                            if let Ok(mut sink) = fault.try_lock()
                                && let Some(mut notify) = sink.take()
                            {
                                notify();
                            }
                            return;
                        }
                        let pts = Timestamp { ticks, rate };
                        ticks += (samples.len() / 2) as i64;
                        stopped = receive(
                            AudioBuffer {
                                pts,
                                sample_rate: hz,
                                channels: 2,
                                samples,
                            },
                            host,
                        )
                        .is_err();
                    },
                    move |_| {
                        if let Ok(mut sink) = errors.try_lock()
                            && let Some(mut notify) = sink.take()
                        {
                            notify();
                        }
                    },
                    None,
                )
                .map_err(|_| failed.clone())?;
            stream.play().map_err(|_| failed)?;
            return Ok(Some(stream));
        }
        DeviceChoice::Microphone(name) if !name.is_empty() => {
            cmd.args(["-f", "dshow", "-i", &format!("audio={name}")]);
        }
        DeviceChoice::Camera(name) if !name.is_empty() => {
            cmd.args(["-f", "dshow", "-i", &format!("video={name}")]);
        }
        _ => return Err(Failure::Invalid("CC-71")),
    }
    Ok(None)
}
