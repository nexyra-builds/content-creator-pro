//! CC-04 CC-45 CC-54 CC-131–CC-135. One active foreground analysis per editor.
//! Called by the desktop blocking executor. IPC progress is intentionally lossy,
//! terminal reports are lossless. Never tear down the whole editor on a driver fault.
use super::*;
use creator_resources::{Hardware, Mode, Settings};
use creator_streams::Cache;
use std::{
    io::{BufRead, BufReader, Read},
    path::Path,
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering::*},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
const MAX_PACKET: usize = 1024 * 1024;
/// CC-44. One replaceable snapshot per lane. UI readers only try_lock.
/// The next tick can pick up a missed update, so nothing waits for a repaint.
#[derive(Debug, Default, Clone)]
pub struct Live {
    pub motion: Option<Arc<[f32]>>,
    pub peaks: Option<Arc<[f32]>>,
}
#[derive(Debug, Default)]
pub struct Progress {
    /// CC-06.08. A parked request still belongs to this generation.
    pub waiting_for_space: AtomicBool,
    cancel: AtomicBool,
    live: Mutex<Live>,
    pub video: AtomicU64,
    pub audio: AtomicU64,
}
impl Progress {
    pub fn snapshot(&self) -> Option<Live> {
        self.live.try_lock().ok().map(|v| v.clone())
    }
    fn update(&self, series: Series) -> Result<(), String> {
        let values = match &series {
            Series::Motion(v) | Series::Peaks(v) => v,
        };
        if values.len() != BINS || values.iter().any(|v| !v.is_finite() || *v < 0.) {
            return Err("Invalid analysis lane.".into());
        }
        if let Ok(mut state) = self.live.try_lock() {
            match series {
                Series::Motion(v) => state.motion = Some(v.into()),
                Series::Peaks(v) => state.peaks = Some(v.into()),
            }
        }
        Ok(())
    }
    pub fn cancel(&self) {
        self.cancel.store(true, Release)
    }
    pub fn cancelled(&self) -> bool {
        self.cancel.load(Acquire)
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct Outcome {
    pub report: Report,
    pub hit: bool,
    pub cache_bytes: usize,
    pub cache_entries: usize,
    pub budget: Budget,
}
#[derive(Default, Clone)]
pub struct Client(Arc<Mutex<Option<Cache>>>, Arc<Mutex<()>>);
struct Guard(Child, #[allow(dead_code)] crate::contain::Tree);
impl Drop for Guard {
    fn drop(&mut self) {
        // Closing stdin also signals the worker to release decoder children.
        self.0.stdin.take();
        for _ in 0..25 {
            if let Ok(Some(_)) = self.0.try_wait() {
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
/// CC-132. Auto and manual accelerator preference both require a real device run.
pub fn probe(s: Settings) -> Result<Route, String> {
    if s.mode == Mode::Cpu {
        return Ok(Route {
            selected: "CPU".into(),
            reason: "CPU only. No device libraries loaded.".into(),
            ..Default::default()
        });
    }
    match request(None, s, &Progress::default(), false)? {
        Event::Runtime(route) => Ok(route),
        Event::Error(message) => Err(message),
        _ => Err("The device probe returned an invalid response.".into()),
    }
}
/// CC-45 / CC-132–CC-135. Only the Performance screen requests the sweep.
/// Run on the blocking executor with its own cancellation handle. A stalled
/// or failed accelerator must never leave a partially measured curve.
pub fn calibrate(s: Settings, progress: &Progress) -> Result<Vec<Profile>, String> {
    if progress.cancelled() {
        return Err("Calibration cancelled.".into());
    }
    let mut retry = None;
    let event = match request(None, s, progress, true) {
        Err(err)
            if !progress.cancelled()
                && s.mode != Mode::Cpu
                && (err.starts_with("Analysis worker") || err.starts_with("Analysis stopped")) =>
        {
            retry = Some(err);
            request(
                None,
                Settings {
                    mode: Mode::Cpu,
                    ..s
                },
                progress,
                true,
            )?
        }
        outcome => outcome?,
    };
    if progress.cancelled() {
        return Err("Calibration cancelled.".into());
    }
    if let Event::Error(message) = event {
        return Err(message);
    }
    let Event::Calibrated(mut points) = event else {
        return Err("Unexpected calibration response.".into());
    };
    let custom = s.cpu_percent != s.ram_percent || !PROFILE_LEVELS.contains(&s.cpu_percent);
    if points.len() != PROFILE_LEVELS.len() + usize::from(custom) {
        return Err("Incomplete performance measurements.".into());
    }
    let baseline = points[0].baseline_ns;
    for (i, point) in points.iter_mut().enumerate() {
        let (cpu, ram) = PROFILE_LEVELS
            .get(i)
            .map_or((s.cpu_percent, s.ram_percent), |&n| (n, n));
        let mode = if retry.is_some() { Mode::Cpu } else { s.mode };
        if point.settings.cpu_percent != cpu
            || point.settings.ram_percent != ram
            || point.settings.mode != mode
            || !(1..=32).contains(&point.workers)
            || baseline == 0
            || point.baseline_ns != baseline
            || point.elapsed_ns == 0
            || (point.route.selected != "CPU"
                && (mode == Mode::Cpu
                    || point.route.device.as_ref() != Some(&point.route.selected)
                    || point.route.cpu_ns == 0
                    || !point.route.device_ns.is_some_and(|n| n > 0)))
        {
            return Err("Invalid performance measurement.".into());
        }
        if let Some(reason) = &retry {
            point.settings.mode = s.mode;
            point.route.reason = format!("Calibrated on CPU after device failure. {reason}");
        }
    }
    Ok(points)
}
fn request(
    media: Option<(
        &Path,
        u64,
        u32,
        u32,
        Option<&creator_contracts::domain::Lease>,
    )>,
    s: Settings,
    progress: &Progress,
    calibration: bool,
) -> Result<Event, String> {
    s.validate()?;
    let path = creator_probe::tool("creator-analysis")?;
    // CC-04.02, .06–07. A persisted stream binds the command and
    // every progress, error and terminal packet to the same attempt.
    // The worker receives no project, database or staging path.
    use creator_contracts::Failure;
    let owner = if let Some((_, _, _, _, Some(lease))) = media {
        if lease.owner != "Analysis"
            || lease.generation == 0
            || lease.expires <= std::time::SystemTime::now()
            || lease.job.project_id.parse::<u128>().is_err()
            || lease.job.job_id.parse::<u128>().is_err()
        {
            return Err("Invalid or expired analysis lease.".into());
        }
        Some(format!(
            "{WIRE}:{}:{}:{}:{}",
            lease.job.project_id, lease.job.revision.0, lease.job.job_id, lease.generation
        ))
    } else {
        None
    };
    if !path.is_file() || path.is_symlink() {
        return Err("Cannot locate the installed analysis worker.".into());
    }
    let mut c = Command::new(path);
    // CC-45. The calibration worker samples up to the full hardware
    // budget. Each conversion pool still obeys the budget of its point.
    let hardware = Hardware::detect();
    let limit = if calibration {
        hardware.threads
    } else {
        hardware.budget(&s).threads
    };
    let leased_command = owner.as_ref().map(|token| format!("--stream={token}"));
    c.arg(if calibration {
        "--calibrate"
    } else if media.is_some() {
        leased_command.as_deref().unwrap_or("--stream")
    } else {
        "--device"
    })
    .arg(serde_json::to_string(&s).map_err(|_| "Invalid settings.")?)
    .stdin(Stdio::piped())
    .stderr(Stdio::null())
    .stdout(Stdio::piped())
    .env("OMP_WAIT_POLICY", "PASSIVE")
    .env("OMP_MAX_ACTIVE_LEVELS", "1")
    .env("OMP_DYNAMIC", "FALSE")
    .env("OMP_THREAD_LIMIT", limit.to_string());
    #[cfg(target_os = "macos")]
    let mut transfer = None;
    if let Some((p, d, w, h, _)) = media {
        // The inherited sandbox covers private scratch files. External media
        // needs a dynamic grant. Never put a bookmark on the command line.
        #[cfg(target_os = "macos")]
        let p = if creator_resources::file_access::sandboxed()
            && !p.starts_with(creator_resources::file_access::scratch_directory())
            && !creator_resources::Settings::path()?.parent().is_some_and(|dir| p.starts_with(dir))
        {
            transfer = Some(creator_resources::file_access::transfer(p)?);
            Path::new("--granted-source")
        } else {
            p
        };
        c.arg(p)
            .arg(d.to_string())
            .arg(w.to_string())
            .arg(h.to_string());
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x08000000);
    }
    if progress.cancelled() {
        return Err("Analysis cancelled.".into());
    }
    let (process, tree) = crate::contain::launch(&mut c)?;
    let mut child = Guard(process, tree);
    #[cfg(target_os = "macos")]
    let transfer = if let Some(packet) = transfer {
        use std::os::fd::AsFd;
        let denied = "Cannot transfer analysis file access.";
        let input = child.0.stdin.as_ref().ok_or(denied)?.as_fd()
            .try_clone_to_owned().map_err(|_| denied)?;
        Some((std::fs::File::from(input), packet))
    } else {
        None
    };
    let pipe = child
        .0
        .stdout
        .take()
        .ok_or("Missing analysis response pipe.")?;
    let (tx, rx) = mpsc::sync_channel(2);
    thread::Builder::new()
        .name("ccp-events".into())
        .spawn(move || {
            // Keep the supervisor's cancellation and timeout loop live even
            // when a slow-starting worker hasn't drained its stdin pipe yet.
            #[cfg(target_os = "macos")]
            if let Some((mut input, packet)) = transfer {
                use std::io::Write;
                if input.write_all(&packet).is_err() {
                    let _ = tx.send(Err(Failure::Unavailable("CC-84")));
                    return;
                }
            }
            let mut input = BufReader::new(pipe);
            loop {
                let mut line = Vec::new();
                // CC-04.02. A bad packet is a protocol fault, not a
                // crashed device. Never feed it to the CPU retry path.
                let invalid = || {
                    let _ = tx.send(Err(Failure::Invalid("CC-04")));
                };
                match input
                    .by_ref()
                    .take(MAX_PACKET as u64 + 1)
                    .read_until(b'\n', &mut line)
                {
                    Ok(0) | Err(_) => break,
                    _ => {}
                }
                if line.len() > MAX_PACKET {
                    invalid();
                    break;
                }
                if line.last() != Some(&b'\n') {
                    // EOF mid-packet can be a crash. The owner checks
                    // the exit status before authorizing any retry.
                    break;
                }
                let packet = if let Some(expected) = &owner {
                    serde_json::from_slice::<(String, Packet)>(&line)
                        .ok()
                        .filter(|(token, _)| token == expected)
                        .map(|(_, p)| p)
                } else {
                    serde_json::from_slice::<Packet>(&line).ok()
                };
                let Some(mut packet) = packet.filter(|p| p.version == WIRE) else {
                    invalid();
                    break;
                };
                // CC-04. Never allocate a worker-supplied byte count. A
                // partial or stalled tail is handled by the watchdog.
                if let Event::Finished(r) = &mut packet.event
                    && let Some(v) = &mut r.video
                {
                    v.cover.resize(creator_streams::VIDEO_BYTES, 0);
                    if input.read_exact(&mut v.cover).is_err() {
                        break;
                    }
                }
                let more = matches!(&packet.event, Event::Progress { .. });
                if tx.send(Ok(packet.event)).is_err() || !more {
                    break;
                }
            }
        })
        .map_err(|_| "Cannot start analysis event reader.")?;
    let mut last = Instant::now();
    let timeout = Duration::from_secs(if media.is_some() { 75 } else { 12 });
    loop {
        if progress.cancelled() {
            return Err("Analysis cancelled.".into());
        }
        match rx.recv_timeout(Duration::from_millis(40)) {
            Ok(Err(Failure::Invalid("CC-04"))) => {
                return Err("Incompatible analysis protocol or stale job response.".into());
            }
            #[cfg(target_os = "macos")]
            Ok(Err(Failure::Unavailable("CC-84"))) => return Err("Cannot transfer analysis file access.".into()),
            Ok(Err(_)) => return Err("Invalid analysis response.".into()),
            Ok(Ok(Event::Progress {
                video,
                audio,
                series,
            })) if media.is_some() => {
                progress.update(series)?;
                // CC-44.05 / CC-54.04. Each producer samples both counters
                // before writing its own lane. An older peer observation
                // must not rewind the other stream or reset the watchdog.
                let prior_video = progress.video.fetch_max(video, Relaxed);
                let prior_audio = progress.audio.fetch_max(audio, Relaxed);
                if video > prior_video || audio > prior_audio {
                    last = Instant::now();
                }
            }
            // A worker-supplied error is data. Only local supervision
            // failures authorize another media process.
            Ok(Ok(Event::Error(e))) => return Ok(Event::Error(e)),
            Ok(Ok(report)) => {
                let stop = Instant::now();
                loop {
                    if progress.cancelled() {
                        return Err("Analysis cancelled.".into());
                    }
                    match child.0.try_wait() {
                        Ok(Some(status)) if status.success() => return Ok(report),
                        Ok(None) if stop.elapsed() < Duration::from_secs(3) => {
                            // CC-04. A terminal packet usually precedes exit by
                            // less than a scheduler tick. Back off only if the
                            // worker is still finalizing after the first checks.
                            thread::sleep(
                                (stop.elapsed() + Duration::from_millis(1))
                                    .min(Duration::from_millis(10)),
                            )
                        }
                        _ => return Err("Analysis worker failed at finalization.".into()),
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                // CC-04.03, .05. An empty or short terminal read on a
                // successful exit is invalid data. A crash may interrupt
                // JSON or a binary cover at any byte, including byte zero.
                let stop = Instant::now();
                loop {
                    if progress.cancelled() {
                        return Err("Analysis cancelled.".into());
                    }
                    match child.0.try_wait() {
                        Ok(Some(status)) if !status.success() => {
                            return Err("Analysis worker stopped unexpectedly.".into());
                        }
                        Ok(None) if stop.elapsed() < Duration::from_secs(3) => thread::sleep(
                            (stop.elapsed() + Duration::from_millis(1))
                                .min(Duration::from_millis(10)),
                        ),
                        _ => return Err("Incomplete analysis protocol response.".into()),
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if last.elapsed() >= timeout {
            return Err("Analysis stopped after a period without progress.".into());
        }
    }
}
/// CC-44. Cache within one editor session only. A mapped summary is reusable for
/// precisely this source revision and quality policy. A changed file cannot commit.
fn identity(path: &Path, d: u64, w: u32, h: u32, s: Settings) -> Result<String, String> {
    let m = path
        .metadata()
        .map_err(|_| "Cannot check the current source.")?;
    if !m.is_file() {
        return Err("Choose a regular media file.".into());
    }
    let modified = m
        .modified()
        .map_err(|_| "Cannot read the source modification time.")?;
    let mut key = format!(
        "{WIRE}|{:?}|{}|{modified:?}|{d}|{w}|{h}|{s:?}",
        path.as_os_str().as_encoded_bytes(),
        m.len()
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        key.push_str(&format!(
            "|{}|{}|{}|{}",
            m.dev(),
            m.ino(),
            m.ctime(),
            m.ctime_nsec()
        ));
    }
    #[cfg(windows)]
    {
        // CC-44.05. A replacement can retain the old modification time
        // and length. Include the Windows creation stamp in its revision.
        use std::os::windows::fs::MetadataExt;
        key.push_str(&format!("|{}", m.creation_time()));
    }
    #[cfg(not(any(unix, windows)))]
    key.push_str("|native");
    Ok(key)
}
impl Client {
    /// CC-45 / CC-134. Use this on a blocking executor so waiting for a
    /// previous analysis to stop cannot put a mutex on the UI update path.
    pub fn reset(&self) {
        if let Ok(mut slot) = self.0.lock() {
            *slot = None;
        }
    }

    pub fn resize(&self, limit: usize) {
        if let Ok(mut cache) = self.0.lock()
            && let Some(c) = cache.as_mut()
        {
            c.resize(limit);
        }
    }
    /// CC-04.02–07 / CC-135.02. A durable owner supplies the current
    /// lease on admission (false) and a fresh one on the sole retry (true).
    /// Temporary inspections use None. This regression launches only the
    /// test executable as a private sibling. The first attempt exits after
    /// progress. The replacement emits an incompatible terminal packet.
    /// ```rust,standalone_crate
    /// use creator_analysis::{Client, Progress, WIRE, BINS, Event, Series, Packet};
    /// use creator_contracts::domain::*;
    /// use std::{cell::Cell, env, fs, process, sync::atomic::Ordering};
    /// let exe = env::current_exe().unwrap();
    /// let arg = env::args_os().nth(1).unwrap_or_default();
    /// if let Some(token) = arg.to_str().and_then(|s|s.strip_prefix("--stream=")) {
    ///     let first = token == format!("{WIRE}:17:3:71:1");
    ///     let packet = if first {
    ///         Packet {version:WIRE.into(),event:Event::Progress {
    ///             video:2,audio:1,series:Series::Motion(vec![0.;BINS])}}
    ///     } else {
    ///         assert_eq!(token,format!("{WIRE}:17:3:71:2"));
    ///         Packet {version:"wrong".into(),event:Event::Error("stale".into())}
    ///     };
    ///     println!("{}",serde_json::to_string(&(token,packet)).unwrap());
    ///     process::exit(if first {101} else {0});
    /// } else if arg == "--exercise" {
    ///     let count = Cell::new(0u64);
    ///     let grant = |retry:bool| {
    ///         assert_eq!(retry,count.get()==1);
    ///         count.set(count.get()+1);
    ///         Ok(Lease {owner:"Analysis".into(), generation:count.get(),
    ///             job:JobHandle{project_id:"17".into(),revision:Revision(3),job_id:"71".into()},
    ///             expires:SystemTime::now()+Duration::from_secs(10)})
    ///     };
    ///     let p = Progress::default();
    ///     let error=Client::default().analyze(&exe,1,0,0,Default::default(),&p,Some(&grant)).unwrap_err();
    ///     assert!(error.starts_with("Incompatible analysis protocol"));
    ///     assert_eq!(count.get(),2);
    ///     assert_eq!(p.video.load(Ordering::Relaxed),0);
    ///     assert!(p.snapshot().unwrap().motion.is_none());
    /// } else {
    ///     let root = exe.parent().unwrap().join(format!("cc04-{}",process::id()));
    ///     fs::create_dir(&root).unwrap();
    ///     let controller = root.join(format!("client{}",env::consts::EXE_SUFFIX));
    ///     let child = root.join(format!("creator-analysis{}",env::consts::EXE_SUFFIX));
    ///     fs::copy(&exe,&controller).unwrap();
    ///     fs::copy(&exe,&child).unwrap();
    ///     let status = process::Command::new(controller).arg("--exercise").status();
    ///     fs::remove_dir_all(root).unwrap();
    ///     assert!(status.unwrap().success());
    /// }
    /// ```
    pub fn analyze(
        &self,
        path: &Path,
        d: u64,
        w: u32,
        h: u32,
        s: Settings,
        p: &Progress,
        authorize: Option<&dyn Fn(bool) -> Result<creator_contracts::domain::Lease, String>>,
    ) -> Result<Outcome, String> {
        s.validate()?;
        if p.cancelled() {
            return Err("Analysis cancelled.".into());
        }
        // CC-44.03, .05 / CC-45.03–04. A ready lane needs no decoder
        // reservation. An unrelated long decode must not block this read.
        // Only the admitted owner can create or expand the shared cache.
        let key = identity(path, d, w, h, s)?;
        let lookup = |admitted: bool| -> Result<(Budget, Option<Outcome>), String> {
            let budget = Hardware::detect().budget(&s);
            let limit = cache_limit(budget);
            let mut slot = self
                .0
                .lock()
                .map_err(|_| "Reopen the project to recover the media cache.")?;
            if p.cancelled() {
                return Err("Analysis cancelled.".into());
            }
            if admitted && slot.is_none() {
                *slot = Some(Cache::new(limit)?);
            }
            let Some(cache) = slot.as_mut() else {
                return Ok((budget, None));
            };
            if admitted {
                cache.resize(limit);
            } else if cache.used_bytes() > limit {
                return Ok((budget, None));
            }
            let hit = cache
                .get(&key)
                .and_then(Report::unpack)
                .map(|report| Outcome {
                    report,
                    hit: true,
                    cache_entries: cache.len(),
                    cache_bytes: cache.used_bytes(),
                    budget,
                });
            drop(slot);
            if hit.is_some() && identity(path, d, w, h, s)? != key {
                return Err("Source changed while reading cache. Import it again.".into());
            }
            if p.cancelled() {
                return Err("Analysis cancelled.".into());
            }
            Ok((budget, hit))
        };
        // A competing miss may fill this same entry. Recheck the source
        // revision and the cache after admission before launching any work.
        let mut waited = false;
        let _admission = loop {
            if p.cancelled() {
                return Err("Analysis cancelled.".into());
            }
            match self.1.try_lock() {
                Ok(lock) => break lock,
                Err(std::sync::TryLockError::WouldBlock) if !waited => {
                    if let (_, Some(hit)) = lookup(false)? {
                        return Ok(hit);
                    }
                    waited = true;
                }
                Err(std::sync::TryLockError::WouldBlock) => {
                    thread::sleep(Duration::from_millis(20))
                }
                Err(_) => return Err("The analysis scheduler was interrupted.".into()),
            }
        };
        if waited && identity(path, d, w, h, s)? != key {
            return Err("Source changed while queued. Import it again.".into());
        }
        let (budget, hit) = lookup(true)?;
        if let Some(hit) = hit {
            return Ok(hit);
        }
        // CC-04.07. Acquire the live lease after admission, never from
        // a cached response. A fresh process must use a newer attempt.
        let lease = authorize.map(|grant| grant(false)).transpose()?;
        if lease.is_some() && identity(path, d, w, h, s)? != key {
            return Err("Source changed during analysis authorization. Import it again.".into());
        }
        let inputs = Some((path, d, w, h, lease.as_ref()));
        let mut recovered = false;
        let event = match request(inputs, s, p, false) {
            Err(err)
                if !p.cancelled()
                    && s.mode != Mode::Cpu
                    && (err.starts_with("Analysis worker")
                        || err.starts_with("Analysis stopped")) =>
            {
                recovered = true;
                // CC-135.02. A new CPU worker may only resume the same
                // source revision. Reject replacements before opening it.
                if identity(path, d, w, h, s)? != key {
                    return Err("Source changed before analysis retry. Import it again.".into());
                }
                if let Ok(mut live) = p.live.lock() {
                    *live = Live::default();
                }
                p.audio.store(0, Relaxed);
                p.video.store(0, Relaxed);
                let next = authorize.map(|grant| grant(true)).transpose()?;
                if next.is_some() && identity(path, d, w, h, s)? != key {
                    return Err(
                        "Source changed during analysis retry authorization. Import it again."
                            .into(),
                    );
                }
                if let (Some(old), Some(new)) = (&lease, &next)
                    && (old.job != new.job || old.generation >= new.generation)
                {
                    return Err("Stale analysis retry lease.".into());
                }
                if p.cancelled() {
                    return Err("Analysis cancelled.".into());
                }
                request(
                    Some((path, d, w, h, next.as_ref())),
                    Settings {
                        mode: Mode::Cpu,
                        ..s
                    },
                    p,
                    false,
                )?
            }
            r => r?,
        };
        if let Event::Error(message) = event {
            return Err(message);
        }
        let Event::Finished(mut report) = event else {
            return Err("Unexpected worker response.".into());
        };
        if !report.valid() {
            return Err("The worker returned an invalid summary.".into());
        }
        if p.cancelled() {
            return Err("Analysis cancelled.".into());
        }
        if identity(path, d, w, h, s)? != key {
            return Err("Source changed during analysis. Import it again.".into());
        }
        if recovered {
            report
                .notes
                .push("Recovered from worker failure by restarting once on CPU.".into());
        }
        let mut slot = self.0.lock().map_err(|_| "The cache was interrupted.")?;
        let cache = slot.as_mut().ok_or("No media cache index.")?;
        if p.cancelled() {
            return Err("Analysis cancelled.".into());
        }
        if !recovered
            && report.notes.is_empty()
            && let Some(bytes) = report.packed()
        {
            cache.put(&key, &bytes);
        }
        Ok(Outcome {
            report,
            hit: false,
            cache_entries: cache.len(),
            cache_bytes: cache.used_bytes(),
            budget,
        })
    }
}
