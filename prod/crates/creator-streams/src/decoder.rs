//! CC-04, CC-43, CC-44, CC-45, CC-84, CC-131, CC-134, CC-142.
//! Open only a user-authorized regular file, pass a seekable descriptor to
//! FFmpeg and dispose of the child even if a consumer returns early.
use super::{AUDIO_BYTES, VIDEO_BYTES};
use std::{
    fs::{File, OpenOptions},
    io::{ErrorKind, Read, Seek},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Video { max_pixels: u64 },
    Audio,
}

const CANCELLED: &str = "Media analysis cancelled.";
const ACCESS: &str = "Choose an accessible regular file for analysis.";
const DECODER: &str = "Install a compatible FFmpeg with fd input support beside the application.";
const STALL: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(40);

/// CC-11, CC-12. Avoid PATH lookup, shell expansion and media-specified
/// binaries. Linux development machines can use the distribution package.
fn executable() -> Result<PathBuf, String> {
    creator_probe::tool("ffmpeg").map_err(|_| DECODER.into())
}

/// CC-84. The authorization unit is the open handle. The media filename
/// never becomes a command argument. No URL demuxer or playlist is enabled.
fn source(path: &Path, cancel: &AtomicBool) -> Result<(File, bool), String> {
    if !path.is_file() {
        return Err(ACCESS.into());
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK);
    }
    let mut file = options.open(path).map_err(|_| ACCESS)?;
    if !file.metadata().map_err(|_| ACCESS)?.is_file() {
        return Err(ACCESS.into());
    }
    let mut magic = [0u8; 21];
    let n = file.read(&mut magic).map_err(|_| ACCESS)?;
    file.rewind().map_err(|_| ACCESS)?;
    if n == magic.len()
        && &magic[..4] == b"RIFF"
        && &magic[8..16] == b"WEBPVP8X"
        && magic[20] & 2 != 0
    {
        let mut staged = tempfile::tempfile().map_err(|_| "Cannot reserve animation storage.")?;
        creator_probe::inspect_local(path, Some((&file, &mut staged, cancel)))?;
        staged.rewind().map_err(|_| ACCESS)?;
        return Ok((staged, false));
    }
    let wav = matches!(&magic[..4], b"RIFF" | b"RF64" | b"BW64") && &magic[8..12] == b"WAVE";
    Ok((file, wav))
}

/// CC-45, CC-131, CC-134. The scheduler divides its allocation between
/// concurrent streams. Restrict native libraries to that allocation in
/// this child only. Codec and filter helpers use independent thread pools.
fn command(
    path: &Path,
    kind: Kind,
    threads: usize,
    cancel: &AtomicBool,
) -> Result<Command, String> {
    let (input, _) = source(path, cancel)?;
    let threads = threads.clamp(1, i32::MAX as usize).to_string();
    let mut cmd = Command::new(executable()?);
    cmd.stdin(Stdio::from(input))
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .env_remove("FFREPORT")
        .env_remove("AV_LOG_FORCE_COLOR")
        .env("OMP_NUM_THREADS", &threads)
        .env("OMP_THREAD_LIMIT", &threads)
        .env("OMP_MAX_ACTIVE_LEVELS", "1")
        .env("OMP_WAIT_POLICY", "PASSIVE")
        .env("OPENBLAS_NUM_THREADS", "1")
        .env("MKL_NUM_THREADS", "1")
        .args([
            "-nostdin",
            "-hide_banner",
            "-nostats",
            "-loglevel",
            "error",
            "-xerror",
            "-filter_threads",
            "1",
            "-filter_complex_threads",
            "1",
            "-protocol_whitelist",
            "fd",
            "-threads",
            &threads,
        ]);
    // CC-84. Content detection supports the same local containers as import.
    cmd.args(["-format_whitelist", creator_probe::DEMUXERS]);
    // CC-45. Apply the ceiling to the input decoder rather than the
    // much smaller frame emitted by the analysis scaling filter.
    match kind {
        Kind::Video { max_pixels } => {
            if !(1..=i32::MAX as u64).contains(&max_pixels) {
                return Err("Invalid decoder surface budget.".into());
            }
            cmd.stderr(Stdio::piped())
                .args(["-loglevel", "info"])
                .arg("-max_pixels:v")
                .arg(max_pixels.to_string())
                .arg("-an");
        }
        Kind::Audio => {
            cmd.arg("-vn");
        }
    }
    cmd.args(["-i", "fd:", "-sn", "-dn", "-threads", "1"]);
    match kind {
        Kind::Video { .. } => cmd.args([
            "-map",
            "0:V:0",
            "-an",
            "-vf",
            "scale=320:180:flags=fast_bilinear:force_original_aspect_ratio=decrease:out_range=full,pad=320:180:(ow-iw)/2:(oh-ih)/2,format=rgb24,settb=1/1000000,showinfo=checksum=0",
            "-fps_mode", "passthrough",
            "-c:v",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            "-f",
            "rawvideo",
        ]),
        Kind::Audio => cmd.args([
            "-map",
            "0:a:0",
            "-vn",
            "-ac",
            "1",
            "-ar",
            "16000",
            "-c:a",
            "pcm_f32le",
            "-f",
            "f32le",
        ]),
    };
    cmd.arg("pipe:1");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    Ok(cmd)
}

/// CC-04. Covers cancellation, an early consumer exit, watcher creation
/// failure and stack unwinding. try_wait caches completed status.
struct Reap(Child);
impl Drop for Reap {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

#[derive(Default)]
struct Flow {
    abort: AtomicBool,
    progress: AtomicUsize,
}

struct AbortOnDrop<'a>(Option<&'a Flow>);
impl Drop for AbortOnDrop<'_> {
    fn drop(&mut self) {
        if let Some(flow) = self.0 {
            flow.abort.store(true, Ordering::Release)
        }
    }
}

/// CC-04, CC-45. A blocked OS read cannot observe a cancellation flag.
/// Killing the sole writer unblocks it. Only inactivity expires a stream,
/// so healthy long recordings are independent of an arbitrary wall limit.
fn watch(mut child: Reap, cancel: &AtomicBool, flow: &Flow) -> Result<bool, String> {
    let mut seen = 0;
    let mut last = Instant::now();
    loop {
        if cancel.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        if flow.abort.load(Ordering::Acquire) {
            return Ok(false);
        }
        if let Some(status) = child
            .0
            .try_wait()
            .map_err(|_| "Cannot monitor the decoder.")?
        {
            return Ok(status.success());
        }
        let current = flow.progress.load(Ordering::Relaxed);
        if current != seen {
            seen = current;
            last = Instant::now();
        } else if last.elapsed() >= STALL {
            return Err("Analysis stalled for 60 seconds. Check the source and retry.".into());
        }
        // CC-04, CC-45. EOF can arrive just before process exit. The
        // consumer wakes this thread once. Check the exit promptly then
        // back off if a decoder takes longer to release its resources.
        let wait = if current == usize::MAX {
            (last.elapsed() + Duration::from_millis(1)).min(POLL)
        } else {
            POLL
        };
        thread::park_timeout(wait);
    }
}

/// CC-44, CC-45. No packet queue or unbounded accumulation. A slow
/// consumer naturally backpressures the decoder through its stdout pipe.
fn consume(
    mut pipe: impl Read,
    kind: Kind,
    cancel: &AtomicBool,
    flow: &Flow,
    mut receive: impl FnMut(&[u8]) -> Result<(), String>,
) -> Result<bool, String> {
    let mut abort = AbortOnDrop(Some(flow));
    let size = match kind {
        Kind::Video { .. } => VIDEO_BYTES,
        Kind::Audio => AUDIO_BYTES,
    };
    let mut buffer = vec![0; size];
    let mut produced = false;
    let mut offset = 0;
    loop {
        if cancel.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        let count = match pipe.read(&mut buffer[offset..]) {
            Ok(n) => n,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return Err("Cannot read the decoder output.".into()),
        };
        flow.progress.fetch_add(1, Ordering::Relaxed);
        offset += count;
        if count == 0 {
            if offset > 0 {
                if matches!(kind, Kind::Video { .. }) || !offset.is_multiple_of(4) {
                    return Err("Truncated media analysis output.".into());
                }
                receive(&buffer[..offset])?;
                produced = true;
            }
            // EOF: leave the child time to exit, and inspect its status.
            flow.progress.store(usize::MAX, Ordering::Relaxed);
            abort.0 = None;
            return Ok(produced);
        }
        if offset == size {
            receive(&buffer)?;
            produced = true;
            offset = 0;
        }
    }
}

/// CC-04, CC-84. Publish successful completion only after both the decoder
/// and every downstream callback finished successfully.
pub(super) fn stream(
    kind: Kind,
    path: &Path,
    threads: usize,
    cancel: Arc<AtomicBool>,
    mut receive: impl FnMut(&[u8], i64) -> Result<(), String>,
) -> Result<(), String> {
    if cancel.load(Ordering::Acquire) {
        return Err(CANCELLED.into());
    }
    let mut child = Reap(
        command(path, kind, threads, &cancel)?
            .spawn()
            .map_err(|_| DECODER)?,
    );
    let pipe = child
        .0
        .stdout
        .take()
        .ok_or("Cannot open the decoder pipe.")?;
    let timing = child.0.stderr.take();
    let flow = Flow::default();
    thread::scope(|scope| {
        let watchdog = thread::Builder::new()
            .name("ccp-decode-watch".into())
            .spawn_scoped(scope, || watch(child, &cancel, &flow))
            .map_err(|_| "Cannot start a media supervisor.")?;
        let mut guard = AbortOnDrop(Some(&flow));
        // CC-142. Pair each raw plane with the same decoder's presentation
        // timestamp. Bound read-ahead and discard all other decoder logging.
        let (tx, rx) = std::sync::mpsc::sync_channel(32);
        let video = timing.is_some();
        let reader = thread::Builder::new()
            .name("ccp-frame-clock".into())
            .spawn_scoped(scope, move || {
                use std::io::{BufRead, BufReader};
                let Some(log) = timing else { return Ok(()) };
                let mut input = BufReader::new(log);
                let mut line = Vec::with_capacity(512);
                let mut ordinal = 0u64;
                loop {
                    line.clear();
                    if input
                        .by_ref()
                        .take(8192)
                        .read_until(b'\n', &mut line)
                        .map_err(|_| "Cannot read frame times.")?
                        == 0
                    {
                        break;
                    }
                    let Ok(text) = std::str::from_utf8(&line) else {
                        continue;
                    };
                    if !text.starts_with("[Parsed_showinfo_") {
                        continue;
                    }
                    let Some((prefix, rest)) = text.split_once(" pts:") else {
                        continue;
                    };
                    let Some((_, index)) = prefix.rsplit_once(" n:") else {
                        continue;
                    };
                    if index.trim().parse::<u64>() != Ok(ordinal) {
                        return Err("Discontinuous frame metadata.");
                    }
                    let pts = rest
                        .split_whitespace()
                        .next()
                        .and_then(|v| v.parse::<i64>().ok())
                        .ok_or("No timestamp on a decoded frame.")?;
                    if tx.send(pts).is_err() {
                        break;
                    }
                    ordinal += 1;
                }
                Ok(())
            })
            .map_err(|_| "Cannot start the frame clock.")?;
        guard.0 = None;
        let data = consume(pipe, kind, &cancel, &flow, |bytes| {
            let pts = if video {
                rx.recv_timeout(STALL)
                    .map_err(|_| "Missing decoded frame time.")?
            } else {
                0
            };
            receive(bytes, pts)
        });
        drop(rx);
        watchdog.thread().unpark();
        let ok = watchdog
            .join()
            .map_err(|_| "Media supervisor interrupted.")??;
        if cancel.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        reader.join().map_err(|_| "Frame clock interrupted.")??;
        if !data? || !ok {
            return Err(match kind {
                Kind::Video{..} => "No decodable video track, unsupported dimensions, or the decoder rejected the source.",
                Kind::Audio => "No decodable audio track, or the decoder rejected the source.",
            }
            .into());
        }
        Ok(())
    })
}
