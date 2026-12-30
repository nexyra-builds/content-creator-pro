//! CC-63/64/75/78. All source callbacks stay in the worker. Sample the latest
//! native images on one pause-adjusted clock and keep independent soundtracks.
use super::*;
use creator_audio::cc_118::{Narration, enhance_narration};
use creator_capture_api::{
    cc_064::*, cc_075::apply_recording_control, cc_078::compose_live_camera_preview,
};
use creator_ipc::capture::{Backdrop, Check, Event, Phase, Recorder};
use creator_studio::cc_193::{Presenter, SCENES, key_presenter_matte};
use std::{fs, num::NonZeroU64};

impl Process {
    fn encoder(
        tool: &Path,
        folder: &Path,
        filename: &str,
        frame: Option<&VideoFrame>,
        rate: u32,
        threads: usize,
    ) -> Result<Self> {
        let mut cmd = Command::new(tool);
        cmd.args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-nostdin",
            "-n",
            "-filter_threads",
            "1",
        ]);
        let mut header = Vec::new();
        if let Some(frame) = frame {
            // CC-75/78. Timestamp before crossing the encoder pipe. Rawvideo
            // invents a constant clock from the packet count, losing seconds
            // of narration whenever the encoder can't accept every picture.
            // Stream a single top-down BGRA track using Matroska's VFW mapping.
            let [w, h] = frame.size;
            let element = |dst: &mut Vec<u8>, id: &[u8], bytes: &[u8]| {
                dst.extend_from_slice(id);
                dst.extend_from_slice(&(0x4000 | bytes.len() as u16).to_be_bytes());
                dst.extend_from_slice(bytes);
            };
            let mut ebml = Vec::new();
            element(&mut ebml, &[0x42, 0x82], b"matroska");
            element(&mut header, &[0x1a, 0x45, 0xdf, 0xa3], &ebml);
            // Unknown segment length for a live, non-seekable stream.
            header.extend_from_slice(&[
                0x18, 0x53, 0x80, 0x67, 0x01, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            ]);
            let mut info = Vec::new();
            element(&mut info, &[0x2a, 0xd7, 0xb1], &1_000_000u32.to_be_bytes());
            element(&mut info, &[0x4d, 0x80], b"creator-capture");
            element(&mut info, &[0x57, 0x41], b"creator-capture");
            element(&mut header, &[0x15, 0x49, 0xa9, 0x66], &info);
            let mut bitmap = [0u8; 40];
            bitmap[..4].copy_from_slice(&40u32.to_le_bytes());
            bitmap[4..8].copy_from_slice(&w.to_le_bytes());
            bitmap[8..12].copy_from_slice(&(-(h as i32)).to_le_bytes());
            bitmap[12] = 1;
            bitmap[14] = 32;
            let mut video = Vec::new();
            element(&mut video, &[0xb0], &w.to_be_bytes());
            element(&mut video, &[0xba], &h.to_be_bytes());
            let mut track = Vec::new();
            element(&mut track, &[0xd7], &[1]);
            element(&mut track, &[0x73, 0xc5], &[1]);
            element(&mut track, &[0x83], &[1]);
            element(&mut track, &[0x86], b"V_MS/VFW/FOURCC");
            element(&mut track, &[0x63, 0xa2], &bitmap);
            element(
                &mut track,
                &[0x23, 0xe3, 0x83],
                &(1_000_000_000 / rate).to_be_bytes(),
            );
            element(&mut track, &[0xe0], &video);
            let mut tracks = Vec::new();
            element(&mut tracks, &[0xae], &track);
            element(&mut header, &[0x16, 0x54, 0xae, 0x6b], &tracks);
            cmd.args([
                "-f",
                "matroska",
                "-analyzeduration", "0", "-probesize", "32",
                "-i", "pipe:0",
                "-r", &rate.to_string(),
                "-fps_mode", "cfr",
                "-an",
                "-vf",
                if matches!(filename, "composite.mp4" | "screen.mp4") {
                    "scale=1920:1080:force_original_aspect_ratio=decrease:force_divisible_by=2:out_color_matrix=bt709:out_range=tv:flags=bicubic+accurate_rnd,format=yuv420p,pad=1920:1080:(ow-iw)/2:(oh-ih)/2,setsar=1"
                } else {
                    "pad=ceil(iw/2)*2:ceil(ih/2)*2,scale=out_color_matrix=bt709:out_range=tv:flags=bicubic+accurate_rnd,format=yuv420p"
                },
                "-c:v",
                "libx264",
                "-preset",
                "ultrafast",
                "-tune",
                "zerolatency",
                "-crf",
                "16",
                "-colorspace", "bt709", "-color_trc", "bt709", "-color_primaries", "bt709",
                "-threads",
                &threads.to_string(),
                "-g",
                &(rate * 2).to_string(),
                "-movflags",
                "+frag_keyframe+empty_moov+default_base_moof",
            ]);
        } else {
            cmd.args([
                "-f",
                "f32le",
                "-analyzeduration",
                "0",
                "-probesize",
                "32",
                "-ar",
                &rate.to_string(),
                "-ac",
                "2",
                "-i",
                "pipe:0",
                "-c:a",
                "flac",
                "-threads",
                "1",
            ]);
        }
        let mut child = cmd
            .arg(folder.join(filename))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(Process)
            .map_err(|_| "Could not start the local FFmpeg encoder.")?;
        child.write(&header)?;
        Ok(child)
    }
    fn write(&mut self, bytes: &[u8]) -> Result<()> {
        self.0
            .stdin
            .as_mut()
            .unwrap()
            .write_all(bytes)
            .map_err(|_| "Recording encoder stopped. Check space and FFmpeg H.264 support.".into())
    }
    fn finish(mut self) -> Result<()> {
        drop(self.0.stdin.take());
        let status = self.0.wait().map_err(|e| e.to_string())?;
        if !status.success() {
            return Err(
                "Could not finish the recording. Check disk space and FFmpeg support.".into(),
            );
        }
        Ok(())
    }
}

pub fn record(
    req: &Request,
    tool: &Path,
    rx: mpsc::Receiver<Control>,
    replay: Vec<f32>,
    mut report: impl FnMut(Update, [f32; 2], Option<&VideoFrame>) -> Result<()>,
) -> Result<bool> {
    if !matches!(req.fps, 30 | 60)
        || !matches!(req.countdown, 0 | 3 | 5)
        || !req.folder.is_absolute()
        || req
            .folder
            .read_dir()
            .map_err(|_| "Recording folder is unavailable.")?
            .next()
            .is_some()
    {
        return Err("Choose an empty recording folder and a supported frame rate.".into());
    }
    if !tool.is_file() {
        return Err("Install the bundled FFmpeg encoder and restart.".into());
    }
    let settings = creator_resources::Settings {
        cpu_percent: req.cpu_percent,
        ram_percent: req.ram_percent,
        ..Default::default()
    };
    settings.validate()?;
    let limits = creator_resources::Hardware::detect().budget(&settings);
    let budget = ResourceBudget {
        threads: limits.threads.min(3),
        ram_bytes: limits.memory_bytes / 4,
        ..Default::default()
    };
    let mut recorder = Recorder::default();
    let advance = |r: &mut Recorder, event| {
        r.advance(r.snapshot().1, event)
            .map_err(|_| "Invalid recording transition.")
    };
    advance(&mut recorder, Event::Select)?;
    let mut source = req.screen.split(':');
    let kind = source.next();
    let id = source
        .next()
        .filter(|v| !v.is_empty())
        .ok_or("Choose a screen.")?;
    let owner = source.next().and_then(|s| s.parse().ok());
    let target = match kind {
        Some("display") => DeviceChoice::Display(id.into()),
        Some("window") => DeviceChoice::Window(id.into()),
        _ => return Err("Choose a screen or window.".into()),
    };
    let mut extra = Vec::new();
    if let Some(m) = &req.microphone {
        extra.push(DeviceChoice::Microphone(m.clone()));
    }
    if let Some(m) = &req.output {
        extra.push(DeviceChoice::SystemAudio(m.clone()));
    }
    if let Some(m) = &req.camera {
        extra.push(DeviceChoice::Camera(m.clone()));
    }
    let rate = |hz| Rate {
        numerator: NonZeroU32::new(hz).unwrap(),
        denominator: NonZeroU32::MIN,
    };
    let request = Arc::new(CaptureConfig {
        target,
        extra_devices: extra,
        profile: VideoProfile {
            width: 1920,
            height: 1080,
            fps: rate(req.fps),
            pixel_aspect: rate(1),
            codec: "h264".into(),
            color_space: "bt709".into(),
            alpha_mode: "opaque".into(),
        },
        pointer: true,
        pointer_metadata: req.pointer_metadata,
        destination: req.folder.clone(),
    });
    let (audio_tx, audio) = mpsc::sync_channel(256);
    let (fail_tx, failures) = mpsc::sync_channel(8);
    let feed = Arc::new(sources::Feed {
        ctx: TaskContext::default(),
        #[cfg(any(windows, target_os = "macos"))]
        inputs: Default::default(),
        frames: Default::default(),
        audio: audio_tx,
        failures: fail_tx,
    });
    let ctx = &feed.ctx;
    let enabled = Inputs {
        microphone: req.microphone.is_some(),
        system: req.output.is_some(),
        camera: req.camera.is_some(),
    };
    let active = [true, enabled.microphone, enabled.system, enabled.camera];
    let mut pending: [Option<LiveProbe>; 4] = Default::default();
    let mut pointer = None;
    let mut separate_pointer = false;
    let mut pictures: [Option<VideoFrame>; 2] = Default::default();
    let mut sizes = [[0; 2]; 2];
    let mut tuning = req.tuning;
    let mut narration = Narration::default();
    let mut processed = Vec::new();
    let enhanced = enabled.microphone
        && (tuning.noise_reduction > 0
            || tuning.gain_db != 0
            || tuning.low_cut
            || tuning.limit
            || tuning.level_voice);
    let mut presenter = Presenter::default();
    let process_camera = |frame: &VideoFrame, tuning, state: &mut Presenter, grid| {
        key_presenter_matte(ctx, frame, tuning, state, grid)
            .map_err(|_| "Camera effect unavailable. Choose Original and retry.".to_owned())
    };
    if enabled.camera
        && (tuning.backdrop == Backdrop::Image || req.check == Some(Check::Camera))
        && let Some(path) = &req.background
    {
        let error = "Cannot load this background. Choose a PNG or JPEG up to 4096 × 4096.";
        let mut reader = image::io::Reader::open(path)
            .map_err(|_| error)?
            .with_guessed_format()
            .map_err(|_| error)?;
        let mut bounds = image::io::Limits::default();
        bounds.max_image_width = Some(4096);
        bounds.max_image_height = Some(4096);
        bounds.max_alloc = Some(96 << 20);
        reader.limits(bounds);
        let decoded = reader.decode().map_err(|_| error)?;
        presenter.brand = Some(decoded);
    }
    let mut encoders: [Option<Process>; 6] = Default::default();
    // Borrow the same picture buffers until both pipes accept them. No
    // backlog, per-frame thread creation or use of the shared Rayon pool.
    let writers = if enabled.camera && req.check.is_none() && limits.threads >= 5 {
        rayon::ThreadPoolBuilder::new().num_threads(2).build().ok()
    } else {
        None
    };
    let mut peaks = [0_f32; 2];
    let mut last = [Instant::now(); 4];
    let mut audio_rates = [0u32; 2];
    let mut audio_counts = [0u64; 2];
    let mut signal = [false; 2];
    let mut recording_at = None;
    let mut countdown_at = None;
    let mut prior = Duration::ZERO;
    let mut frames = 0u64;
    let mut finishing = false;
    let mut spare = Vec::new();
    let mut camera_gap = false;
    let mut scheduled:Option<ScheduledTake>=None;
    let mut missed_frames=0u64;
    let mut recent_skips=std::collections::VecDeque::with_capacity(3);
    // CC-79. Report isolation only after the native source delivered a
    // picture. CC-72 verifies the owner or excludes the editor process.
    // CC-68 reads an isolated XComposite pixmap, never a desktop crop.
    // Opaque pickers and desktop acquisition cannot establish isolation.
    let controller_excluded=req.check.is_none() && req.editor_pid!=0 && (
        cfg!(target_os="macos") ||
        (cfg!(target_os="linux") && kind==Some("window")
            && req.controller_xid.is_some_and(|editor| editor!=0
                && id.parse::<u32>().is_ok_and(|window|window!=0 && window!=editor)))
    );
    let mut previewed = false;
    let mut free = 0;
    let mut next_check = Instant::now();
    let mut next_report = Instant::now();
    let mut journal: Option<fs::File> = None;
    let take_id = req
        .folder
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("Invalid take name.")?;
    let portal = id == "portal";
    let mut first_screen = None;
    let started = Instant::now();
    report(
        Update::Waiting(
            if portal {
                "Permission required. Choose what to share in the system picker before scheduling."
            } else {
                "Checking live sources. Complete any system permission prompts before scheduling."
            }
            .into(),
        ),
        peaks,
        None,
    )?;
    // Drop the device owners even when a read blocks or preflight fails.
    struct LiveInputs(Arc<sources::Feed>);
    impl Drop for LiveInputs {
        fn drop(&mut self) {
            self.0.ctx.cancelled.store(true, Ordering::Release);
            #[cfg(any(windows, target_os = "macos"))]
            self.0.inputs.lock().unwrap().clear();
        }
    }
    let live_inputs = LiveInputs(feed.clone());
    sources::start(
        feed.clone(),
        request.clone(),
        budget,
        tool,
        req.editor_pid,
        owner,
        req.check.is_none(),
    );
    // CC-64 / CC-119. Stream the microphone directly to a project take.
    // Unlike a device audition this has no fixed duration or in-memory replay.
    if req.check == Some(Check::Narration) {
        if !enabled.microphone || enabled.system || enabled.camera {
            return Err("Narration requires only a microphone.".into());
        }
        let mut encoder = None;
        let mut rate = 0;
        loop {
            match rx.recv_timeout(Duration::from_millis(4)) {
                Ok(Control::Stop) => break,
                Ok(Control::Cancel) | Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(false),
                _ => {}
            }
            if let Ok((_, reason)) = failures.try_recv() {
                return Err(reason);
            }
            if last[0].elapsed() > Duration::from_secs(10) {
                return Err("No microphone samples. Check access and refresh devices.".into());
            }
            for (_, block, _) in audio.try_iter().take(64) {
                last[0] = Instant::now();
                if encoder.is_none() {
                    rate = block.sample_rate.get();
                    encoder = Some(Process::encoder(tool, &req.folder, "Narration.flac", None, rate, 1)?);
                }
                if block.channels != 2 || rate != block.sample_rate.get() {
                    return Err("Microphone format changed during narration.".into());
                }
                let samples = if enhanced && rate == 48000 {
                    enhance_narration(&mut narration, &block.samples, tuning, false, &mut processed);
                    processed.as_slice()
                } else {
                    &block.samples[..]
                };
                encoder.as_mut().unwrap().write(bytemuck::cast_slice(samples))?;
                frames += (block.samples.len() / 2) as u64;
                // Meter the audio actually written, including noise reduction.
                const FLAC_STEP: f32 = 1. / 8_388_608.;
                peaks[0] = samples.iter().fold(peaks[0], |m, x| m.max(x.abs()));
                signal[1] |= peaks[0] >= FLAC_STEP;
                if !signal[0] && !signal[1] {
                    signal[0] = block.samples.iter().any(|x| x.abs() >= FLAC_STEP);
                }
                if Instant::now() >= next_report {
                    report(Update::Live {
                        millis: frames * 1000 / u64::from(rate),
                        paused: false,
                        camera_gap: false, missed_frames:0,free_mb:0,
                        controller_excluded:false, overloaded:false,
                    }, peaks, None)?;
                    peaks[0] = 0.;
                    next_report = Instant::now() + Duration::from_millis(60);
                }
            }
        }
        drop(live_inputs);
        report(Update::Finalizing, [0.; 2], None)?;
        let mut encoder = encoder.ok_or("No microphone samples received.")?;
        if enhanced && rate == 48000 {
            enhance_narration(&mut narration, &[], tuning, true, &mut processed);
            encoder.write(bytemuck::cast_slice(&processed))?;
            signal[1] |= processed.iter().any(|x| x.abs() >= 1. / 8_388_608.);
        }
        encoder.finish()?;
        if !signal[1] {
            return Err(if signal[0] {
                "Audio processing silenced this take. Reduce noise reduction and try again. Timeline unchanged."
            } else {
                "No microphone signal. Check mute or choose another microphone. Timeline unchanged."
            }.into());
        }
        return Ok(true);
    }
    // CC-64.03. Device auditions never request a display, never publish
    // a take and keep at most ten seconds of microphone data in memory.
    if let Some(check) = req.check {
        use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
        let mut sample = replay;
        let mut clipped = false;
        let mut last_input = Instant::now();
        if matches!(check, Check::Mic | Check::Camera) {
            loop {
                match rx.recv_timeout(Duration::from_millis(6)) {
                    Ok(Control::Tune(v)) if check == Check::Camera => {
                        tuning = v;
                    }
                    Ok(Control::Cancel | Control::Stop)
                    | Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(false),
                    _ => {}
                }
                if let Ok((_, reason)) = failures.try_recv() {
                    return Err(reason);
                }
                if last_input.elapsed() > Duration::from_secs(10) {
                    return Err("No samples received. Check operating system permissions and the selected device.".into());
                }
                if check == Check::Camera {
                    if Instant::now() >= next_report
                        && let Some((_, frame, _, _)) = {
                            let mut latest = feed.frames[1].lock().unwrap();
                            latest.take()
                        }
                    {
                        last_input = Instant::now();
                        let picture = process_camera(&frame, tuning, &mut presenter, true)?;
                        report(
                            Update::Checking {
                                message: if tuning.backdrop != Backdrop::Original
                                    && !presenter.visible
                                {
                                    "No presenter detected. Check framing or switch to Original."
                                        .into()
                                } else {
                                    format!("Live · {} × {}", frame.size[0], frame.size[1])
                                },
                                clipped: false,
                                levels: Vec::new(),
                            },
                            peaks,
                            Some(&picture),
                        )?;
                        next_report = Instant::now() + Duration::from_millis(55);
                    }
                    continue;
                }
                while let Ok((_, block, _)) = audio.try_recv() {
                    last_input = Instant::now();
                    if block.channels != 2 || block.sample_rate.get() != 48000 {
                        return Err("Select a 48 kHz microphone.".into());
                    }
                    let n = block.samples.len().min(MIC_SAMPLES - sample.len());
                    sample.extend_from_slice(&block.samples[..n]);
                    let peak = block.samples.iter().fold(0f32, |m, x| m.max(x.abs()));
                    clipped |= peak >= 0.995;
                    peaks[0] = peaks[0].max(peak);
                    if Instant::now() >= next_report {
                        let tail = &sample[sample.len().saturating_sub(9600)..];
                        let levels = tail
                            .chunks(160)
                            .map(|chunk| chunk.iter().fold(0f32, |m, x| m.max(x.abs())))
                            .collect();
                        report(
                            Update::Checking {
                                message: format!(
                                    "Microphone · {:.1} / {MIC_SECONDS} s",
                                    sample.len() as f32 / 96000.
                                ),
                                clipped,
                                levels,
                            },
                            peaks,
                            None,
                        )?;
                        peaks[0] = 0.;
                        next_report = Instant::now() + Duration::from_millis(80);
                    }
                    if sample.len() == MIC_SAMPLES {
                        break;
                    }
                }
                if sample.len() == MIC_SAMPLES {
                    break;
                }
            }
        }
        drop(live_inputs);
        if check == Check::Mic {
            report(
                Update::MicSample {
                    samples: sample.clone(),
                },
                [0.; 2],
                None,
            )?;
        }
        let host = cpal::default_host();
        let error = "Cannot play through this speaker. Check the selected output and its format.";
        let output = if let Some(id) = &req.speaker {
            host.output_devices()
                .map_err(|_| error)?
                .find(|d| d.id().is_ok_and(|s| s.to_string() == *id))
        } else {
            host.default_output_device()
        }
        .ok_or(error)?;
        let config = output.default_output_config().map_err(|_| error)?;
        let channels = config.channels() as usize;
        let hz = config.sample_rate() as usize;
        if hz == 0 || channels == 0 {
            return Err(error.into());
        }
        let playback = matches!(check, Check::Mic | Check::Replay);
        if playback {
            enhance_narration(&mut narration, &sample, tuning, true, &mut processed);
        }
        report(
            Update::Checking {
                message: if playback {
                    "Playing your mic test".into()
                } else {
                    "Playing left, then right".into()
                },
                clipped,
                levels: vec![],
            },
            [0.; 2],
            None,
        )?;
        let volume = f32::from(req.volume.min(100)) / 100.;
        let mut cursor = 0usize;
        let total = if playback { MIC_SECONDS * hz } else { 2 * hz };
        let (done, wait) = mpsc::sync_channel(1);
        let failed = done.clone();
        let stream_error = done.clone();
        let mut render = move |channel: usize| {
            let n = cursor / channels;
            cursor += 1;
            if n >= total {
                if cursor == total * channels + 1 {
                    let _ = done.try_send(true);
                }
                return 0.;
            }
            if playback {
                return processed
                    .get((n * 48000 / hz) * 2 + channel.min(1))
                    .copied()
                    .unwrap_or(0.)
                    * volume;
            }
            if channels > 1 && channel != n / hz {
                return 0.;
            }
            let t = (n % hz) as f32 / hz as f32;
            let envelope = (t * 40.).min(1.).min((0.8 - t) * 40.).max(0.);
            0.22 * volume
                * envelope
                * (t * std::f32::consts::TAU * if n < hz { 440. } else { 660. }).sin()
        };
        let format = config.sample_format();
        let stream = output
            .build_output_stream_raw(
                config.config(),
                format,
                move |buffer, _| {
                    macro_rules! fill {
                        ($t:ty) => {
                            if let Some(out) = buffer.as_slice_mut::<$t>() {
                                for (i, v) in out.iter_mut().enumerate() {
                                    *v = <$t as cpal::FromSample<f32>>::from_sample_(render(
                                        i % channels,
                                    ));
                                }
                            }
                        };
                    }
                    match format {
                        cpal::SampleFormat::F32 => fill!(f32),
                        cpal::SampleFormat::I16 => fill!(i16),
                        cpal::SampleFormat::U16 => fill!(u16),
                        cpal::SampleFormat::I32 => fill!(i32),
                        _ => {
                            let _ = failed.try_send(false);
                        }
                    }
                },
                move |_| {
                    let _ = stream_error.try_send(false);
                },
                None,
            )
            .map_err(|_| error)?;
        stream.play().map_err(|_| error)?;
        let start = Instant::now();
        loop {
            if !matches!(
                rx.recv_timeout(Duration::from_millis(20)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ) {
                return Ok(false);
            }
            if let Ok(result) = wait.try_recv() {
                if !result {
                    return Err(error.into());
                }
                std::thread::sleep(Duration::from_millis(120));
                return Ok(false);
            }
            if start.elapsed() > Duration::from_secs((MIC_SECONDS + 4) as u64) {
                return Err(error.into());
            }
        }
    }

    advance(&mut recorder, Event::Selected)?;
    loop {
        let poll = if recorder.snapshot().0 == Phase::Recording {
            Duration::ZERO
        } else {
            Duration::from_millis(3)
        };
        let control = match rx.recv_timeout(poll) {
            Ok(control) => Some(control),
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err("Editor disconnected.".into()),
            Err(mpsc::RecvTimeoutError::Timeout) => None,
        };
        let now = Instant::now();
        let phase = recorder.snapshot().0;
        let elapsed =
            prior + recording_at.map_or(Duration::ZERO, |t| now.saturating_duration_since(t));
        let at = Timestamp {
            ticks: elapsed.as_micros() as i64,
            rate: rate(1_000_000),
        };
        let mut pausing = false;
        // A schedule is bound to this live picker grant. The editor must
        // still request Start from a current preview at the scheduled time.
        let control=if let Some(Control::Schedule{start,stop,offset})=control{
            if !previewed || phase!=Phase::Checking || scheduled.is_some() || offset.unsigned_abs()>86400 {
                return Err("Open a fresh preview to schedule recording.".into())
            }
            let zone=format!("UTC{}{:02}:{:02}",if offset<0 {"-"}else{"+"},offset.unsigned_abs()/3600,offset.unsigned_abs()/60%60);
            scheduled=Some(creator_capture_api::cc_076::schedule_local_capture(ctx,&request,start,Some(stop),&zone)
                .map_err(|_|"Cannot save this schedule. Open a fresh preview and select a future time.")?);
            None
        }else{control};
        let control=if let Some(plan)=&scheduled {
            let wall=SystemTime::now();
            if matches!(phase,Phase::Checking|Phase::Countdown) && wall.duration_since(plan.start).is_ok_and(|late|late>Duration::from_secs(3)){
                return Err("Scheduled start missed. Reopen preview to check desktop sharing and devices.".into())
            }
            if phase==Phase::Checking && matches!(control,Some(Control::Start)) {
                if wall<plan.start || active.iter().enumerate().any(|(i,on)|*on && last[i].elapsed()>Duration::from_secs(3))
                    || fs4::available_space(&req.folder).unwrap_or(0)<128<<20 {
                    return Err("Scheduled start blocked. Check active inputs, permissions and disk space.".into())
                }
            }
            if matches!(phase,Phase::Recording|Phase::Paused) && plan.stop.is_some_and(|end|wall>=end ||
                elapsed>=end.duration_since(plan.start).unwrap_or_default()) {Some(Control::Stop)}else{control}
        }else{control};
        if let Some(command) = control {
            let command = match (phase, command) {
                (Phase::Recording | Phase::Paused, Control::Cancel) => Control::Stop,
                _ => command,
            };
            let (state, action, event) = match (phase, command) {
                (Phase::Checking, Control::Start) if previewed => (
                    CaptureState::Preflight,
                    RecorderControl::StartCountdown,
                    Event::Checked,
                ),
                (Phase::Checking | Phase::Countdown, Control::Cancel) => (
                    CaptureState::Preflight,
                    RecorderControl::Cancel,
                    Event::Cancel,
                ),
                (Phase::Recording, Control::Pause) => (
                    CaptureState::Recording,
                    RecorderControl::Pause,
                    Event::Paused,
                ),
                (Phase::Paused, Control::Resume) => (
                    CaptureState::Paused,
                    RecorderControl::Resume,
                    Event::Resumed,
                ),
                (Phase::Recording, Control::Stop) => {
                    (CaptureState::Recording, RecorderControl::Stop, Event::Stop)
                }
                (Phase::Paused, Control::Stop) => {
                    (CaptureState::Paused, RecorderControl::Stop, Event::Stop)
                }
                _ => continue,
            };
            let boundary = apply_recording_control(ctx, state, action, at, take_id)
                .map_err(|_| "Invalid recording control.")?;
            advance(&mut recorder, event)?;
            if matches!(command, Control::Start) {
                countdown_at = Some(now);
            }
            if let Some(log) = journal.as_mut() {
                writeln!(log,"{}",serde_json::json!({"event":boundary.reason,"take_us":at.ticks,"host_us":started.elapsed().as_micros()}))
                    .map_err(|_|"Cannot save timing.")?;
            }
            match command {
                Control::Cancel => {
                    ctx.cancelled.store(true, Ordering::Release);
                    return Ok(false);
                }
                Control::Stop => {
                    // Emit a final timestamp even if the last display was static.
                    finishing = true;
                    report(Update::Finalizing, [0.; 2], None)?;
                }
                Control::Pause => {
                    // Drain pending sound through the pause boundary first.
                    pointer=None;
                    prior = elapsed;
                    pausing = true;
                }
                Control::Resume => recording_at = Some(now),
                _ => {}
            }
            next_report = now;
            if !finishing && !pausing {
                continue;
            }
        }
        while let Ok((index, reason)) = failures.try_recv() {
            if finishing {
                break;
            }
            if index == 3 && matches!(phase, Phase::Recording | Phase::Paused) {
                camera_gap = true;
                if let Some(log) = journal.as_mut() {
                    writeln!(
                        log,
                        "{}",
                        serde_json::json!({"event":"camera-gap","take_us":at.ticks})
                    )
                    .map_err(|_| "Cannot save camera gap.")?;
                }
            } else if reason == "Selection cancelled." {
                return Ok(false);
            } else {
                return Err(reason);
            }
        }
        for (slot, stream) in [(0, 0), (1, 3)] {
            if finishing {
                break;
            }
            let latest = feed.frames[slot].lock().unwrap().take();
            if let Some((descriptor, picture, host, sample)) = latest {
                if slot == 0 {
                    separate_pointer = sample.is_some();
                    pointer=sample.filter(|_|phase==Phase::Recording && !pausing
                        && recording_at.is_some_and(|begin|host>=begin));
                    first_screen.get_or_insert(now);
                }
                if previewed && sizes[slot] != picture.size {
                    return Err("Recording size changed. Select the source again. Earlier fragments were retained.".into());
                }
                sizes[slot] = picture.size;
                last[stream] = host;
                if !previewed {
                    let mode = CaptureMode {
                        size: picture.size,
                        fps: request.profile.fps,
                    };
                    pending[stream] = Some(LiveProbe {
                        stream: descriptor,
                        sample: PacketData::Image(picture),
                        modes: vec![mode],
                        bytes_per_second: NonZeroU64::new(8_000_000).unwrap(),
                    });
                } else {
                    pictures[slot] = Some(picture);
                }
            }
        }
        while let Ok((descriptor, block, host)) = audio.try_recv() {
            if (finishing || pausing) && host > now {
                continue;
            }
            let index = descriptor.index as usize;
            let channel = index - 1;
            last[index] = host;
            peaks[channel] = block
                .samples
                .iter()
                .fold(peaks[channel], |m, v| m.max(v.abs()))
                .min(1.);
            if !previewed {
                audio_rates[channel] = block.sample_rate.get();
                pending[index] = Some(LiveProbe {
                    stream: descriptor,
                    sample: PacketData::Sound(block),
                    modes: vec![],
                    bytes_per_second: NonZeroU64::new(384000).unwrap(),
                });
            } else if let Some(begin) = recording_at
                && host > begin
            {
                if block.sample_rate.get() != audio_rates[channel] || block.channels != 2 {
                    return Err("Audio format changed during recording.".into());
                }
                // A native callback marks the end of the sample block. Drop
                // pre-countdown or paused samples that straddle a boundary.
                let keep = ((host.duration_since(begin).as_secs_f64()
                    * block.sample_rate.get() as f64) as usize)
                    .min(block.samples.len() / 2);
                if keep > 0 {
                    encoders[index]
                        .as_mut()
                        .unwrap()
                        .write(bytemuck::cast_slice(
                            &block.samples[block.samples.len() - 2 * keep..],
                        ))?;
                    if index == 1 && enhanced {
                        enhance_narration(
                            &mut narration,
                            &block.samples[block.samples.len() - 2 * keep..],
                            tuning,
                            false,
                            &mut processed,
                        );
                        encoders[5]
                            .as_mut()
                            .unwrap()
                            .write(bytemuck::cast_slice(&processed))?;
                    }
                    if !signal[channel] {
                        signal[channel] = block.samples[block.samples.len() - 2 * keep..]
                            .iter().any(|&sample| sample != 0.0);
                    }
                    audio_counts[channel] += keep as u64;
                }
            }
        }
        if pausing {
            recording_at = None;
            continue;
        }
        if !previewed {
            if !active
                .iter()
                .enumerate()
                .all(|(i, yes)| !*yes || pending[i].is_some())
            {
                if first_screen.unwrap_or(started).elapsed()
                    > Duration::from_secs(if first_screen.is_none() && portal {
                        120
                    } else {
                        12
                    })
                {
                    return Err(
                        "Missing live source. Check permissions or disable the unavailable input."
                            .into(),
                    );
                }
                continue;
            }
            let actual = CaptureConfig {
                target: request.target.clone(),
                extra_devices: request.extra_devices.clone(),
                pointer: request.pointer,
                pointer_metadata: request.pointer_metadata,
                destination: req.folder.clone(),
                profile: VideoProfile {
                    width: sizes[0][0],
                    height: sizes[0][1],
                    ..request.profile.clone()
                },
            };
            let setup = preflight_capture(
                ctx,
                &actual,
                &req.folder,
                Preparation {
                    enabled,
                    auditions: &[],
                    script: None,
                    planned_duration: None,
                    finalization_bytes: NonZeroU64::new(128 << 20).unwrap(),
                    composed_bytes_per_second: NonZeroU64::new(8_000_000),
                },
                |device| {
                    Ok(CaptureGrant {
                        source: device.clone(),
                        scope_id: take_id.to_owned(),
                        expiry: None,
                    })
                },
                |grant| {
                    pending
                        .iter_mut()
                        .find(|p| {
                            p.as_ref()
                                .is_some_and(|p| p.stream.device.as_ref() == Some(&grant.source))
                        })
                        .and_then(Option::take)
                        .ok_or(io::ErrorKind::NotConnected.into())
                },
                |_, _| Err(io::ErrorKind::Unsupported.into()),
            )
            .map_err(|_| "Cannot validate recording setup.")?;
            if !setup.readiness.blockers.is_empty() {
                return Err(setup.readiness.blockers.join(" "));
            }
            for source in setup.sources {
                if let Preview::Picture(frame) = source.preview {
                    pictures[usize::from(matches!(source.device, DeviceChoice::Camera(_)))] =
                        Some(frame);
                }
            }
            free = setup.available_bytes.unwrap_or(0) / (1 << 20);
            previewed = true;
        }
        for index in 1..=2 {
            if active[index] && last[index].elapsed() > Duration::from_secs(3) {
                return Err("An audio stream stopped delivering samples.".into());
            }
        }
        if now >= next_check {
            free = fs4::available_space(&req.folder)
                .map_err(|_| "Recording folder unavailable.")?
                / (1 << 20);
            if free < 128 {
                return Err(
                    "Low disk space. Recording stopped and existing fragments were kept.".into(),
                );
            }
            next_check = now + Duration::from_secs(1);
        }
        let screen = pictures[0].as_ref().unwrap();
        // Preflight already has an authorized frame. Damage-driven streams
        // may not send another one until something actually changes.
        let wait = if scheduled.is_some(){Duration::ZERO}else{Duration::from_secs(req.countdown.into())};
        if let Some(begin) = countdown_at
            && begin.elapsed() >= wait
        {
            if scheduled.as_ref().is_some_and(|plan|SystemTime::now()<plan.start
                || plan.stop.is_some_and(|stop|SystemTime::now()>=stop)){
                return Err("Scheduled interval changed or elapsed. Reopen preview.".into())
            }
            let slots = if enabled.camera { 3 } else { 1 };
            let threads =
                ((limits.threads - 2 * usize::from(writers.is_some())) / slots).clamp(1, 8);
            encoders[0] = Some(Process::encoder(
                tool,
                &req.folder,
                "screen.mp4",
                Some(screen),
                req.fps,
                threads,
            )?);
            if enabled.camera {
                encoders[3] = Some(Process::encoder(
                    tool,
                    &req.folder,
                    "camera.mp4",
                    pictures[1].as_ref(),
                    req.fps,
                    threads,
                )?);
                encoders[4] = Some(Process::encoder(
                    tool,
                    &req.folder,
                    "composite.mp4",
                    Some(screen),
                    req.fps,
                    threads,
                )?);
            }
            for (i, name) in [(1, "microphone.flac"), (2, "computer.flac")] {
                if active[i] {
                    encoders[i] = Some(Process::encoder(
                        tool,
                        &req.folder,
                        name,
                        None,
                        audio_rates[i - 1],
                        1,
                    )?);
                }
            }
            if enhanced {
                if audio_rates[0] != 48000 {
                    return Err("Microphone enhancement requires 48 kHz input.".into());
                }
                encoders[5] = Some(Process::encoder(
                    tool,
                    &req.folder,
                    "voice.flac",
                    None,
                    48000,
                    1,
                )?);
            }
            if enabled.camera
                && let Backdrop::Scene(scene) = tuning.backdrop
            {
                let (_, bytes) = SCENES
                    .iter()
                    .find(|(s, _)| *s == scene)
                    .ok_or("Unknown camera background.")?;
                fs::write(req.folder.join("background.jpg"), bytes)
                    .map_err(|_| "Cannot save the recording background.")?;
            }
            if enabled.camera && tuning.backdrop == Backdrop::Image {
                presenter
                    .brand
                    .as_ref()
                    .ok_or("Choose a custom background first.")?
                    .save(req.folder.join("background.png"))
                    .map_err(|_| "Cannot save the recording background.")?;
            }
            let mut log = fs::File::create_new(req.folder.join("timing.jsonl"))
                .map_err(|_| "Cannot write recording timing.")?;
            writeln!(log,"{}",serde_json::json!({"version":1,"event":"start","pointer_metadata_requested":req.pointer_metadata,"pointer_metadata":separate_pointer,
                "click_events":false,"scheduled":scheduled.is_some(),"started_at":SystemTime::now(),"fps":req.fps,"tuning":tuning,"camera":req.camera.is_some(),"corner":req.corner,
                "microphone":enabled.microphone,"computer":enabled.system,"host_us":started.elapsed().as_micros()})).map_err(|_|"Cannot write recording timing.")?;
            journal = Some(log);
            recording_at = Some(Instant::now());
            advance(&mut recorder, Event::Started)?;
            countdown_at = None;
            next_report = now;
            continue;
        }
        let due = (elapsed.as_nanos() * req.fps as u128 / 1_000_000_000) as u64 + 1;
        let writing = (phase == Phase::Recording || finishing) && frames < due;
        if finishing && !writing {
            break;
        }
        if !writing && now < next_report {
            if phase == Phase::Recording {
                std::thread::sleep(Duration::from_millis(1));
            }
            continue;
        }
        let pip = if let Some(camera) = pictures[1].as_ref()
            && !camera_gap
        {
            let processed;
            let camera = if tuning.brightness != 0
                || tuning.contrast != 0
                || tuning.mirror
                || tuning.backdrop != Backdrop::Original
            {
                processed = process_camera(camera, tuning, &mut presenter, false)?;
                &processed
            } else {
                camera
            };
            Some(
                compose_live_camera_preview(
                    ctx,
                    screen,
                    camera,
                    req.corner,
                    std::mem::take(&mut spare),
                )
                .map_err(|_| "Cannot compose the camera inset.")?,
            )
        } else {
            None
        };
        let picture = pip.as_ref().unwrap_or(screen);
        if writing {
            // One cluster per picture. The timestamp advances over skipped
            // ticks, so FFmpeg holds the previous picture without queueing
            // redundant full-resolution frames in the capture worker.
            let tick = if frames == 0 { 0 } else { due - 1 };
            let skipped=tick.saturating_sub(frames);
            missed_frames=missed_frames.saturating_add(skipped);
            for _ in 0..skipped.min(3) {
                if recent_skips.len()==3 {recent_skips.pop_front();}
                recent_skips.push_back(now);
            }
            let ms = (tick * 1000 + u64::from(req.fps) / 2) / u64::from(req.fps);
            let send_picture =
                |out: &mut Option<Process>, src: Option<&VideoFrame>| -> Result<()> {
                    let Some(src) = src else { return Ok(()) };
                    let size = u32::try_from(src.pixels.len()).map_err(|_| "Frame too large.")?;
                    if size > 0x0fff_ff00 {
                        return Err("Frame too large.".into());
                    }
                    // Cluster includes Timestamp (10 bytes), SimpleBlock prefix
                    // (5), track number, relative time and keyframe flag (4).
                    let mut prefix = [0u8; 27];
                    prefix[..4].copy_from_slice(&[0x1f, 0x43, 0xb6, 0x75]);
                    prefix[4..8].copy_from_slice(&(0x1000_0000 | (size + 19)).to_be_bytes());
                    prefix[8..10].copy_from_slice(&[0xe7, 0x88]);
                    prefix[10..18].copy_from_slice(&ms.to_be_bytes());
                    prefix[18] = 0xa3;
                    prefix[19..23].copy_from_slice(&(0x1000_0000 | (size + 4)).to_be_bytes());
                    prefix[23..].copy_from_slice(&[0x81, 0, 0, 0x80]);
                    let encoder = out.as_mut().ok_or("Video encoder is unavailable.")?;
                    encoder.write(&prefix)?;
                    encoder.write(&src.pixels)
                };
            let [main, _, _, camera, mixed, _] = &mut encoders;
            let originals = || {
                send_picture(main, Some(screen))?;
                send_picture(camera, pictures[1].as_ref().filter(|_| !camera_gap))
            };
            let composite = || send_picture(mixed, enabled.camera.then_some(picture));
            if let Some(pool) = &writers {
                let (a, b) = pool.join(originals, composite);
                a?;
                b?;
            } else {
                let (mut originals, mut composite) = (originals, composite);
                originals()?;
                composite()?;
            }
            // Only published, pause-adjusted recording frames enter the
            // journal. Never emit samples for preview, pause or Stop.
            if !finishing && !pausing && let Some(p)=pointer.take() && let Some(log)=journal.as_mut(){
                writeln!(log,"{}",serde_json::json!({"event":"pointer","frame":tick,"source_pts":p.at,
                    "tip":p.tip,"shape":p.shape,"hotspot":p.hotspot,"scale":p.scale,"size":screen.size}))
                    .map_err(|_|"Cannot save pointer timing.")?;
            }
            frames = tick + 1;
        }
        if finishing {
            break;
        }
        if now >= next_report {
            let update = if let Some(begin) = countdown_at {
                Update::Countdown(wait.saturating_sub(begin.elapsed()).as_secs_f32().ceil() as u32)
            } else if phase == Phase::Checking {
                Update::Preview {
                    controller_excluded,
                    width: screen.size[0],
                    height: screen.size[1],
                    free_mb: free,
                }
            } else {
                Update::Live {
                    millis: elapsed.as_millis() as u64,
                    paused: phase == Phase::Paused,
                    camera_gap, missed_frames, free_mb:free, controller_excluded,
                    overloaded:phase!=Phase::Paused && recent_skips.len()==3
                        && now.saturating_duration_since(recent_skips[0])<Duration::from_secs(1),
                }
            };
            report(update, peaks, Some(picture))?;
            peaks = [0.; 2];
            next_report = Instant::now() + Duration::from_millis(125);
        }
        if let Some(p) = pip {
            spare = p.pixels;
        }
    }
    drop(live_inputs);
    if frames == 0 {
        return Err("No video captured.".into());
    }
    if enhanced {
        enhance_narration(&mut narration, &[], tuning, true, &mut processed);
        encoders[5]
            .as_mut()
            .unwrap()
            .write(bytemuck::cast_slice(&processed))?;
    }
    for encoder in encoders.into_iter().flatten() {
        encoder.finish()?;
    }
    if let Some(log) = journal {
        log.sync_all()
            .map_err(|_| "Cannot save recording timing.")?;
    }
    let video = if enabled.camera {
        "composite.mp4"
    } else {
        "screen.mp4"
    };
    let mut mux = Command::new(tool);
    mux.current_dir(&req.folder)
        .args(["-nostdin", "-loglevel", "error", "-n", "-i", video]);
    let mut inputs = 0;
    for (i, name) in [(1, "microphone.flac"), (2, "computer.flac")] {
        if active[i] {
            if audio_counts[i - 1] == 0 {
                return Err("Missing recorded audio.".into());
            }
            mux.args([
                "-i",
                if i == 1 && enhanced {
                    "voice.flac"
                } else {
                    name
                },
            ]);
            inputs += 1;
        }
    }
    mux.args(["-map", "0:v:0", "-c:v", "copy"]);
    if inputs > 0 {
        // A connected but digitally silent device must not consume
        // half the mix headroom. Keep both local source files intact.
        let filter = if inputs == 2 && !signal[0] {
            "[2:a]apad[mix]"
        } else if inputs == 2 && signal[1] {
            "[1:a][2:a]amix=inputs=2:duration=longest,apad[mix]"
        } else {
            "[1:a]apad[mix]"
        };
        mux.args([
            "-filter_complex",
            filter,
            "-map",
            "[mix]",
            "-c:a",
            "aac",
            "-ar",
            "48000",
            "-ac",
            "2",
            "-b:a",
            "256k",
            "-t",
            &format!("{:.9}", frames as f64 / req.fps as f64),
        ]);
    }
    let staged = req.folder.join("finishing.mp4");
    let output = req.folder.join("Recording.mp4");
    Process(
        mux.args(["-movflags", "+faststart", "finishing.mp4"])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?,
    )
    .finish()?;
    let info = creator_probe::inspect_local(&staged, None)?;
    if info.duration_ms == 0
        || !info
            .streams
            .iter()
            .any(|s| s.codec == "h264" && s.kind == "video")
        || (inputs != 0
            && !info
                .streams
                .iter()
                .any(|s| s.codec == "aac" && s.kind == "audio" && s.sample_rate == 48000))
    {
        return Err("Could not verify the completed picture and audio.".into());
    }
    fs::File::open(&staged)
        .and_then(|f| f.sync_all())
        .and_then(|_| fs::rename(&staged, &output))
        .map_err(|e| e.to_string())?;
    if enhanced {
        let _ = fs::remove_file(req.folder.join("voice.flac"));
    }
    if enabled.camera {
        let _ = fs::remove_file(req.folder.join(video));
    } else if inputs == 0 {
        let _ = fs::remove_file(req.folder.join("screen.mp4"));
    }
    advance(&mut recorder, Event::Finalized)?;
    Ok(true)
}
