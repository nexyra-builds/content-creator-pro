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
    mut receive: impl FnMut(AudioBuffer) -> Result<(), Failure> + Send + 'static,
    mut disconnected: impl FnMut() + Send + 'static,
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
            if mic && config.sample_rate() != 48000 {
                return Err(failed);
            }
            if config.sample_format() != cpal::SampleFormat::F32 || config.channels() == 0 {
                return Err(failed);
            }
            let channels = config.channels() as usize;
            let hz = std::num::NonZeroU32::new(config.sample_rate()).ok_or(failed.clone())?;
            let mut ticks = 0;
            let rate = Rate {
                numerator: hz,
                denominator: std::num::NonZeroU32::MIN,
            };
            let stream = d
                .build_input_stream::<f32, _, _>(
                    config.config(),
                    move |data, _| {
                        let samples = data
                            .chunks_exact(channels)
                            .flat_map(|f| [f[0], f[1.min(channels - 1)]])
                            .collect();
                        let pts = Timestamp { ticks, rate };
                        ticks += (data.len() / channels) as i64;
                        let _ = receive(AudioBuffer {
                            pts,
                            sample_rate: hz,
                            channels: 2,
                            samples,
                        });
                    },
                    move |_| disconnected(),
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
