//! CC-04 CC-44 CC-45 CC-54 CC-131–CC-135 CC-142. The update loop only
//! changes state, signals cancellation or delegates work. It never reads a
//! driver, configuration file, media file, or cache lock on the UI thread.
use crate::{
    Editor, Message,
    session::{Asset, Change},
};
use creator_analysis::{Client, MIB, Outcome, Profile, Progress, Route, cache_limit};
use creator_resources::{Hardware, Mode, Settings};
use iced::{Task, widget::image};
use std::{
    path::PathBuf,
    sync::{Arc, atomic::Ordering},
    time::{Duration, Instant},
};
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub hw: Hardware,
    pub settings: Settings,
    pub route: Route,
    pub warning: String,
    pub setup_pending: bool,
}
impl Snapshot {
    /// CC-133. This can run in a blocking task or a non-window CLI only.
    pub fn read(request: Option<Settings>, probe_device: bool) -> Result<Self, String> {
        let mut warning = String::new();
        let (settings, setup_pending) = match request {
            Some(s) => {
                s.validate()?;
                (s, false)
            }
            None => Settings::load_with_setup().unwrap_or_else(|e| {
                warning = e;
                (Settings::default(), false)
            }),
        };
        let hw = Hardware::detect();
        // CC-61.10 / CC-133. Returning users probe their saved route during
        // startup, on the blocking worker. First-run calibration supplies its
        // own route; later preference saves do not start a duplicate probe.
        let route = if !probe_device || setup_pending {
            Route {
                selected: "CPU".into(),
                reason: "Ready to measure.".into(),
                ..Default::default()
            }
        } else {
            creator_analysis::probe(settings).unwrap_or_else(|reason| Route {
                selected: "CPU".into(),
                reason,
                ..Default::default()
            })
        };
        Ok(Self {
            setup_pending,
            hw,
            settings,
            route,
            warning,
        })
    }
}
#[derive(Debug, Clone)]
pub struct View {
    pub output: Outcome,
    pub cover: Option<image::Handle>,
}
impl View {
    /// CC-44. Finish allocating display pixels on the worker. Iced clones
    /// a handle to a single cover. Waveforms share the same immutable result.
    fn new(mut output: Outcome) -> Arc<Self> {
        let cover = output.report.video.as_mut().map(|v| {
            let rgb = std::mem::take(&mut v.cover);
            let mut rgba = Vec::with_capacity(320 * 180 * 4);
            for x in rgb.chunks_exact(3) {
                rgba.extend_from_slice(&[x[0], x[1], x[2], 255]);
            }
            image::Handle::from_rgba(320, 180, rgba)
        });
        Arc::new(Self { output, cover })
    }
}
#[derive(Clone, Debug)]
pub enum Msg {
    Open,
    Close,
    CPU(u8),
    Ram(u8),
    Prefer(Mode),
    Defaults,
    Apply,
    Refresh,
    Configured(Result<Snapshot, String>, bool),
    Level(u8),
    Measure,
    Checked(Arc<Progress>, Hardware),
    Measured(Arc<Progress>, Result<Arc<[Profile]>, String>),
    Completed(u64, Result<Arc<View>, String>),
    Stop(u64),
    StopProxy([u8;32], std::sync::Weak<creator_ui::cc_052::ScrubProxy>),
    Retry,
    Poll,
}
/// CC-44 / CC-54. Count each original once, regardless of the number of cuts.
pub struct Preparation {
    pub name: String,
    // Exclude decoder startup and initial probe samples from the rate.
    pub first_sample: Option<(Instant, u64)>,
    pub ordinal: usize,
    pub count: usize,
    pub finished_ms: u64,
    pub total_ms: u64,
    pub current_ms: u64,
    pub video: bool,
    pub audio: bool,
}

#[derive(Default)]
pub struct State {
    pub preparation: Option<Preparation>,
    // CC-54 / CC-61. A terminal startup result releases the loading gate,
    // including an error; optional calibration has its separate live token.
    pub ready: bool,
    pub open: bool,
    pub saving: bool,
    pub draft: Settings,
    // CC-132 / CC-133. One validated series per processing mode for this session.
    // Each series owns its baseline and at most one extra custom measurement.
    pub measuring: Option<(Settings, Arc<Progress>)>,
    curves: Vec<(Mode, Arc<[Profile]>)>,
    hardware_checked_at: Option<Instant>,
    pub config: Option<Snapshot>,
    pub note: String,
    pub result: Option<Arc<View>>,
    pub active: Option<Arc<Progress>>,
    pub failed: bool,
    pub live: creator_analysis::Live,
    // CC-51. Reuse reduced covers, never full playback frames.
    pub covers: Arc<std::collections::BTreeMap<[u8;32], image::Handle>>,
    // CC-144. Calibration and analysis are different workloads. Keep
    // observed telemetry separate from the currently selected slider point.
    pub last_analysis: Option<Route>,
    pub shots: std::collections::BTreeMap<[u8;32],Arc<[(u64,u8)]>>,
    pub sensitivity: Option<u8>,
    pub shot_time: Option<u64>,
    pub bars: Arc<std::collections::BTreeMap<[u8;32],creator_analysis::Live>>,
    pub analyzing: Option<[u8;32]>,
    pub chunks: Arc<creator_ui::cc_052::ChunkMap>,
    pub proxy: Option<([u8; 32], Arc<creator_ui::cc_052::ScrubProxy>)>,
    pub generation: u64,
    pub client: Client,
    queued: bool,
}
impl Drop for State {
    fn drop(&mut self) {
        for entry in self.chunks.values() {
            entry.cancelled.store(true, Ordering::Release);
        }
        if let Some((_, proxy)) = &self.proxy {
            proxy.owner.cancelled.store(true, Ordering::Release);
        }
        if let Some((_, p)) = &self.measuring {
            p.cancel();
        }
        if let Some(p) = &self.active {
            p.cancel();
        }
    }
}
impl State {
    pub fn profiles(&self) -> &[Profile] {
        self.curves
            .iter()
            .find(|(mode, _)| *mode == self.draft.mode)
            .map_or(&[], |(_, points)| points.as_ref())
    }

    // Mirror the worker's memory gates. A small change in available RAM only
    // changes the displayed budget unless it affects calibration or device use.
    fn calibration_key(hw: &Hardware) -> (usize, u64, bool, bool) {
        let cap = hw
            .budget(&Settings {
                ram_percent: 100,
                ..Settings::default()
            })
            .memory_bytes;
        (
            hw.threads,
            hw.total_bytes,
            cap >= 16 * MIB,
            cap >= 256 * MIB,
        )
    }

    /// CC-45. Only the newest requested selection may begin after cancellation.
    pub fn invalidate(&mut self) {
        if let Some((_, proxy)) = self.proxy.take() {
            proxy.owner.cancelled.store(true, Ordering::Release);
        }
        self.generation = self.generation.wrapping_add(1);
        self.result = None;
        self.analyzing = None;
        self.preparation = None;
        self.live = Default::default();
        self.failed = false;
        self.queued = false;
        if let Some(p) = &self.active {
            p.cancel();
        }
    }
    pub fn status(&self) -> Option<String> {
        let progress = self.active.as_ref()?;
        let frames = progress.video.load(Ordering::Relaxed);
        let seconds = progress.audio.load(Ordering::Relaxed) as f64 / 16000.;
        Some(if progress.cancelled() {
            "Stopping analysis…".into()
        } else if progress.waiting_for_space.load(Ordering::Relaxed) {
            "Analysis queued · Free space on the project drive to resume.".into()
        } else {
            format!("Analyzing   ·   {frames} frames   ·   {seconds:.1} s audio")
        })
    }
    pub fn configure(&mut self, request: Option<Settings>, save: bool) -> Task<Message> {
        let startup = request.is_none() && self.config.is_none();
        let changed = self
            .config
            .as_ref()
            .is_some_and(|cfg| Some(cfg.settings) != request);
        let close_on_success = save && self.open;
        if changed {
            for slot in self.chunks.values() {
                if !slot.complete.load(Ordering::Acquire) {
                    slot.cancelled.store(true, Ordering::Release);
                }
            }
        }
        if changed && self.active.is_some() {
            self.invalidate();
            self.queued = true;
        }
        self.saving = save;
        self.note.clear();
        let client = self.client.clone();
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    if save && let Some(s) = request {
                        s.save()?;
                    }
                    let snap = Snapshot::read(request, startup)?;
                    if changed {
                        client.reset();
                    }
                    client.resize(cache_limit(snap.hw.budget(&snap.settings)));
                    Ok(snap)
                })
                .await
                .map_err(|_| "Could not load performance settings.".to_owned())?
            },
            move |r| Message::Performance(Msg::Configured(r, close_on_success)),
        )
    }
}
impl Editor {
    // CC-51 / CC-84. Browser and viewer share the same original-file checks.
    pub(super) fn verified_picture(asset: &Asset, active: &creator_contracts::TaskContext,
        sha256: [u8; 32], bytes: u64, poster: Option<(u32, u32)>) -> Result<Vec<u8>, String> {
        use sha2::{Digest as _, Sha256};
        use std::io::{Read, Seek, SeekFrom};
        let check = || {
            if active.cancelled.load(Ordering::Acquire) {
                Err("Image preview cancelled.".to_owned())
            } else {
                Ok(())
            }
        };
        check()?;
        let unavailable = "Original image unavailable. Import it again.";
        let changed = "Original image changed. Import it again.";
        let mut options = std::fs::OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NONBLOCK);
        }
        let mut file = options.open(&asset.path).map_err(|_| unavailable)?;
        let before = file.metadata().map_err(|_| unavailable)?;
        if !before.is_file() || bytes == 0 || before.len() != bytes {
            return Err(changed.into());
        }
        let unchanged = |file: &std::fs::File| -> Result<(), String> {
            let same = |now: &std::fs::Metadata| {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    if (before.dev(), before.ino(), before.ctime(), before.ctime_nsec())
                        != (now.dev(), now.ino(), now.ctime(), now.ctime_nsec())
                    {
                        return false;
                    }
                }
                now.is_file() && now.len() == before.len()
                    && before.modified().is_ok()
                    && now.modified().ok() == before.modified().ok()
            };
            if same(&file.metadata().map_err(|_| unavailable)?)
                && same(&std::fs::metadata(&asset.path).map_err(|_| unavailable)?)
            {
                Ok(())
            } else {
                Err(changed.into())
            }
        };
        unchanged(&file)?;
        let mut hash = Sha256::new();
        let mut block = vec![0_u8; 256 * 1024];
        let mut remaining = bytes;
        while remaining != 0 {
            check()?;
            let length = remaining.min(block.len() as u64) as usize;
            file.read_exact(&mut block[..length]).map_err(|_| changed)?;
            hash.update(&block[..length]);
            remaining -= length as u64;
        }
        let digest: [u8; 32] = hash.finalize().into();
        if digest != sha256 {
            return Err(changed.into());
        }
        drop(block);
        unchanged(&file)?;
        check()?;
        file.seek(SeekFrom::Start(0)).map_err(|_| unavailable)?;
        // CC-51. Read posters from the already verified descriptor. Seek to
        // a representative early frame, then try the start for short clips.
        if let Some((w, h)) = poster {
            let expected = w as usize * h as usize * 4;
            let seek = (asset.duration_ms / 10).min(1000);
            for offset in [seek, 0] {
                check()?;
                file.rewind().map_err(|_| unavailable)?;
                let mut cmd = std::process::Command::new(creator_delivery::cc_214::tool("ffmpeg")?);
                cmd.stdin(file.try_clone().map_err(|_| unavailable)?)
                    .env("OMP_NUM_THREADS", "1")
                    .args(["-nostdin", "-v", "error", "-protocol_whitelist", "fd",
                        "-format_whitelist", creator_probe::DEMUXERS, "-threads", "1",
                        "-filter_threads", "1"]);
                if offset > 0 {
                    cmd.args(["-ss", &format!("{offset}ms")]);
                }
                cmd.args(["-i", "fd:", "-map", "0:V:0", "-an", "-sn", "-dn",
                    "-vf", &format!("scale={w}:{h}:flags=fast_bilinear"), "-frames:v", "1",
                    "-pix_fmt", "rgba", "-threads", "1", "-f", "rawvideo", "pipe:1"]);
                let result = creator_delivery::cc_214::capture(
                    active, cmd, expected, std::time::Duration::from_secs(12), None);
                check()?;
                unchanged(&file)?;
                if let Ok(rgba) = result && rgba.len() == expected {
                    return Ok(rgba);
                }
                if offset == 0 { break; }
            }
            return Err("Video poster unavailable.".into());
        }
        // CC-84. Use the same bounded decoder and SVG policy as import.
        let metadata = creator_probe::MediaInfo {
            duration_ms: 0, width: asset.width, height: asset.height,
            format: asset.format.clone(), streams: Vec::new(),
        };
        let rgba = creator_probe::decode_still(&mut file, &metadata, &active.cancelled)?;
        check()?;
        unchanged(&file)?;
        check()?;
        Ok(rgba)
    }

    /// CC-34 / CC-45 / CC-84. Reopened metadata cannot grant permission to read a file.
    pub fn schedule(&mut self) -> Task<Message> {
        // CC-43 / CC-52. Advancing an analysis job must not retire the viewer’s
        // newly started decoder or proxy. Project changes and settings still cancel it.
        // Deleting media must release its temporary files. An outstanding
        // reader retains the directory until its decoder has retired.
        let retired: Vec<_> = self.perf.chunks.iter().filter_map(|(digest, slot)| {
            (!self.session.items.iter().any(|a| a.inspected && a.unavailable.is_none()
                && a.identity.is_some_and(|id| id.0 == *digest)) || slot.cancelled.load(Ordering::Acquire))
                .then_some(*digest)
        }).collect();
        if !retired.is_empty() {
            let slots = Arc::make_mut(&mut self.perf.chunks);
            for id in retired {
                if let Some(entry) = slots.remove(&id) {
                    entry.cancelled.store(true, Ordering::Release);
                    if let Ok(runtime) = tokio::runtime::Handle::try_current() {
                        runtime.spawn_blocking(move || drop(entry));
                    }
                }
            }
        }
        let preview = self.perf.proxy.take();
        self.perf.invalidate();
        self.perf.proxy = preview;
        // CC-44 / CC-119. Keep one bounded analysis worker and one small
        // immutable summary per original. Cuts and moves only change bin offsets.
        let mut finished = 0;
        let mut finished_ms = 0u64;
        let mut total_ms = 0u64;
        let mut count = 0;
        let asset = if self.viewer.sequence {
            let required: std::collections::BTreeSet<_> = self
                .session
                .splices
                .iter()
                .flat_map(|s| s.iter().filter(|p| p.lanes != 4).map(|p| p.source))
                .collect();
            let mut seen = std::collections::BTreeSet::new();
            let mut next = None;
            for a in self.session.items.iter() {
                let Some(id) = a.identity else { continue };
                if !a.inspected || a.unavailable.is_some()
                    || self.session.approved.get(&a.path) != Some(&id)
                    || !required.contains(&a.source_id.unwrap_or(id.0))
                    || !seen.insert(id.0)
                {
                    continue;
                }
                count += 1;
                total_ms = total_ms.saturating_add(a.duration_ms);
                if self.perf.bars.contains_key(&id.0) {
                    finished += 1;
                    finished_ms = finished_ms.saturating_add(a.duration_ms);
                } else if next.is_none() {
                    next = Some(a);
                }
            }
            next
        } else {
            self.session
                .selected
                .and_then(|i| self.session.items.get(i))
                .filter(|a| a.inspected)
        };
        let Some(asset) = asset else {
            return Task::none();
        };
        if creator_probe::is_still(&asset.format) {
            // CC-84.01–02 / CC-54. A still has no video clock, audio route or
            // analysis job. Decode only the explicitly approved original on
            // the same serialized preview owner used by moving pictures.
            let asset = asset.clone();
            if let Some(previous) = self.viewer.owner.take() {
                previous.cancelled.store(true, Ordering::Release);
            }
            let retired = self.viewer.picture.take();
            self.viewer.playing = false;
            self.viewer.duration = None;
            self.viewer.position = 0;
            self.viewer.start = 0;
            self.viewer.end = 0;
            self.viewer.picture_tick = 0;
            let Some((sha256, bytes)) = asset.identity.filter(|identity| {
                self.session.project.is_none()
                    || self.session.approved.get(&asset.path) == Some(identity)
            }) else {
                self.viewer.status = Some("Missing source · Import to reconnect");
                return Task::none();
            };
            self.viewer.generation = self.viewer.generation.wrapping_add(1);
            let project = self.session.project;
            let owner = Arc::new(creator_contracts::TaskContext {
                project: project.map(|p| p.0),
                revision: project.map(|p| p.1),
                job: Some(u128::from(self.viewer.generation)),
                ..Default::default()
            });
            self.viewer.owner = Some(owner.clone());
            self.viewer.status = Some("Loading image…");
            self.info.clear();
            let gate = self.preview_gate.clone();
            let path = asset.path.clone();
            let workspace = self.session.workspace.clone();
            return Task::perform(
                async move {
                    let result = async {
                        if owner.cancelled.load(Ordering::Acquire) {
                            return Err("Image preview cancelled.".to_owned());
                        }
                        let lock = gate.lock_owned().await;
                        if owner.cancelled.load(Ordering::Acquire) {
                            return Err("Image preview cancelled.".to_owned());
                        }
                        let active = owner.clone();
                        tokio::task::spawn_blocking(move || -> Result<image::Handle, String> {
                            // CC-36 / CC-50. Keep packet originals available
                            // until this reader finishes after a project switch.
                            let _workspace = workspace;
                            let _lock = lock;
                            drop(retired);
                            let rgba = Self::verified_picture(&asset, &active, sha256, bytes, None)?;
                            Ok(image::Handle::from_rgba(asset.width, asset.height, rgba))
                        }).await.map_err(|_| "Image preview worker could not complete.".to_owned())?
                    }.await;
                    (owner, path, sha256, result)
                },
                |(owner, path, sha256, result)| Message::StillImageReady(owner, path, sha256, result),
            );
        }
        let Some(snap) = &self.perf.config else {
            self.perf.queued = true;
            return Task::none();
        };
        if self.perf.active.is_some() || self.perf.saving {
            self.perf.queued = true;
            return Task::none();
        }
        let (s, id, client) = (
            snap.settings,
            self.perf.generation,
            self.perf.client.clone(),
        );
        let asset = asset.clone();
        // CC-34.01, .04. Capture the exact owner and live picker grant.
        // A saved media path, even in a verified project, is not a grant.
        let project = self.session.project;
        let store = self.session.file.clone();
        let workspace = self.session.workspace.clone();
        let approved = self.session.approved.get(&asset.path).copied();
        let budget = snap.hw.budget(&s);
        // CC-43 / CC-52. Start on import, independently of the first seek.
        // A single bounded transcode owns the disk writer across sources.
        let mut build = Task::none();
        if let Some((digest, bytes)) = asset.identity.filter(|id|
            asset.inspected && asset.unavailable.is_none() && (project.is_none() || approved == Some(*id)))
            && !self.export.busy && self.recorder.commands.is_none()
            && budget.threads >= 4
            && budget.memory_bytes.saturating_sub(budget.cache_bytes) as u64
                >= (512 << 20) + u64::from(asset.width) * u64::from(asset.height) * 64
            && asset.streams.iter().find(|s| s.kind == "video").is_some_and(|v|
                !v.alpha && v.rotation == 0 && matches!(v.codec.as_str(), "vp8" | "vp9" | "av1" | "hevc" | "h264" | "mpeg4" | "mpeg2video" | "prores" | "mjpeg"))
            && !self.perf.chunks.contains_key(&digest)
        {
            let slot = Arc::new(creator_ui::cc_052::PreviewChunks::default());
            Arc::make_mut(&mut self.perf.chunks).insert(digest, slot.clone());
            let path = asset.path.clone();
            let duration = asset.duration_ms;
            let team = budget.threads.saturating_sub(3).clamp(1, 4);
            let enc = if budget.threads >= 8 { "2" } else { "1" };
            build = Task::perform(async move {
                use std::sync::OnceLock;
                static WRITER: OnceLock<tokio::sync::Semaphore> = OnceLock::new();
                let Ok(permit) = WRITER.get_or_init(|| tokio::sync::Semaphore::new(1)).acquire().await else { return };
                let writer = slot.clone();
                let result = tokio::task::spawn_blocking(move || -> Option<()> {
                    use sha2::{Digest as _, Sha256};
                    use std::{fs::File, io::{Read, Seek}, process::{Command, Stdio}};
                    let _permit = permit;
                    let cancelled = || writer.cancelled.load(Ordering::Acquire);
                    if cancelled() { return None; }
                    let mut options = File::options();
                    options.read(true);
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::OpenOptionsExt;
                        options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
                    }
                    let mut file = options.open(&path).ok()?;
                    let stat = file.metadata().ok()?;
                    let modified = stat.modified().ok()?;
                    if !stat.is_file() || stat.len() != bytes { return None; }
                    let mut hash = Sha256::new();
                    let mut buffer = vec![0; 256 * 1024];
                    let mut remaining = bytes;
                    while remaining > 0 {
                        if cancelled() { return None; }
                        let n = remaining.min(buffer.len() as u64) as usize;
                        file.read_exact(&mut buffer[..n]).ok()?;
                        hash.update(&buffer[..n]);
                        remaining -= n as u64;
                    }
                    if <[u8; 32]>::from(hash.finalize()) != digest { return None; }
                    file.rewind().ok()?;
                    let folder = tempfile::tempdir().ok()?;
                    let free = fs4::available_space(folder.path()).ok()?;
                    if free < (512 << 20) + duration.saturating_mul(1024) { return None; }
                    writer.folder.set((folder, stat)).ok()?;
                    let dir = writer.folder.get()?.0.path();
                    let mut cmd = Command::new(creator_delivery::cc_214::tool("ffmpeg").ok()?);
                    cmd.current_dir(dir).stdin(file).stdout(Stdio::null()).stderr(Stdio::null())
                        .env_remove("FFREPORT").env("OMP_NUM_THREADS", "1")
                        .args(["-nostdin", "-v", "error", "-xerror", "-protocol_whitelist", "fd",
                            "-format_whitelist", creator_probe::DEMUXERS, "-threads", &team.to_string(),
                            "-filter_threads", "1", "-i", "fd:", "-map", "0:V:0", "-an", "-sn", "-dn",
                            "-vf", "fps=30:start_time=0:round=up,scale=1280:720:force_original_aspect_ratio=decrease:force_divisible_by=2:flags=fast_bilinear,setsar=1,format=yuv420p",
                            "-c:v", "libx264", "-preset", "ultrafast", "-crf", "20", "-threads", enc,
                            "-bf", "0", "-g", "15", "-sc_threshold", "0", "-f", "segment",
                            "-segment_time", "5", "-segment_format", "mp4", "-reset_timestamps", "1",
                            "part-%09d.mp4"]);
                    #[cfg(windows)]
                    {
                        use std::os::windows::process::CommandExt;
                        cmd.creation_flags(0x0800_4000);
                    }
                    let mut child = cmd.spawn().ok()?;
                    let mut next = 0u64;
                    loop {
                        let status = child.try_wait();
                        if status.is_err() || cancelled()
                            || fs4::available_space(dir).unwrap_or(0) < 512 << 20
                            || !path.symlink_metadata().is_ok_and(|m| m.is_file() && m.len() == bytes && m.modified().ok() == Some(modified))
                        {
                            let _ = child.kill();
                            let _ = child.wait();
                            return None;
                        }
                        let done = status.ok()?.map(|s| s.success());
                        if done == Some(false) { return None; }
                        // FFmpeg closes the MP4 trailer before opening the next file.
                        while dir.join(format!("part-{:09}.mp4", next + u64::from(done.is_none()))).is_file() {
                            next += 1;
                            writer.ready.store(next, Ordering::Release);
                        }
                        if done.is_some() { return (next > 0).then_some(()); }
                        std::thread::sleep(Duration::from_millis(80));
                    }
                }).await;
                if matches!(result, Ok(Some(()))) {
                    slot.complete.store(true, Ordering::Release);
                } else {
                    slot.cancelled.store(true, Ordering::Release);
                }
            }, |_| Message::Performance(Msg::Poll));
        }
        let p = Arc::new(Progress::default());
        self.perf.active = Some(p.clone());
        self.perf.analyzing = asset.identity.map(|id|id.0);
        self.perf.preparation = Some(Preparation {
            name: asset.name(),
            first_sample: None,
            ordinal: finished + 1,
            count: count.max(1),
            finished_ms,
            total_ms: total_ms.max(asset.duration_ms),
            current_ms: asset.duration_ms,
            video: asset.width > 0,
            audio: asset.streams.iter().any(|s| s.kind == "audio"),
        });
        self.info.clear();
        let run = move || {
            // CC-34 / CC-36. Cancellation still persists its terminal state;
            // retain the packet's live database and sources through that write.
            let _workspace = workspace;
            use creator_analysis::{Report, WIRE};
            use creator_contracts::{
                Failure, TaskContext,
                domain::{
                    DurableJob, FileRecord, JobAction, JobSpec, JobState, Lease, ResourceBudget,
                    Stage, WorkClass, WorkerKind, WorkerRequest,
                },
            };
            use creator_storage::cc_034::recover_expired_jobs;
            use sha2::{Digest as _, Sha256};
            use std::{
                fs,
                io::{Read, Write},
                path::Path,
                sync::mpsc,
                thread,
                time::{Duration, SystemTime},
            };

            let analyze =
                |source: &Path, authorize: Option<&dyn Fn(bool) -> Result<Lease, String>>| {
                    client.analyze(
                        source,
                        asset.duration_ms,
                        asset.width,
                        asset.height,
                        s,
                        &p,
                        authorize,
                    )
                };
            let Some((project, revision)) = project else {
                return analyze(&asset.path, None).map(View::new);
            };
            let store = store.ok_or("Reopen this project before analysis.")?;
            let staging = store
                .parent()
                .filter(|dir| !dir.as_os_str().is_empty())
                .unwrap_or(Path::new("."))
                .canonicalize()
                .map_err(|_| "Cannot reach the project directory.")?;
            let (sha256, bytes) = asset
                .identity
                .filter(|value| Some(*value) == approved)
                .ok_or("Import the original again to authorize analysis.")?;
            let config =
                serde_json::to_vec(&(WIRE, asset.duration_ms, asset.width, asset.height, s))
                    .map_err(|_| "Cannot identify these analysis settings.")?;
            let spec = JobSpec {
                scope: "analysis:whole-source".into(),
                input: FileRecord {
                    // The picker permits symlinks. Resolve once so the queue
                    // verifies the same target passed to the media worker.
                    path: asset
                        .path
                        .canonicalize()
                        .map_err(|_| "Cannot reach the approved source. Import it again.")?,
                    sha256,
                    bytes,
                },
                config_digest: Sha256::digest(config).into(),
                // Use the existing media worker's no-progress timeout.
                lease_duration: Duration::from_secs(75),
                // The live waveform and motion bins are provisional.
                // Only a complete report with its cover is reusable.
                indivisible: true,
                cancelled: &|| p.cancelled(),
            };
            let digest = Sha256::new()
                .chain_update(project.to_be_bytes())
                .chain_update(revision.to_be_bytes())
                .chain_update(spec.input.sha256)
                .chain_update(spec.config_digest)
                .chain_update(spec.scope.as_bytes())
                .finalize();
            let mut key = [0u8; 16];
            key.copy_from_slice(&digest[..16]);
            let job = u128::from_be_bytes(key);
            let ctx = TaskContext {
                project: Some(project),
                revision: Some(revision),
                job: Some(job),
                ..TaskContext::default()
            };
            const CANCELLED: &str = "Analysis cancelled.";
            const STALE: &str = "This result belongs to an older project revision.";
            const CHANGED: &str = "The staged analysis file changed. Retry analysis.";
            let queue = |action: JobAction<'_>| -> Result<DurableJob, String> {
                // CC-04.07. Inspection itself does not wait for the writer.
                // A concurrent save may briefly own the lock. Retry that
                // read only, bounded by one heartbeat period on this worker.
                let started = std::time::Instant::now();
                let mut jobs = loop {
                    match recover_expired_jobs(&ctx, &store, SystemTime::now(), action) {
                        Err(Failure::Unavailable(_))
                            if matches!(action, JobAction::Inspect)
                                && started.elapsed() < spec.lease_duration / 3 =>
                        {
                            if p.cancelled() {
                                return Err(CANCELLED.into());
                            }
                            thread::sleep(
                                (started.elapsed() + Duration::from_millis(1))
                                    .min(Duration::from_millis(20)),
                            );
                        }
                        result => break result,
                    }
                }
                .map_err(|error| match error {
                    Failure::Cancelled(_) => CANCELLED,
                    Failure::Invalid(_) => {
                        "Project or source changed. Reopen and import the original again."
                    }
                    _ => "Analysis unavailable. Check storage or retry after the lease expires.",
                })?;
                let row = jobs.pop().ok_or("Analysis job is missing.")?;
                if !jobs.is_empty()
                    || row.handle.project_id != project.to_string()
                    || row.handle.revision.0 != revision
                    || row.handle.job_id != job.to_string()
                    || row.input_digest != spec.input.sha256
                    || row.config_digest != spec.config_digest
                    || row.scope != spec.scope
                    || !row.indivisible
                {
                    return Err("The analysis request no longer matches the project.".into());
                }
                Ok(row)
            };
            if p.cancelled() {
                return Err(CANCELLED.into());
            }
            // CC-06.08. A queued owner has no lease to expire. Do not
            // decode a source until its bounded report can be staged.
            // A verified cache hit needs no additional report space.
            use creator_platform::cc_006::{evaluate_local_access, LocalRequirement};
            use creator_contracts::domain::AccessDecision;
            const RGB_BYTES: u64 = 320 * 180 * 3;
            const REPORT_LIMIT: u64 = MIB + RGB_BYTES;
            let wait_for_space = |required, queued| -> Result<(), String> {
                loop {
                    if p.cancelled() {
                        if queued {
                            let _ = queue(JobAction::CancelQueued(&spec));
                        }
                        return Err(CANCELLED.into());
                    }
                    let available = fs4::available_space(&staging);
                    match evaluate_local_access(&ctx, "Analysis", LocalRequirement::Storage {
                        available, required,
                    }).map_err(|_| CANCELLED)? {
                        AccessDecision::Available => {
                            p.waiting_for_space.store(false, Ordering::Relaxed);
                            return Ok(());
                        }
                        AccessDecision::Deferred(_) => {
                            p.waiting_for_space.store(true, Ordering::Relaxed);
                            // No database lock or active decoder while parked.
                            for _ in 0..10 {
                                if p.cancelled() { break; }
                                thread::sleep(Duration::from_millis(100));
                            }
                        }
                        AccessDecision::NeedsPermission(reason) | AccessDecision::NeedsDevice(reason)
                        | AccessDecision::Unavailable(reason) => return Err(reason),
                    }
                }
            };
            let submitted = loop {
                match queue(JobAction::Submit(&spec)) {
                    Ok(row) => break row,
                    Err(_) if !p.cancelled() && fs4::available_space(&staging)
                        .is_ok_and(|bytes| bytes < REPORT_LIMIT) => {
                        // Even the queue transaction may need more disk.
                        // Keep the original idempotent request in this worker.
                        wait_for_space(REPORT_LIMIT, false)?;
                    }
                    Err(reason) => return Err(reason),
                }
            };
            if matches!(submitted.state, JobState::Queued | JobState::Failed | JobState::Cancelled) {
                wait_for_space(REPORT_LIMIT, submitted.state == JobState::Queued)?;
            }
            if p.cancelled() {
                if submitted.state == JobState::Queued {
                    queue(JobAction::CancelQueued(&spec))?;
                }
                return Err(CANCELLED.into());
            }
            let retry = JobAction::Retry {
                spec: &spec,
                owner: "Analysis",
                staging: &staging,
            };
            let claimed = match submitted.state {
                JobState::Stale => return Err(STALE.into()),
                JobState::Failed | JobState::Cancelled => queue(retry),
                _ => queue(JobAction::Claim {
                    spec: &spec,
                    owner: "Analysis",
                    staging: &staging,
                }),
            };
            if claimed.is_err() && p.cancelled() && submitted.state == JobState::Queued {
                let _ = queue(JobAction::CancelQueued(&spec));
                return Err(CANCELLED.into());
            }
            let mut claim = claimed?;
            // CC-34.04–05. Only use private, ordinary staging files
            // returned by the claim. Never create or truncate a path
            // supplied by a recovered project.
            let open_stage = |path: &Path, write: bool, length: u64| -> Result<fs::File, String> {
                if path.parent() != Some(staging.as_path())
                    || !path
                        .file_name()
                        .and_then(|v| v.to_str())
                        .is_some_and(|s| s.starts_with(".cc-34-"))
                {
                    return Err(CHANGED.into());
                }
                let mut options = fs::OpenOptions::new();
                options.read(!write).write(write);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
                }
                #[cfg(windows)]
                {
                    use std::os::windows::fs::OpenOptionsExt;
                    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
                    options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
                }
                let file = options.open(path).map_err(|_| CHANGED)?;
                let info = file.metadata().map_err(|_| CHANGED)?;
                if !info.is_file() || info.len() != length {
                    return Err(CHANGED.into());
                }
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    if info.nlink() != 1 {
                        return Err(CHANGED.into());
                    }
                }
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if info.file_attributes() & 0x400 != 0 {
                        return Err(CHANGED.into());
                    }
                }
                Ok(file)
            };
            if claim.state == JobState::Completed {
                let output = claim.result.as_ref().ok_or(CHANGED)?;
                let report = if output.bytes <= REPORT_LIMIT {
                    let mut data = Vec::with_capacity(output.bytes as usize);
                    open_stage(&output.path, false, output.bytes)?
                        .take(output.bytes + 1)
                        .read_to_end(&mut data)
                        .map_err(|_| CHANGED)?;
                    if data.len() as u64 != output.bytes
                        || Sha256::digest(&data)[..] != output.sha256
                    {
                        return Err(CHANGED.into());
                    }
                    Report::unpack(&data)
                } else {
                    None
                };
                if p.cancelled() {
                    return Err(CANCELLED.into());
                }
                if let Some(mut report) = report {
                    // Existing worker warnings keep priority in the status bar.
                    report
                        .notes
                        .push("Analysis restored from the project.".into());
                    return Ok(View::new(Outcome {
                        report,
                        hit: true,
                        // Only this verified project entry was loaded.
                        cache_bytes: output.bytes as usize,
                        cache_entries: 1,
                        budget,
                    }));
                }
                // A matching digest cannot make an invalid report usable.
                claim = queue(retry)?;
            }
            if claim.state != JobState::Running {
                return Err(STALE.into());
            }
            let mut lease = claim.lease.ok_or("Cannot obtain the analysis lease.")?;
            let mut settled = false;
            let result = (|| -> Result<Outcome, String> {
                if p.cancelled() {
                    return Err(CANCELLED.into());
                }
                let mut path = claim.staging.ok_or(CHANGED)?;
                let mut attempt = claim.attempt;
                // CC-34.02–03. The existing worker streams RGB frames
                // and mono f32 samples. CPU fallback can reset counters.
                // Persist the high-water mark without blocking Iced.
                let decoded = |frames: u64, samples: u64| {
                    frames
                        .saturating_mul(RGB_BYTES)
                        .saturating_add(samples.saturating_mul(4))
                };
                let mut progress_bytes = claim.progress_bytes;
                let outcome = thread::scope(|scope| -> Result<Outcome, String> {
                    let (tx, rx) = mpsc::sync_channel(1);
                    // CC-04.02–03, .07. The blocking owner alone controls
                    // the durable lease. An admitted worker must get its
                    // attempt from this bounded channel before each launch.
                    let (grant, permission) = mpsc::sync_channel(1);
                    let source = spec.input.path.as_path();
                    let worker = thread::Builder::new()
                        .spawn_scoped(scope, move || {
                            let authorize = |restart| {
                                tx.send(Err(restart)).map_err(|_| STALE.to_owned())?;
                                permission.recv().map_err(|_| STALE.to_owned())
                            };
                            let _ = tx.send(Ok(analyze(source, Some(&authorize))));
                        })
                        .map_err(|_| "Could not start analysis.")?;
                    loop {
                        match rx.recv_timeout(spec.lease_duration / 3) {
                            Ok(Ok(result)) => return result,
                            Ok(Err(restart)) => {
                                if p.cancelled() {
                                    return Err(CANCELLED.into());
                                }
                                if restart {
                                    // CC-34.04–05 / CC-135.01–02. Retire
                                    // the crashed attempt. Retry checks the
                                    // current head, grant and full digest and
                                    // creates new, empty private staging.
                                    queue(JobAction::Fail(&lease))?;
                                    settled = true;
                                    let fresh = queue(retry)?;
                                    let generation = lease.generation;
                                    lease = fresh.lease.ok_or(STALE)?;
                                    settled = false;
                                    if fresh.state != JobState::Running
                                        || fresh.attempt <= attempt
                                        || lease.generation <= generation
                                        || fresh.staging.as_ref() == Some(&path)
                                    {
                                        return Err(STALE.into());
                                    }
                                    path = fresh.staging.ok_or(CHANGED)?;
                                    progress_bytes = fresh.progress_bytes;
                                    attempt = fresh.attempt;
                                }
                                // CC-04.05–07. Require leased-packet support
                                // before handing an authorized source to any
                                // persisted worker, including its first launch.
                                {
                                    let command = WorkerRequest {
                                        class: WorkClass::Visible,
                                        demand: ResourceBudget {
                                            threads: budget.threads,
                                            ram_bytes: budget.memory_bytes,
                                            ..Default::default()
                                        },
                                        generation: lease.generation,
                                        version: creator_ipc::PROTOCOL_VERSION,
                                        worker: WorkerKind::Analysis,
                                        job: lease.job.clone(),
                                        deadline: lease
                                            .expires
                                            .min(SystemTime::now() + Duration::from_secs(8)),
                                        stage: Stage::SceneAnalysis,
                                    };
                                    let health = creator_platform::cc_004::supervise_worker(
                                        &ctx, &command, &lease,
                                    );
                                    let report = health.map_err(|error| match error {
                                        Failure::Invalid(_) => "Incompatible analysis worker.",
                                        _ => "Analysis worker health check failed.",
                                    })?;
                                    if !report.ready {
                                        return Err("Analysis worker is unavailable.".into());
                                    }
                                }
                                // Revalidate authenticated ownership under
                                // the writer lock. Inspection independently
                                // confirms the current head and grants no rights.
                                let renewed = queue(JobAction::Heartbeat {
                                    spec: &spec,
                                    lease: &lease,
                                    progress_bytes,
                                })?;
                                if renewed.state != JobState::Running
                                    || renewed.attempt != attempt
                                    || renewed.staging.as_ref() != Some(&path)
                                {
                                    return Err(STALE.into());
                                }
                                lease = renewed
                                    .lease
                                    .filter(|next| {
                                        next.generation == lease.generation
                                            && next.job == lease.job
                                            && next.owner == lease.owner
                                    })
                                    .ok_or(STALE)?;
                                let current = queue(JobAction::Inspect)?;
                                if current.state != JobState::Running
                                    || current.attempt != attempt
                                    || current.handle != lease.job
                                    || lease.owner != "Analysis"
                                    || lease.expires <= SystemTime::now()
                                {
                                    return Err(STALE.into());
                                }
                                if p.cancelled() {
                                    return Err(CANCELLED.into());
                                }
                                grant
                                    .send(Lease {
                                        job: lease.job.clone(),
                                        owner: lease.owner.clone(),
                                        generation: lease.generation,
                                        expires: lease.expires,
                                    })
                                    .map_err(|_| STALE.to_owned())?;
                                continue;
                            }
                            Err(mpsc::RecvTimeoutError::Disconnected) => {
                                let _ = worker.join();
                                return Err("The analysis worker was interrupted.".into());
                            }
                            Err(mpsc::RecvTimeoutError::Timeout) => {}
                        }
                        if p.cancelled() {
                            return Err(CANCELLED.into());
                        }
                        progress_bytes = progress_bytes.max(decoded(
                            p.video.load(Ordering::Relaxed),
                            p.audio.load(Ordering::Relaxed),
                        ));
                        let renewed = queue(JobAction::Heartbeat {
                            spec: &spec,
                            lease: &lease,
                            progress_bytes,
                        })
                        .and_then(|row| {
                            row.lease
                                .filter(|new| {
                                    row.state == JobState::Running
                                        && new.generation == lease.generation
                                        && new.owner == lease.owner
                                })
                                .ok_or_else(|| STALE.to_string())
                        });
                        match renewed {
                            Ok(next) => lease = next,
                            Err(reason) => {
                                p.cancel();
                                return Err(reason);
                            }
                        }
                    }
                })?;
                if p.cancelled() {
                    return Err(CANCELLED.into());
                }
                let report = &outcome.report;
                progress_bytes = progress_bytes.max(decoded(
                    report.video.as_ref().map_or(0, |v| v.frames),
                    report.audio.as_ref().map_or(0, |a| a.samples),
                ));
                let data = report
                    .packed()
                    .filter(|d| d.len() as u64 <= REPORT_LIMIT)
                    .ok_or("Could not prepare the analysis result.")?;
                // CC-06.08. A different process can consume disk space
                // after admission. Retain only the bounded packed report.
                // Never publish through an expired or superseded lease.
                loop {
                    if p.cancelled() { return Err(CANCELLED.into()); }
                    let mut file = open_stage(&path, true, 0)?;
                    match file.write_all(&data).and_then(|()| file.sync_all()) {
                        Ok(()) => break,
                        Err(error) if matches!(error.kind(),
                            std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded) => {
                            file.set_len(0).map_err(|_| CHANGED)?;
                            drop(file);
                            // Filesystem metadata can need space beyond
                            // the payload. Back off even if free space is
                            // reported before the next physical write.
                            p.waiting_for_space.store(true, Ordering::Relaxed);
                            for _ in 0..10 {
                                if p.cancelled() { return Err(CANCELLED.into()); }
                                thread::sleep(Duration::from_millis(100));
                            }
                            wait_for_space(data.len() as u64, false)?;
                            if lease.expires <= SystemTime::now() {
                                let fresh = queue(JobAction::Claim {
                                    spec: &spec, owner: "Analysis", staging: &staging,
                                })?;
                                if fresh.state != JobState::Running { return Err(STALE.into()); }
                                lease = fresh.lease.ok_or(STALE)?;
                                path = fresh.staging.ok_or(CHANGED)?;
                            }
                        }
                        Err(_) => return Err("Cannot save the analysis. Check project folder permissions and retry.".into()),
                    }
                }
                let output = FileRecord {
                    path,
                    bytes: data.len() as u64,
                    sha256: Sha256::digest(&data).into(),
                };
                if p.cancelled() {
                    return Err(CANCELLED.into());
                }
                // CC-34.06. Publish to the UI only after the current
                // project head and lease accepted this exact output.
                let committed = queue(JobAction::Complete {
                    spec: &spec,
                    lease: &lease,
                    output: &output,
                    progress_bytes,
                })?;
                settled = true;
                if p.cancelled() {
                    return Err(CANCELLED.into());
                }
                if committed.state != JobState::Completed
                    || committed.result.as_ref() != Some(&output)
                {
                    return Err(STALE.into());
                }
                Ok(outcome)
            })();
            if result.is_err() && !settled {
                // The cancellation flag must not abort its own durable
                // state transition. The queue fences superseded leases.
                queue(if p.cancelled() {
                    JobAction::Cancel(&lease)
                } else {
                    JobAction::Fail(&lease)
                })?;
            }
            result.map(View::new)
        };
        Task::batch([build, Task::perform(
            async move {
                tokio::task::spawn_blocking(run)
                    .await
                    .map_err(|_| "The analysis job was interrupted.".to_owned())?
            },
            move |r| Message::Performance(Msg::Completed(id, r)),
        )])
    }
    pub fn performance(&mut self, m: Msg) -> Task<Message> {
        let f = &mut self.perf;
        match m {
            Msg::Configured(r, close_on_success) => {
                f.ready = true;
                f.saving = false;
                match r {
                    Err(e) => {
                        if f.open {
                            f.note = e;
                        } else {
                            self.info = e;
                        }
                        if f.queued && f.config.is_some() {
                            return self.schedule();
                        }
                    }
                    Ok(config) => {
                        let changed = f
                            .config
                            .as_ref()
                            .is_some_and(|old| old.settings != config.settings);
                        if f.config.as_ref().is_some_and(|old| {
                            State::calibration_key(&old.hw) != State::calibration_key(&config.hw)
                        }) {
                            f.curves.clear();
                        }
                        f.note = config.warning.clone();
                        f.draft = config.settings;
                        f.open = config.setup_pending || (f.open && !close_on_success);
                        f.config = Some(config);
                        f.hardware_checked_at = Some(Instant::now());
                        // CC-54 / CC-132. Also warm the saved profile in
                        // the remaining splash time on subsequent launches.
                        let measure = f.open || (self.startup_loading && self.elapsed < crate::launch::END);
                        let schedule = changed || f.queued;
                        let task = if schedule {
                            self.schedule()
                        } else {
                            Task::none()
                        };
                        return if measure {
                            Task::batch([task, self.performance(Msg::Measure)])
                        } else {
                            task
                        };
                    }
                }
            }
            // CC-132 / CC-133. Retire stale results as soon as resource limits
            // change, even when the replacement measurement subsequently fails.
            Msg::Checked(token, hw) => {
                let Some((draft, active)) = &f.measuring else {
                    return Task::none();
                };
                if (!f.open && !self.startup_loading) || !Arc::ptr_eq(active, &token) {
                    return Task::none();
                }
                let draft = *draft;
                if let Some(cfg) = &mut f.config {
                    // Device availability can change without a CPU/RAM change.
                    // Let a stale Auto or preferred route earn a fresh measurement.
                    if draft.mode != Mode::Cpu && f.hardware_checked_at.is_some_and(|t| t.elapsed() >= Duration::from_secs(60)) {
                        f.curves.retain(|(mode, _)| *mode == Mode::Cpu);
                    }
                    if State::calibration_key(&cfg.hw) != State::calibration_key(&hw) {
                        f.curves.clear();
                    }
                    cfg.hw = hw;
                    f.hardware_checked_at = Some(Instant::now());
                }
                if f.profiles().iter().any(|p| p.settings == draft) {
                    f.measuring = None;
                    return Task::none();
                }
                let worker = token.clone();
                return Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            creator_analysis::calibrate(draft, &worker).map(Arc::from)
                        })
                        .await
                        .map_err(|_| "Performance measurement was interrupted.".to_owned())?
                    },
                    move |result| Message::Performance(Msg::Measured(token.clone(), result)),
                );
            }
            // Ignore results after dismissal, mode changes or a superseding request.
            Msg::Measured(token, result) => {
                if (!f.open && !self.startup_loading)
                    || !f
                        .measuring
                        .as_ref()
                        .is_some_and(|(_, p)| Arc::ptr_eq(p, &token))
                {
                    return Task::none();
                }
                f.measuring = None;
                match result {
                    Ok(profiles) => {
                        if let Some(cfg) = &mut f.config
                            && let Some(p) = profiles.iter().find(|p| p.settings == cfg.settings)
                        {
                            cfg.route = p.route.clone();
                        }
                        f.curves.retain(|(mode, _)| *mode != f.draft.mode);
                        f.curves.push((f.draft.mode, profiles));
                    }
                    Err(message) => f.note = message,
                }
            }
            Msg::Completed(id, r) => {
                f.active = None;
                let preparation = f.preparation.take();
                f.live = Default::default();
                if f.queued && !f.saving {
                    return self.schedule();
                }
                if f.generation != id {
                    return Task::none();
                }
                match r {
                    Err(e) => {
                        f.failed = true;
                        self.info = e;
                    }
                    Ok(view) => {
                        let out = &view.output;
                        let report = &out.report;
                        if !out.hit && let Some(video) = &report.video {
                            f.last_analysis = Some(video.route.clone());
                        }
                        if !out.hit
                            && let Some(config) = &mut f.config
                            && let Some(v) = &report.video
                        {
                            if config.route.device != v.route.device
                                || config.route.selected != v.route.selected
                                || config.route.device_ns.is_some() != v.route.device_ns.is_some()
                            {
                                f.curves.retain(|(mode, _)| *mode == Mode::Cpu);
                            }
                            config.route = v.route.clone();
                        }
                        // CC-54 / CC-84. A confirmed silent original is valid.
                        // Keep decoder failures visible for files that advertised audio.
                        self.info = if let Some(job) = preparation.filter(|job| job.video && !job.audio)
                            && report.video.is_some() && report.audio.is_none()
                        {
                            format!("{} · Video ready · No audio track", job.name)
                        } else if let Some(note) = report.notes.first() {
                            note.clone()
                        } else if out.hit {
                            "Analysis restored from memory cache.".into()
                        } else {
                            format!(
                                "Analysis ready   ·   {} scene suggestions   ·   {} ms",
                                report.video.as_ref().map_or(0, |v| v.changes),
                                report.elapsed_ms
                            )
                        };
                        if let Some(digest) = f.analyzing.take() {
                            if let Some(video)=&report.video {
                                f.shots.insert(digest,video.shots.as_slice().into());
                            }
                            if let Some(cover) = view.cover.clone() {
                                let covers = Arc::make_mut(&mut f.covers);
                                if covers.len() >= 128 { covers.pop_first(); }
                                covers.insert(digest, cover);
                            }
                            Arc::make_mut(&mut f.bars).insert(
                                digest,
                                creator_analysis::Live {
                                    motion: report.video.as_ref().map(|v| v.motion.clone().into()),
                                    peaks: report.audio.as_ref().map(|a| a.peaks.clone().into()),
                                },
                            );
                            if self.viewer.sequence {
                                return self.schedule();
                            }
                        }
                        f.result = Some(view);
                    }
                }
            }
            Msg::Poll => {
                if let Some(p) = &f.active && !p.cancelled() {
                    if let Some(live) = p.snapshot() {
                        f.live = live;
                    }
                    if let Some(job) = &mut f.preparation {
                        let count = if job.video { &p.video } else { &p.audio }.load(Ordering::Relaxed);
                        if count == 0 {
                            job.first_sample = None;
                        } else if job.first_sample.is_none_or(|(_, first)| count < first) {
                            job.first_sample = Some((Instant::now(), count));
                        }
                    }
                }
            }
            _ if self.confirm.is_some()
                || (self.splash.is_some() && !matches!(m, Msg::Measure)) => (),
            Msg::Open if f.open => (),
            Msg::Open => {
                self.file = false;
                f.open = true;
                if let Some(cfg) = &f.config {
                    f.draft = cfg.settings;
                    f.note = cfg.warning.clone();
                    // CC-132 / CC-133. Reuse a freshly checked curve for
                    // repeated openings. Recheck limits after one minute
                    // and support an immediate explicit refresh.
                    if !f.hardware_checked_at.is_some_and(|time| time.elapsed() < Duration::from_secs(60))
                        || !f.profiles().iter().any(|p| p.settings == f.draft)
                    {
                        return self.performance(Msg::Measure);
                    }
                }
            }
            Msg::Close if f.saving => (),
            Msg::Close => {
                if let Some((_, p)) = f.measuring.take() {
                    p.cancel();
                }
                f.open = false;
                // CC-61.10. Dismissal keeps the previously saved policy, never a draft.
                if let Some(cfg) = f.config.as_ref()
                    && cfg.setup_pending
                {
                    let active = cfg.settings;
                    return f.configure(Some(active), true);
                }
            }
            Msg::StopProxy(source, token) => {
                if f.proxy.as_ref().is_some_and(|(id, proxy)| *id == source
                    && token.as_ptr() == Arc::as_ptr(proxy) && proxy.indexing.load(Ordering::Acquire))
                    && let Some((_, proxy)) = f.proxy.take() {
                    proxy.owner.cancelled.store(true, Ordering::Release);
                    self.info = "Preview indexing stopped. Scrub again to restart.".into();
                }
            }
            Msg::Stop(generation) => {
                if generation != f.generation || f.active.is_none() { return Task::none(); }
                let proxy = f.proxy.take();
                f.invalidate();
                f.proxy = proxy;
                self.info = "Analysis cancelled.".into();
                f.failed = true;
            }
            Msg::Retry => return self.schedule(),
            _ if (!f.open && !(self.startup_loading && matches!(m, Msg::Measure)))
                || f.saving || f.config.is_none() => (),
            Msg::CPU(percent) | Msg::Level(percent) => {
                let percent = percent.clamp(1, 100);
                f.draft.cpu_percent = percent;
                if matches!(m, Msg::Level(_)) {
                    f.draft.ram_percent = percent;
                }
            }
            Msg::Ram(percent) => f.draft.ram_percent = percent,
            Msg::Prefer(mode) => {
                if mode != f.draft.mode {
                    f.draft.mode = mode;
                    return self.performance(Msg::Measure);
                }
            }
            Msg::Defaults => {
                f.draft = Settings::default();
                return self.performance(Msg::Measure);
            }
            Msg::Apply => {
                if let Some((_, p)) = f.measuring.take() {
                    p.cancel();
                }
                // CC-45. A no-op Apply must not cancel an analysis or flush its cache.
                if f.config.as_ref().is_some_and(|cfg| {
                    cfg.settings == f.draft && !cfg.setup_pending && cfg.warning.is_empty()
                }) {
                    if self.appearance.draft != self.appearance.active {
                        return self.appearance_action(crate::accessibility::Action::Tab(true));
                    }
                    return self.performance(Msg::Close);
                }
                return f.configure(Some(f.draft), true);
            }
            Msg::Measure if f.measuring.as_ref().is_some_and(|(s, _)| *s == f.draft) => (),
            Msg::Refresh | Msg::Measure => {
                if let Some((_, old)) = f.measuring.take() {
                    old.cancel();
                }
                if matches!(m, Msg::Refresh) {
                    // Detect again explicitly discards all prior device observations.
                    f.curves.clear();
                }
                f.note = f
                    .config
                    .as_ref()
                    .map_or_else(String::new, |cfg| cfg.warning.clone());
                let token = Arc::new(Progress::default());
                f.measuring = Some((f.draft, token.clone()));
                // Initial configuration just detected these limits. Reuse
                // that snapshot; explicit later measurements still refresh.
                if self.splash.is_some() && matches!(m, Msg::Measure)
                    && let Some(cfg) = &f.config
                {
                    let hw = cfg.hw.clone();
                    return self.performance(Msg::Checked(token, hw));
                }
                // The cached graph is visible while checking current CPU/RAM limits.
                // Only a missing or invalidated series starts the analysis process.
                return Task::perform(
                    async { tokio::task::spawn_blocking(Hardware::detect).await },
                    move |result| {
                        Message::Performance(match result {
                            Ok(hw) => Msg::Checked(token.clone(), hw),
                            Err(_) => Msg::Measured(
                                token.clone(),
                                Err("Hardware detection was interrupted.".into()),
                            ),
                        })
                    },
                );
            }
        }
        Task::none()
    }
}
/// CC-84. Use the same authorization and metadata path for explicit CLI inputs.
pub fn source(path: PathBuf) -> Result<Asset, String> {
    let Change::Imported(asset, _) = crate::session::inspect(path)? else {
        return Err("No local media selected.".into());
    };
    Ok(asset)
}
/// CC-45 CC-132. The CLI emits bounded statistics, never the raw media or file name.
pub fn cli(
    media: Option<PathBuf>,
    options: &[std::ffi::OsString],
) -> Result<(), Box<dyn std::error::Error>> {
    let mut s = Settings::load()?;
    let mut save = false;
    let mut paths: Vec<_> = media.into_iter().collect();
    let mut i = options.iter();
    while let Some(arg) = i.next() {
        match arg.to_str() {
            Some("--save") if paths.is_empty() => save = true,
            Some("--also") if !paths.is_empty() => {
                paths.push(PathBuf::from(i.next().ok_or("Missing next media path.")?))
            }
            Some("--cpu") => s.mode = Mode::Cpu,
            Some("--prefer-device") => s.mode = Mode::Accelerated,
            Some("--auto") => s.mode = Mode::Auto,
            Some("--cpu-percent") => {
                s.cpu_percent = i
                    .next()
                    .and_then(|x| x.to_str())
                    .ok_or("Missing CPU percentage.")?
                    .parse()?
            }
            Some("--ram-percent") => {
                s.ram_percent = i
                    .next()
                    .and_then(|x| x.to_str())
                    .ok_or("Missing memory percentage.")?
                    .parse()?
            }
            _ => return Err("Unknown option.".into()),
        }
    }
    s.validate()?;
    if save {
        s.save()?;
    }
    let hw = Hardware::detect();
    let mut diag = serde_json::json!({"hardware":hw,"policy":s,"budget":hw.budget(&s),"summary_cache_limit":cache_limit(hw.budget(&s))});
    if !paths.is_empty() {
        let c = Client::default();
        let many = paths.len() > 1;
        for (idx, path) in paths.into_iter().enumerate() {
            let a = source(path)?;
            let start = std::time::Instant::now();
            let p = Progress::default();
            let v = c.analyze(&a.path, a.duration_ms, a.width, a.height, s, &p, None)?;
            let r = &v.report;
            diag["stream"] = serde_json::json!({"index":idx+1,"cache_hit":v.hit,"cache_entries":v.cache_entries,"request_us":start.elapsed().as_micros(),"analysis_ms":r.elapsed_ms,"concurrent":r.parallel,"summary_bytes":v.cache_bytes,"warnings":r.notes,
            "video":r.video.as_ref().map(|b|serde_json::json!({"frames":b.frames,"pool":b.pool,"scene_changes":b.changes,"route":b.route})),
            "audio":r.audio.as_ref().map(|b|serde_json::json!({"samples":b.samples,"peak":b.peak,"rms":b.rms}))});
            if many {
                println!("{}", serde_json::to_string(&diag)?);
            }
        }
        if many {
            return Ok(());
        }
    } else {
        diag["scene_scoring"] = serde_json::to_value(Snapshot::read(Some(s), true)?.route)?;
    }
    println!("{}", serde_json::to_string_pretty(&diag)?);
    Ok(())
}
pub fn design_frame(editor: &mut Editor, media: Option<PathBuf>) -> Result<(), String> {
    let snap = Snapshot::read(None, false)?;
    let settings = snap.settings;
    editor.perf.draft = settings;
    editor.perf.config = Some(snap);
    if let Some(path) = media {
        let a = source(path)?;
        let v = editor.perf.client.analyze(
            &a.path,
            a.duration_ms,
            a.width,
            a.height,
            settings,
            &Progress::default(),
            None,
        )?;
        let view = View::new(v);
        Arc::make_mut(&mut editor.session.items).push(a);
        editor.session.selected = Some(0);
        let _ = editor.performance(Msg::Completed(0, Ok(view)));
    } else {
        editor.perf.open = true;
        match creator_analysis::calibrate(settings, &Progress::default()) {
            Ok(samples) => editor.perf.curves.push((settings.mode, samples.into())),
            Err(reason) => editor.perf.note = reason,
        }
    }
    Ok(())
}
