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
    // Recently verified file handles only. Do not multiply the frame or animation budget.
    recent: std::collections::VecDeque<(FileRecord, File, Metadata, Option<bool>, Option<i64>)>,
}

/// CC-43. Kept only by the active editor and its bounded worker. The
/// temporary directory owns both the ordinal clock and the verified MOV.
#[derive(Default)]
pub struct ScrubProxy {
    pub owner: TaskContext,
    building: AtomicBool,
    // The admission flag stays set for a published index. Only advertise live work.
    pub indexing: AtomicBool,
    // Startup includes the decoder, transfer and scale. Zero means unobserved.
    device_start_us: std::sync::atomic::AtomicU64,
    cpu_start_us: std::sync::atomic::AtomicU64,
    device_error: AtomicBool,
    cadence: std::sync::Mutex<SeekCadence>,
    device_confirmed: AtomicBool,
    pub last_frame: std::sync::Mutex<Option<&'static str>>,
    retry_after: std::sync::Mutex<Option<std::time::Instant>>,
    ready: std::sync::Mutex<Option<ScrubIndex>>,
}

// CC-133. Observations belong to one source, API and display size.
// Keep only the last request and measured bounds, never a seek history.
#[derive(Default)]
struct SeekCadence {
    profile: Option<(&'static str, u32, u32, usize)>,
    opened: Option<std::time::Instant>,
    attempted: bool,
    minimum_us: u64,
}

struct ScrubIndex {
    _folder: tempfile::TempDir,
    height: u32,
    map: ProxyIndex,
    expected: Metadata,
    packets: Vec<(u64, u32)>,
    origin_us: i64,
}

/// CC-43 / CC-52. One verified original, five seconds (150 frames) per
/// independent MP4. Only closed segments are visible to the monitor.
#[derive(Default)]
pub struct PreviewChunks {
    pub folder: std::sync::OnceLock<(tempfile::TempDir, Metadata)>,
    pub ready: std::sync::atomic::AtomicU64,
    pub complete: AtomicBool,
    pub cancelled: AtomicBool,
}

pub type ChunkMap = std::collections::BTreeMap<Digest, Arc<PreviewChunks>>;

/// CC-52.04. Resolved playback intervals and their original files, local to one worker.
pub type MonitorSources = std::cell::RefCell<
    Vec<(i64, i64, Arc<(std::path::PathBuf, Metadata)>)>,
>;

/// CC-40.01–06 / CC-52.01–05. A single explicitly imported source on
/// the blocking preview owner. Never store handles in a project. The
/// owner serializes seeks so no two demuxers share a descriptor offset.
pub struct Preview<'a> {
    /// CC-52. Session-only viewport ceiling, independent of delivery.
    pub quality: Option<u32>,
    /// Studio audition only, in thousandths. Authored edits use the normal clock.
    pub preview_rate: u32,
    pub chunks: Option<Arc<PreviewChunks>>,
    pub cpu_only: bool,
    pub prefer_device: bool,
    pub proxy: Option<(Arc<ScrubProxy>, creator_probe::StreamInfo)>,
    /// CC-119. Feed the same trimmed graph as export into the bounded playback queues.
    pub timeline: Option<&'a mut dyn FnMut(bool, u32, &MonitorSources) -> Result<(std::process::Command, Option<File>), String>>,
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
    const CANCEL: &str = "Playback cancelled";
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
    // CC-52.05. A single native viewer coalesces same-direction drags.
    // A distant jump must also retire work already inside its decode gate.
    // Signal the outgoing generation only. The UI owns the timeline tick,
    // which can differ from this worker's source tick on a trimmed clip.
    static JUMP_FROM: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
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
        // CC-52.03–04. Recenter the actual fitted picture, including the
        // current hand offset. Letterboxing is never a selectable target.
        ViewerAction::PickTarget { point, fitted } => {
            next.zoom = (view.zoom * 2.).min(8.);
            let center = |p: f32, origin: f32, extent: f32, fit: f32, pan: f32| {
                if !p.is_finite() || !fit.is_finite() || fit <= 0. || fit > extent + 0.001
                    || p < origin || p > origin + extent
                {
                    return Err(BAD);
                }
                let limit = ((fit * view.zoom - extent) * 0.5).max(0.);
                let offset = p - origin - extent * 0.5 - pan.clamp(-limit, limit);
                if offset.abs() > fit * view.zoom * 0.5 {
                    return Err(BAD);
                }
                let limit = ((fit * next.zoom - extent) * 0.5).max(0.);
                Ok((-offset * next.zoom / view.zoom).clamp(-limit, limit))
            };
            next.pan.x = center(point.x, rect.origin.x, rect.width, fitted[0], view.pan.x)?;
            next.pan.y = center(point.y, rect.origin.y, rect.height, fitted[1], view.pan.y)?;
        }
        ViewerAction::Playback(command) => {
            let old = view.transport.as_ref().ok_or(UNAVAILABLE)?;
            let scrub = preview.is_none() && matches!(command, TransportAction::Seek(_));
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
            if scrub {
                // While a sample is in flight the desktop keeps its generation
                // but moves the cursor on every event. Remember the original
                // timeline position before that first coalesced move. The
                // worker's source timestamp cannot identify a trimmed cut.
                thread_local! {
                    static ANCHOR: std::cell::Cell<Option<(u64, Timestamp)>> =
                        const { std::cell::Cell::new(None) };
                }
                let anchor = ANCHOR.with(|slot| match slot.get() {
                    Some((generation, position)) if generation == old.generation => position,
                    _ => {
                        slot.set(Some((old.generation, old.position)));
                        old.position
                    }
                });
                // On a long project a single pixel can span several seconds.
                // Do not continuously abort useful samples during a drag.
                let span = selection.map_or(0, |s| s.end_exclusive.ticks.abs_diff(s.start.ticks));
                let distance = transport.position.ticks.abs_diff(old.position.ticks);
                let superseded = transport.position != anchor
                    && (distance > (span / 50).max(48_000)
                        || JUMP_FROM.load(Ordering::Acquire) == old.generation);
                JUMP_FROM.store(
                    if superseded { old.generation } else { 0 },
                    Ordering::Release,
                );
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
    let generation = state.generation;
    let jumped = || {
        !playing
            && generation != 0
            && ctx.job == Some(u128::from(generation))
            && JUMP_FROM.load(Ordering::Acquire) == generation
    };
    let budget = output.budget;
    const INDEX_READY: &str = "Indexed preview ready";
    let mut run = || -> Result<(), &'static str> {
        const MISSING: &str = "Missing or changed source · Import again";
        const DECODER: &str = "Playback requires FFmpeg and FFprobe";
        const UNSUPPORTED: &str = "Cannot decode this media stream";
        const SEEK: &str = "Cannot decode this position · Retry from the start";
        const AUDIO: &str = "Audio device unavailable · Check output";
        const LIMIT: &str = "Playback needs more memory · Check Performance";
        const STALL: &str = "Playback stalled · Retry";
        let cancelled = || ctx.cancelled.load(Ordering::Acquire);
        let max_pixels = u64::from(meta.width)
            .next_multiple_of(64)
            .checked_mul(u64::from(meta.height).next_multiple_of(64))
            .ok_or(LIMIT)?;
        // CC-40 / CC-45. Fit the live preview inside an HD surface.
        // Original dimensions and the delivery graph are never changed.
        let paused_source = !playing && !sequence && output.proxy.is_some();
        let side = if let Some(height) = output.quality {
            f64::from(height)
        } else if paused_source && next.zoom <= 1. {
            if budget.threads <= 2 || budget.ram_bytes < 512 << 20 {
                360.
            } else if output.chunks.as_ref().is_some_and(|s| !s.cancelled.load(Ordering::Acquire) && begin as u64 / 240_000 < s.ready.load(Ordering::Acquire)) {
                720.
            } else if meta.duration_ms >= 60_000 {
                540.
            } else {
                720.
            }
        } else {
            720.
        };
        let scale = if video {
            (side * 16. / 9. / meta.width as f64)
                .min(side / meta.height as f64)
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
            creator_probe::tool(name).map_err(|_| DECODER)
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
            // CC-52. A drag over a cut can alternate between large originals.
            // Preserve verification only within this viewer and recheck both handles.
            let mut recent = VecDeque::new();
            if let Some(mut old) = output.grant.take() {
                std::mem::swap(&mut recent, &mut old.recent);
                if old.record != *current && old.animation.is_none() {
                    recent.push_front((old.record, old.file, old.stat, old.sound, old.end));
                }
            }
            let prior = recent
                .iter()
                .position(|r| r.0 == *current)
                .and_then(|i| recent.remove(i))
                .filter(|(_, file, stat, ..)| {
                    present(stat) && file.metadata().is_ok_and(|m| same(stat, &m))
                });
            recent.truncate(3);
            let (file, before, sound, measured) =
                if let Some((_, file, before, sound, measured)) = prior {
                    (file, before, sound, measured)
                } else {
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
                    (file, before, None, None)
                };
            *output.grant = Some(ViewerGrant {
                record: current.clone(),
                file,
                stat: before,
                recent,
                sound,
                animation: None,
                end: measured,
                last_seek: None,
                pictures: creator_streams::Cache::new(0).map_err(|_| LIMIT)?,
            });
        }
        // Finish one-time source authentication even when the pointer moves.
        // The following seek can then use this same verified handle.
        let cancelled = || ctx.cancelled.load(Ordering::Acquire) || jumped();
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
        let sound = playing && output.preview_rate == 1000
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
        // The floor covers three queued pictures. Overlap at most 79
        // pictures (under 1.33 s at 60 Hz), without a batch barrier.
        let extra = if paused_source {
            ((spare / 16).min(96 << 20) as usize / frame_bytes).min(76)
        } else {
            0
        };
        let window = 3 + extra;
        let cache_bytes = (spare / 4).min(512 << 20) as usize;
        cache.resize(cache_bytes);
        let limit = cache_bytes / (frame_bytes.next_multiple_of(65536) + 512);
        // CC-43. Select in source time after trim and layer retiming. Never
        // hand a user-controlled manifest to the concat demuxer.
        let chunks = output.chunks.as_ref().filter(|s| !s.cancelled.load(Ordering::Acquire));
        let part = begin as u64 / 240_000;
        let chunk = chunks.filter(|s| !sequence && video && output.quality.is_none_or(|h| h <= 720)
            && (!playing || s.complete.load(Ordering::Acquire))
            && part < s.ready.load(Ordering::Acquire))
            .and_then(|s| s.folder.get()).filter(|(_, original)| same(stat, original))
            .map(|(folder, _)| folder.path())
            .filter(|dir| dir.join(format!("part-{part:09}.mp4")).is_file());
        let end = if chunk.is_some() && !playing { end.min((part as i64 + 1) * 240_000) } else { end };
        let key = |tick| if chunk.is_some() {
            format!("mp4/{w}x{h}/{tick}")
        } else { format!("source/{w}x{h}/{tick}") };
        let mut hit = (!playing && !sequence && video)
            .then(|| cache.get(&key(begin)).map(<[u8]>::to_vec))
            .flatten();

        let from_memory = hit.is_some();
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
            && ready.as_ref().is_some_and(|idx| output.quality.is_none_or(|height| height <= idx.height))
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
        // Backward misses can reuse earlier samples from the same keyframe.
        // A forward miss starts at the requested picture, without preroll output.
        let before = if !playing && !sequence && (-3200..0).contains(&delta) {
            (limit.saturating_sub(1).min(3) as i64).min((begin - bounds.start.ticks) / 800)
        } else {
            0
        };
        let before = if chunk.is_some() { before.min(begin % 240_000 / 800) } else { before };
        let first_picture = begin - before * 800;
        let room = budget
            .ram_bytes
            .saturating_sub(fixed)
            .saturating_sub((cache_bytes + extra * frame_bytes) as u64);
        // CC-52.01/.05. Keep one paused decode cursor across generations.
        // Only the serialized preview worker touches this slot. Its reader
        // blocks on a bounded queue and never owns a UI callback or a grant.
        struct Route {
            hardware: bool,
            child: std::process::Child,
            reader: thread::JoinHandle<()>,
            queue: std::sync::mpsc::Receiver<(i64, Vec<u8>)>,
            // A duplicate of this route's stdin shares its OS offset. Observe
            // demux progress without touching the authenticated viewer handle.
            input: File,
            bytes_read: u64,
        }
        struct Cursor {
            owner: std::sync::Weak<ScrubProxy>,
            stat: Metadata,
            digest: Digest,
            size: [u32; 2],
            threads: usize,
            end: i64,
            part: Option<u64>,
            next: i64,
            window: usize,
            ready_until: Arc<std::sync::atomic::AtomicI64>,
            device: Option<(&'static str, &'static str)>,
            used: Instant,
            routes: Vec<Route>,
            wake: std::sync::mpsc::Receiver<()>,
        }
        static CURSOR: std::sync::Mutex<Option<Cursor>> = std::sync::Mutex::new(None);
        let retire = |old: Cursor| {
            for mut route in old.routes {
                drop(route.queue);
                let _ = route.child.kill();
                let _ = route.child.wait();
                let _ = route.reader.join();
            }
        };
        let streaming = !playing
            && video
            && !sequence
            && output
                .proxy
                .as_ref()
                .is_some_and(|(owner, _)| !owner.owner.cancelled.load(Ordering::Acquire));
        // CC-140-sub-1. A candidate has to deliver an actual hardware
        // surface and a compatible download. MLX is not a video codec.
        // Reserve a decoder and a filter slot for hardware. A second
        // independent reader may run only inside the shared grant. Software
        // always starts immediately, even on the first use of a device.
        let dual_bytes = max_pixels * 48 + frame_bytes as u64 * (window as u64 + 2);
        let acceleration = if streaming && chunk.is_none()
            && !output.cpu_only
            && budget.threads >= 4
            && room.saturating_sub(dual_bytes) >= max_pixels * 48 + budget.ram_bytes / 4
        {
            if cfg!(target_os = "macos") {
                Some(("videotoolbox", "videotoolbox_vld"))
            } else if cfg!(target_os = "windows") {
                Some(("d3d11va", "d3d11"))
            } else if Path::new("/dev/nvidiactl").exists()
                && !output
                    .proxy
                    .as_ref()
                    .is_some_and(|(s, _)| s.device_error.load(Ordering::Acquire))
            {
                Some(("cuda", "cuda"))
            } else if cfg!(target_os = "linux") && Path::new("/dev/dri").is_dir() {
                Some(("vaapi", "vaapi"))
            } else {
                None
            }
        } else {
            None
        };
        let room = if acceleration.is_some() {
            room - dual_bytes
        } else {
            room
        };
        let proxy_worker = streaming && chunks.is_none() && budget.threads >= 3 && budget.ram_bytes >= 512 << 20;
        let threads = budget
            .threads
            .saturating_sub(
                usize::from(sound || proxy_worker) + 2 * usize::from(acceleration.is_some()),
            )
            .max(1)
            .min((room / (max_pixels.max(1) * 4)).saturating_sub(3).max(1) as usize)
            .min(8);
        let mut cursor = CURSOR.lock().map_err(|_| DECODER)?;
        if cursor.as_ref().is_some_and(|prior| {
            !streaming
                || prior.digest != current.sha256
                || !same(&prior.stat, stat)
                || prior.size != [w, h]
                || prior.end != end
                || prior.part != chunk.map(|_| part)
                || prior.threads > threads
                || (prior.device.is_some() && prior.device != acceleration)
                || prior.window > window
                || !output
                    .proxy
                    .as_ref()
                    .is_some_and(|(slot, _)| prior.owner.ptr_eq(&Arc::downgrade(slot)))
                || (hit.is_none()
                    && (begin < prior.next
                        || (begin - prior.next) % 800 != 0
                        || (begin - prior.next > 800 * 24
                            && begin >= prior.ready_until.load(Ordering::Acquire))))
        }) && let Some(old) = cursor.take()
        {
            retire(old);
        }
        let mut cursor = streaming.then_some(cursor);

        if let Some(pixels) = hit {
            if cancelled() {
                return Err(CANCEL);
            }
            if !present(stat) {
                return Err(MISSING);
            }
            if let Some((owner, _)) = output.proxy.as_ref()
                && let Ok(mut last) = owner.last_frame.try_lock()
            {
                *last = Some(if from_memory {
                    "Frame cache"
                } else {
                    "Indexed proxy"
                });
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
        let frames = if playing || streaming {
            ((end - first_picture) as u64).div_ceil(800)
        } else {
            (1 + before) as u64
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
                config.buffer_size = cpal::BufferSize::Fixed((rate / 100).clamp(min, max));
            }
            let mut emitted = 0u64;
            let (alive, failed, failed_stream, volume, token) = (
                stop.clone(),
                broken.clone(),
                broken.clone(),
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
                        // CC-40.01. Once primed, the device is the master.
                        // Only an empty PCM ring can stall it. Late animation
                        // frames must never punch gaps into buffered sound.
                        let first = emitted;
                        let gain = volume.load(Ordering::Relaxed) as f32 / 100.;
                        for frame in block.chunks_exact_mut(channels * width) {
                            if emitted >= samples {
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
        // Raw playback opens a private list beginning at the requested
        // shard. Paused scrubbing only needs one independently seekable fd.
        let playlist = if playing && let Some(dir) = chunk {
            use std::io::Write;
            let mut list = tempfile::NamedTempFile::new_in(dir).map_err(|_| LIMIT)?;
            let count = chunks.ok_or(MISSING)?.ready.load(Ordering::Acquire);
            for i in part..count {
                writeln!(list, "file part-{i:09}.mp4").map_err(|_| LIMIT)?;
            }
            Some(list)
        } else { None };
        let sources = MonitorSources::default();
        let mut prepare = |input_file: &mut File,
                           visual: bool,
                           indexed_webm: bool,
                           device: Option<(&str, &str)>|
         -> Result<(Command, Option<File>), &'static str> {
            if let Some(make) = output.timeline.as_mut() {
                return make(visual, rate, &sources).map_err(|reason| match reason.as_str() {
                    "Missing timeline original." | "Reconnect the timeline original."
                    | "Timeline source unavailable." | "Timeline original changed."
                    | "Timeline original truncated." | "Cannot open timeline original."
                    | "Cannot read timeline original." => MISSING,
                    _ => "Cannot stream timeline · Check sources and disk space",
                });
            }
            let mut cmd = Command::new(&decoder);
            let part_dir = chunk.filter(|_| visual);
            let first_picture = if part_dir.is_some() { first_picture % 240_000 } else { first_picture };
            if visual && playlist.is_some() {
                cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null())
                    .env_remove("FFREPORT").args(["-protocol_whitelist", "file", "-f", "concat", "-safe", "1"]);
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    cmd.creation_flags(0x0800_0000);
                }
            } else if let Some(dir) = part_dir {
                let mut shard = File::open(dir.join(format!("part-{part:09}.mp4"))).map_err(|_| MISSING)?;
                input(&mut cmd, &mut shard)?;
            } else {
                input(&mut cmd, input_file)?;
            }
            // CC-45 / CC-52. FFmpeg dispatches native SIMD at runtime.
            // Split the software team between codec and swscale slices.
            // Keep the hardware feed and transfer single-threaded.
            let software = streaming && visual && device.is_none();
            let filters = if software { (threads / 3).max(1) } else { 1 };
            let team = if !visual || device.is_some() {
                1
            } else if software {
                threads.saturating_sub(filters).max(1)
            } else {
                threads
            }
            .to_string();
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
                    &filters.to_string(),
                    "-filter_complex_threads",
                    "1",
                ]);
            if visual {
                if let Some((api, format)) = device {
                    cmd.args(["-hwaccel", api, "-hwaccel_output_format", format]);
                    // AMD and Intel can occupy different render nodes on
                    // hybrid Linux machines. Avoid relying on node 128.
                    if api == "vaapi"
                        && let Ok(nodes) = std::fs::read_dir("/dev/dri")
                        && let Some(node) = nodes
                            .flatten()
                            .filter(|n| n.file_name().to_string_lossy().starts_with("renderD"))
                            .min_by_key(|n| {
                                let vendor = std::fs::read_to_string(
                                    Path::new("/sys/class/drm")
                                        .join(n.file_name())
                                        .join("device/vendor"),
                                )
                                .unwrap_or_default();
                                (
                                    match vendor.trim() {
                                        "0x1002" => 0,
                                        "0x8086" => 1,
                                        _ => 2,
                                    },
                                    n.file_name(),
                                )
                            })
                    {
                        cmd.arg("-hwaccel_device").arg(node.path());
                    }
                }
                cmd.arg("-max_pixels:v")
                    .arg(if part_dir.is_some() { 1280 * 768 } else { max_pixels }.to_string())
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
            // A distant paused WebM seek can start at the demuxer's cue.
            // Broken screen-capture cues retry with full decoder history.
            // Animated canvases always require their previous frames.
            if seek > 0 && !(visual && playlist.is_some())
                && (part_dir.is_some() || indexed_webm
                    || !matches!(meta.format.as_str(), "WEBM" | "WEBP-ANIM" | "GIF" | "APNG"))
            {
                let us =
                    i64::try_from((seek as i128) * 1_000_000 / 48000).map_err(|_| UNSUPPORTED)?;
                cmd.args(["-noaccurate_seek", "-ss"]).arg(format!("{us}us"));
            }
            if visual && let Some(list) = &playlist {
                cmd.arg("-i").arg(list.path());
            } else {
                cmd.args(["-i", "fd:"]);
            }
            cmd.args(["-sn", "-dn"]);
            if visual {
                // One output per project tick. Hold the actual last picture
                // to the end of a longer sound track or fractional frame.
                // 720 kHz represents both 90 kHz source PTS and the
                // 48 kHz cursor exactly, including 30000/1001 frames.
                // Do not round source PTS to a sample before comparison.
                // Never let fps backfill a missing WebM reference picture
                // with the first keyframe *after* the requested instant.
                let guard = if indexed_webm {
                    "select='lte(pts,0)+gt(selected_n,0)',"
                } else {
                    ""
                };
                let transfer = if device.is_some() {
                    "hwdownload,format=nv12,"
                } else {
                    ""
                };
                let filter = format!(
                    "settb=1/720000,setpts=PTS-{first_picture}*15,{guard}fps=60:start_time=0:round=up:eof_action=pass,tpad=stop_mode=clone:stop=-1,trim=end_frame={frames},{transfer}scale={w}:{h}:flags=fast_bilinear,format=rgba"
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
            let monitor = if !streaming && begin > 0 { input_file.try_clone().ok() } else { None };
            Ok((cmd, monitor))
        };
        let pictures = if video && !streaming {
            Some(prepare(
                animation.as_mut().unwrap_or(file),
                true,
                false,
                None,
            )?)
        } else {
            None
        };
        let audio = if sound && video {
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
            Some(prepare(&mut other, false, false, None)?)
        } else if sound {
            Some(prepare(file, false, false, None)?)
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
        let mut monitors = Vec::with_capacity(2);
        let mut take_command = |(cmd, monitor): (Command, Option<File>)| {
            if let Some(input) = monitor {
                monitors.push((input, 0u64));
            }
            cmd
        };
        let mut pictures = pictures.map(&mut take_command);
        let mut audio = audio.map(&mut take_command);
        let mut picture = pipes(&mut pictures)?;
        let mut pcm = pipes(&mut audio)?;
        drop((pictures, audio));
        // CC-43. Start a whole-source index on the first paused miss
        // when the clip cannot fit in the decoded frame cache. Keep the
        // original available throughout the build, including distant jumps.
        if let Some((slot, stream)) = output.proxy.as_ref()
            && proxy_worker
            && !cancelled()
            && (display_end.div_ceil(800) > limit as u128
                || meta.format == "WEBM"
                || delta != 0
                || frames > window as u64)
            && !slot.owner.cancelled.load(Ordering::Acquire)
            && slot
                .retry_after
                .try_lock()
                .is_ok_and(|t| t.is_none_or(|when| Instant::now() >= when))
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
                    worker.indexing.store(true, Ordering::Release);
                    let build = || {
                        // Prefer local disk to a memory-backed temporary filesystem.
                        let root = if cfg!(windows) {
                            std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from)
                        } else if cfg!(target_os = "macos") {
                            std::env::var_os("HOME").map(|d| Path::new(&d).join("Library/Caches"))
                        } else {
                            std::env::var_os("XDG_CACHE_HOME")
                                .map(std::path::PathBuf::from)
                                .or_else(|| {
                                    std::env::var_os("HOME").map(|d| Path::new(&d).join(".cache"))
                                })
                        };
                        let folder = root
                            .filter(|p| p.is_absolute())
                            .and_then(|p| tempfile::tempdir_in(p).ok())
                            .or_else(|| tempfile::tempdir().ok())?;
                        let free = fs4::available_space(folder.path()).ok()?;
                        let count = u64::try_from(display_end.div_ceil(800)).ok()?.max(1);
                        let scratch = (free / 4).min(count.saturating_mul(128 << 10).max(64 << 20));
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
                        let height = if h <= 360 || scratch / count < 40 << 10 {
                            360
                        } else if h > 540 && budget.threads >= 5 && scratch / count >= 80 << 10 {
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
                        // CC-43 / CC-45. Reserve foreground codec and transfer teams
                        // first. Limit additional decode surfaces inside the proxy grant.
                        let ram_bytes = (budget.ram_bytes / 4).min(512 << 20);
                        let spare_threads = budget.threads.saturating_sub(
                            threads + 2 * usize::from(acceleration.is_some()),
                        );
                        let surfaces = ram_bytes.saturating_sub(max_pixels * 48)
                            / (max_pixels.max(1) * 8);
                        let allowance = ResourceBudget {
                            threads: spare_threads.clamp(1, 4).min(1 + surfaces as usize),
                            ram_bytes,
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
                            height,
                            map,
                            expected: stat,
                            packets,
                            origin_us,
                        })
                    };
                    let verified = build();
                    worker.indexing.store(false, Ordering::Release);
                    if let Some(verified) = verified
                        && let Ok(mut ready) = worker.ready.lock()
                    {
                        *ready = Some(verified);
                    } else if let Ok(mut retry) = worker.retry_after.lock() {
                        *retry = Some(Instant::now() + Duration::from_secs(60));
                        worker.building.store(false, Ordering::Release);
                    }
                });
            if spawn.is_err() {
                slot.building.store(false, Ordering::Release);
            }
        }
        let result = thread::scope(|scope| {
            if let Some(slot) = cursor.as_mut() {
                let owner = &output.proxy.as_ref().ok_or(DECODER)?.0;
                let mut indexed = chunk.is_none() && meta.format == "WEBM" && first_picture > 800;
                loop {
                    if slot.is_none() {
                        // A retained decoder cannot share the grant's seek offset
                        // with playback, a later probe, or the background indexer.
                        let mut options = File::options();
                        options.read(true);
                        #[cfg(unix)]
                        {
                            use std::os::unix::fs::OpenOptionsExt;
                            options.custom_flags(libc::O_NONBLOCK);
                        }
                        // CC-133 / CC-140-sub-1. Re-evaluate each independent
                        // seek. Do not repeatedly open a device during a drag
                        // whose cold seeks outpace the measured first picture.
                        // No delay is inserted. Slowing down or switching API,
                        // raster or resource grant automatically allows a probe.
                        let acceleration = acceleration.filter(|(api, _)| {
                            let Ok(mut history) = owner.cadence.lock() else {
                                return false;
                            };
                            let profile = Some((*api, w, h, threads));
                            if history.profile != profile {
                                *history = SeekCadence {
                                    profile,
                                    ..Default::default()
                                };
                                owner.cpu_start_us.store(0, Ordering::Release);
                                owner.device_start_us.store(0, Ordering::Release);
                                owner.device_confirmed.store(false, Ordering::Release);
                            }
                            let now = Instant::now();
                            let elapsed = history.opened.replace(now).map_or(u64::MAX, |t| {
                                now.saturating_duration_since(t).as_micros() as u64
                            });
                            let gpu = owner.device_start_us.load(Ordering::Acquire);
                            let cpu = owner.cpu_start_us.load(Ordering::Acquire);
                            if history.attempted && gpu == 0 {
                                // The previous request ended before any device
                                // output. Its lifetime is a lower bound only.
                                history.minimum_us =
                                    elapsed.saturating_add(cpu.max(elapsed / 2)).min(1_330_000);
                            } else if gpu > 0 {
                                history.minimum_us = if cpu > 0 && gpu > cpu {
                                    gpu.saturating_add(gpu - cpu)
                                } else {
                                    0
                                };
                            }
                            history.attempted = elapsed >= history.minimum_us;
                            history.attempted
                        });
                        // Prepare independent file offsets before starting
                        // either child, so a failed open leaks no processes.
                        let mut commands = Vec::with_capacity(2);
                        for route in [None, acceleration]
                            .into_iter()
                            .take(1 + usize::from(acceleration.is_some()))
                        {
                            let mut source = options.open(&current.path).map_err(|_| MISSING)?;
                            if !same(stat, &source.metadata().map_err(|_| MISSING)?) {
                                return Err(MISSING);
                            }
                            commands.push((
                                route.is_some(),
                                prepare(&mut source, true, indexed, route)?.0,
                                source,
                            ));
                        }
                        let ready_until =
                            Arc::new(std::sync::atomic::AtomicI64::new(first_picture));
                        let (signal, wake) = std::sync::mpsc::sync_channel(1);
                        let mut routes = Vec::with_capacity(2);
                        let gpu = owner.device_start_us.load(Ordering::Acquire);
                        let cpu = owner.cpu_start_us.load(Ordering::Acquire);
                        for (hardware, mut cmd, input) in commands {
                            let start = Instant::now();
                            let Ok(mut child) = cmd.spawn() else {
                                if hardware {
                                    continue;
                                }
                                return Err(DECODER);
                            };
                            let Some(mut pipe) = child.stdout.take() else {
                                let _ = child.kill();
                                let _ = child.wait();
                                if hardware {
                                    continue;
                                }
                                return Err(DECODER);
                            };
                            // Measured warm-up determines how far the CPU
                            // should run ahead when the device is faster.
                            let depth =
                                if !hardware && acceleration.is_some() && gpu > 0 && cpu > gpu {
                                    (window * gpu as usize / cpu as usize).clamp(3, window)
                                } else {
                                    window
                                };
                            let (tx, queue) = std::sync::mpsc::sync_channel(depth);
                            let frontier = ready_until.clone();
                            let notify = signal.clone();
                            let sensor = Arc::downgrade(owner);
                            let reader = thread::Builder::new().name("cc52-stream".into()).spawn(
                                move || {
                                    let mut tick = first_picture;
                                    for i in 0..frames {
                                        let mut bytes = vec![0; frame_bytes];
                                        if pipe.read_exact(&mut bytes).is_err() {
                                            break;
                                        }
                                        if i == 0
                                            && let Some(owner) = sensor.upgrade()
                                        {
                                            let observed =
                                                start.elapsed().as_micros().max(1) as u64;
                                            let latency = if hardware {
                                                &owner.device_start_us
                                            } else {
                                                &owner.cpu_start_us
                                            };
                                            // One producer per route under the cursor lease.
                                            let old = latency.load(Ordering::Acquire);
                                            latency.store(
                                                if old == 0 {
                                                    observed
                                                } else {
                                                    (old * 3 + observed) / 4
                                                },
                                                Ordering::Release,
                                            );
                                        }
                                        if tx.send((tick, bytes)).is_err() {
                                            break;
                                        }
                                        tick = tick.saturating_add(800);
                                        frontier.fetch_max(tick, Ordering::Release);
                                        let _ = notify.try_send(());
                                    }
                                    drop(tx);
                                    let _ = notify.try_send(());
                                },
                            );
                            let Ok(reader) = reader else {
                                let _ = child.kill();
                                let _ = child.wait();
                                if hardware {
                                    continue;
                                }
                                return Err(LIMIT);
                            };
                            routes.push(Route {
                                input,
                                bytes_read: 0,
                                hardware,
                                child,
                                reader,
                                queue,
                            });
                        }
                        drop(signal);
                        // Both paths are nonblocking. In Auto break ties
                        // using successful transfer-inclusive observations.
                        if output.prefer_device || (gpu > 0 && cpu > gpu) {
                            routes.reverse();
                        }
                        **slot = Some(Cursor {
                            owner: Arc::downgrade(owner),
                            stat: stat.clone(),
                            digest: current.sha256,
                            size: [w, h],
                            threads,
                            end,
                            part: chunk.map(|_| part),
                            next: first_picture,
                            window,
                            ready_until,
                            device: acceleration,
                            used: Instant::now(),
                            routes,
                            wake,
                        });
                        // One idle watcher for all jumps. Both changes to WATCHING
                        // happen under CURSOR, including retirement after close.
                        static WATCHING: AtomicBool = AtomicBool::new(false);
                        if !WATCHING.swap(true, Ordering::Relaxed)
                            && thread::Builder::new()
                                .name("cc52-idle".into())
                                .spawn(move || {
                                    loop {
                                        thread::sleep(Duration::from_millis(100));
                                        let mut active =
                                            CURSOR.lock().unwrap_or_else(|e| e.into_inner());
                                        if active.as_ref().is_none_or(|live| {
                                            live.used.elapsed() >= Duration::from_millis(1330)
                                                || live.owner.upgrade().is_none_or(|slot| {
                                                    slot.owner.cancelled.load(Ordering::Acquire)
                                                })
                                        }) {
                                            if let Some(old) = active.take() {
                                                retire(old);
                                            }
                                            WATCHING.store(false, Ordering::Relaxed);
                                            break;
                                        }
                                    }
                                })
                                .is_err()
                        {
                            WATCHING.store(false, Ordering::Relaxed);
                            if let Some(old) = slot.take() {
                                retire(old);
                            }
                            return Err(LIMIT);
                        }
                    }
                    let live = slot.as_mut().ok_or(DECODER)?;
                    let mut last_probe = Instant::now();
                    let mut progress = last_probe;
                    let mut preparing = false;
                    let result = loop {
                        if cancelled() {
                            break Err(CANCEL);
                        }
                        if last_probe.elapsed() >= Duration::from_millis(100) {
                            if !present(stat) {
                                break Err(MISSING);
                            }
                            // A single-keyframe capture can spend seconds decoding
                            // dependencies before the first output. Measure actual
                            // reads, independently of hardware initialization.
                            for route in &mut live.routes {
                                if let Ok(offset) = route.input.stream_position()
                                    && offset != route.bytes_read
                                {
                                    route.bytes_read = offset;
                                    progress = Instant::now();
                                }
                            }
                            if !preparing {
                                preparing = true;
                                (output.publish)(begin, None, Some("Preparing seek…"));
                            }
                            if chunk.is_none() && output.quality.is_none_or(|h| h <= 720)
                                && chunks.is_some_and(|s| part < s.ready.load(Ordering::Acquire)
                                    && s.folder.get().is_some_and(|(_, old)| same(old, stat)))
                            {
                                break Err(INDEX_READY);
                            }
                            if owner.ready.try_lock().is_ok_and(|v| v.as_ref()
                                .is_some_and(|idx| output.quality.is_none_or(|height| height <= idx.height))) {
                                break Err(INDEX_READY);
                            }
                            last_probe = Instant::now();
                        }
                        // An actual complete picture is the readiness signal.
                        // Never wait for discovery, a fixed device trial or
                        // the slower route. Discard duplicate/late timestamps.
                        let mut sample = None;
                        let mut connected = false;
                        'routes: for route in &live.routes {
                            loop {
                                match route.queue.try_recv() {
                                    Ok((tick, _)) if tick < live.next => {
                                        if cancelled() {
                                            break 'routes;
                                        }
                                    }
                                    Ok((tick, bytes)) => {
                                        sample = Some((tick, bytes, route.hardware));
                                        break 'routes;
                                    }
                                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                                        connected = true;
                                        break;
                                    }
                                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                                        if route.hardware && !cancelled() {
                                            // Only an actual failed stream suggests the alternate
                                            // Linux API. A late surface remains eligible.
                                            let cuda = matches!(live.device, Some(("cuda", _)));
                                            owner.device_error.store(cuda, Ordering::Release);
                                        }
                                        break;
                                    }
                                }
                            }
                        }
                        if cancelled() {
                            break Err(CANCEL);
                        }
                        let Some((tick, pixels, hardware)) = sample else {
                            // A live demuxer is not stalled. Use the same no-progress
                            // watchdog as playback. Keep cancellation responsive.
                            if progress.elapsed() >= Duration::from_secs(8) {
                                break Err(STALL);
                            }
                            if !connected {
                                break Err(if begin > 0 { SEEK } else { UNSUPPORTED });
                            }
                            // Either producer wakes us. The timeout only polls
                            // cancellation when both decoders are silent.
                            let _ = live.wake.recv_timeout(Duration::from_millis(2));
                            continue;
                        };
                        progress = Instant::now();
                        live.next = tick.saturating_add(800);
                        if cancelled() {
                            break Err(CANCEL);
                        }
                        if tick < begin {
                            // Do not memcpy a whole look-ahead window before a
                            // jump. Keep just the nearby samples for reversals.
                            if limit > 0 && begin - tick <= 4 * 800 {
                                cache.put(&key(tick), &pixels);
                            }
                            continue;
                        }
                        if tick != begin {
                            break Err(SEEK);
                        }
                        if !present(stat) {
                            break Err(MISSING);
                        }
                        if limit > 0 {
                            cache.put(&key(tick), &pixels);
                        }
                        if cancelled() {
                            break Err(CANCEL);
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
                        if let Ok(mut last) = owner.last_frame.try_lock() {
                            *last = Some(match (hardware, live.device) {
                                (true, Some(("cuda", _))) => "CUDA · NV12 to RGBA",
                                (true, Some(("vaapi", _))) => "VAAPI · NV12 to RGBA",
                                (true, Some(("d3d11va", _))) => "D3D11VA · NV12 to RGBA",
                                (true, Some(("videotoolbox", _))) => "VideoToolbox · NV12 to RGBA",
                                _ if chunk.is_some() => "MP4 shard · FFmpeg CPU",
                                _ => "FFmpeg CPU · RGBA",
                            });
                        }
                        if hardware
                            && let Some((api, _)) = acceleration
                            && !owner.device_confirmed.swap(true, Ordering::AcqRel)
                        {
                            eprintln!(
                                "CC-140-sub-1 · {api} scrub frame downloaded as NV12 and converted to RGBA"
                            );
                        }
                        live.used = Instant::now();
                        break Ok(());
                    };
                    if (result.is_err() || live.next >= end)
                        && let Some(old) = slot.take()
                    {
                        retire(old);
                    }
                    if indexed && result == Err(SEEK) && !cancelled() {
                        indexed = false;
                        continue;
                    }
                    return result;
                }
            }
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
                // CC-52.04–05. Staged copies can outlive an original. Follow
                // the resolved cuts, checking only live lanes on the worker.
                let mut cuts = sources.take();
                cuts.sort_unstable_by_key(|cut| cut.0);
                let mut upcoming = cuts.into_iter().peekable();
                let mut live = Vec::new();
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
                    let probe = last_probe.elapsed() >= Duration::from_millis(100);
                    let entering = upcoming.peek().is_some_and(|cut| cut.0 <= at);
                    if entering || probe {
                        while let Some((_, until, original)) = upcoming.next_if(|cut| cut.0 <= at) {
                            live.push((until, original));
                        }
                        live.retain(|(until, _)| at < *until);
                        for (_, original) in &live {
                            if !original.0.symlink_metadata().is_ok_and(|now| same(&original.1, &now)) {
                                return Err(MISSING);
                            }
                        }
                    }
                    if probe {
                        if !present(stat) {
                            return Err(MISSING);
                        }
                        // During initial preroll the audio clock cannot advance
                        // until video is primed. Preserve the normal playback
                        // watchdog once the clock has actually started.
                        if timeline.is_none() {
                            for (input, previous) in &mut monitors {
                                if let Ok(offset) = input.stream_position() && offset != *previous {
                                    *previous = offset;
                                    progress = Instant::now();
                                }
                            }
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
                        // Drain overdue pictures without starving clock updates
                        // if the decoder refills the queue while we catch up.
                        let through = wanted.min(next_frame.saturating_add(ahead as u64));
                        while next_frame <= through {
                            let packet = if playing {
                                rx.try_recv()
                            } else {
                                use std::sync::mpsc::{RecvTimeoutError, TryRecvError};
                                rx.recv_timeout(Duration::from_millis(2))
                                    .map_err(|e| match e {
                                        RecvTimeoutError::Timeout => TryRecvError::Empty,
                                        RecvTimeoutError::Disconnected => {
                                            TryRecvError::Disconnected
                                        }
                                    })
                            };
                            match packet {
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
                    let picture_prime = samples.min(u64::from(rate).div_ceil(20));
                    let audio_prime = samples.min(u64::from(rate).div_ceil(10));
                    if timeline.is_none()
                        && (!video || next_frame > 0)
                        && (!sound
                            || (decoded.load(Ordering::Acquire) >= picture_prime
                                && queued.load(Ordering::Acquire) >= audio_prime))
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
                        || ((!video || sound) && at - previous >= 800)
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
                    if (!playing && delivered) || at == end {
                        return Ok(());
                    }
                    if !playing {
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
                            + (origin.elapsed().as_nanos() * 48 * u128::from(output.preview_rate) / 1_000_000_000)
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
                                (position - begin) as f64 / (48. * f64::from(output.preview_rate)),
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
        result
    };
    let mut result = run();
    // Re-resolve the same presentation time against a newly verified proxy.
    if result == Err(INDEX_READY) && !jumped() && !ctx.cancelled.load(Ordering::Acquire) {
        result = run();
    }
    // CC-52.05. A jump can be withdrawn while a cancelled reader is being
    // joined. At the original position the desktop has no queued successor.
    // Reuse the verified grant once, without retrying real cancellation,
    // a decoder error, or playback.
    if result == Err(CANCEL) && !playing && !ctx.cancelled.load(Ordering::Acquire) && !jumped() {
        result = run();
    }
    match result {
        Ok(()) => Ok(next),
        Err(_) if ctx.cancelled.load(Ordering::Acquire) => Err(STOP),
        // An empty successful completion tells the desktop to submit its
        // newest coalesced position without presenting an obsolete picture.
        Err(_) if jumped() => Ok(next),
        Err(why) => {
            (output.publish)(state.position.ticks, None, Some(why));
            Err(UNAVAILABLE)
        }
    }
}
