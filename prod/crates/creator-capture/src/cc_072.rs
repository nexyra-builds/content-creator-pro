//! CC-72 · Implement ScreenCaptureKit content filters and system sound
//! Assignment: planning/tickets/CC-72.md
//! Prerequisites: CC-63, CC-65, CC-66

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-72.01–05. The picker supplies the window owner's PID and the recorder
/// UI PID, including when the recorder runs in a different process. Use None
/// for owner on a display and for controls on a headless capture worker.
pub struct MacSelection<'a> {
    pub screen_index: u32,
    pub owner_pid: Option<u32>,
    pub controls_pid: Option<u32>,
    pub system: Option<(u32, &'a CaptureGrant)>,
    pub replacement_live: &'a std::sync::atomic::AtomicBool,
}

/// CC-72.02–05. Borrowed on the capture worker. BGRA pixels stay in native
/// storage for direct Metal handoff. The audio scratch buffer is reused.
pub enum MacMedia<'a> {
    #[cfg(target_os = "macos")]
    Screen {
        pixels: &'a screencapturekit::CVPixelBuffer,
        geometry: crate::cc_065::CaptureGeometry,
        cursor_embedded: bool,
    },
    System(&'a AudioBuffer),
}

/// CC-72.02. Sequence and device time are independent for each source.
/// Host time marks arrival at the native callback, before queueing.
pub struct MacSample<'a> {
    pub descriptor: &'a StreamDescriptor,
    pub pts: Timestamp,
    pub host: std::time::Instant,
    pub sequence: u64,
    pub media: MacMedia<'a>,
}

/// CC-72 · Implement ScreenCaptureKit content filters and system sound
///
/// Select a Mac display or window and keep system audio separate from the clean screen.
///
/// Mac users can record the intended window while handling display changes and sharing permissions.
///
/// # Implementation checklist
/// - [ ] `CC-72.01` Enumerate authorized shareable content and install a display or window filter.
/// - [ ] `CC-72.02` Subscribe to timestamped screen and independent system-audio samples.
/// - [ ] `CC-72.03` Exclude the recorder preview and controls where supported.
/// - [ ] `CC-72.04` Handle source changes, mixed scale, display resets and permission revocation.
/// - [ ] `CC-72.05` Keep a visible cursor if replacement telemetry is unavailable.
/// - [ ] `CC-72.06` Release the stream on cancellation and termination.
///
/// # Required behavior and failure handling
/// Exercise window and display recording on Intel and M1. Deny and regrant sharing, move between displays and verify no duplicate preview, exposed unrelated window or false success.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
/// CC-72.01–06. Call on the admitted capture worker with decimal display or
/// window IDs. Optional SystemAudio("system") is ScreenCaptureKit's mix for
/// the same content filter. Never request a microphone here. Return true
/// to consume another sample, false to finish. A successful return requires
/// at least one valid sample from every requested track.
pub fn open_screen_capture_kit(
    ctx: &TaskContext,
    request: &CaptureConfig,
    grant: &CaptureGrant,
    budget: ResourceBudget,
    selection: MacSelection<'_>,
    mut accept: impl FnMut(MacSample<'_>) -> Result<bool, Failure>,
) -> Result<Vec<StreamDescriptor>, Failure> {
    use std::sync::atomic::Ordering::Acquire;
    #[cfg(target_os = "macos")]
    use std::sync::atomic::Ordering::Release;
    const LOST: Failure = Failure::Unavailable("CC-72");
    const INVALID: Failure = Failure::Invalid("CC-72");
    let check = || {
        if ctx.cancelled.load(Acquire) {
            return Err(Failure::Cancelled("CC-72"));
        }
        let expired = |g: &CaptureGrant| g.expiry.is_some_and(|t| t <= SystemTime::now());
        if expired(grant) || selection.system.is_some_and(|(_, g)| expired(g)) {
            return Err(LOST);
        }
        Ok(())
    };
    check()?;
    let raw_id = match (&request.target, selection.owner_pid) {
        (DeviceChoice::Display(id), None) => id,
        (DeviceChoice::Window(id), Some(1..=0x7fff_ffff)) => id,
        _ => return Err(INVALID),
    };
    let id = raw_id.parse::<u32>().map_err(|_| INVALID)?;
    let mut sounds = request
        .extra_devices
        .iter()
        .filter(|d| matches!(d, DeviceChoice::SystemAudio(_)));
    match (sounds.next(), selection.system) {
        (None, None) => {}
        (Some(device @ DeviceChoice::SystemAudio(route)), Some((index, sound)))
            if route == "system"
                && *device == sound.source
                && !sound.scope_id.trim().is_empty()
                && index != selection.screen_index
                && sounds.next().is_none() => {}
        _ => return Err(INVALID),
    }
    if id == 0
        || id.to_string() != *raw_id
        || request.target != grant.source
        || grant.scope_id.trim().is_empty()
        || selection
            .controls_pid
            .is_some_and(|p| p == 0 || p > i32::MAX as u32)
        || budget.threads == 0
        || budget.ram_bytes == 0
        || request.profile.width == 0
        || request.profile.height == 0
        || request.profile.fps.numerator.get() > i32::MAX as u32
    {
        return Err(INVALID);
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = &mut accept;
        Err(LOST)
    }
    #[cfg(target_os = "macos")]
    {
        use SCStreamOutputType::{Audio, Screen};
        use screencapturekit::{cm::SCFrameStatus, prelude::*, stream::configuration::color_space};
        use std::{
            sync::{Arc, atomic::AtomicBool, mpsc},
            time::Instant,
        };

        // CC-72.01,03. A desktop-independent window filter must never
        // degrade to a screen crop. Excluding applications also covers
        // recorder controls opened after the initial snapshot.
        let content = SCShareableContent::create()
            .with_on_screen_windows_only(true)
            .get()
            .map_err(|_| LOST)?;
        check()?;
        let is_recorder =
            |pid: u32| pid == std::process::id() || Some(pid) == selection.controls_pid;
        let filter = if let Some(owner) = selection.owner_pid {
            let window = content
                .windows()
                .into_iter()
                .find(|w| w.window_id() == id)
                .ok_or(LOST)?;
            if is_recorder(owner)
                || !window.is_on_screen()
                || window
                    .owning_application()
                    .is_none_or(|app| app.process_id() != owner as i32)
            {
                return Err(LOST);
            }
            SCContentFilter::create().with_window(&window).build()
        } else {
            let display = content
                .displays()
                .into_iter()
                .find(|d| d.display_id() == id)
                .ok_or(LOST)?;
            let apps = content.applications();
            let excluded: Vec<_> = apps
                .iter()
                .filter(|app| is_recorder(app.process_id() as u32))
                .collect();
            if selection
                .controls_pid
                .is_some_and(|pid| !excluded.iter().any(|app| app.process_id() == pid as i32))
            {
                return Err(LOST);
            }
            let builder = SCContentFilter::create().with_display(&display);
            if excluded.is_empty() {
                builder.with_excluding_windows(&[]).build()
            } else {
                builder.with_excluding_applications(&excluded, &[]).build()
            }
        }
        .map_err(|_| LOST)?;
        drop(content);

        // CC-72.04. Use the selected source's scale, not a main-monitor
        // scale. Check the surface pool against the lease before every
        // configuration change, including moves to a larger Retina display.
        const DEPTH: u32 = 3;
        const QUEUE: usize = 12;
        const AUDIO_FRAMES: usize = 8192;
        let audio_bytes = if selection.system.is_some() {
            ((QUEUE + 2) * AUDIO_FRAMES * 8) as u64
        } else {
            0
        };
        let fits = |surface: u64| {
            // In addition to the native surface pool, the worker owns
            // one packed mailbox picture and one readback buffer.
            surface
                .checked_mul(u64::from(DEPTH) + 2)
                .and_then(|n| n.checked_add(audio_bytes))
                .is_some_and(|n| n <= budget.ram_bytes)
        };
        let layout = |rect: CGRect, scale: f64| {
            let [x, y, width, height] = [
                rect.origin.x,
                rect.origin.y,
                rect.size.width,
                rect.size.height,
            ]
            .map(|n| (n * scale).round());
            if !scale.is_finite()
                || scale <= 0.0
                || !(scale as f32).is_finite()
                || ![x, y]
                    .iter()
                    .all(|n| (i32::MIN as f64..=i32::MAX as f64).contains(n))
                || ![width, height]
                    .iter()
                    .all(|n| (1.0..=i32::MAX as f64).contains(n))
            {
                return Err(LOST);
            }
            let native = [width as u32, height as u32];
            let row = (u64::from(native[0]) * 4).next_multiple_of(64);
            if !row.checked_mul(u64::from(native[1])).is_some_and(fits) {
                return Err(LOST);
            }
            Ok(crate::cc_065::CaptureGeometry {
                native,
                origin: [x as i32, y as i32],
                scale: scale as f32,
                crop: [0, 0, native[0], native[1]],
                rotation: 0,
            })
        };
        let mut target =
            layout(filter.content_rect(), f64::from(filter.point_pixel_scale()))?.native;
        let show_cursor = || !request.pointer || !selection.replacement_live.load(Acquire);
        let mut embedded = show_cursor();
        let fps = request.profile.fps;
        let mut config = SCStreamConfiguration::new()
            .with_width(target[0])
            .with_height(target[1])
            .with_queue_depth(DEPTH)
            .with_pixel_format(PixelFormat::BGRA)
            .with_minimum_frame_interval(&CMTime::new(
                i64::from(fps.denominator.get()),
                fps.numerator.get() as i32,
            ))
            .with_shows_cursor(embedded)
            .with_captures_audio(selection.system.is_some())
            .with_sample_rate(48000)
            .with_channel_count(2)
            .with_excludes_current_process_audio(true)
            .with_color_space_name(color_space::SRGB)
            .map_err(|_| LOST)?
            .with_ignores_shadows_single_window(true)
            .map_err(|_| LOST)?
            .with_preserves_aspect_ratio(true)
            .map_err(|_| LOST)?;

        // CC-72.02,06. No consumer, conversion or blocking send on an OS
        // callback. Overflow and revocation invalidate queued samples.
        let (tx, rx) = mpsc::sync_channel(QUEUE);
        let lost = Arc::new(AtomicBool::new(false));
        let overflow = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&lost);
        let delegate = ErrorHandler::new(move |_| stop.store(true, Release));
        let mut stream =
            SCStream::new_with_delegate(&filter, &config, delegate).map_err(|_| LOST)?;
        for kind in [Screen, Audio] {
            if kind == Audio && selection.system.is_none() {
                continue;
            }
            let sender = tx.clone();
            let error = Arc::clone(&lost);
            let full = Arc::clone(&overflow);
            stream
                .add_output_handler(
                    move |sample: CMSampleBuffer, actual| {
                        let host = Instant::now();
                        if error.load(Acquire) {
                            return;
                        }
                        if kind != actual
                            || (kind == Audio && sample.num_samples() > AUDIO_FRAMES as i64)
                        {
                            error.store(true, Release);
                            return;
                        }
                        if let Err(reason) = sender.try_send((kind, host, sample)) {
                            if matches!(reason, mpsc::TrySendError::Full(_)) {
                                full.store(true, Release);
                            }
                            error.store(true, Release);
                        }
                    },
                    kind,
                )
                .map_err(|_| LOST)?;
        }
        drop(tx);
        let live = || {
            check()?;
            if lost.load(Acquire) {
                if overflow.load(Acquire) {
                    return Err(Failure::Unavailable(
                        "Screen capture fell behind. Close other workloads or reduce the recording frame rate.",
                    ));
                }
                return Err(LOST);
            }
            Ok(())
        };
        let mut tracks: [Option<StreamDescriptor>; 2] = [None, None];
        let mut previous = [None, None];
        let mut sequence = [0_u64; 2];
        let mut sound = None;
        live()?;
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            stream.start_capture().map_err(|_| LOST)?;
            let mut waiting = Some(Instant::now());
            let start = Instant::now();
            let mut cursor_change = None;
            loop {
                live()?;
                // CC-72.05. A telemetry loss restores the OS cursor even
                // when a static desktop isn't producing picture updates.
                let desired = show_cursor();
                if desired != embedded {
                    config.set_shows_cursor(desired);
                    stream.update_configuration(&config).map_err(|_| LOST)?;
                    cursor_change = Some(Instant::now());
                    embedded = desired;
                }
                if waiting.is_some_and(|since| since.elapsed() > Duration::from_secs(5))
                    || (selection.system.is_some()
                        && tracks[1].is_none()
                        && start.elapsed() > Duration::from_secs(5))
                {
                    return Err(LOST);
                }
                let (kind, host, sample) = match rx.recv_timeout(Duration::from_millis(10)) {
                    Ok(msg) => msg,
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(_) => return Err(LOST),
                };
                live()?;
                if !sample.is_valid() {
                    return Err(LOST);
                }
                let slot = usize::from(kind == Audio);
                let (index, device, codec, frame) = if kind == Screen {
                    match sample.frame_status() {
                        Some(SCFrameStatus::Complete) => {}
                        Some(SCFrameStatus::Started)
                            if sample.data_is_ready() && sample.num_samples() == 1 => {}
                        Some(SCFrameStatus::Started | SCFrameStatus::Idle) => continue,
                        _ => return Err(LOST),
                    }
                    if cursor_change.is_some_and(|at| host < at) {
                        continue;
                    }
                    let surface = sample.pixel_buffer().ok_or(LOST)?;
                    let size = [surface.width(), surface.height()];
                    if size != target.map(|n| n as usize) {
                        waiting.get_or_insert_with(Instant::now);
                        continue;
                    }
                    let g = layout(
                        sample.screen_rect().ok_or(LOST)?,
                        sample.scale_factor().ok_or(LOST)?,
                    )?;
                    if g.native != target {
                        target = g.native;
                        config.set_width(target[0]).set_height(target[1]);
                        stream.update_configuration(&config).map_err(|_| LOST)?;
                        waiting.get_or_insert_with(Instant::now);
                        continue;
                    }
                    if surface.is_planar()
                        || surface.pixel_format() != u32::from_be_bytes(*b"BGRA")
                        || surface.bytes_per_row() < size[0] * 4
                        || !surface
                            .bytes_per_row()
                            .checked_mul(size[1])
                            .is_some_and(|bytes| bytes <= surface.data_size() && fits(bytes as u64))
                    {
                        return Err(LOST);
                    }
                    waiting = None;
                    (
                        selection.screen_index,
                        &request.target,
                        "bgra8",
                        Some((surface, g)),
                    )
                } else {
                    let (index, source) = selection.system.ok_or(LOST)?;
                    (index, &source.source, "f32le", None)
                };
                let time = sample.presentation_timestamp();
                if !sample.data_is_ready()
                    || !time.is_numeric()
                    || time.epoch != 0
                    || time.timescale <= 0
                    || previous[slot].is_some_and(|ticks| time.value <= ticks)
                {
                    return Err(LOST);
                }
                let pts = Timestamp {
                    ticks: time.value,
                    rate: Rate {
                        numerator: NonZeroU32::new(time.timescale as u32).ok_or(LOST)?,
                        denominator: NonZeroU32::MIN,
                    },
                };
                let track = tracks[slot].get_or_insert_with(|| StreamDescriptor {
                    index,
                    device: Some(device.clone()),
                    codec: codec.into(),
                    time_base: pts.rate,
                    geometry: None,
                });
                if track.time_base != pts.rate {
                    return Err(LOST);
                }
                let media = if let Some((pixels, g)) = &frame {
                    track.geometry = Some(Rect {
                        origin: Point {
                            x: g.origin[0] as f32,
                            y: g.origin[1] as f32,
                        },
                        width: g.native[0] as f32,
                        height: g.native[1] as f32,
                    });
                    MacMedia::Screen {
                        pixels,
                        geometry: *g,
                        cursor_embedded: embedded,
                    }
                } else {
                    // CC-72.02. Validate the actual LPCM format rather
                    // than treating a planar right channel as another take.
                    let fmt = sample.format_description().ok_or(LOST)?;
                    let frames = usize::try_from(sample.num_samples()).map_err(|_| LOST)?;
                    if !(1..=AUDIO_FRAMES).contains(&frames)
                        || !fmt.is_pcm()
                        || !fmt.audio_is_float()
                        || fmt.audio_is_big_endian()
                        || fmt.audio_sample_rate() != Some(48000.0)
                        || fmt.audio_channel_count() != Some(2)
                        || fmt.audio_bits_per_channel() != Some(32)
                    {
                        return Err(LOST);
                    }
                    let buffers = sample.audio_buffer_list().map_err(|_| LOST)?;
                    let channels = |i, count| {
                        let buf = buffers.get(i).ok_or(LOST)?;
                        if buf.number_channels != count
                            || buf.data().len() != frames * count as usize * 4
                        {
                            return Err(LOST);
                        }
                        bytemuck::try_cast_slice::<u8, f32>(buf.data()).map_err(|_| LOST)
                    };
                    let audio = sound.get_or_insert(AudioBuffer {
                        pts,
                        sample_rate: NonZeroU32::new(48000).ok_or(LOST)?,
                        channels: 2,
                        samples: Vec::new(),
                    });
                    audio.pts = pts;
                    let pcm = &mut audio.samples;
                    pcm.clear();
                    pcm.try_reserve(frames * 2).map_err(|_| LOST)?;
                    match buffers.num_buffers() {
                        1 => pcm.extend_from_slice(channels(0, 2)?),
                        2 => {
                            let left = channels(0, 1)?;
                            let right = channels(1, 1)?;
                            for (&l, &r) in left.iter().zip(right) {
                                pcm.extend([l, r]);
                            }
                        }
                        _ => return Err(LOST),
                    }
                    if pcm.iter().any(|v| !v.is_finite()) {
                        return Err(LOST);
                    }
                    MacMedia::System(audio)
                };
                live()?;
                let more = accept(MacSample {
                    descriptor: track,
                    pts,
                    host,
                    sequence: sequence[slot],
                    media,
                })?;
                previous[slot] = Some(time.value);
                sequence[slot] = sequence[slot].checked_add(1).ok_or(LOST)?;
                live()?;
                if !more {
                    if tracks[0].is_none() || (selection.system.is_some() && tracks[1].is_none()) {
                        return Err(LOST);
                    }
                    return Ok(());
                }
            }
        }));
        // CC-72.06. Also request release after a timed-out start or a
        // panicking consumer. Never report success when teardown failed.
        let stopped = stream.stop_capture().map_err(|_| LOST);
        drop(stream);
        match outcome {
            Ok(result) => result?,
            Err(payload) => std::panic::resume_unwind(payload),
        }
        stopped?;
        live()?;
        Ok(tracks.into_iter().flatten().collect())
    }
}
