//! CC-221 · Validate and atomically publish each destination
//! Assignment: planning/tickets/CC-221.md
//! Prerequisites: CC-42, CC-214

use creator_contracts::{TaskContext, domain::*};

/// CC-221 · Validate and atomically publish each destination
///
/// Protect approved work from failed, cancelled or corrupted media writes.
///
/// Only independently validated output replaces the destination, and an unsuccessful job leaves the last good file intact.
///
/// # Implementation checklist
/// - [ ] `CC-221.01` Freeze the revision, source digests, layout, settings and dependencies per export.
/// - [ ] `CC-221.02` Allocate unique staging paths on the destination volume and keep workers outside the UI process.
/// - [ ] `CC-221.03` Validate decoded duration, frames, PTS, color metadata, audio and caption timing as applicable.
/// - [ ] `CC-221.04` Run independent playback checks and use platform-safe atomic replacement only on success.
/// - [ ] `CC-221.05` Provide cancellation, retry, finished playback and Open folder actions.
/// - [ ] `CC-221.06` Keep failure diagnostics available without exposing private media.
///
/// # Required behavior and failure handling
/// Inject disk loss, invalid timestamps and cancellation into separate exports targeting an existing file. Its original checksum must survive each failure. After success the new file must open from both actions.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn publish_verified_output(
    ctx: &TaskContext,
    staged: &FileRecord,
    expected: &DeliveryProfile,
    destination: &Path,
    duration: Duration,
    channels: u16,
    previous: Option<([u8;32], u64)>,
    threads: usize,
    cache: Option<&mut Vec<u8>>,
    mode: creator_resources::Mode,
    credits: &[u8],
    recheck: &(dyn Fn() -> Result<(), String> + Sync),
    notify: &(dyn Fn(u64, &'static str, u64, u64) + Sync),
) -> Result<PublishedOutput, String> {
    use crate::cc_214::{capture, tool};
    use sha2::{Digest as _,Sha256};
    use std::{fs::{self,File,OpenOptions},io::{BufRead,Read,Write},process::{Command,Stdio},sync::atomic::Ordering,time::Instant};
    let progress = |step, detail| notify(step, detail, 0, 0);
    let check=||if ctx.cancelled.load(Ordering::Acquire){Err("Export cancelled.".to_owned())}else{Ok(())};
    let record=|path:&Path, mut collect:Option<&mut Vec<u8>>|->Result<FileRecord,String>{
        check()?;let meta=path.symlink_metadata().map_err(|_|"An export file is missing.")?;
        if !meta.is_file()||meta.len()==0{return Err("An export file is empty or is not a regular file.".into());}
        #[cfg(unix)] {use std::os::unix::fs::MetadataExt;if meta.nlink()!=1{return Err("Linked export destinations are not supported.".into());}}
        #[cfg(windows)] {use std::os::windows::fs::MetadataExt;if meta.file_attributes()&0x400!=0{return Err("Redirected export destinations are not supported.".into());}}
        let mut file=File::open(path).map_err(|_|"Cannot read the export file.")?;
        let opened=file.metadata().map_err(|_|"Cannot inspect the export file.")?;
        if opened.len()!=meta.len()||opened.modified().ok()!=meta.modified().ok(){return Err("The export file changed while opening.".into());}
        #[cfg(unix)]{use std::os::unix::fs::MetadataExt;if opened.dev()!=meta.dev()||opened.ino()!=meta.ino(){return Err("The export file changed while opening.".into());}}
        let mut hash = Sha256::new();
        let mut buffer = vec![0u8; 256 * 1024];
        let mut bytes = 0u64;
        loop {
            check()?;
            let n = file.read(&mut buffer).map_err(|_| "Cannot validate the export file.")?;
            if n == 0 { break; }
            bytes += n as u64;
            if bytes > meta.len() { return Err("The export file grew during validation.".into()); }
            hash.update(&buffer[..n]);
            // Only collect the final, verified pass into already reserved memory.
            if let Some(data) = collect.as_deref_mut() {
                if bytes > staged.bytes { return Err("The staged output grew during validation.".into()); }
                data.extend_from_slice(&buffer[..n]);
            }
        }
        let after=path.symlink_metadata().map_err(|_|"The export file disappeared.")?;
        if bytes!=meta.len()||after.len()!=meta.len()||after.modified().ok()!=meta.modified().ok(){return Err("The export file changed during validation.".into());}
        #[cfg(unix)]{use std::os::unix::fs::MetadataExt;if after.dev()!=meta.dev()||after.ino()!=meta.ino()||after.ctime()!=meta.ctime()||after.ctime_nsec()!=meta.ctime_nsec(){return Err("The export file changed during validation.".into());}}
        Ok(FileRecord{path:path.to_owned(),sha256:hash.finalize().into(),bytes})
    };
    progress(1, "Flushing the file and checking media");
    // A single destination-volume file is already streamed by the encoder.
    // Overlap writeback with validation. Windows requires a writable handle.
    let flush = || -> Result<(), String> {
        check()?;
        let mut options = OpenOptions::new();
        options.write(true);
        #[cfg(unix)]
        { use std::os::unix::fs::OpenOptionsExt; options.custom_flags(libc::O_NOFOLLOW); }
        #[cfg(windows)]
        { use std::os::windows::fs::OpenOptionsExt; options.custom_flags(0x0020_0000); }
        options.open(&staged.path).and_then(|file| file.sync_all())
            .map_err(|_| "Cannot flush the encoded output.".to_owned())
    };
    let verified = if threads > 1 {
        std::thread::scope(|scope| -> Result<FileRecord, String> {
            let writer = std::thread::Builder::new().name("export-flush".into())
                .spawn_scoped(scope, flush);
            let sources = if threads >= 3 {
                std::thread::Builder::new().name("export-originals".into())
                    .spawn_scoped(scope, recheck).ok()
            } else { None };
            let verified = record(&staged.path, None);
            if let Some(handle) = sources {
                handle.join().map_err(|_| "Original verification stopped.")??;
            } else {
                recheck()?;
            }
            match writer {
                Ok(handle) => handle.join().map_err(|_| "Export writeback stopped.")??,
                Err(_) => flush()?,
            }
            verified
        })?
    } else {
        flush()?;
        recheck()?;
        record(&staged.path, None)?
    };
    if verified.sha256!=staged.sha256||verified.bytes!=staged.bytes{return Err("The staged output no longer matches the encoded file.".into());}
    progress(2, "Checking the destination");
    let parent=destination.parent().ok_or("Choose an output directory.")?.canonicalize().map_err(|_|"Cannot access the output directory.")?;
    let destination=parent.join(destination.file_name().ok_or("Choose an output filename.")?);
    if staged.path==destination{return Err("The staged export must be separate from the destination.".into());}
    let parent_before=parent.symlink_metadata().map_err(|_|"Cannot inspect the output directory.")?;
    let mut lock_name=destination.as_os_str().to_owned();lock_name.push(".writer");
    let lock_path=Path::new(&lock_name);
    let exists=match lock_path.symlink_metadata(){Ok(m) if m.is_file()&&m.len()==0=>true,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>false,_=>return Err("The output writer lock is invalid.".into())};
    let mut options=OpenOptions::new();options.read(true).write(true).create_new(!exists);
    #[cfg(unix)]{use std::os::unix::fs::OpenOptionsExt;options.custom_flags(libc::O_NOFOLLOW);}
    #[cfg(windows)]{use std::os::windows::fs::OpenOptionsExt;options.custom_flags(0x0020_0000);}
    let writer=options.open(lock_path).map_err(|_|"Cannot reserve this output filename.")?;
    writer.try_lock().map_err(|_|"Another export is publishing this destination.")?;
    let locked=writer.metadata().map_err(|_|"Cannot inspect the output writer.")?;
    if !locked.is_file()||locked.len()!=0{return Err("The output writer lock is invalid.".into());}
    #[cfg(unix)]{use std::os::unix::fs::MetadataExt;let named=lock_path.symlink_metadata().map_err(|_|"The output lock disappeared.")?;if locked.nlink()!=1||locked.dev()!=named.dev()||locked.ino()!=named.ino(){return Err("The output writer lock changed.".into());}}
    let current=match destination.symlink_metadata(){Ok(_)=>{let r=record(&destination, None)?;Some((r.sha256,r.bytes))},Err(e) if e.kind()==std::io::ErrorKind::NotFound=>None,Err(_)=>return Err("Cannot inspect the existing destination.".into())};
    if current!=previous{return Err("The destination changed since the export began. Its current contents were kept.".into());}

    // CC-221. Reuse up to eight independent playback reports in this process
    // for byte-identical media with exactly the same delivery contract.
    // Never trust a report on disk. Both file checks, cancellation, locking
    // and guarded publication still run for every destination.
    type Checked = ([u8;32], u64, DeliveryProfile, Duration, u16, Vec<u8>);
    static LAST: std::sync::Mutex<std::collections::VecDeque<Checked>> =
        std::sync::Mutex::new(std::collections::VecDeque::new());
    let prior=LAST.lock().ok().and_then(|slot|{
        slot.iter().find(|(sha,bytes,profile,time,count,_)|
            sha==&verified.sha256 && *bytes==verified.bytes && profile==expected && *time==duration && *count==channels
        ).map(|(_,_,_,_,_,report)|report.clone())
    });
    progress(3, if prior.is_some() { "Checking the saved inspection" } else if expected.audio_codec.is_some() {
        "Verifying video and audio"
    } else { "Verifying video" });
    let inspection=if let Some(report)=prior { report } else {
    // Independently decode the completed file. Container headers alone do
    // not establish frame count, sound decodability or timeline duration.
    let mut probe=Command::new(tool("ffprobe")?);
    probe.args(["-v","error","-show_entries","stream=codec_type,codec_name,width,height,pix_fmt,color_space,color_transfer,color_primaries,color_range,sample_aspect_ratio,avg_frame_rate,sample_rate,channels,channel_layout,time_base,duration:stream_tags=alpha_mode:format=duration,format_name:format_tags=major_brand","-of","json","-protocol_whitelist","fd","-i","fd:"])
        .stdin(Stdio::from(File::open(&staged.path).map_err(|_|"Cannot inspect the staged output.")?));
    let inspection=capture(ctx,probe,256*1024,Duration::from_secs(3600),None)?;
    let mut json:serde_json::Value=serde_json::from_slice(&inspection).map_err(|_|"The output inspection is unreadable.")?;
    let streams=json["streams"].as_array().ok_or("The output has no decodable streams.")?;
    let video=expected.video.as_ref().ok_or("Select a video profile.")?;
    let actual=streams.iter().filter(|s|s["codec_type"]=="video").collect::<Vec<_>>();
    if actual.len()!=1{return Err("The output has an unexpected video-stream inventory.".into());}
    let actual=actual[0];
    // CC-216. Check the muxed result even when a profile passed local preflight.
    if matches!(expected.container.as_str(),"mov"|"webm") {
        let format=&json["format"];
        if !format["format_name"].as_str().is_some_and(|s|s.split(',').any(|c|c==expected.container))
            || (expected.container=="mov" && format["tags"]["major_brand"].as_str().map(str::trim)!=Some("qt"))
            || video.alpha_mode!="opaque"
            || actual["tags"].as_object().is_some_and(|tags|tags.iter().any(|(k,v)|k.eq_ignore_ascii_case("alpha_mode") && v!="0"))
        {return Err("The output container or alpha mode differs from the selected MOV or WebM profile.".into());}
    }
    let rate=actual["avg_frame_rate"].as_str().and_then(|s|s.split_once('/')).and_then(|(n,d)|Some((n.parse::<u64>().ok()?,d.parse::<u64>().ok()?))).ok_or("The output frame rate is unreadable.")?;

    // The approved Duration is rounded to the nearest nanosecond. Remove
    // only that half-tick uncertainty before taking the half-open ceiling.
    let planned_frames=u64::try_from((duration.as_nanos()*2).saturating_sub(1)
        .checked_mul(u128::from(video.fps.numerator.get())).ok_or("Video duration overflow.")?
        .div_ceil(2_000_000_000*u128::from(video.fps.denominator.get())))
        .map_err(|_|"Video frame count overflow.")?;
    if planned_frames==0 || rate.0==0 || rate.1==0 {return Err("The requested video clock or duration is invalid.".into());}
    if actual["pix_fmt"]!="yuv420p" || actual["color_space"]!=video.color_space
        || actual["color_transfer"]!="bt709" || actual["color_primaries"]!="bt709"
        || actual["color_range"]=="pc" || actual["sample_aspect_ratio"].as_str().is_some_and(|sar|sar!="1:1")
    {return Err("The output color, pixel format or pixel shape differs from the approved profile.".into());}
    if actual["width"].as_u64()!=Some(u64::from(video.width))||actual["height"].as_u64()!=Some(u64::from(video.height))
        ||u128::from(rate.0)*u128::from(video.fps.denominator.get())!=u128::from(rate.1)*u128::from(video.fps.numerator.get())
        ||actual["codec_name"]!=video.codec
    {return Err(format!("Output verification mismatch: decoded {}×{}, {}, {}/{} FPS, requested {}×{}, {}, {}/{} FPS, {} frames. The previous destination was kept.",actual["width"],actual["height"],actual["codec_name"],rate.0,rate.1,video.width,video.height,video.codec,video.fps.numerator,video.fps.denominator,planned_frames));}
    let seconds=json["format"]["duration"].as_str().and_then(|s|s.parse::<f64>().ok()).ok_or("The output duration is unreadable.")?;
    let tolerance=(2.*f64::from(video.fps.denominator.get())/f64::from(video.fps.numerator.get())).max(0.10);
    if !seconds.is_finite()||(seconds-duration.as_secs_f64()).abs()>tolerance{return Err("The encoded duration differs from the approved project interval.".into());}
    let audio=streams.iter().filter(|s|s["codec_type"]=="audio").collect::<Vec<_>>();
    if streams.len()!=1+audio.len(){return Err("The export contains an unexpected subtitle or data stream.".into());}
    if let Some(codec)=&expected.audio_codec {
        if audio.len()!=1||audio[0]["codec_name"]!=*codec||audio[0]["channels"].as_u64()!=Some(u64::from(channels))
            ||(matches!(expected.container.as_str(),"mov"|"webm")
                && audio[0]["channel_layout"].as_str().is_some_and(|layout|
                    !matches!((channels,layout),(1,"mono")|(2,"stereo")|(_,"unknown"))))
            ||audio[0]["sample_rate"].as_str().and_then(|s|s.parse::<u32>().ok())!=expected.audio_rate.map(NonZeroU32::get)
        {return Err("The decoded audio does not match the requested codec, sample rate or channels.".into());}
    } else if !audio.is_empty(){return Err("The output unexpectedly contains audio.".into());}
    // CC-221.03–04. Header duration can conceal truncated audio. Decode all
    // selected samples with strict error handling, then measure actual audio
    // frames as a bounded stream instead of trusting the container endpoint.
    // CC-221.03. Count frames from the strict passthrough decode itself.
    // A separate header count can miss decoder failures and doubles video work.
    let parallel=threads>=3 && expected.audio_codec.is_some();
    // CC-221.03–04. For large CFR H.264 exports, split the independent
    // playback check at a real sync sample. Each decoder has its own handle.
    // Never divide the actual output bitstream or skip inter-frame dependencies.
    let apple = cfg!(all(target_os = "macos", target_arch = "aarch64"));
    let nvidia = cfg!(target_os = "linux") && Path::new("/dev/nvidiactl").exists()
        || cfg!(target_os = "windows")
            && std::env::var_os("SystemRoot")
                .is_some_and(|dir| Path::new(&dir).join("System32/nvcuda.dll").is_file());
    // CC-221.03. Inspect every presentation slot, including CPU-only and
    // short jobs. B pictures arrive out of order. Keep only the outstanding
    // reorder window instead of allocating a bitmap for the whole movie.
    let (num, den) = actual["time_base"].as_str().and_then(|s|s.split_once('/'))
        .and_then(|(n,d)|Some((n.parse::<u32>().ok()?,d.parse::<u32>().ok()?)))
        .filter(|(n,d)|*n>0 && *d>0).ok_or("The video clock is invalid.")?;
    let scale = u128::from(num)*u128::from(video.fps.numerator.get());
    let ticks = u128::from(den)*u128::from(video.fps.denominator.get());
    if scale > ticks {return Err("The video clock cannot represent the requested frame rate.".into());}
    let can_split = mode != creator_resources::Mode::Cpu && (apple || nvidia)
        && threads >= 6 && video.codec == "h264" && expected.container == "mp4"
        && video.width >= 1920 && video.height >= 1080 && planned_frames >= 600
        && ticks % scale == 0;
    progress(3, "Checking video timestamps");
    let mut packets = Command::new(tool("ffprobe")?);
    packets.stdin(Stdio::from(File::open(&staged.path).map_err(|_|"Cannot inspect video timing.")?))
        .args(["-v","error","-threads","1","-protocol_whitelist","fd","-select_streams","v:0",
            "-show_entries","packet=pts,duration,flags","-of","compact=p=0:nk=0","-i","fd:"])
        .stdout(Stdio::piped()).stderr(Stdio::null()).env_remove("FFREPORT");
    #[cfg(windows)] { use std::os::windows::process::CommandExt; packets.creation_flags(0x0800_0000); }
    let mut child=packets.spawn().map_err(|_|"Cannot start the video timing check.")?;
    let pipe=child.stdout.take().ok_or("The video timing inspector returned no stream.")?;
    // CC-06.03. Watch for stalled inspection without capping the length of a valid file.
    let advanced = std::sync::atomic::AtomicU64::new(0);
    let split = std::thread::scope(|scope| -> Result<Option<(u64,String)>,String> {
        let advanced = &advanced;
        let reader=scope.spawn(move || -> Result<Option<u64>,String> {
            let mut input=std::io::BufReader::new(pipe);
            let mut line=String::new();
            let mut pending=std::collections::BTreeSet::new();
            let mut next=0u64;
            let mut boundary=None;
            let mut first=None;
            let target=planned_frames/2 + planned_frames/20;
            loop {
                check()?;
                line.clear();
                if Read::take(&mut input,4097).read_line(&mut line).map_err(|_|"Cannot read video timing.")? == 0 {break;}
                if line.len()>4096 {return Err("Invalid video timestamp record.".into());}
                if line.trim().is_empty() {continue;}
                let field=|key:&str|line.trim().split('|').find_map(|v|v.strip_prefix(key));
                let pts=field("pts=").and_then(|s|s.parse::<u64>().ok()).ok_or("Missing video presentation timestamp.")?;
                // WebM can shift the entire timeline for Opus pre-skip.
                let origin=*first.get_or_insert(pts);
                if origin != 0 && !(expected.container=="webm" && expected.audio_codec.as_deref()==Some("opus")
                    && u128::from(origin)*u128::from(num)*1000 <= 8*u128::from(den)) {
                    return Err("Video does not begin at the approved start.".into());
                }
                let t=u128::from(pts.checked_sub(origin).ok_or("Invalid video timestamp.")?)*scale;
                let ordinal=(t+ticks/2)/ticks;
                let frame=u64::try_from(ordinal).map_err(|_|"Video time overflow.")?;
                // Subtracting two separately rounded WebM timestamps can
                // introduce just under one clock tick of rounding error.
                let tolerance = if origin != 0 && ticks % scale != 0 {scale - 1} else {scale/2};
                if t.abs_diff(ordinal*ticks)>tolerance || frame>=planned_frames || frame<next
                    || !pending.insert(frame) || pending.len()>256 {
                    return Err(format!("Missing, repeated or off-clock picture near frame {next}. The previous file was kept."));
                }
                if let Some(value)=field("duration=").filter(|s|*s!="N/A") {
                    let length=value.parse::<u64>().map_err(|_|"Invalid video frame duration.")?;
                    if length==0 || (u128::from(length)*scale).abs_diff(ticks)>=scale {
                        return Err(format!("Unexpected duration for video frame {frame}."));
                    }
                }
                while pending.remove(&next) {next+=1;}
                advanced.store(next, Ordering::Relaxed);
                if can_split && field("flags=").is_some_and(|s|s.starts_with('K'))
                    && frame.abs_diff(target)<=planned_frames/8
                    && boundary.is_none_or(|old:u64|old.abs_diff(target)>frame.abs_diff(target)) {
                    boundary=Some(frame);
                }
            }
            if next!=planned_frames || !pending.is_empty() {
                return Err(format!("Video ends at frame {next}, expected {planned_frames} frames."));
            }
            Ok(boundary)
        });
        let mut last = 0;
        let mut began = Instant::now();
        let status=loop {
            let current = advanced.load(Ordering::Relaxed);
            if current != last { last = current; began = Instant::now(); }
            if ctx.cancelled.load(Ordering::Acquire) || began.elapsed()>Duration::from_secs(3600) {
                let _=child.kill(); let _=child.wait(); check()?;
                return Err("Video timestamp inspection timed out.".into());
            }
            match child.try_wait() {
                Ok(Some(status))=>break status,
                Ok(None)=>std::thread::sleep(Duration::from_millis(10)),
                Err(_)=>{let _=child.kill();let _=child.wait();return Err("Cannot monitor video timing.".into());}
            }
        };
        let boundary=reader.join().map_err(|_|"Video timestamp inspection stopped.")??;
        if !status.success(){return Err("Video timestamp inspection failed.".into());}
        Ok(boundary.map(|frame|{
            let at=frame as f64*f64::from(video.fps.denominator.get())/f64::from(video.fps.numerator.get());
            (frame,format!("{at:.9}"))
        }))
    })?;
    check()?;
    let video_check = || -> Result<u64, String> {
        let counters = std::sync::Mutex::new([0u64; 2]);
        let decode_part = |range: Option<(&str, bool)>| -> Result<u64, String> {
            check()?;
            let device = range.is_some_and(|(_, tail)| tail);
            let team = if device {
                1
            } else {
                threads
                    .saturating_sub(usize::from(parallel) + usize::from(range.is_some()))
                    .clamp(1, 10)
            }
            .to_string();
            let mut decode = Command::new(tool("ffmpeg")?);
            decode
                .env("OMP_THREAD_LIMIT", &team)
                .env("OMP_NUM_THREADS", &team)
                .env("OMP_SCHEDULE", "static")
                .env("OMP_MAX_ACTIVE_LEVELS", "1")
                .args([
                    "-nostdin",
                    "-hide_banner",
                    "-v",
                    "repeat+info",
                    "-xerror",
                    "-err_detect",
                    "explode",
                    "-threads",
                    &team,
                    "-filter_threads",
                    "1",
                    "-nostats",
                    "-stats_period",
                    "0.2",
                    "-progress",
                    "pipe:1",
                ]);
            if let Some((at, true)) = range {
                if apple {
                    decode.args([
                        "-hwaccel",
                        "videotoolbox",
                        "-hwaccel_output_format",
                        "videotoolbox_vld",
                    ]);
                } else {
                    decode.args([
                        "-hwaccel",
                        "cuda",
                        "-hwaccel_output_format",
                        "cuda",
                        "-extra_hw_frames",
                        "10",
                    ]);
                }
                decode.args(["-ss", at]);
            }
            decode.args(["-protocol_whitelist", "fd", "-i", "fd:"]);
            if let Some((at, false)) = range {
                decode.args(["-to", at]);
            }
            decode
                .args([
                    "-map",
                    "0:v:0",
                    "-map",
                    "0:a:0?",
                    "-vf",
                    "showinfo=checksum=0",
                    "-threads",
                    "1",
                    "-fps_mode",
                    "passthrough",
                    "-f",
                    "null",
                    "-",
                ])
                .stdin(Stdio::from(
                    File::open(&staged.path).map_err(|_| "Cannot decode the staged output.")?,
                ));
            let report = |n| {
                if let Ok(mut counts) = counters.lock() {
                    counts[usize::from(device)] = n;
                    let label = if range.is_none() {
                        "Checking video · CPU"
                    } else if counts[1] == 0 {
                        "Checking video · CPU"
                    } else if apple {
                        "Checking video · CPU + VideoToolbox"
                    } else {
                        "Checking video · CPU + NVDEC"
                    };
                    notify(3, label, counts[0].saturating_add(counts[1]), planned_frames);
                }
            };
            let decoded = capture(ctx, decode, 65536, Duration::from_secs(3600), Some((&report, Some(&video.color_space))))
                .map_err(|error| format!("Strict output decoding failed: {error}"))?;
            String::from_utf8_lossy(&decoded)
                .trim()
                .strip_prefix("frame=")
                .and_then(|s| s.trim().parse().ok())
                .ok_or_else(|| "The decoded frame count is unavailable.".into())
        };
        if let Some((boundary, at)) = &split {
            let (head, tail) = rayon::join(
                || decode_part(Some((at, false))),
                || decode_part(Some((at, true))),
            );
            if matches!((head,tail), (Ok(a),Ok(b)) if a == *boundary && b == planned_frames - boundary) {
                return Ok(planned_frames);
            }
            check()?;
            progress(3, "Retrying the full check on CPU");
            *counters.lock().map_err(|_| "Cannot reset export progress.")? = [0; 2];
        }
        decode_part(None)
    };
    let audio_check=||->Result<(),String>{
    if expected.audio_codec.is_some(){
        let sample_rate=f64::from(expected.audio_rate.ok_or("Missing expected audio rate.")?.get());
        let clock_tick=audio[0]["time_base"].as_str().and_then(|value|value.split_once('/')).and_then(|(n,d)|{
            let n=n.parse::<f64>().ok()?;let d=d.parse::<f64>().ok()?;
            (n.is_finite()&&d.is_finite()&&n>0.&&d>0.).then_some(n/d)
        }).ok_or("The decoded audio clock is invalid.")?;
        let rounding=clock_tick+2./sample_rate;
        let mut command=Command::new(tool("ffprobe")?);
        command.args(["-v","error","-threads","1","-protocol_whitelist","fd","-select_streams","a:0","-show_frames","-show_entries","frame=best_effort_timestamp_time,nb_samples","-of","compact=p=0:nk=0","-i","fd:"])
            .stdin(Stdio::from(File::open(&staged.path).map_err(|_|"Cannot inspect decoded audio.")?))
            .stdout(Stdio::piped()).stderr(Stdio::null()).env_remove("FFREPORT");
        #[cfg(windows)]{use std::os::windows::process::CommandExt;command.creation_flags(0x0800_0000);}
        let mut child=command.spawn().map_err(|_|"Cannot start decoded audio inspection.")?;
        let pipe=child.stdout.take().ok_or("The audio inspector returned no stream.")?;
        // CC-06.03. Watch for stalled inspection without capping the length of a valid file.
        let advanced = std::sync::atomic::AtomicU64::new(0);
        let (first,last,samples,largest)=std::thread::scope(|scope|->Result<(f64,f64,u64,u64),String>{
            let advanced = &advanced;
            let reader=scope.spawn(move ||->Result<(f64,f64,u64,u64),String>{
                let mut reader=std::io::BufReader::new(pipe);let mut first=None;let mut last=None;let mut samples=0u64;let mut largest=0u64;
                loop{
                    check()?;let mut line=String::new();
                    if Read::take(&mut reader,4097).read_line(&mut line).map_err(|_|"Cannot read decoded audio timing.")?==0{break;}
                    if line.len()>4096{return Err("The decoded audio response exceeds its bound.".into());}
                    if line.trim().is_empty(){continue;}
                    let field=|name:&str|line.trim().split('|').find_map(|part|part.strip_prefix(name));
                    let pts=field("best_effort_timestamp_time=").and_then(|value|value.parse::<f64>().ok()).filter(|value|value.is_finite()).ok_or("A decoded audio frame has no valid timestamp.")?;
                    let count=field("nb_samples=").and_then(|value|value.parse::<u64>().ok()).filter(|count|*count>0).ok_or("A decoded audio frame has no samples.")?;
                    let end=pts+count as f64/sample_rate;
                    if !end.is_finite()||last.is_some_and(|previous:f64|(pts-previous).abs()>rounding){return Err("The decoded audio contains a discontinuity or invalid timing.".into());}
                    first.get_or_insert(pts);last=Some(end);samples=samples.checked_add(count).ok_or("Decoded audio length overflow.")?;largest=largest.max(count);
                    advanced.store(samples, Ordering::Relaxed);
                }
                Ok((first.ok_or("The output has no decoded audio.")?,last.ok_or("The output has no decoded audio.")?,samples,largest))
            });
            let mut last = 0;
            let mut began = Instant::now();
            let status=loop {
                let current = advanced.load(Ordering::Relaxed);
                if current != last { last = current; began = Instant::now(); }
                if ctx.cancelled.load(Ordering::Acquire) || began.elapsed()>Duration::from_secs(3600){let _=child.kill();let _=child.wait();break Err("Audio validation cancelled or exceeded its time limit.".to_owned());}
                match child.try_wait(){Ok(Some(status))=>break if status.success(){Ok(())}else{Err("Independent decoded audio inspection failed.".into())},Ok(None)=>std::thread::sleep(Duration::from_millis(20)),Err(_)=>{let _=child.kill();let _=child.wait();break Err("Cannot monitor decoded audio inspection.".into());}}
            };
            let coverage=reader.join().map_err(|_|"Decoded audio inspection stopped.")??;status?;Ok(coverage)
        })?;
        let padding=(2.*largest as f64/sample_rate+rounding).max(0.002);
        if first.abs()>padding||(last-duration.as_secs_f64()).abs()>padding
            ||(samples as f64/sample_rate-duration.as_secs_f64()).abs()>padding*2.
        {return Err("Decoded audio does not cover the approved project interval. The previous destination was kept.".into());}
    }
        Ok(())
    };
    let frame_count=if parallel || split.is_some() {
        let pool=rayon::ThreadPoolBuilder::new().num_threads(2 + usize::from(parallel && split.is_some())).build().map_err(|_|"Cannot reserve validation workers.")?;
        let (video_result,audio_result)=pool.install(||rayon::join(video_check,audio_check));
        audio_result?;
        video_result?
    }else{
        let count=video_check()?;
        audio_check()?;
        count
    };
    if frame_count!=planned_frames {
        return Err(format!("Decoded {frame_count} frames, expected {planned_frames}. The previous destination was kept."));
    }
    json["streams"].as_array_mut().unwrap().iter_mut().find(|s|s["codec_type"]=="video").unwrap()["nb_read_frames"]=frame_count.to_string().into();
    serde_json::to_vec_pretty(&json).map_err(|_|"Cannot serialize the independent inspection.")?
    };
    progress(4, "Checking the final file");
    // CC-221. A sandbox's private working directory can be on a different
    // volume. Only cross that boundary in the parent, before the final hash,
    // directory and replacement checks. Preserve the rename fast path.
    #[cfg(target_os = "macos")]
    let copied = {
        use std::os::unix::fs::MetadataExt;
        use std::os::unix::fs::OpenOptionsExt;
        let meta = staged.path.symlink_metadata().map_err(|_| "Cannot inspect the verified export.")?;
        if !meta.is_file() || meta.nlink() != 1 || meta.len() != staged.bytes {
            return Err("The verified export changed during publication.".into());
        }
        if meta.dev() == parent_before.dev() {
            None
        } else {
            let mut input = File::options().read(true).custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
                .open(&staged.path).map_err(|_| "Cannot read the verified export.")?;
            let opened = input.metadata().map_err(|_| "Cannot inspect the verified export.")?;
            if opened.dev() != meta.dev() || opened.ino() != meta.ino() {
                return Err("The verified export changed while opening.".into());
            }
            let mut output = tempfile::NamedTempFile::new_in(&parent)
                .map_err(|_| "Cannot stage the verified export in the selected folder.")?;
            let mut buffer = vec![0; 1024 * 1024];
            let mut remaining = staged.bytes;
            while remaining > 0 {
                check()?;
                let n = remaining.min(buffer.len() as u64) as usize;
                input.read_exact(&mut buffer[..n]).map_err(|_| "Cannot read the verified export.")?;
                output.write_all(&buffer[..n]).map_err(|_| "Cannot write the verified export.")?;
                remaining -= n as u64;
            }
            output.as_file().sync_all().map_err(|_| "Cannot flush the verified export.")?;
            Some(output.into_temp_path())
        }
    };
    #[cfg(not(target_os = "macos"))]
    let copied: Option<tempfile::TempPath> = None;
    let final_record=record(copied.as_deref().unwrap_or(&staged.path), cache)?;
    if final_record.sha256!=staged.sha256{return Err("The output changed after independent decoding.".into());}
    // CC-07.10 / CC-221.01–04. Bind attribution to these exact bytes.
    // A replacement export must never overwrite another revision's credits.
    let companion = if credits.is_empty() {
        None
    } else {
        progress(4, "Preparing asset credits");
        let video_hash = staged.sha256.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let header = format!("Asset credits\nMedia SHA-256  {video_hash}\n\n");
        let hash = Sha256::new().chain_update(header.as_bytes()).chain_update(credits).finalize();
        let mut name = destination.as_os_str().to_owned();
        name.push(format!(".credits-{:.12x}.txt", hash));
        let path = PathBuf::from(name);
        let mut file = tempfile::NamedTempFile::new_in(&parent)
            .map_err(|_| "Cannot stage the asset credits in the output folder.")?;
        file.write_all(header.as_bytes()).and_then(|_| file.write_all(credits))
            .and_then(|_| file.as_file().sync_all())
            .map_err(|_| "Cannot save the asset credits. Check available disk space.")?;
        let written = record(file.path(), None)?;
        if written.sha256 != <[u8; 32]>::from(hash) {
            return Err("The staged asset credits failed verification.".into());
        }
        Some((file, path, written))
    };
    check()?;
    let after=parent.symlink_metadata().map_err(|_|"The output directory disappeared.")?;
    #[cfg(unix)]{use std::os::unix::fs::MetadataExt;if parent_before.dev()!=after.dev()||parent_before.ino()!=after.ino(){return Err("The output directory changed.".into());}}
    #[cfg(windows)]{use std::os::windows::fs::MetadataExt;if parent_before.creation_time()!=after.creation_time()||after.file_attributes()&0x400!=0{return Err("The output directory changed.".into());}}
    let current=match destination.symlink_metadata(){Ok(_)=>{let r=record(&destination, None)?;Some((r.sha256,r.bytes))},Err(e) if e.kind()==std::io::ErrorKind::NotFound=>None,Err(_)=>return Err("Cannot inspect the existing destination.".into())};
    if current!=previous{return Err("The destination changed during validation. Nothing was replaced.".into());}
    progress(5, "Saving the verification report");
    let reports=parent.join(".ccpro-export-inspections");fs::create_dir_all(&reports).map_err(|_|"Cannot preserve the output inspection record.")?;
    if !reports.symlink_metadata().map_err(|_|"Cannot inspect the report folder.")?.is_dir(){return Err("The report directory is not a regular directory.".into());}
    let report_path=reports.join(format!("{}.json",staged.sha256.iter().map(|b|format!("{b:02x}")).collect::<String>()));
    let mut report=tempfile::NamedTempFile::new_in(&reports).map_err(|_|"Cannot stage the inspection record.")?;
    report.write_all(&inspection).map_err(|_|"Cannot write the inspection record.")?;report.as_file().sync_all().map_err(|_|"Cannot flush the inspection record.")?;
    report.persist(&report_path).map_err(|_|"Cannot preserve the inspection record.")?;
    let inspection_record=record(&report_path, None)?;
    progress(6, "Finishing the file");
    check()?;
    let staged_path = match copied {
        Some(path) => path,
        None => tempfile::TempPath::try_from_path(&staged.path).map_err(|_|"Cannot publish the approved output.")?,
    };
    let mut created = None;
    if let Some((file, path, written)) = companion {
        match file.persist_noclobber(&path) {
            Ok(handle) => created = Some((path, handle)),
            Err(error) if error.error.kind() == std::io::ErrorKind::AlreadyExists => {
                let prior = record(&path, None)?;
                if prior.bytes != written.bytes || prior.sha256 != written.sha256 {
                    return Err("The credits filename is in use. Choose another output filename.".into());
                }
            }
            Err(_) => return Err("Cannot publish the asset credits. The previous video was kept.".into()),
        }
    }
    let published = check().and_then(|_| {
        if previous.is_some() {
            staged_path.persist(&destination).map_err(|_| "Cannot replace the output. The previous file was kept.".to_owned())
        } else {
            staged_path.persist_noclobber(&destination).map_err(|_| "The output filename is now in use. Nothing was overwritten.".to_owned())
        }
    });
    if let Err(error) = published {
        // Only roll back a new file we still own, never a reused companion.
        if let Some((path, file)) = created
            && let (Ok(ours), Ok(named)) = (same_file::Handle::from_file(file), same_file::Handle::from_path(&path))
            && ours == named
        {
            let _ = fs::remove_file(path);
        }
        return Err(error);
    }
    // Publication is the commit point: a late cancellation cannot undo a valid file.
    #[cfg(unix)] {let _=File::open(&parent).and_then(|dir|dir.sync_all());}
    if let Ok(mut slot)=LAST.lock() {
        slot.retain(|(sha, ..)| *sha != verified.sha256);
        slot.truncate(7);
        slot.push_front((verified.sha256, verified.bytes, expected.clone(), duration, channels, inspection));
    }
    Ok(PublishedOutput{file:FileRecord{path:destination,sha256:staged.sha256,bytes:staged.bytes},profile:expected.clone(),inspection:inspection_record})
}
