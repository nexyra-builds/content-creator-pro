//! CC-42 · Compare preview and export before and after encoding
//! Assignment: planning/tickets/CC-42.md
//! Prerequisites: CC-39, CC-40, CC-41

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-42 · Compare preview and export before and after encoding
///
/// Instrument the shared pipeline with pre-encode frame and PCM captures plus independent output decoding.
///
/// Regression reports distinguish compositor errors from codec delay or lossy compression.
///
/// # Implementation checklist
/// - [ ] `CC-42.01` Match resolution, time, source policy and renderer settings for deterministic CPU comparisons.
/// - [ ] `CC-42.02` Assert identical hashes and PCM for identical CPU evaluation.
/// - [ ] `CC-42.03` Compare cue boundaries and mask coverage across backends.
/// - [ ] `CC-42.04` Measure geometry and level deltas against proposed one-pixel and 0.2 dB tone thresholds.
/// - [ ] `CC-42.05` Compensate codec delay when validating decoded files.
/// - [ ] `CC-42.06` Record glyph edges, contrast, lip sync, peaks and fades.
///
/// # Required behavior and failure handling
/// Run the nine-second acceptance fixture and a captioned PiP mix, then inject a one-frame cue error, clipped samples and exposed mask pixel. Each fault must fail its comparison.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

/// CC-42.01–06. Two lossless taps of a captioned inset with a protected
/// patch and a faded test tone. A shifted cue, a single exposed pixel and
/// clipping must each block independently, even without a review record.
///
/// ```rust
/// # #[cfg(target_os="linux")]
/// # {
/// use creator_media::cc_042::review_preview_export_parity as review;
/// use creator_contracts::{TaskContext,Failure,domain::*};
/// use sha2::{Digest as _,Sha256};
/// use std::{fs,process::Command};
/// let root=tempfile::tempdir().unwrap();
/// let ctx=TaskContext::default();
/// let rate=|x:u32|Rate{numerator:x.try_into().unwrap(),denominator:NonZeroU32::MIN};
/// let font=Path::new(env!("CARGO_MANIFEST_DIR"))
///     .join("../../assets/brand/concept-04/type/Montserrat-Medium.otf");
/// fs::copy(font,root.path().join("font.otf")).unwrap();
/// let capture=|name:&str,exposed:bool,gain:&str,encoded:bool|{
///     let path=root.path().join(name);
///     let fault=if exposed{",drawbox=x=10:y=10:w=1:h=1:t=fill:color=white:enable='eq(n,4)'"}else{""};
///     let filter=format!("format=rgba,drawbox=x=80:y=4:w=40:h=24:t=fill:color=white,drawbox=x=4:y=4:w=16:h=16:t=fill:color=black,drawtext=fontfile=font.otf:text=Demo:fontcolor=white:x=40:y=45:fontsize=14:enable='gte(n,3)'{fault}");
///     let codec=if encoded{["libx264","aac"]}else{["qtrle","pcm_f32le"]};
///     assert!(Command::new("/usr/bin/ffmpeg").current_dir(root.path()).args(["-nostdin","-v","error",
///       "-f","lavfi","-i","color=blue:s=128x72:r=60:d=0.25","-f","lavfi","-i","sine=frequency=1000:sample_rate=48000:duration=0.25",
///       "-vf",&filter,"-af",&format!("volume={gain},afade=t=in:d=0.03,afade=t=out:st=0.22:d=0.03"),
///       "-threads","1","-c:v",codec[0],"-c:a",codec[1]]).arg(&path).status().unwrap().success());
///     let data=fs::read(&path).unwrap();
///     TimingReport{artifact:FileRecord{path,sha256:Sha256::digest(&data).into(),bytes:data.len() as u64},
///         frames:15,frame_rate:rate(60),sample_rate:rate(48000).numerator,
///         onsets:vec![Timestamp{ticks:3,rate:rate(60)}]}
/// };
/// let a=capture("preview.mov",false,"1",false);
/// let mut b=capture("output.mov",false,"1",false);
/// let blocked=|left:&TimingReport,right:&TimingReport,why:&str|assert!(matches!(
///     review(&ctx,left,right,&[]),Ok(Review::Blocked(m)) if m.iter().any(|x|x.contains(why))));
/// let Ok(Review::Pending(notes))=review(&ctx,&a,&b,&[]) else{panic!("missing tap metrics")};
/// let measured:serde_json::Value=serde_json::from_str(notes.last().unwrap()).unwrap();
/// assert_eq!(measured["preview"],measured["master"]);
/// assert!(measured["master"]["edge_count"].as_u64().unwrap()>0);
/// b.onsets[0].ticks+=1;
/// blocked(&a,&b,"cue");
/// blocked(&a,&capture("exposed.mov",true,"1",false),"frame mismatch");
/// blocked(&a,&capture("clipped.mov",false,"10",false),"clipped");
/// blocked(&a,&capture("changed.mov",false,"2",false),"PCM mismatch");
/// let coded=capture("delivery.mp4",false,"1",true);
/// let Ok(Review::Pending(notes))=review(&ctx,&a,&coded,&[]) else{panic!("missing codec metrics")};
/// let measured:serde_json::Value=serde_json::from_str(notes.last().unwrap()).unwrap();
/// assert_eq!(measured["samples"],12000);
/// assert_eq!(measured["master"]["decoded_padding"],288);
/// ctx.cancelled.store(true,std::sync::atomic::Ordering::Release);
/// assert!(matches!(review(&ctx,&a,&b,&[]),Err(Failure::Cancelled("CC-42"))));
/// # }
/// ```
///
/// CC-42.01–06. Run on a qualification worker. The two reports identify
/// authorized MOV/MP4 captures on the same frame and sample clocks. Pass
/// lossless RGBA and float PCM taps first. Repeat with independently encoded
/// delivery to measure codec effects separately. An encoded match can never
/// replace a missing tap comparison. Missing reviewed inputs stay pending.
///
/// The CC-37 measurement record convention binds ticket, platform and
/// build_sha256. The preview and master measurements bind sha256, the
/// render request, renderer, frames_sha256 (ordered RGBA8 bytes) and
/// pcm_sha256 (interleaved little-endian f32). Protected rectangles are
/// [first frame, exclusive end, x, y, width, height] in output pixels.
/// Only supplied file records grant access. JSON grants no file access.
pub fn review_preview_export_parity(
    ctx: &TaskContext,
    preview: &TimingReport,
    master: &TimingReport,
    comparisons: &[Proof],
) -> Result<Review, Failure> {
    use serde_json::{Value, json};
    use sha2::{Digest as _, Sha256};
    use std::{
        fs::File,
        io::{Read, Seek},
        process::{Command, Stdio},
        sync::atomic::Ordering,
        thread,
        time::Instant,
    };
    const CANCELLED: Failure = Failure::Cancelled("CC-42");
    const UNAVAILABLE: Failure = Failure::Unavailable("CC-42");
    let cancelled = || ctx.cancelled.load(Ordering::Acquire);
    if cancelled() {
        return Err(CANCELLED);
    }
    let blocked = |why: &str| Ok(Review::Blocked(vec![format!("CC-42 {why}")]));
    // CC-42.01, .03. TimingReport carries cue positions in either native
    // clock (CC-05). Never convert to milliseconds or round to a frame.
    let rate = preview.frame_rate;
    let hz = preview.sample_rate.get();
    let n = u128::from(rate.numerator.get());
    let d = u128::from(rate.denominator.get());
    let frames = preview.frames;
    let same_rate = |a: Rate, b: Rate| {
        u64::from(a.numerator.get()) * u64::from(b.denominator.get())
            == u64::from(b.numerator.get()) * u64::from(a.denominator.get())
    };
    let samples = (u128::from(frames) * d * u128::from(hz)).div_ceil(n);
    if frames == 0
        || frames != master.frames
        || !same_rate(rate, master.frame_rate)
        || preview.sample_rate != master.sample_rate
        || samples > i64::MAX as u128
        || frames > i64::MAX as u64
        || u128::from(hz) * d == n
    {
        return blocked("Incompatible frame counts, rates or sample clocks.");
    }
    let samples = samples as u64;
    let sample_rate = Rate {
        numerator: preview.sample_rate,
        denominator: NonZeroU32::MIN,
    };
    let cues = |report: &TimingReport| {
        let mut video = Vec::new();
        let mut audio = Vec::new();
        for cue in &report.onsets {
            if cancelled() {
                return None;
            }
            let tick = u64::try_from(cue.ticks).ok()?;
            if same_rate(cue.rate, rate) && tick < frames {
                video.push(tick)
            } else if same_rate(cue.rate, sample_rate) && tick < samples {
                audio.push(tick)
            } else {
                return None;
            }
        }
        video.sort_unstable();
        audio.sort_unstable();
        Some((video, audio))
    };
    let (Some((flash, tone)), Some((other_flash, other_tone))) = (cues(preview), cues(master))
    else {
        if cancelled() {
            return Err(CANCELLED);
        }
        return blocked("Unclassified or out-of-range cue.");
    };
    if flash != other_flash {
        return blocked("Video cue boundaries differ.");
    }
    if tone.len() != other_tone.len() {
        return blocked("Audio cue counts differ.");
    }
    let hex = |b: &Digest| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    let open = |r: &FileRecord| -> Result<File, &'static str> {
        if r.bytes == 0
            || !r
                .path
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() == r.bytes)
        {
            return Err("Missing, non-regular or resized input.");
        }
        let mut f = File::open(&r.path).map_err(|_| "Unreadable input.")?;
        let mut hash = Sha256::new();
        let mut buf = [0u8; 65536];
        let mut left = r.bytes;
        while left != 0 {
            if cancelled() {
                return Err("Cancelled.");
            }
            let len = left.min(buf.len() as u64) as usize;
            f.read_exact(&mut buf[..len]).map_err(|_| "Short input.")?;
            hash.update(&buf[..len]);
            left -= len as u64;
        }
        if <Digest>::from(hash.finalize()) != r.sha256 || f.read(&mut buf[..1]).ok() != Some(0) {
            return Err("Input SHA-256 mismatch.");
        }
        f.rewind().map_err(|_| "Input must be seekable.")?;
        Ok(f)
    };
    // CC-42.01–03. Proof is a previous measurement, never a verdict.
    // Compare actual bytes and settings under the same immutable request.
    let mut approved = Vec::new();
    let mut records = Vec::new();
    let mut masks = Vec::<[u64; 6]>::new();
    let mut exact = true;
    let mut pending = Vec::<String>::new();
    let mut test_tone = false;
    for proof in comparisons.iter().filter(|p| p.ticket == "CC-42") {
        let (platform, tag) = match proof.platform {
            Platform::LinuxX64 => (Platform::LinuxX64, "linux-x64"),
            Platform::WindowsX64 => (Platform::WindowsX64, "windows-x64"),
            Platform::MacArm64 => (Platform::MacArm64, "mac-arm64"),
            Platform::MacX64 => (Platform::MacX64, "mac-x64"),
        };
        if proof.build == [0; 32]
            || proof.reviewer.trim().is_empty()
            || proof.record.bytes > 1_048_576
        {
            return blocked("Invalid comparison record.");
        }
        let bytes = open(&proof.record).and_then(|f| {
            serde_json::from_reader::<_, Value>(f.take(proof.record.bytes + 1))
                .map_err(|_| "Invalid measurement JSON.")
        });
        if cancelled() {
            return Err(CANCELLED);
        }
        let Ok(r) = bytes else {
            return blocked("Missing, malformed or changed comparison record.");
        };
        if r["ticket"] != "CC-42"
            || r["build_sha256"] != hex(&proof.build)
            || r["platform"] != tag
            || r["preview"]["sha256"] != hex(&preview.artifact.sha256)
            || r["master"]["sha256"] != hex(&master.artifact.sha256)
        {
            return blocked("Reviewed build or artifact identity mismatch.");
        }
        let a = &r["preview"]["request"];
        let b = &r["master"]["request"];
        if [
            "project_digest",
            "revision",
            "sequence_id",
            "ticks_per_second",
            "start_tick",
            "end_tick",
            "layout_id",
            "source_policy",
            "output_profile",
        ]
        .iter()
        .any(|k| a[*k].is_null() || a[*k] != b[*k])
            || a["source_policy"] != "Original"
            || a["quality"] != "Preview"
            || b["quality"] != "Delivery"
            || !a["project_digest"].as_str().is_some_and(|s| {
                s.len() == 64
                    && s.bytes().all(|v| v.is_ascii_hexdigit())
                    && s.bytes().any(|v| v != b'0')
            })
            || ["sequence_id", "layout_id", "output_profile", "revision"]
                .iter()
                .any(|k| {
                    a[*k].as_u64().is_none()
                        && !a[*k].as_str().is_some_and(|s| s.parse::<u128>().is_ok())
                })
            || ctx.revision.is_some_and(|v| a["revision"] != v)
        {
            return blocked("Render revision, original-source policy, layout or settings differ.");
        }
        let (Some(start), Some(end), Some(clock)) = (
            a["start_tick"].as_i64(),
            a["end_tick"].as_i64(),
            a["ticks_per_second"]
                .as_u64()
                .and_then(|x| u32::try_from(x).ok()),
        ) else {
            return blocked("Invalid render interval.");
        };
        if end <= start
            || clock == 0
            || (i128::from(end) - i128::from(start)) as u128 * n
                != u128::from(frames) * d * u128::from(clock)
        {
            return blocked("Render interval differs from the reports.");
        }
        let (Some(l), Some(h)) = (
            r["preview"]["renderer"].as_str(),
            r["master"]["renderer"].as_str(),
        ) else {
            return blocked("Missing renderer identification.");
        };
        if l.trim().is_empty() || h.trim().is_empty() {
            return blocked("Missing renderer identification.");
        }
        let same = l == h;
        if !records.is_empty() && same != exact {
            return blocked("Conflicting renderer comparisons.");
        }
        exact = same;
        if let Some(zones) = r["masks"].as_array() {
            for zone in zones {
                let Ok(rect) = serde_json::from_value::<[u64; 6]>(zone.clone()) else {
                    return blocked("Invalid protected interval.");
                };
                masks.push(rect);
            }
        } else {
            pending.push("Missing reviewed mask coverage for the render request.".into());
        }
        test_tone |= r["test_tone"] == true;
        records.push(r);
        approved.push(Proof {
            ticket: proof.ticket.clone(),
            build: proof.build,
            platform,
            record: proof.record.clone(),
            reviewer: proof.reviewer.clone(),
        });
    }
    if approved.is_empty() {
        pending.push("No matching reviewed render requests and pre-encode measurements.".into());
    }
    // CC-42.05. Use the CC-38 sibling decoder on an already open original.
    // Reject external references and nested protocols. No command line,
    // executable, filter, URL or file path is taken from measurements.
    let tool = |name: &str| -> Result<PathBuf, Failure> {
        let exe = std::env::current_exe()
            .map_err(|_| UNAVAILABLE)?
            .with_file_name(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        #[cfg(target_os = "linux")]
        let exe = if exe.exists() {
            exe
        } else {
            Path::new("/usr/bin").join(name)
        };
        if exe.is_file() && !exe.is_symlink() {
            Ok(exe)
        } else {
            Err(UNAVAILABLE)
        }
    };
    let probe = tool("ffprobe")?;
    let ffmpeg = tool("ffmpeg")?;
    let command = |program: &Path, file: &mut File| -> Result<Command, Failure> {
        file.rewind().map_err(|_| UNAVAILABLE)?;
        let mut child = Command::new(program);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            child.creation_flags(0x0800_0000);
        }
        child
            .stdin(Stdio::from(file.try_clone().map_err(|_| UNAVAILABLE)?))
            .stderr(Stdio::null())
            .env_remove("FFREPORT")
            .env("OMP_THREAD_LIMIT", "1")
            .env("OMP_WAIT_POLICY", "PASSIVE")
            .args([
                "-v",
                "error",
                "-threads",
                "1",
                "-protocol_whitelist",
                "fd",
                "-f",
                "mov",
                "-enable_drefs",
                "0",
                "-use_absolute_path",
                "0",
            ]);
        Ok(child)
    };
    let mut files = Vec::new();
    let mut profile = None;
    let mut taps = [false; 2];
    let mut lengths = [0u64; 2];
    for (index, report) in [preview, master].into_iter().enumerate() {
        let file = open(&report.artifact);
        if cancelled() {
            return Err(CANCELLED);
        }
        let mut file = match file {
            Ok(f) => f,
            Err(e) => return blocked(e),
        };
        // Count decoded frames and check each presentation instant. Average
        // FPS alone hides a one-frame jump followed by a repeated frame.
        let mut out = tempfile::tempfile().map_err(|_| UNAVAILABLE)?;
        let mut child=command(&probe,&mut file)?
          .args(["-show_entries","frame=media_type,pts,nb_samples:stream=codec_type,codec_name,width,height,pix_fmt,channel_layout,channels,sample_rate,time_base,start_pts,sample_aspect_ratio,color_primaries,color_transfer:stream_side_data=rotation","-of","json","fd:"])
          .stdout(Stdio::from(out.try_clone().map_err(|_|UNAVAILABLE)?)).spawn().map_err(|_|UNAVAILABLE)?;
        let start = Instant::now();
        let limit = 64 * 1024 * 1024;
        loop {
            if !cancelled()
                && start.elapsed() < Duration::from_secs(300)
                && out.metadata().is_ok_and(|s| s.len() <= limit)
            {
                match child.try_wait() {
                    Ok(Some(s)) if s.success() => break,
                    Ok(Some(_)) => {
                        return blocked("Cannot independently probe the video and audio.");
                    }
                    Ok(None) => {
                        thread::sleep(Duration::from_millis(5));
                        continue;
                    }
                    Err(_) => {}
                }
            }
            let _ = child.kill();
            let _ = child.wait();
            return Err(if cancelled() { CANCELLED } else { UNAVAILABLE });
        }
        out.rewind().map_err(|_| UNAVAILABLE)?;
        let Ok(meta) =
            serde_json::from_reader::<_, Value>(std::io::BufReader::new(out.take(limit)))
        else {
            return blocked("Incomplete independent probe.");
        };
        let Some(streams) = meta["streams"].as_array() else {
            return blocked("No streams.");
        };
        let (Some(v), Some(a)) = (
            streams.iter().find(|v| v["codec_type"] == "video"),
            streams.iter().find(|v| v["codec_type"] == "audio"),
        ) else {
            return blocked("Missing video or audio capture.");
        };
        if streams.len() != 2 {
            return blocked("Ambiguous capture streams.");
        }
        let integer = |x: &Value| {
            x.as_u64()
                .and_then(|j| u32::try_from(j).ok())
                .filter(|v| *v > 0)
        };
        let (Some(w), Some(h), Some(c)) = (
            integer(&v["width"]),
            integer(&v["height"]),
            integer(&a["channels"]),
        ) else {
            return blocked("Invalid capture dimensions.");
        };
        if u64::from(w) * u64::from(h) > 8192 * 8192
            || c > 64
            || a["sample_rate"]
                .as_str()
                .and_then(|s| s.parse::<u32>().ok())
                != Some(hz)
        {
            return blocked("Unsupported surface or mismatched audio rate.");
        }
        let p = (
            w as usize,
            h as usize,
            c as usize,
            v["sample_aspect_ratio"]
                .as_str()
                .unwrap_or("1:1")
                .to_owned(),
            a["channel_layout"].clone(),
            v["side_data_list"].clone(),
            v["color_primaries"].clone(),
            v["color_transfer"].clone(),
        );
        if profile.as_ref().is_some_and(|lhs| lhs != &p) {
            return blocked("Resolution, orientation or channel layout differs.");
        }
        profile = Some(p);
        taps[index] = matches!(
            v["codec_name"].as_str(),
            Some("rawvideo" | "qtrle" | "png" | "ffv1")
        ) && matches!(
            v["pix_fmt"].as_str(),
            Some("rgba" | "argb" | "bgra" | "abgr" | "rgb24" | "bgr24" | "gbrp" | "gbrap")
        ) && matches!(a["codec_name"].as_str(), Some("pcm_f32le" | "pcm_f32be"));
        let timebase = |s: &Value| {
            let (u, v) = s["time_base"].as_str()?.split_once('/')?;
            Some((
                u.parse::<NonZeroU32>().ok()?.get() as u128,
                v.parse::<NonZeroU32>().ok()?.get() as u128,
            ))
        };
        let (Some((vn, vd)), Some((an, ad)), Some(points)) =
            (timebase(v), timebase(a), meta["frames"].as_array())
        else {
            return blocked("No presentation timeline.");
        };
        let mut count = 0u64;
        let mut pcm = 0u64;
        for point in points {
            if cancelled() {
                return Err(CANCELLED);
            }
            let Some(pts) = point["pts"].as_u64().map(u128::from) else {
                return blocked("Missing or negative presentation time after codec priming.");
            };
            match point["media_type"].as_str() {
                Some("video") if pts * vn * n == u128::from(count) * vd * d => count += 1,
                Some("audio") if pts * an * u128::from(hz) == u128::from(pcm) * ad => {
                    let Some(k) = integer(&point["nb_samples"]) else {
                        return blocked("Invalid PCM block length.");
                    };
                    pcm += u64::from(k);
                }
                _ => {
                    return blocked("Discontinuous presentation times or different frame cadence.");
                }
            }
        }
        let padding = if a["codec_name"] == "aac" { 1024 } else { 0 };
        if count != frames || pcm < samples || pcm - samples > padding {
            return blocked("Decoded frame count or logical PCM interval differs.");
        }
        lengths[index] = pcm;
        files.push(file);
    }
    let (w, h, channels, ..) = profile.ok_or(UNAVAILABLE)?;
    if masks.iter().any(|&[a, b, x, y, dx, dy]| {
        a >= b
            || b > frames
            || dx == 0
            || dy == 0
            || x >= w as u64
            || y >= h as u64
            || dx > w as u64 - x
            || dy > h as u64 - y
    }) {
        return blocked("Protected interval outside the render surface.");
    }
    let deterministic = taps == [true, true] && exact;
    if taps == [true, true] && tone != other_tone {
        return blocked("Pre-encode audio cue boundaries differ.");
    }
    if !exact {
        // Geometry and tone agreement cannot establish that a device
        // actually ran the requested backend on both sides of the tap.
        pending.push("Confirm the qualified render backends for this comparison.".into());
    }
    if preview.artifact.path == master.artifact.path {
        pending.push("A single capture cannot establish independent render paths.".into());
    }
    if !taps[0] {
        pending.push(
            "Preview is compressed. Supply the uncompressed evaluation for comparison.".into(),
        );
    }
    // CC-42.02, .05. One worker per capture. Drain in lockstep, with
    // reusable buffers, backpressure and a watchdog independent of read().
    // The decoder consumes MP4 skip_samples once. Only trim trailing AAC
    // padding. Do not cross-correlate clips into a false timing match.
    type Compare<'a> = dyn FnMut(u64, &[u8], &[u8]) -> Result<(), &'static str> + Send + 'a;
    let mut stream = |video: bool, compare: &mut Compare<'_>| -> Result<(), &'static str> {
        let mut workers = Vec::new();
        let mut pipes = Vec::new();
        let result = (|| {
            let mut buffers = [Vec::new(), Vec::new()];
            let block = if video {
                w * h * 4
            } else {
                4096 * channels * 4
            };
            for (i, f) in files.iter_mut().enumerate() {
                buffers[i]
                    .try_reserve_exact(block)
                    .map_err(|_| "Insufficient decoder memory.")?;
                buffers[i].resize(block, 0);
                let mut child = command(&ffmpeg, f).map_err(|_| "Missing decoder.")?;
                child.args([
                    "-nostdin",
                    "-xerror",
                    "-filter_threads",
                    "1",
                    "-copyts",
                    "-noautorotate",
                    "-i",
                    "fd:",
                    "-threads",
                    "1",
                    "-dn",
                    "-sn",
                ]);
                if video {
                    child.args([
                        "-map",
                        "0:v:0",
                        "-an",
                        "-fps_mode",
                        "passthrough",
                        "-pix_fmt",
                        "rgba",
                        "-c:v",
                        "rawvideo",
                        "-f",
                        "rawvideo",
                    ]);
                } else {
                    child.args([
                        "-map",
                        "0:a:0",
                        "-vn",
                        "-af",
                        &format!("atrim=start_sample=0:end_sample={samples}"),
                        "-c:a",
                        "pcm_f32le",
                        "-f",
                        "f32le",
                    ]);
                }
                let child = child
                    .arg("pipe:1")
                    .stdout(Stdio::piped())
                    .spawn()
                    .map_err(|_| "Cannot start independent decoder.")?;
                workers.push(child);
                pipes.push(workers[i].stdout.take().ok_or("Missing decoder pipe.")?);
            }
            thread::scope(|scope| {
                let reader = thread::Builder::new()
                    .spawn_scoped(scope, move || {
                        let total = if video { frames } else { samples };
                        let mut offset = 0;
                        while offset < total {
                            if cancelled() {
                                return Err("Cancelled.");
                            }
                            let amount = if video { 1 } else { (total - offset).min(4096) };
                            let size = if video {
                                block
                            } else {
                                amount as usize * channels * 4
                            };
                            for i in 0..2 {
                                pipes[i]
                                    .read_exact(&mut buffers[i][..size])
                                    .map_err(|_| "Short independent decode.")?;
                            }
                            compare(offset, &buffers[0][..size], &buffers[1][..size])?;
                            offset += amount;
                        }
                        if pipes.iter_mut().any(|p| p.read(&mut [0]).ok() != Some(0)) {
                            return Err("Unexpected decoder tail.");
                        }
                        Ok(())
                    })
                    .map_err(|_| "Cannot supervise decoder pipes.")?;
                let start = Instant::now();
                while !reader.is_finished() {
                    if cancelled() || start.elapsed() > Duration::from_secs(300) {
                        for child in &mut workers {
                            let _ = child.kill();
                        }
                        let _ = reader.join();
                        return Err("Decoder interrupted or timed out.");
                    }
                    thread::sleep(Duration::from_millis(5));
                }
                reader.join().map_err(|_| "Interrupted decoder reader.")??;
                for child in &mut workers {
                    loop {
                        if cancelled() || start.elapsed() > Duration::from_secs(300) {
                            return Err("Decoder interrupted or timed out.");
                        }
                        match child.try_wait() {
                            Ok(Some(s)) if s.success() => break,
                            Ok(None) => thread::sleep(Duration::from_millis(5)),
                            _ => return Err("Decoder did not finish successfully."),
                        }
                    }
                }
                Ok(())
            })
        })();
        if result.is_err() {
            for child in &mut workers {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
        result
    };
    let mut video_hash = [Sha256::new(), Sha256::new()];
    let mut audio_hash = [Sha256::new(), Sha256::new()];
    let mut peak = [0f32; 2];
    let mut first = [0f32; 2];
    let mut last = [0f32; 2];
    let mut energies = [vec![0f64; channels], vec![0f64; channels]];
    let mut attests = Vec::new();
    let mut mismatch = None;
    let head = (u128::from(hz) * d).div_ceil(n) as u64;
    let kit: Value =
        serde_json::from_slice(include_bytes!("../../../docs/measurements/CC-05.json"))
            .map_err(|_| UNAVAILABLE)?;
    let fixture = &kit["fixtures"][if w == 1920 { "hd" } else { "4k" }]["included"];
    let lab = [&preview.artifact, &master.artifact]
        .into_iter()
        .any(|f| fixture["decoded"]["sha256"] == hex(&f.sha256));
    if lab {
        if frames != 540 || n != 60 * d || hz != 48000 || flash != [30, 225, 450] || tone.len() != 3
        {
            return blocked("The nine-second fixture requires three flash and three tone cues.");
        }
        test_tone = true;
    }
    let mut detected = [[None; 3]; 2];
    let audio = stream(false, &mut |offset, a, b| {
        for (i, bytes) in [a, b].into_iter().enumerate() {
            audio_hash[i].update(bytes);
            for (k, bin) in bytes.chunks_exact(4).enumerate() {
                let value = f32::from_le_bytes([bin[0], bin[1], bin[2], bin[3]]).abs();
                if !value.is_finite() || value >= 1.0 {
                    return Err("Non-finite or clipped audio sample.");
                }
                peak[i] = peak[i].max(value);
                let tick = offset + (k / channels) as u64;
                if lab {
                    // Calibrated to the two CC-05 reference signals. Detect
                    // the first crossing in each marker's own interval,
                    // independently of the reported onset or the other tap.
                    let marker = usize::from(tick >= 102000) + usize::from(tick >= 270000);
                    if value > 0.045 && detected[i][marker].is_none() {
                        detected[i][marker] = Some(tick)
                    }
                }
                if tick < head {
                    first[i] = first[i].max(value)
                }
                if tick >= samples.saturating_sub(head) {
                    last[i] = last[i].max(value)
                }
                energies[i][k % channels] += f64::from(value).powi(2);
            }
        }
        if deterministic && a != b {
            return Err("Pre-encode CPU PCM mismatch.");
        }
        Ok(())
    });
    if cancelled() {
        return Err(CANCELLED);
    }
    if let Err(e) = audio {
        return blocked(e);
    }
    if lab {
        for (i, markers) in detected.iter().enumerate() {
            for (j, &expected) in [24000u64, 180000, 360000].iter().enumerate() {
                let Some(at) = markers[j] else {
                    return blocked("Missing decoded tone.");
                };
                if at.abs_diff(expected) > 960 {
                    return blocked("Decoded tone exceeds the twenty-millisecond allowance.");
                }
                if (if i == 0 { tone[j] } else { other_tone[j] }) != at {
                    return blocked("Tone report differs from the measured onset.");
                }
            }
        }
    }
    let mut db = 0f64;
    for (&a, &b) in energies[0].iter().zip(&energies[1]) {
        if (a == 0.) != (b == 0.) {
            return blocked("Silent or unexpected audio channel.");
        }
        if a > 0. {
            db = db.max((10. * (b / a).log10()).abs())
        }
    }
    // CC-42.03–06. Geometry uses both directions of the half-contrast
    // contour, not a thumbnail or a sparse grid. An opaque protected
    // region never inherits the one-pixel geometry allowance.
    let mut edges = [0u64; 2];
    let mut contrast = [0u64; 2];
    let mut geometry = 0usize;
    let mut exposure = None;
    let mut covered = 0u128;
    let mut flashes = [Vec::new(), Vec::new()];
    let mut lit = [false; 2];
    if !lab && tone != other_tone {
        return blocked("Decoded audio cue boundaries differ after codec priming.");
    }
    if test_tone && (db > 0.2 || peak.contains(&0.)) {
        return blocked("Missing reference signal or tone delta exceeds 0.2 dB.");
    }
    // Directed nearest-edge distance, computed from the two live frames.
    // No contour lists proportional to the number of glyphs or transitions.
    let luma = |p: &[u8]| {
        ((54 * u32::from(p[0]) + 183 * u32::from(p[1]) + 19 * u32::from(p[2])) >> 8) as u8
    };
    let video = stream(true, &mut |t, a, b| {
        let same = a == b;
        if !same && mismatch.is_none() {
            mismatch = Some(t);
        }
        for &[begin, end, x, y, dx, dy] in &masks {
            if t < begin || t >= end {
                continue;
            }
            for row in y..y + dy {
                let start = (row as usize * w + x as usize) * 4;
                let end = start + 4 * dx as usize;
                if a[start..end] != b[start..end]
                    || a[start..end].chunks_exact(4).any(|p| p[3] != 255)
                {
                    exposure = Some(t);
                    return Err("Unconfirmed or exposed protected pixels.");
                }
                covered += u128::from(dx);
            }
        }
        if !same && deterministic {
            return Err("Pre-encode CPU frame mismatch.");
        }
        let mut stats = (0, 0, false);
        for (i, bytes) in [a, b].into_iter().enumerate() {
            if i == 1 && mismatch.is_none() {
                video_hash[1] = video_hash[0].clone();
            } else {
                video_hash[i].update(bytes);
            }
            if i == 0 || !same {
                let peer = if i == 0 { b } else { a };
                let mut min = 255u8;
                let mut max = 0u8;
                let mut count = 0u64;
                let mut prev_row = bytes;
                for (y, row) in bytes.chunks_exact(w * 4).enumerate() {
                    if cancelled() {
                        return Err("Cancelled.");
                    }
                    let mut prior = false;
                    for (x, p) in row.chunks_exact(4).enumerate() {
                        let level = luma(p);
                        min = min.min(level);
                        max = max.max(level);
                        let side = level >= 128;
                        let horizontal = x != 0 && side != prior;
                        let vertical = y != 0 && side != (luma(&prev_row[x * 4..]) >= 128);
                        prior = side;
                        if horizontal || vertical {
                            count += 1;
                            if same || geometry > 1 {
                                continue;
                            }
                            let near = |x: usize, y: usize| {
                                let z = (y * w + x) * 4;
                                let a = luma(&peer[z..]) >= 128;
                                (horizontal && x > 0 && a != (luma(&peer[z - 4..]) >= 128))
                                    || (vertical && y > 0 && a != (luma(&peer[z - w * 4..]) >= 128))
                            };
                            if near(x, y) {
                                continue;
                            }
                            geometry = 1;
                            if !(y.saturating_sub(1)..=(y + 1).min(h - 1)).any(|r| {
                                (x.saturating_sub(1)..=(x + 1).min(w - 1)).any(|c| near(c, r))
                            }) {
                                geometry = 2;
                            }
                        }
                    }
                    prev_row = row;
                }
                stats = (count, u64::from(max - min), max >= 128);
            }
            if lab {
                if stats.2 && !lit[i] {
                    flashes[i].push(t)
                }
                lit[i] = stats.2;
            }
            contrast[i] += stats.1;
            edges[i] += stats.0;
        }
        Ok(())
    });
    if cancelled() {
        return Err(CANCELLED);
    }
    if let Err(e) = video {
        return match exposure.or(mismatch) {
            Some(t) => blocked(&format!("{e} At frame {t}.")),
            None => blocked(e),
        };
    }
    if lab && (flashes[0] != flash || flashes[1] != flash) {
        return blocked("Decoded flash boundaries differ from the nine-second reference.");
    }
    if geometry > 1 && taps == [true, true] {
        return blocked("An uncompressed edge moved by more than one pixel.");
    }
    let mut offsets = [Vec::new(), Vec::new()];
    for (i, report) in [preview, master].into_iter().enumerate() {
        let cues = if i == 0 { &tone } else { &other_tone };
        if cues.len() == flash.len() {
            for (&f, &s) in flash.iter().zip(cues) {
                let expected = (u128::from(f) * d * u128::from(hz)).div_ceil(n);
                let delta = i128::from(s) - expected as i128;
                if lab && delta.abs() > 960 {
                    return blocked("Decoded audio exceeds the fixture lip-sync allowance.");
                }
                offsets[i].push(delta as i64);
            }
        }
        if lab
            && fixture["decoded"]["sha256"] == hex(&report.artifact.sha256)
            && fixture["tone_samples"] != json!(cues)
        {
            return blocked("Tone onsets do not match the identified fixture.");
        }
        if let Err(e) = open(&report.artifact) {
            if cancelled() {
                return Err(CANCELLED);
            }
            return blocked(e);
        }
        let v = format!("{:x}", video_hash[i].clone().finalize());
        let a = format!("{:x}", audio_hash[i].clone().finalize());
        for r in &records {
            let capture = &r[if i == 0 { "preview" } else { "master" }];
            if capture["frames_sha256"] != v || capture["pcm_sha256"] != a {
                return blocked("Reviewed frame or PCM hash differs from the independent decode.");
            }
        }
        attests.push(json!({"frames_sha256":v,"pcm_sha256":a,"peak":peak[i],"fade_start_peak":first[i],
            "fade_end_peak":last[i],"lip_sync_samples":offsets[i],"decoded_padding":lengths[i]-samples,
            "edge_count":edges[i],"mean_contrast":contrast[i] as f64/frames as f64}));
    }
    if cancelled() {
        return Err(CANCELLED);
    }
    if !taps[1] {
        pending.push(
            "Encoded delivery measured independently. Verify the pre-encode taps separately."
                .into(),
        );
    }
    if geometry > 1 {
        pending.push("Decoded edge deviation exceeds one pixel. Inspect codec effects.".into());
    }
    if pending.is_empty() {
        Ok(Review::Accepted(approved))
    } else {
        pending.push(json!({"ticket":"CC-42","width":w,"height":h,"frames":frames,"samples":samples,
            "preview":attests[0],"master":attests[1],"max_channel_rms_delta_db":db,"first_different_frame":mismatch,
            "edge_pixel_distance_capped_at_two":geometry,"checked_mask_pixels":covered as u64}).to_string());
        Ok(Review::Pending(pending))
    }
}
