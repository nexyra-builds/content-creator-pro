//! CC-52 · Connect playback transport and inspection-only navigation
//! Assignment: planning/tickets/CC-52.md
//! Prerequisites: CC-40, CC-49

use creator_contracts::{Failure, TaskContext, domain::*};

use std::{
    fs::{File, Metadata},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

/// CC-40.04 / CC-52.05. Only a verified open handle owns reusable
/// paused pictures. Restrict the cache to that input and exact timestamp.
pub struct ViewerGrant {
    record: FileRecord,
    file: File,
    stat: Metadata,
    sound: Option<bool>,
    animation: Option<File>,
    /// CC-40.05. Exact viewer grid end, independent of the header display label.
    pub end: Option<i64>,
    last_seek: Option<i64>,
    pictures: creator_streams::Cache,
}

/// CC-43. Kept only by the active editor and its bounded worker. The
/// temporary directory owns both the ordinal clock and the verified MOV.
#[derive(Default)]
pub struct ScrubProxy {
    pub owner: TaskContext,
    building: AtomicBool,
    ready: std::sync::Mutex<Option<ScrubIndex>>,
}

struct ScrubIndex {
    _folder: tempfile::TempDir,
    map: ProxyIndex,
    expected: Metadata,
    packets: Vec<(u64, u32)>,
    origin_us: i64,
}

/// CC-40.01–06 / CC-52.01–05. A single explicitly imported source on
/// the blocking preview owner. Never store handles in a project. The
/// owner serializes seeks so no two demuxers share a descriptor offset.
pub struct Preview<'a> {
    pub proxy: Option<(Arc<ScrubProxy>, creator_probe::StreamInfo)>,
    /// CC-119. Feed the same trimmed graph as export into the bounded playback queues.
    pub timeline: Option<&'a mut dyn FnMut(bool, u32) -> Result<std::process::Command, String>>,
    pub timeline_audio: bool,
    /// First live microphone block, compensated for captured sample time.
    pub narration_origin: Option<std::time::Instant>,
    pub trade_show: bool,
    pub source: &'a FileRecord,
    pub metadata: &'a MediaMetadata,
    pub budget: ResourceBudget,
    pub grant: &'a mut Option<ViewerGrant>,
    pub volume: Arc<std::sync::atomic::AtomicU8>,
    pub owner: Arc<TaskContext>,
    pub publish: &'a mut dyn FnMut(i64, Option<VideoFrame>, Option<&'static str>),
}

/// CC-52 · Connect playback transport and inspection-only navigation
///
/// Viewport controls need to inspect the edited picture without adding camera effects or drifting into neighboring footage.
///
/// The presenter can check a moment at high magnification without changing the exported composition.
///
/// # Implementation checklist
/// - [ ] `CC-52.01` Implement play/pause, elapsed/total time, mute, previous/next, scrub and fullscreen.
/// - [ ] `CC-52.02` Play bounded selections with a visible endpoint.
/// - [ ] `CC-52.03` Apply the hand tool and viewer zoom capsule only to the inspection transform.
/// - [ ] `CC-52.04` Distinguish paused, playing, buffering, missing source and target-picking states.
/// - [ ] `CC-52.05` Ignore obsolete seek frames and maintain monotonic playhead progress during buffering.
/// - [ ] `CC-52.06` Show microphone and camera status only in relevant contexts.
///
/// # Required behavior and failure handling
/// Scrub rapidly and zoom the viewer while paused. Verify no project mutation or exported zoom, then disconnect media and confirm missing-source feedback and no stale playback.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
///
/// CC-52.03–05. Gesture calls never open files. Only the serialized owner
/// supplies Preview. Its view and range are immutable for one generation.
/// The editor alone retains presentation state, including mute and fullscreen.
///
/// ```rust
/// use creator_contracts::{TaskContext, Failure, domain::*};
/// use creator_ui::cc_052::apply_viewer_navigation as apply;
/// let ctx=TaskContext::default();
/// let at=|ticks|Timestamp{ticks,rate:Rate{numerator:48000.try_into().unwrap(),denominator:1.try_into().unwrap()}};
/// let p=Point{x:0.,y:0.};
/// let initial=ViewState{viewport:Rect{origin:p.clone(),width:640.,height:360.}, pan:p,
///     zoom:1.,transport:Some(Transport{position:at(800),playing:false,generation:1}),presenter_notes:None};
/// let bounds=Some(TimeSpan{start:at(800),end_exclusive:at(3200)});
/// let zoomed=apply(&ctx,&initial,ViewerAction::Zoom(4.),bounds,None).unwrap();
/// let shifted=apply(&ctx,&zoomed,ViewerAction::Pan(Point{x:90.,y:-120.}),bounds,None).unwrap();
/// assert_eq!((initial.zoom,initial.pan.x,shifted.zoom,shifted.pan.x,shifted.pan.y),(1.,0.,4.,90.,-120.));
/// let fit=apply(&ctx,&shifted,ViewerAction::Fit,bounds,None).unwrap();
/// assert!(fit.pan==initial.pan && fit.viewport==initial.viewport && fit.zoom==1.);
/// for n in [f32::NAN,f32::INFINITY,0.,-1.] {
///     assert!(matches!(apply(&ctx,&initial,ViewerAction::Zoom(n),bounds,None),Err(Failure::Invalid("CC-52"))));
/// }
/// let go=|state:&ViewState,action|apply(&ctx,state,ViewerAction::Playback(action),bounds,None).unwrap();
/// let mut v=go(&fit,TransportAction::Play);
/// for i in 0..1000 {
///    v=go(&v,TransportAction::Seek(at(2400-i%3*800)));
///    let t=v.transport.as_ref().unwrap();
///    assert_eq!((t.generation,t.position.ticks,t.playing),(2+i as u64,2400-i%3*800,true));
/// }
/// let stop=go(&v,TransportAction::Seek(at(9000))).transport.unwrap();
/// assert!(!stop.playing && stop.position==at(3200));
/// assert_eq!(go(&v,TransportAction::Step(-5000)).transport.unwrap().position.ticks,800);
/// ```
pub fn apply_viewer_navigation(
    ctx: &TaskContext,
    view: &ViewState,
    action: ViewerAction,
    selection: Option<TimeSpan>,
    preview: Option<Preview<'_>>,
) -> Result<ViewState, Failure> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use creator_ipc::Fault;
    use creator_media::cc_040::advance_transport;
    use sha2::{Digest as _, Sha256};
    use std::{
        collections::VecDeque,
        io::{Read, Seek},
        process::{Command, Stdio},
        thread,
        time::Instant,
    };

    const BAD: Failure = Failure::Invalid("CC-52");
    const STOP: Failure = Failure::Cancelled("CC-52");
    const UNAVAILABLE: Failure = Failure::Unavailable("CC-52");
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(STOP);
    }
    let rect = &view.viewport;
    if ![rect.width, rect.height, view.zoom]
        .iter()
        .all(|n| n.is_finite() && *n > 0.)
        || ![rect.origin.x, rect.origin.y, view.pan.x, view.pan.y]
            .iter()
            .all(|n| n.is_finite())
    {
        return Err(BAD);
    }
    let mut next = ViewState {
        viewport: rect.clone(),
        pan: view.pan.clone(),
        zoom: view.zoom,
        transport: view.transport.as_ref().map(|t| Transport {
            position: t.position,
            playing: t.playing,
            generation: t.generation,
        }),
        presenter_notes: view.presenter_notes.clone(),
    };
    let mut jobs = VecDeque::new();
    let mut buffered = VecDeque::new();
    match action {
        ViewerAction::Fit => next.zoom = 1.,
        ViewerAction::Fill => {
            let meta = preview.as_ref().ok_or(BAD)?.metadata;
            if meta.width == 0 || meta.height == 0 {
                return Err(BAD);
            }
            let ratio = (rect.width / rect.height) / (meta.width as f32 / meta.height as f32);
            next.zoom = ratio.max(1. / ratio);
        }
        ViewerAction::Zoom(n) if n.is_finite() && n > 0. => {
            next.zoom = n;
            next.pan.x *= n / view.zoom;
            next.pan.y *= n / view.zoom;
        }
        ViewerAction::Pan(delta) => {
            next.pan.x += delta.x;
            next.pan.y += delta.y;
        }
        ViewerAction::Playback(command) => {
            let old = view.transport.as_ref().ok_or(UNAVAILABLE)?;
            let (transport, issue) = advance_transport(
                ctx,
                old,
                Ok((old.position, None)),
                command,
                old.generation,
                selection,
                &mut jobs,
                &mut buffered,
            )?;
            if issue.is_some() {
                return Err(UNAVAILABLE);
            }
            next.transport = Some(transport);
        }
        _ => return Err(BAD),
    }
    if !next.zoom.is_finite() || !next.pan.x.is_finite() || !next.pan.y.is_finite() {
        return Err(BAD);
    }
    let half = (next.zoom - 1.).max(0.) * 0.5;
    next.pan.x = next.pan.x.clamp(-rect.width * half, rect.width * half);
    next.pan.y = next.pan.y.clamp(-rect.height * half, rect.height * half);
    let Some(mut output) = preview else {
        return Ok(next);
    };
    let bounds = selection.ok_or(BAD)?;
    let state = next.transport.as_mut().ok_or(BAD)?;
    let grid = state.position.rate;
    let stamp = |ticks| Timestamp { ticks, rate: grid };
    let begin = state.position.ticks;
    let end = bounds.end_exclusive.ticks;
    let meta = output.metadata;
    if !std::ptr::eq(ctx, output.owner.as_ref())
        || state.position.rate.numerator.get() != 48000
        || state.position.rate.denominator.get() != 1
        || bounds.start.rate != state.position.rate
        || bounds.end_exclusive.rate != state.position.rate
        || begin < 0
        || begin >= end
        || end as u128 > u128::from(meta.duration_ms) * 48 + 48
        || (meta.width == 0) != (meta.height == 0)
    {
        return Err(BAD);
    }
    // CC-52.04. The grant is a live handle. Reuse its digest and track
    // probe only while both the open file and the selected path still match.
    let sequence = output.timeline.is_some();
    let current = output.source;
    let video = meta.width > 0;
    let playing = state.playing;
    let budget = output.budget;
    let mut run = || -> Result<(), &'static str> {
        const MISSING: &str = "Missing or changed source · Import again";
        const DECODER: &str = "Playback requires FFmpeg and FFprobe";
        const UNSUPPORTED: &str = "Cannot decode this media stream";
        const SEEK: &str = "Cannot decode this position · Retry from the start";
        const AUDIO: &str = "Audio device unavailable · Check output";
        const LIMIT: &str = "Playback needs more memory · Check Performance";
        const STALL: &str = "Playback stalled · Retry";
        const CANCEL: &str = "Playback cancelled";
        let cancelled = || ctx.cancelled.load(Ordering::Acquire);
        let max_pixels = u64::from(meta.width)
            .next_multiple_of(64)
            .checked_mul(u64::from(meta.height).next_multiple_of(64))
            .ok_or(LIMIT)?;
        // CC-40 / CC-45. Fit the live preview inside an HD surface.
        // Original dimensions and the delivery graph are never changed.
        let scale = if video {
            (1280. / meta.width as f64)
                .min(720. / meta.height as f64)
                .min(1.)
        } else {
            1.
        };
        let w = (meta.width as f64 * scale).round().max(1.) as u32;
        let h = (meta.height as f64 * scale).round().max(1.) as u32;
        let frame_bytes = w as usize * h as usize * 4;
        // CC-45 / CC-52. Reject impossible requests before a digest,
        // track probe or device open. Leave no cached surfaces over budget.
        let floor = (32u64 << 20) + frame_bytes as u64 * 8;
        if budget.threads == 0
            || budget.ram_bytes < floor
            || max_pixels > i32::MAX as u64
            || max_pixels > (budget.ram_bytes - floor) / 16
        {
            *output.grant = None;
            return Err(LIMIT);
        }
        let same = |a: &Metadata, b: &Metadata| {
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if (a.dev(), a.ino(), a.ctime(), a.ctime_nsec())
                    != (b.dev(), b.ino(), b.ctime(), b.ctime_nsec())
                {
                    return false;
                }
            }
            a.is_file()
                && b.is_file()
                && a.len() == b.len()
                && a.modified().is_ok()
                && a.modified().ok() == b.modified().ok()
        };
        let present = |before: &Metadata| current.path.metadata().is_ok_and(|m| same(before, &m));
        let executable = |name: &str| {
            let sibling = std::env::current_exe()
                .map_err(|_| DECODER)?
                .with_file_name(format!("{name}{}", std::env::consts::EXE_SUFFIX));
            if sibling.is_file() && !sibling.is_symlink() {
                return Ok(sibling);
            }
            #[cfg(target_os = "linux")]
            {
                let system = Path::new("/usr/bin").join(name);
                if system.is_file() {
                    return Ok(system);
                }
            }
            Err(DECODER)
        };
        let input = |cmd: &mut Command, file: &mut File| {
            file.rewind().map_err(|_| MISSING)?;
            cmd.stdin(Stdio::from(file.try_clone().map_err(|_| MISSING)?))
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .env_remove("FFREPORT")
                .env_remove("AV_LOG_FORCE_COLOR")
                .env("OMP_WAIT_POLICY", "PASSIVE")
                .env("OMP_MAX_ACTIVE_LEVELS", "1")
                .env("OPENBLAS_NUM_THREADS", "1")
                .args(["-hide_banner", "-v", "quiet", "-protocol_whitelist", "fd"]);
            // CC-84 / CC-52. Detect the authorized container; fd-only
            // access and an explicit demuxer list still exclude playlists.
            cmd.args(["-format_whitelist", creator_probe::DEMUXERS]);
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x0800_0000);
            }
            Ok::<_, &'static str>(())
        };
        if !output.grant.as_ref().is_some_and(|grant| {
            grant.record == *current
                && present(&grant.stat)
                && grant.file.metadata().is_ok_and(|m| same(&grant.stat, &m))
        }) {
            *output.grant = None;
            let mut options = File::options();
            options.read(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.custom_flags(libc::O_NONBLOCK);
            }
            let mut file = options.open(&current.path).map_err(|_| MISSING)?;
            let before = file.metadata().map_err(|_| MISSING)?;
            if !before.is_file() || before.len() != current.bytes || current.bytes == 0 {
                return Err(MISSING);
            }
            let mut left = current.bytes;
            let mut digest = Sha256::new();
            let mut block = vec![0; 256 * 1024];
            while left > 0 {
                if cancelled() {
                    return Err(CANCEL);
                }
                let size = left.min(block.len() as u64) as usize;
                file.read_exact(&mut block[..size]).map_err(|_| MISSING)?;
                digest.update(&block[..size]);
                left -= size as u64;
            }
            if Digest::from(digest.finalize()) != current.sha256 || !present(&before) {
                return Err(MISSING);
            }
            *output.grant = Some(ViewerGrant {
                record: current.clone(),
                file,
                stat: before,
                sound: None,
                animation: None,
                end: None,
                last_seek: None,
                pictures: creator_streams::Cache::new(0).map_err(|_| LIMIT)?,
            });
        }
        let ViewerGrant {
            file,
            stat,
            sound: has_sound,
            animation,
            end: measured_end,
            last_seek,
            pictures: cache,
            ..
        } = output.grant.as_mut().ok_or(MISSING)?;
        if cancelled() {
            return Err(CANCEL);
        }
        if !sequence && meta.format == "WEBP-ANIM" && animation.is_none() {
            let mut staged =
                tempfile::tempfile().map_err(|_| "Cannot reserve animation storage")?;
            let info = creator_probe::inspect_local(
                &current.path,
                Some((file, &mut staged, &ctx.cancelled)),
            )
            .map_err(|_| "Cannot decode animated WebP · Check source and temporary storage")?;
            if !present(stat)
                || info.duration_ms != meta.duration_ms
                || (info.width, info.height) != (meta.width, meta.height)
            {
                return Err(MISSING);
            }
            *animation = Some(staged);
            *measured_end = Some(i64::try_from(info.duration_ms * 48).map_err(|_| UNSUPPORTED)?);
            *has_sound = Some(false);
        }
        if playing && !sequence && has_sound.is_none() {
            // A paused scrub never opens a sound device or waits for a
            // track probe. Ask for a single numeric stream index. The reply cannot grow
            // with media duration, tags, captions or the number of streams.
            let mut probe = Command::new(executable("ffprobe")?);
            input(&mut probe, file)?;
            let mut child = probe
                .args([
                    "-threads",
                    "1",
                    "-probesize",
                    "65536",
                    "-analyzeduration",
                    "1",
                    "-select_streams",
                    "a:0",
                    "-show_entries",
                    "stream=index:format=duration",
                    "-of",
                    "default=noprint_wrappers=1",
                    "fd:",
                ])
                .spawn()
                .map_err(|_| DECODER)?;
            let started = Instant::now();
            loop {
                match child.try_wait() {
                    Ok(Some(status)) if status.success() => break,
                    Ok(Some(_)) => return Err(UNSUPPORTED),
                    Ok(None) if !cancelled() && started.elapsed() < Duration::from_secs(8) => {
                        thread::sleep(Duration::from_millis(2))
                    }
                    _ => {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err(if cancelled() { CANCEL } else { STALL });
                    }
                }
            }
            let mut index = String::new();
            child
                .stdout
                .take()
                .ok_or(DECODER)?
                .take(128)
                .read_to_string(&mut index)
                .map_err(|_| UNSUPPORTED)?;
            let audio = index.lines().any(|row| {
                row.strip_prefix("index=")
                    .is_some_and(|id| id.parse::<u32>().is_ok())
            });
            if !video && !audio {
                return Err(UNSUPPORTED);
            }
            // Round the probe's microsecond duration directly to samples,
            // never via the millisecond label used by the file picker.
            let length = index
                .lines()
                .find_map(|row| row.strip_prefix("duration="))
                .ok_or(UNSUPPORTED)?;
            let (whole, fraction) = length.split_once('.').ok_or(UNSUPPORTED)?;
            if fraction.len() != 6 {
                return Err(UNSUPPORTED);
            }
            let seconds = whole.parse::<u64>().map_err(|_| UNSUPPORTED)?;
            let micros = fraction.parse::<u32>().map_err(|_| UNSUPPORTED)?;
            let grid = i64::try_from(
                u128::from(seconds) * 48000 + (u128::from(micros) * 48000 + 500000) / 1000000,
            )
            .map_err(|_| UNSUPPORTED)?;
            if grid <= 0 || (u128::from(meta.duration_ms) * 48).abs_diff(grid as u128) > 48 {
                return Err(UNSUPPORTED);
            }
            *measured_end = Some(grid);
            if !present(stat) {
                return Err(MISSING);
            }
            *has_sound = Some(audio);
        }
        if cancelled() {
            return Err(CANCEL);
        }
        let display_end = u128::from(meta.duration_ms) * 48;
        let end = match *measured_end {
            _ if sequence => end,
            Some(actual) if end as u128 == display_end => actual,
            Some(actual) => actual.min(end),
            None => end,
        };
        if begin >= end {
            return Err(UNSUPPORTED);
        }
        let selection = Some(TimeSpan {
            start: bounds.start,
            end_exclusive: stamp(end),
        });
        let sound = playing
            && if sequence {
                output.timeline_audio
            } else {
                *has_sound == Some(true)
            };
        if !playing && !video {
            return Ok(());
        }
        let fixed = floor + if sound { 48 << 20 } else { 0 };
        let spare = budget
            .ram_bytes
            .saturating_sub(fixed)
            .saturating_sub(max_pixels.saturating_mul(48));
        // CC-45 / CC-52. The verified grant scopes this byte LRU to
        // one source. Budget whole mappings, shrink on pressure and keep
        // original samples distinct from lower-resolution proxy ordinals.
        let cache_bytes = (spare / 4).min(256 << 20) as usize;
        cache.resize(cache_bytes);
        let limit = cache_bytes / (frame_bytes.next_multiple_of(65536) + 512);
        let key = |tick| format!("source/{w}x{h}/{tick}");
        let mut hit = (!playing && !sequence && video)
            .then(|| cache.get(&key(begin)).map(<[u8]>::to_vec))
            .flatten();

        // CC-43. Use the last presentation at or before this instant.
        // Several 60 Hz project positions can share one VFR sample. Decode
        // only that verified JPEG packet, without launching a new process.
        if hit.is_none()
            && !playing
            && !sequence
            && video
            && let Some((slot, _)) = &output.proxy
            && !slot.owner.cancelled.load(Ordering::Acquire)
            && let Ok(mut ready) = slot.ready.try_lock()
            && let Some(ScrubIndex {
                map,
                expected,
                packets,
                origin_us,
                ..
            }) = ready.as_ref()
        {
            let mut sample = || -> Option<Vec<u8>> {
                let mut file = File::open(&map.proxy.path).ok()?;
                if map.source.0 != current.sha256 || !same(expected, &file.metadata().ok()?) {
                    return None;
                }
                // Match the original decoder's -copyts -start_at_zero.
                // Video may start after audio. 6 MHz exactly represents
                // both the 48 kHz cursor and the demuxer’s microseconds.
                let target = i128::from(begin) * 125 + i128::from(*origin_us) * 6;
                let i = map
                    .timestamps
                    .partition_point(|(_, pts)| {
                        i128::from(pts.ticks) * i128::from(pts.rate.denominator.get()) * 6_000_000
                            <= target * i128::from(pts.rate.numerator.get())
                    })
                    .saturating_sub(1);
                let key = format!("proxy/{w}x{h}/{i}");
                if let Some(pixels) = cache.get(&key) {
                    return Some(pixels.to_vec());
                }
                let &(offset, size) = packets.get(i)?;
                file.seek(std::io::SeekFrom::Start(offset)).ok()?;
                let mut jpeg = vec![0; size as usize];
                file.read_exact(&mut jpeg).ok()?;
                // Check geometry before allowing a native allocation.
                use image::ImageDecoder;
                let decoder = image::codecs::jpeg::JpegDecoder::new(&jpeg[..]).ok()?;
                let (pw, ph) = decoder.dimensions();
                if pw > 1920 || ph > 1080 || pw > meta.width || ph > meta.height {
                    return None;
                }
                #[cfg(feature = "opencv-scrub")]
                let pixels = {
                    use opencv::{core, imgcodecs, imgproc, prelude::*};
                    static TEAM: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
                    if !*TEAM.get_or_init(|| core::set_num_threads(1).is_ok()) {
                        return None;
                    }
                    let input = Mat::from_slice(&jpeg).ok()?;
                    let bgr = imgcodecs::imdecode(
                        &input,
                        imgcodecs::IMREAD_COLOR | imgcodecs::IMREAD_IGNORE_ORIENTATION,
                    )
                    .ok()?;
                    if bgr.cols() != pw as i32 || bgr.rows() != ph as i32 {
                        return None;
                    }
                    let mut resized = Mat::default();
                    let surface = if (pw, ph) == (w, h) {
                        &bgr
                    } else {
                        imgproc::resize(
                            &bgr,
                            &mut resized,
                            core::Size::new(w as i32, h as i32),
                            0.,
                            0.,
                            imgproc::INTER_LINEAR,
                        )
                        .ok()?;
                        &resized
                    };
                    let mut rgba = Mat::default();
                    imgproc::cvt_color_def(surface, &mut rgba, imgproc::COLOR_BGR2RGBA).ok()?;
                    rgba.data_bytes().ok()?.to_vec()
                };
                #[cfg(not(feature = "opencv-scrub"))]
                let pixels = {
                    let picture = image::DynamicImage::from_decoder(decoder).ok()?;
                    if (pw, ph) == (w, h) {
                        picture.into_rgba8()
                    } else {
                        picture
                            .resize_exact(w, h, image::imageops::FilterType::Triangle)
                            .into_rgba8()
                    }
                    .into_raw()
                };
                if pixels.len() != frame_bytes || !same(expected, &file.metadata().ok()?) {
                    return None;
                }
                cache.put(&key, &pixels);
                Some(pixels)
            };
            hit = sample();
            if hit.is_none() {
                *ready = None;
                slot.building.store(false, Ordering::Release);
            }
        }
        let delta = last_seek.map_or(0, |previous| begin - previous);
        *last_seek = (!playing).then_some(begin);
        let extra = if !playing && !sequence && delta.unsigned_abs() <= 3200 {
            limit.saturating_sub(1).min(3) as i64
        } else {
            0
        };
        let before = if delta < 0 {
            extra.min((begin - bounds.start.ticks) / 800)
        } else {
            0
        };
        let after = if delta > 0 {
            extra.min((end - 1 - begin) / 800)
        } else {
            0
        };
        let first_picture = begin - before * 800;
        let room = budget
            .ram_bytes
            .saturating_sub(fixed)
            .saturating_sub(cache_bytes as u64);
        if let Some(pixels) = hit {
            if cancelled() {
                return Err(CANCEL);
            }
            if !present(stat) {
                return Err(MISSING);
            }
            (output.publish)(
                begin,
                Some(VideoFrame {
                    pts: stamp(begin),
                    size: [w, h],
                    stride: w as usize * 4,
                    format: "rgba8".into(),
                    color_space: "sRGB".into(),
                    pixels,
                }),
                None,
            );
            return Ok(());
        }
        if budget.threads == 0
            || budget.ram_bytes < fixed
            || max_pixels > i32::MAX as u64
            || max_pixels > room / 16
        {
            return Err(LIMIT);
        }
        // Reserve the extra look-ahead only when both memory and
        // decoder slots permit it. The queue cannot grow with duration.
        let ahead =
            if video && playing && room.saturating_sub(max_pixels * 48) >= frame_bytes as u64 * 3 {
                6
            } else {
                3
            };
        let threads = budget
            .threads
            .saturating_sub(usize::from(sound))
            .max(1)
            .min((room / (max_pixels.max(1) * 4)).saturating_sub(3).max(1) as usize)
            .min(8);
        // CC-40.01, .04. The sample ring has one producer and one
        // device callback. The return ring carries only presentation
        // timestamps, never an allocation, a file or a window lock.
        let device = if sound {
            let device = cpal::default_host().default_output_device().ok_or(AUDIO)?;
            let format = device.default_output_config().map_err(|_| AUDIO)?;
            Some((device, format))
        } else {
            None
        };
        let rate = device.as_ref().map_or(48000, |(_, cfg)| cfg.sample_rate());
        if !(8000..=384000).contains(&rate) {
            return Err(AUDIO);
        }
        let samples_at = |ticks: i64| ((ticks as u128 * rate as u128).div_ceil(48000)) as u64;
        let samples = samples_at(end) - samples_at(begin);
        let sound = sound && samples > 0;
        // CC-40.01. A sub-sample selection may contain no device sample
        // at all. Its silent fence must stay in 48 kHz timeline units.
        let (rate, samples) = if sound {
            (rate, samples)
        } else {
            (48000, (end - begin) as u64)
        };
        let device = device.filter(|_| sound);
        let frames = if playing {
            ((end - begin) as u64).div_ceil(800)
        } else {
            (1 + before + after) as u64
        };
        let capacity = if sound { (rate / 2) as usize } else { 1 };
        let (mut write, mut read) = rtrb::RingBuffer::<[f32; 2]>::new(capacity);
        let (mut send, mut clock) = rtrb::RingBuffer::new(if sound { 256 } else { 1 });
        let broken = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));
        let decoded = Arc::new(std::sync::atomic::AtomicU64::new(if video {
            0
        } else {
            samples
        }));
        let queued = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let stream = if let Some((device, format)) = device {
            let channels = usize::from(format.channels());
            let ty = format.sample_format();
            use cpal::SampleFormat::*;
            if channels == 0 || !matches!(ty, F32 | F64 | I16 | I32 | U16) {
                return Err(AUDIO);
            }
            let config = format.config();
            // Fixed CoreAudio sizes change the system-wide buffer. Leave
            // hardware ownership with the host on macOS and Windows.
            #[cfg(target_os = "linux")]
            let mut config = config;
            #[cfg(target_os = "linux")]
            if let cpal::SupportedBufferSize::Range { min, max } = *format.buffer_size() {
                config.buffer_size = cpal::BufferSize::Fixed((rate / 200).clamp(min, max));
            }
            let mut emitted = 0u64;
            let (alive, failed, failed_stream, fence, volume, token) = (
                stop.clone(),
                broken.clone(),
                broken.clone(),
                decoded.clone(),
                output.volume.clone(),
                output.owner.clone(),
            );
            let width = ty.sample_size();
            let stream = device
                .build_output_stream_raw(
                    config,
                    ty,
                    move |data, info| {
                        let now = info.timestamp();
                        let block = data.bytes_mut();
                        block.fill(0);
                        if ty == U16 {
                            for sample in block.chunks_exact_mut(2) {
                                sample.copy_from_slice(&32768u16.to_ne_bytes());
                            }
                        }
                        if alive.load(Ordering::Acquire) || token.cancelled.load(Ordering::Acquire)
                        {
                            return;
                        }
                        // Never advance the master through an underrun. While
                        // waiting for video, send silence without consuming PCM.
                        let first = emitted;
                        let limit = fence.load(Ordering::Acquire).min(samples);
                        let gain = volume.load(Ordering::Relaxed) as f32 / 100.;
                        for frame in block.chunks_exact_mut(channels * width) {
                            if emitted >= limit {
                                break;
                            }
                            let Ok([l, r]) = read.pop() else { break };
                            emitted += 1;
                            if gain == 0. {
                                continue;
                            }
                            for (i, channel) in frame.chunks_exact_mut(width).take(2).enumerate() {
                                let val = if channels == 1 {
                                    (l + r) * 0.5
                                } else if i == 0 {
                                    l
                                } else {
                                    r
                                };
                                let v = (val * gain).clamp(-1., 1.);
                                match ty {
                                    F32 => channel.copy_from_slice(&v.to_ne_bytes()),
                                    F64 => channel.copy_from_slice(&(v as f64).to_ne_bytes()),
                                    I16 => channel.copy_from_slice(
                                        &((v * 32767.).round() as i16).to_ne_bytes(),
                                    ),
                                    I32 => channel.copy_from_slice(
                                        &((v * 2147483647.).round() as i32).to_ne_bytes(),
                                    ),
                                    U16 => channel.copy_from_slice(
                                        &((v * 32767. + 32768.).round() as u16).to_ne_bytes(),
                                    ),
                                    _ => {}
                                }
                            }
                        }
                        if emitted > first
                            && send.push((now.playback, first, emitted - first)).is_err()
                        {
                            failed.store(true, Ordering::Release);
                        }
                    },
                    move |err| {
                        if !matches!(
                            err.kind(),
                            cpal::ErrorKind::Xrun | cpal::ErrorKind::RealtimeDenied
                        ) {
                            failed_stream.store(true, Ordering::Release);
                        }
                    },
                    None,
                )
                .map_err(|_| AUDIO)?;
            Some(stream)
        } else {
            None
        };
        // CC-40.01, .04. A shared demuxer can block both consumers when
        // a delayed track needs packets beyond a full video queue. Use
        // independent seekable cursors. A cloned descriptor shares offsets.
        let decoder = executable("ffmpeg")?;
        let started_decode = Instant::now();
        let mut prepare = |input_file: &mut File, visual: bool| -> Result<Command, &'static str> {
            if let Some(make) = output.timeline.as_mut() {
                return make(visual, rate)
                    .map_err(|_| "Cannot stream timeline · Check sources and disk space");
            }
            let mut cmd = Command::new(&decoder);
            input(&mut cmd, input_file)?;
            let team = if visual { threads } else { 1 }.to_string();
            // These formats carry a header inventory. Limit the initial
            // packet scan while retaining all packets for actual decoding.
            cmd.args(["-probesize", "65536", "-analyzeduration", "1"]);
            cmd.env("OMP_THREAD_LIMIT", &team)
                .env("OMP_NUM_THREADS", &team)
                .args([
                    "-nostdin",
                    "-nostats",
                    "-xerror",
                    "-copyts",
                    "-start_at_zero",
                    "-threads",
                    &team,
                    "-filter_threads",
                    "1",
                    "-filter_complex_threads",
                    "1",
                ]);
            if visual {
                cmd.arg("-max_pixels:v")
                    .arg(max_pixels.to_string())
                    .arg("-an");
            } else {
                cmd.arg("-vn");
            }
            // CC-40.04 / CC-52.05. A demuxer can round a seek just
            // before a keyframe up to that keyframe. Keep a picture of
            // preroll for B-frame reordering. The filter still selects
            // the exact requested instant. Audio keeps its own cursor.
            let seek = if visual {
                (first_picture - 800).max(0)
            } else {
                begin
            };
            // WebM screen captures may have a single sync picture and cues
            // pointing to dependent packets. Preserve decoder history and
            // select by the exact PTS below. Animated canvases need it too.
            if seek > 0 && !matches!(meta.format.as_str(), "WEBM" | "WEBP-ANIM" | "GIF" | "APNG") {
                let us =
                    i64::try_from((seek as i128) * 1_000_000 / 48000).map_err(|_| UNSUPPORTED)?;
                cmd.args(["-noaccurate_seek", "-ss"]).arg(format!("{us}us"));
            }
            cmd.args(["-i", "fd:", "-sn", "-dn"]);
            if visual {
                // One output per project tick. Hold the actual last picture
                // to the end of a longer sound track or fractional frame.
                // 720 kHz represents both 90 kHz source PTS and the
                // 48 kHz cursor exactly, including 30000/1001 frames.
                // Do not round source PTS to a sample before comparison.
                let filter = format!(
                    "settb=1/720000,setpts=PTS-{first_picture}*15,fps=60:start_time=0:round=up:eof_action=pass,tpad=stop_mode=clone:stop=-1,trim=end_frame={frames},scale={w}:{h}:flags=fast_bilinear,format=rgba"
                );
                cmd.args([
                    "-map",
                    "0:V:0",
                    "-an",
                    "-vf",
                    &filter,
                    "-threads",
                    "1",
                    "-fps_mode",
                    "passthrough",
                    "-pix_fmt",
                    "rgba",
                    "-f",
                    "rawvideo",
                    "pipe:1",
                ]);
            } else {
                let first = samples_at(begin);
                let last = samples_at(end);
                let cleanup = if output.trade_show {
                    format!(
                        "aresample=48000,{},aresample={rate},",
                        creator_media::cc_041::TRADE_SHOW_FILTER
                    )
                } else {
                    String::new()
                };
                let filter = format!(
                    "aresample={rate}:async=1:first_pts={first},atrim=start_pts={first}:end_pts={last},asetpts=PTS-STARTPTS,{cleanup}apad=whole_len={samples},atrim=end_sample={samples}"
                );
                cmd.args([
                    "-map",
                    "0:a:0",
                    "-vn",
                    "-af",
                    &filter,
                    "-threads",
                    "1",
                    "-ac",
                    "2",
                    "-c:a",
                    "pcm_f32le",
                    "-f",
                    "f32le",
                    "pipe:1",
                ]);
            }
            Ok(cmd)
        };
        let mut pictures = if video {
            Some(prepare(animation.as_mut().unwrap_or(file), true)?)
        } else {
            None
        };
        let mut audio = if sound && video {
            let mut options = File::options();
            options.read(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.custom_flags(libc::O_NONBLOCK);
            }
            let mut other = options.open(&current.path).map_err(|_| MISSING)?;
            if !same(stat, &other.metadata().map_err(|_| MISSING)?) {
                return Err(MISSING);
            }
            Some(prepare(&mut other, false)?)
        } else if sound {
            Some(prepare(file, false)?)
        } else {
            None
        };
        if cancelled() {
            return Err(CANCEL);
        }
        let mut children = Vec::<std::process::Child>::with_capacity(2);
        let mut pipes = |cmd: &mut Option<Command>| {
            let Some(cmd) = cmd else { return Ok(None) };
            match cmd.spawn() {
                Ok(mut child) => {
                    let pipe = child.stdout.take();
                    children.push(child);
                    Ok(pipe)
                }
                Err(_) => {
                    for child in &mut children {
                        let _ = child.kill();
                        let _ = child.wait();
                    }
                    Err(DECODER)
                }
            }
        };
        let mut picture = pipes(&mut pictures)?;
        let mut pcm = pipes(&mut audio)?;
        drop((pictures, audio));
        let result = thread::scope(|scope| {
            let (tx, rx) = std::sync::mpsc::sync_channel(ahead);
            let video_done = if video {
                let decoded = decoded.clone();
                let quit = stop.clone();
                thread::Builder::new()
                    .spawn_scoped(scope, move || -> Result<(), &'static str> {
                        let mut pipe = picture.take().ok_or(DECODER)?;
                        for i in 0..frames {
                            if quit.load(Ordering::Acquire) || cancelled() {
                                return Err(CANCEL);
                            }
                            let mut bytes = vec![0; frame_bytes];
                            pipe.read_exact(&mut bytes).map_err(|_| UNSUPPORTED)?;
                            if tx.send((i, bytes)).is_err() {
                                return Err(CANCEL);
                            }
                            decoded.store(
                                (((i + 1) as u128 * rate as u128).div_ceil(60) as u64).min(samples),
                                Ordering::Release,
                            );
                        }
                        Ok(())
                    })
                    .ok()
            } else {
                None
            };
            let audio_done = if sound {
                let quit = stop.clone();
                let count = queued.clone();
                thread::Builder::new()
                    .spawn_scoped(scope, move || -> Result<(), &'static str> {
                        let mut pipe = pcm.take().ok_or(DECODER)?;
                        let mut block = [0u8; 8192];
                        let mut total = 0u64;
                        while total < samples {
                            let n = (samples - total).min(1024) as usize;
                            pipe.read_exact(&mut block[..n * 8])
                                .map_err(|_| UNSUPPORTED)?;
                            for pair in block[..n * 8].chunks_exact(8) {
                                let data = [
                                    f32::from_le_bytes(pair[..4].try_into().unwrap()),
                                    f32::from_le_bytes(pair[4..].try_into().unwrap()),
                                ];
                                if !data[0].is_finite() || !data[1].is_finite() {
                                    return Err(UNSUPPORTED);
                                }
                                while write.push(data).is_err() {
                                    if quit.load(Ordering::Acquire) || cancelled() {
                                        return Err(CANCEL);
                                    }
                                    thread::sleep(Duration::from_millis(1));
                                }
                            }
                            total += n as u64;
                            count.store(total, Ordering::Release);
                        }
                        Ok(())
                    })
                    .ok()
            } else {
                None
            };
            let mut pump = || -> Result<(), &'static str> {
                let mut at = begin;
                let mut last_probe = Instant::now();
                let mut progress = last_probe;
                let mut timeline = None;
                let mut media_clock = VecDeque::with_capacity(16);
                let mut heard = 0u64;
                let mut next_frame = 0u64;
                let mut waiting = true;
                let mut previous = begin;
                let mut delivered = false;
                loop {
                    if cancelled() {
                        return Err(CANCEL);
                    }
                    if broken.load(Ordering::Acquire) {
                        return Err(AUDIO);
                    }
                    if last_probe.elapsed() >= Duration::from_millis(100) {
                        if !present(stat) {
                            return Err(MISSING);
                        }
                        last_probe = Instant::now();
                    }
                    if progress.elapsed() > Duration::from_secs(8) {
                        return Err(STALL);
                    }
                    for child in &mut children {
                        if let Some(exit) = child.try_wait().map_err(|_| DECODER)?
                            && !exit.success()
                        {
                            return Err(if begin > 0 && video {
                                SEEK
                            } else {
                                UNSUPPORTED
                            });
                        }
                    }
                    if audio_done.as_ref().is_some_and(|j| j.is_finished())
                        && queued.load(Ordering::Acquire) < samples
                    {
                        return Err(UNSUPPORTED);
                    }
                    if video_done.as_ref().is_some_and(|j| j.is_finished())
                        && decoded.load(Ordering::Acquire) < samples
                        && playing
                    {
                        return Err(UNSUPPORTED);
                    }
                    let mut visible = None;
                    if video {
                        let wanted = if playing {
                            ((at - begin) as u64 / 800).min(frames - 1)
                        } else {
                            frames - 1
                        };
                        while next_frame <= wanted {
                            match rx.try_recv() {
                                Ok((i, pixels)) => {
                                    if i != next_frame {
                                        return Err(UNSUPPORTED);
                                    }
                                    // CC-52.05. Retain every recently decoded picture,
                                    // including those passed between playback redraws.
                                    let tick = first_picture + (i * 800) as i64;
                                    next_frame += 1;
                                    if !sequence && limit > 0 {
                                        cache.put(&key(tick), &pixels);
                                    }
                                    if !playing && tick != begin {
                                        continue;
                                    }
                                    visible = Some(VideoFrame {
                                        pts: stamp(tick),
                                        size: [w, h],
                                        stride: w as usize * 4,
                                        format: "rgba8".into(),
                                        color_space: "sRGB".into(),
                                        pixels,
                                    });
                                    if !playing {
                                        break;
                                    }
                                }
                                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                                Err(_) => return Err(if begin > 0 { SEEK } else { UNSUPPORTED }),
                            }
                        }
                    }
                    // CC-45.02 / CC-40.01. Publish the first picture as
                    // soon as it arrives. Start the device with three pictures
                    // of runway (less for a short selection). A cold decoder
                    // burst must not starve the first callbacks.
                    let prime = samples.min(u64::from(rate).div_ceil(20));
                    if timeline.is_none()
                        && (!video || next_frame > 0)
                        && (!sound
                            || (decoded.load(Ordering::Acquire) >= prime
                                && queued.load(Ordering::Acquire) >= prime))
                    {
                        if let Some(stream) = &stream {
                            stream.play().map_err(|_| AUDIO)?;
                        }
                        timeline = Some(output.narration_origin.unwrap_or_else(Instant::now));
                        progress = Instant::now();
                    }
                    let buffering = timeline.is_none()
                        || (playing && progress.elapsed() > Duration::from_millis(80));
                    if !delivered
                        || visible.is_some()
                        || waiting != buffering
                        || (!video && at - previous >= 800)
                        || at == end
                    {
                        if cancelled() {
                            return Err(CANCEL);
                        }
                        if visible.is_some() && !present(stat) {
                            return Err(MISSING);
                        }
                        if visible.is_some() || !video || delivered {
                            (output.publish)(at, visible, buffering.then_some("Buffering…"));
                            delivered = true;
                            waiting = buffering;
                            previous = at;
                        }
                    }
                    if (!playing && delivered && next_frame == frames) || at == end {
                        return Ok(());
                    }
                    if !playing {
                        thread::sleep(Duration::from_millis(1));
                        continue;
                    }
                    let Some(origin) = timeline else {
                        thread::sleep(Duration::from_millis(1));
                        continue;
                    };
                    let now = Instant::now();
                    let tick = if let Some(device) = &stream {
                        while let Ok(item) = clock.pop() {
                            if media_clock.len() >= 256 {
                                return Err(AUDIO);
                            }
                            media_clock.push_back(item);
                        }
                        let presented = device.now();
                        while let Some(&(when, first, len)) = media_clock.front() {
                            let Some(elapsed) = presented.checked_duration_since(when) else {
                                break;
                            };
                            let position = (elapsed.as_nanos() * u128::from(rate) / 1_000_000_000)
                                .min(len as u128) as u64;
                            heard = heard.max(first + position);
                            if position < len {
                                break;
                            }
                            media_clock.pop_front();
                        }
                        if heard == samples {
                            end
                        } else {
                            begin
                                + ((u128::from(heard) * 48000 / rate as u128) as i64)
                                    .min(end - begin)
                        }
                    } else {
                        // Hold the silent clock at the next undecoded frame
                        // during starvation. Wall time spent waiting is lost.
                        let target = begin
                            + (origin.elapsed().as_nanos() * 48000 / 1_000_000_000)
                                .min((end - begin) as u128) as i64;
                        let limit = begin
                            + decoded.load(Ordering::Acquire).min((end - begin) as u64) as i64;
                        // A late wake after starvation cannot skip the
                        // first available picture of a silent selection.
                        let edge =
                            begin + next_frame.saturating_mul(800).min((end - begin) as u64) as i64;
                        // Keep timer rounding in the next interval. Rebasing on
                        // every late wake adds that delay to every silent frame.
                        // During a voice-over the microphone keeps recording
                        // while the decoder primes. Catch up to that clock using
                        // the newest decoded picture, never rebase the take.
                        let position = if output.narration_origin.is_some() {
                            target.min(limit)
                        } else {
                            target.min(limit).min(edge.saturating_add(799))
                        };
                        if target > position && output.narration_origin.is_none() {
                            timeline = now.checked_sub(Duration::from_secs_f64(
                                (position - begin) as f64 / 48000.,
                            ));
                        }
                        position
                    };
                    if tick > at {
                        // Audio was already compensated against the measured
                        // playback timestamp. No second latency subtraction.
                        let (advanced, issue) = advance_transport(
                            ctx,
                            state,
                            Ok((stamp(tick), sound.then_some(0))),
                            TransportAction::Play,
                            state.generation,
                            selection,
                            &mut jobs,
                            &mut buffered,
                        )
                        .map_err(|_| CANCEL)?;
                        if issue == Some(Fault::StaleRequest) {
                            return Err(CANCEL);
                        }
                        *state = advanced;
                        let last = at;
                        at = state.position.ticks;
                        progress = now;
                        // CC-40.05. Publish a due picture or terminal cursor
                        // immediately instead of sleeping through its deadline.
                        if at == end || (at - begin) / 800 != (last - begin) / 800 {
                            continue;
                        }
                    }
                    // CC-40.01. Sleep only to the next deadline when close.
                    // Never spin on a stationary device clock.
                    let remaining = (800 - (at - begin) % 800).min(end - at);
                    thread::sleep(Duration::from_micros(
                        (remaining as u64 * 1_000_000 / 48000).clamp(150, 1000),
                    ));
                }
            };
            let result = if video && video_done.is_none() || sound && audio_done.is_none() {
                Err(LIMIT)
            } else {
                pump()
            };
            stop.store(true, Ordering::Release);
            drop(stream);
            drop(rx);
            // Retire blocked readers even when a seek superseded a stalled
            // child. Decoder exit never waits for a window repaint.
            for child in &mut children {
                let _ = child.kill();
                let _ = child.wait();
            }
            for join in [video_done, audio_done].into_iter().flatten() {
                if join.join().is_err() {
                    return Err(UNSUPPORTED);
                }
            }
            result
        });
        // Demand-driven CC-43. Skip cheap seeks. Reserve two cores for
        // interactive work and never queue encoders behind another build.
        if let Some((slot, stream)) = output.proxy.as_ref()
            && !sequence
            && !playing
            && !cancelled()
            && budget.threads >= 3
            && budget.ram_bytes >= 512 << 20
            && (meta.format == "WEBM" || started_decode.elapsed() > Duration::from_millis(120))
            && !slot.owner.cancelled.load(Ordering::Acquire)
            && !slot.building.swap(true, Ordering::AcqRel)
        {
            let worker = slot.clone();
            let record = current.clone();
            let stream = stream.clone();
            let spawn = thread::Builder::new()
                .name("cc43-preview".into())
                .spawn(move || {
                    static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
                    let Ok(_guard) = SERIAL.try_lock() else {
                        worker.building.store(false, Ordering::Release);
                        return;
                    };
                    let build = || {
                        let folder = tempfile::tempdir().ok()?;
                        let free = fs4::available_space(folder.path()).ok()?;
                        let scratch = (free / 10).min(4 << 30);
                        if scratch < 32 << 20 {
                            return None;
                        }
                        let mut original = File::open(&record.path).ok()?;
                        let time_base = Rate {
                            numerator: NonZeroU32::new(stream.time_base_den)?,
                            denominator: NonZeroU32::new(stream.time_base_num)?,
                        };
                        let media = MediaSource {
                            id: SourceId(record.sha256),
                            display_name: None,
                            original: record,
                            metadata: None,
                            sampled_sha256: None,
                            streams: vec![StreamDescriptor {
                                index: stream.index,
                                device: None,
                                codec: stream.codec,
                                time_base,
                                geometry: None,
                            }],
                        };
                        let height = if budget.threads >= 8
                            && budget.ram_bytes >= 4 << 30
                            && scratch >= 2 << 30
                        {
                            1080
                        } else if budget.threads >= 5 && scratch >= 512 << 20 {
                            720
                        } else {
                            540
                        };
                        let profile = VideoProfile {
                            width: height * 16 / 9,
                            height,
                            pixel_aspect: Rate {
                                numerator: NonZeroU32::MIN,
                                denominator: NonZeroU32::MIN,
                            },
                            fps: Rate {
                                numerator: NonZeroU32::new(60)?,
                                denominator: NonZeroU32::MIN,
                            },
                            codec: "mjpeg".into(),
                            color_space: "preserve".into(),
                            alpha_mode: "opaque".into(),
                        };
                        let allowance = ResourceBudget {
                            threads: 1,
                            ram_bytes: (budget.ram_bytes / 4).min(512 << 20),
                            scratch_bytes: scratch,
                            ..Default::default()
                        };
                        let map = creator_media::cc_043::build_indexed_proxy(
                            &worker.owner,
                            &media,
                            &profile,
                            folder.path(),
                            (&mut original, stream.index),
                            &allowance,
                            &[],
                            &mut String::new(),
                        )
                        .ok()?;
                        let stat = map.proxy.path.metadata().ok()?;
                        if stat.len() != map.proxy.bytes
                            || worker.owner.cancelled.load(Ordering::Acquire)
                        {
                            return None;
                        }
                        // One bounded packet inventory per newly verified MOV. Do
                        // not keep a decoder open or scan the movie per gesture.
                        let count = map.timestamps.len();
                        if count == 0 || count > (allowance.ram_bytes / 128) as usize {
                            return None;
                        }
                        let mut origin_us = 0;
                        let mut table = tempfile::tempfile().ok()?;
                        for (mut source, fields, format) in [
                            (original, "format=start_time", "csv=p=0"),
                            (
                                File::open(&map.proxy.path).ok()?,
                                "packet=size,pos",
                                "compact=p=0:nk=0",
                            ),
                        ] {
                            if worker.owner.cancelled.load(Ordering::Acquire) {
                                return None;
                            }
                            let mut cmd = Command::new(executable("ffprobe").ok()?);
                            input(&mut cmd, &mut source).ok()?;
                            let mut child = cmd
                                .args([
                                    "-threads",
                                    "1",
                                    "-select_streams",
                                    "v:0",
                                    "-show_entries",
                                    fields,
                                    "-of",
                                    format,
                                    "fd:",
                                ])
                                .stdout(Stdio::from(table.try_clone().ok()?))
                                .spawn()
                                .ok()?;
                            let start = Instant::now();
                            loop {
                                match child.try_wait() {
                                    Ok(Some(status)) if status.success() => break,
                                    Ok(None)
                                        if !worker.owner.cancelled.load(Ordering::Acquire)
                                            && start.elapsed() < Duration::from_secs(60) =>
                                    {
                                        thread::sleep(Duration::from_millis(5))
                                    }
                                    _ => {
                                        let _ = child.kill();
                                        let _ = child.wait();
                                        return None;
                                    }
                                }
                            }
                            if fields == "format=start_time" {
                                if table.metadata().ok()?.len() > 64 {
                                    return None;
                                }
                                table.rewind().ok()?;
                                let mut value = String::new();
                                table.read_to_string(&mut value).ok()?;
                                let start = value.trim().parse::<f64>().ok()?;
                                if !start.is_finite() {
                                    return None;
                                }
                                origin_us = (start * 1_000_000.).round() as i64;
                                table.set_len(0).ok()?;
                                table.rewind().ok()?;
                            }
                        }
                        if table.metadata().ok()?.len() > count as u64 * 48 {
                            return None;
                        }
                        table.rewind().ok()?;
                        use std::io::BufRead;
                        let mut packets = Vec::with_capacity(count);
                        let mut last = 0;
                        for row in std::io::BufReader::new(table).lines() {
                            if worker.owner.cancelled.load(Ordering::Acquire) {
                                return None;
                            }
                            let line = row.ok()?;
                            let field = |key| line.split('|').find_map(|v| v.strip_prefix(key));
                            let size = field("size=")?.parse::<u32>().ok()?;
                            let offset = field("pos=")?.parse::<u64>().ok()?;
                            if packets.len() == count
                                || size == 0
                                || size > 16 << 20
                                || offset < last
                            {
                                return None;
                            }
                            last = offset.checked_add(u64::from(size))?;
                            if last > stat.len() {
                                return None;
                            }
                            packets.push((offset, size));
                        }
                        if packets.len() != count {
                            return None;
                        }
                        Some(ScrubIndex {
                            _folder: folder,
                            map,
                            expected: stat,
                            packets,
                            origin_us,
                        })
                    };
                    if let Some(verified) = build()
                        && let Ok(mut ready) = worker.ready.lock()
                    {
                        *ready = Some(verified);
                    }
                });
            if spawn.is_err() {
                slot.building.store(false, Ordering::Release);
            }
        }
        result
    };
    match run() {
        Ok(()) => Ok(next),
        Err(_) if ctx.cancelled.load(Ordering::Acquire) => Err(STOP),
        Err(why) => {
            (output.publish)(state.position.ticks, None, Some(why));
            Err(UNAVAILABLE)
        }
    }
}
