//! CC-43 · Generate time-indexed proxies and optimized media
//! Assignment: planning/tickets/CC-43.md
//! Prerequisites: CC-34, CC-39

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-43 · Generate time-indexed proxies and optimized media
///
/// Create background, seek-friendly derivatives while retaining original source PTS and identity for accurate edits.
///
/// Changing preview quality preserves the current source moment and export always uses originals.
///
/// # Implementation checklist
/// - [ ] `CC-43.01` Key each proxy by digest, stream, orientation, time base, color and preset.
/// - [ ] `CC-43.02` Build in cancellable chunks and publish verified ranges.
/// - [ ] `CC-43.03` Map each proxy frame to its original presentation timestamp and duplicate occurrence.
/// - [ ] `CC-43.04` Allow original and proxy switching with a stable playhead.
/// - [ ] `CC-43.05` Regenerate invalid or missing derivatives without touching originals.
/// - [ ] `CC-43.06` Disallow proxy substitution at final delivery.
/// - [ ] `CC-43.07` Select a proxy preset from measured source cost, display needs, storage and decoder availability. Explain overrides and retain a manual choice.
///
/// # Required behavior and failure handling
/// Switch repeatedly on a variable-rate capture with duplicate images and rotation. Delete the proxy cache and regenerate offline. Remove the original and verify final render requests relinking.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// CC-43.01–07. Run on an admitted background worker with an independently
/// opened original and an application-owned cache directory. Never derive an
/// access grant from a document path. The selected stream uses its original
/// clock. Each (proxy, original) pair describes one displayed occurrence in
/// order, including ties. The derivative clock labels frames, not edit time.
/// Only this video tap changes. Sound and delivery retain the original grant.
/// A manual MJPEG or ProRes choice is immutable. Auto uses measured decode
/// profiles for this device and reports its decision to the caller.
///
/// CC-43.01–07. Use a rotated VFR recording with a deliberate gap.
/// Synthetic decoder observations exercise selection, not hardware claims.
///
/// ```rust
/// # #[cfg(target_os="linux")]
/// # {
/// use creator_contracts::{TaskContext,Failure,domain::*};
/// use creator_media::cc_043::build_indexed_proxy as build;
/// use sha2::{Sha256,Digest as _};
/// use std::{fs::{self,File},process::Command};
/// let tmp=tempfile::tempdir().unwrap();
/// let flat=tmp.path().join("flat.mov");
/// let path=tmp.path().join("rotated.mov");
/// let cache=tmp.path().join("cache");
/// assert!(Command::new("/usr/bin/ffmpeg").args(["-nostdin","-v","error","-f","lavfi","-i",
///     "testsrc2=s=192x96:r=10:d=3","-vf","select=not(eq(n\\,2))","-c:v","mpeg4","-threads","1",
///     "-fps_mode","vfr","-video_track_timescale","1000"]).arg(&flat).status().unwrap().success());
/// assert!(Command::new("/usr/bin/ffmpeg").args(["-nostdin","-v","error","-display_rotation:v:0","90",
///     "-i"]).arg(&flat).args(["-c","copy","-video_track_timescale","1000"]).arg(&path)
///     .status().unwrap().success());
/// let raw=fs::read(&path).unwrap();
/// let sha256=Sha256::digest(&raw).into();
/// let hz=|v|Rate{numerator:NonZeroU32::new(v).unwrap(),denominator:NonZeroU32::MIN};
/// let source=MediaSource{display_name:None,id:SourceId(sha256),sampled_sha256:None,metadata:None,
///     original:FileRecord{path:path.clone(),sha256,bytes:raw.len() as u64},
///     streams:vec![StreamDescriptor{index:0,time_base:hz(1000),device:None,geometry:None,codec:"mpeg4".into()}]};
/// let auto=VideoProfile{width:128,height:64,fps:hz(10),pixel_aspect:hz(1),
///     codec:"auto".into(),color_space:"preserve".into(),alpha_mode:"opaque".into()};
/// let preset=|w,c:&str|VideoProfile{width:w,height:w/2,codec:c.into(),..auto.clone()};
/// let probe=|w,c,ns|Capability{adapter:"synthetic".into(),stage:Stage::Decode,backend:Backend::Cpu,
///     profile:preset(w,c),median_ns:Some(ns),headroom_ok:true,status:ProbeStatus::Measured};
/// let costs=[probe(192,"mpeg4",100),probe(128,"prores",120),probe(96,"mjpeg",40)];
/// let budget=ResourceBudget{threads:1,scratch_bytes:8<<20,ram_bytes:16<<20,..Default::default()};
/// let ctx=TaskContext::default();
/// let run=|spec:&VideoProfile,info:&[Capability],reason:&mut String|build(&ctx,&source,spec,&cache,
///     (&mut File::open(&path).unwrap(),0),&budget,info,reason);
/// let mut why=String::new();
/// assert!(matches!(run(&auto,&[],&mut why),Err(Failure::Unavailable("CC-43"))));
/// let map=run(&auto,&costs,&mut why).unwrap();
/// assert!(why.contains("mjpeg 96×48"));
/// assert_eq!(map.timestamps.len(),29);
/// assert_eq!((map.timestamps[2].0.ticks,map.timestamps[2].1.ticks),(2,300));
/// let encoded=fs::read(&map.proxy.path).unwrap();
/// assert_eq!(encoded.windows(4).filter(|w|*w==b"moof").count(),3);
/// let manual=preset(96,"mjpeg");
/// assert!(run(&manual,&[],&mut why).unwrap().proxy==map.proxy && why.contains("Reused"));
/// fs::write(&map.proxy.path,vec![0;encoded.len()]).unwrap();
/// assert!(run(&manual,&[],&mut why).unwrap().proxy==map.proxy && !why.contains("Reused"));
/// fs::remove_dir_all(&cache).unwrap();
/// assert!(run(&manual,&[],&mut why).unwrap().timestamps==map.timestamps);
/// assert_eq!(fs::read(&path).unwrap(),raw);
/// ctx.cancelled.store(true,std::sync::atomic::Ordering::Release);
/// assert!(matches!(run(&manual,&[],&mut why),Err(Failure::Cancelled("CC-43"))));
/// # }
/// ```
pub fn build_indexed_proxy(
    ctx: &TaskContext,
    source: &MediaSource,
    profile: &VideoProfile,
    cache: &Path,
    grant: (&mut std::fs::File, u32),
    budget: &ResourceBudget,
    measurements: &[Capability],
    explanation: &mut String,
) -> Result<ProxyIndex, Failure> {
    use sha2::{Digest as _, Sha256};
    use std::{
        env,
        fs::{self, File},
        io::{BufRead, BufReader, Read, Seek, Write},
        process::{Command, Stdio},
        sync::atomic::Ordering,
        thread,
    };
    const INVALID: Failure = Failure::Invalid("CC-43");
    const UNAVAILABLE: Failure = Failure::Unavailable("CC-43");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-43"))
        } else {
            Ok(())
        }
    };
    check()?;
    explanation.clear();
    let (original, index) = grant;
    let mut streams = source.streams.iter().filter(|s| s.index == index);
    let selected = streams.next().ok_or(INVALID)?;
    let rate = selected.time_base;
    if streams.next().is_some()
        || source.original.bytes == 0
        || profile.width < 2
        || profile.height < 2
        || selected.codec.is_empty()
        || profile.fps.numerator.get() > i32::MAX as u32
        || profile.fps.denominator.get() > i32::MAX as u32
    {
        return Err(INVALID);
    }
    if budget.threads == 0 || budget.ram_bytes < 65536 {
        return Err(UNAVAILABLE);
    }
    let snapshot = original.metadata().map_err(|_| UNAVAILABLE)?;
    if !snapshot.is_file() || snapshot.len() != source.original.bytes {
        return Err(INVALID);
    }
    let stable = || {
        check()?;
        let now = original.metadata().map_err(|_| UNAVAILABLE)?;
        if now.len() != snapshot.len()
            || now.modified().map_err(|_| UNAVAILABLE)?
                != snapshot.modified().map_err(|_| UNAVAILABLE)?
        {
            return Err(INVALID);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if now.nlink() == 0
                || (now.ctime(), now.ctime_nsec()) != (snapshot.ctime(), snapshot.ctime_nsec())
            {
                return Err(INVALID);
            }
        }
        Ok(())
    };
    let hash = |mut input: &File| -> Result<Digest, Failure> {
        input.rewind().map_err(|_| UNAVAILABLE)?;
        let mut h = Sha256::new();
        let mut block = [0; 65536];
        let mut left = input.metadata().map_err(|_| UNAVAILABLE)?.len();
        while left > 0 {
            check()?;
            let n = left.min(block.len() as u64) as usize;
            input.read_exact(&mut block[..n]).map_err(|_| UNAVAILABLE)?;
            h.update(&block[..n]);
            left -= n as u64;
        }
        Ok(h.finalize().into())
    };
    if hash(original)? != source.original.sha256 {
        return Err(INVALID);
    }
    stable()?;

    // CC-04.06 / CC-43.02. Children receive a seekable, inherited file
    // descriptor only. MOV references cannot open paths or network streams.
    let command = |tool: &str, mut file: &File| -> Result<Command, Failure> {
        let exe = env::current_exe()
            .map_err(|_| UNAVAILABLE)?
            .with_file_name(format!("{tool}{}", env::consts::EXE_SUFFIX));
        #[cfg(target_os = "linux")]
        let exe = if !exe.exists() {
            Path::new("/usr/bin").join(tool)
        } else {
            exe
        };
        if !exe.is_file() || exe.is_symlink() {
            return Err(UNAVAILABLE);
        }
        file.rewind().map_err(|_| UNAVAILABLE)?;
        let mut cmd = Command::new(exe);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        cmd.stdin(Stdio::from(file.try_clone().map_err(|_| UNAVAILABLE)?))
            .env_remove("FFREPORT")
            .env("OMP_NUM_THREADS", "1")
            .env("OMP_THREAD_LIMIT", "1")
            .env("OMP_WAIT_POLICY", "PASSIVE")
            .stderr(Stdio::null())
            .args([
                "-v",
                "error",
                "-protocol_whitelist",
                "fd",
                "-format_whitelist",
                creator_probe::DEMUXERS,
                "-threads",
                // CC-43. Only original decode can use spare foreground capacity.
                // Inventory, scaling and intra encoding remain serial.
                &if tool == "ffmpeg" { budget.threads.min(4) } else { 1 }.to_string(),
            ]);
        Ok(cmd)
    };
    let capacity = usize::try_from(
        (budget.ram_bytes - 65536) / std::mem::size_of::<(Timestamp, Timestamp)>() as u64,
    )
    .unwrap_or(usize::MAX);
    // Packet PTS, with discarded edit-list preroll removed, are the same
    // presentation index used by CC-38. Verify the output by decoding each
    // frame, not by trusting the muxer's estimated frame count.
    let probe = |file: &File,
                 id: u32,
                 verify: Option<(&[(Timestamp, Timestamp)], u32, u32)>|
     -> Result<_, Failure> {
        check()?;
        let mut cmd = command("ffprobe", file)?;
        let entries = if verify.is_some() {
            "frame=pts,key_frame,width,height:frame_side_data="
        } else {
            "packet=pts,duration,flags:packet_side_data="
        };
        let mut child=cmd.stdout(Stdio::piped()).arg("-select_streams").arg(id.to_string())
            .arg("-show_entries").arg(format!("{entries}:stream=codec_name,codec_type,width,height,pix_fmt,color_range,color_space,color_transfer,color_primaries,time_base,start_pts,duration_ts,sample_aspect_ratio:stream_side_data=rotation,displaymatrix"))
            .args(["-of","compact=p=1:nk=0","fd:"]).spawn().map_err(|_|UNAVAILABLE)?;
        drop(cmd);
        thread::scope(|scope| {
            let reader = child.stdout.take().and_then(|pipe| {
                thread::Builder::new()
                    .spawn_scoped(scope, move || {
                        let mut input = BufReader::new(pipe);
                        let mut line = String::new();
                        let mut seen = 0usize;
                        let mut info = None;
                        let mut stamps = Vec::new();
                        let mut final_packet = None;
                        loop {
                            check()?;
                            line.clear();
                            let len = input
                                .by_ref()
                                .take(4096)
                                .read_line(&mut line)
                                .map_err(|_| INVALID)?;
                            if len == 0 {
                                break;
                            }
                            if !line.ends_with('\n') {
                                return Err(INVALID);
                            }
                            let row = line.trim_end();
                            if row.is_empty() {
                                continue;
                            }
                            let field =
                                |key: &str| row.split('|').find_map(|v| v.strip_prefix(key));
                            if row.starts_with("stream|") {
                                if info.is_some() || field("codec_type=") != Some("video") {
                                    return Err(INVALID);
                                }
                                info = Some(row.to_owned());
                                continue;
                            }
                            let pts = field("pts=")
                                .and_then(|v| v.parse::<i64>().ok())
                                .ok_or(INVALID)?;
                            if let Some((expected, w, h)) = verify {
                                if !row.starts_with("frame|")
                                    || field("key_frame=") != Some("1")
                                    || field("width=").and_then(|x| x.parse().ok()) != Some(w)
                                    || field("height=").and_then(|x| x.parse().ok()) != Some(h)
                                    || expected.get(seen).is_none_or(|p| p.0.ticks != pts)
                                {
                                    return Err(INVALID);
                                }
                            } else {
                                let flags = field("flags=").ok_or(INVALID)?;
                                if !row.starts_with("packet|") || flags.contains('C') {
                                    return Err(INVALID);
                                }
                                if flags.contains('D') {
                                    continue;
                                }
                                if stamps.len() == stamps.capacity() {
                                    let extra = capacity.saturating_sub(seen).min(seen.max(256));
                                    if extra == 0 {
                                        return Err(UNAVAILABLE);
                                    }
                                    stamps.try_reserve_exact(extra).map_err(|_| UNAVAILABLE)?;
                                }
                                if final_packet.is_none_or(|(last, _)| pts >= last) {
                                    final_packet = Some((
                                        pts,
                                        field("duration=").and_then(|s| s.parse::<i64>().ok()),
                                    ));
                                }
                                let stamp = Timestamp { ticks: pts, rate };
                                stamps.push((stamp, stamp));
                            }
                            seen += 1;
                        }
                        if seen == 0
                            || verify.is_some_and(|(expected, _, _)| seen != expected.len())
                        {
                            return Err(INVALID);
                        }
                        let mut info = info.ok_or(INVALID)?;
                        if let Some((last, duration)) = final_packet {
                            // CC-43.03. Match CC-38's exclusive native end,
                            // including the MOV edit-list tie fallback. Do
                            // not extend the last picture to the audio end.
                            let value = |key| {
                                info.split('|')
                                    .find_map(|s| s.strip_prefix(key))
                                    .and_then(|s| s.parse::<i64>().ok())
                            };
                            let end = value("start_pts=")
                                .zip(value("duration_ts="))
                                .and_then(|(start, n)| start.checked_add(n))
                                .filter(|&end| end > last)
                                .or_else(|| duration.and_then(|n| last.checked_add(n)))
                                .filter(|&end| end > last)
                                .ok_or(INVALID)?;
                            info.insert_str(0, &format!("cc43_end={end}|"));
                        }
                        Ok((stamps, info))
                    })
                    .ok()
            });
            let status = loop {
                if reader.is_none() || check().is_err() {
                    let _ = child.kill();
                    let _ = child.wait();
                    check()?;
                    return Err(UNAVAILABLE);
                }
                match child.try_wait() {
                    Ok(Some(status)) => break status,
                    Ok(None) => thread::sleep(Duration::from_millis(4)),
                    Err(_) => {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err(UNAVAILABLE);
                    }
                }
            };
            let output = reader
                .ok_or(UNAVAILABLE)?
                .join()
                .map_err(|_| UNAVAILABLE)??;
            if !status.success() {
                return Err(INVALID);
            }
            Ok(output)
        })
    };
    fs::create_dir_all(cache).map_err(|_| UNAVAILABLE)?;
    if cache.is_symlink() || !cache.is_dir() {
        return Err(INVALID);
    }
    let orig_hex = source
        .original
        .sha256
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    let safe = |name: &Path| -> Result<(), Failure> {
        if name == &source.original.path || name.is_symlink() {
            return Err(INVALID);
        }
        if let Ok(m) = name.symlink_metadata() {
            if !m.is_file() {
                return Err(INVALID);
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                // Do not replace a reparse point or any alias of the
                // granted source. Stable Windows Rust does not expose a
                // portable file-id comparison, so compare matching bytes.
                if m.file_attributes() & 0x400 != 0
                    || (m.len() == snapshot.len()
                        && hash(&File::open(name).map_err(|_| UNAVAILABLE)?)?
                            == source.original.sha256)
                {
                    return Err(INVALID);
                }
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if (m.dev(), m.ino()) == (snapshot.dev(), snapshot.ino()) {
                    return Err(INVALID);
                }
            }
        }
        Ok(())
    };
    // CC-43.01–03. Share the original packet scan across presets. A
    // persistent index contains metadata and integer source ticks only.
    // It cannot select an input. Bound allocations before reading any
    // entries and verify the entire record before deriving a seek map.
    let pts_path = cache.join(format!("cc43-{orig_hex}-{index}.pts"));
    safe(&pts_path)?;
    let mut seed = Sha256::new();
    seed.update(b"CC-43/source-index/2");
    seed.update(source.original.sha256);
    seed.update(index.to_le_bytes());
    let read_index = || -> Option<(Vec<(Timestamp, Timestamp)>, String)> {
        let file = File::open(&pts_path).ok()?;
        let len = file.metadata().ok()?.len();
        let mut input = BufReader::new(file);
        let mut size = [0u8; 4];
        input.read_exact(&mut size).ok()?;
        let bytes = u32::from_le_bytes(size);
        if bytes > 4096 {
            return None;
        }
        let body = len.checked_sub(36 + u64::from(bytes))?;
        let count = usize::try_from(body / 8).ok()?;
        if body % 8 != 0 || count == 0 || count > capacity {
            return None;
        }
        let mut h = seed.clone();
        h.update(size);
        let mut info = vec![0; bytes as usize];
        input.read_exact(&mut info).ok()?;
        h.update(&info);
        let mut stamps = Vec::new();
        stamps.try_reserve_exact(count).ok()?;
        for n in 0..count {
            if n.is_multiple_of(1024) {
                check().ok()?;
            }
            let mut b = [0u8; 8];
            input.read_exact(&mut b).ok()?;
            h.update(b);
            let t = Timestamp {
                ticks: i64::from_le_bytes(b),
                rate,
            };
            stamps.push((t, t));
        }
        let mut receipt = [0; 32];
        input.read_exact(&mut receipt).ok()?;
        if Digest::from(h.finalize()) != receipt {
            return None;
        }
        Some((stamps, String::from_utf8(info).ok()?))
    };
    let cached = read_index();
    let fresh = cached.is_none();
    let (mut timestamps, source_info) = match cached {
        Some(v) => v,
        None => probe(original, index, None)?,
    };
    let mut available = budget.scratch_bytes;
    let field = |key: &str| {
        source_info
            .split('|')
            .find_map(|p| p.strip_prefix(key))
            .ok_or(INVALID)
    };
    let width = field("width=")?.parse::<u32>().map_err(|_| INVALID)?;
    let height = field("height=")?.parse::<u32>().map_err(|_| INVALID)?;
    let (num, den) = field("time_base=")?.split_once('/').ok_or(INVALID)?;
    if width < 2
        || height < 2
        || field("codec_name=")? != selected.codec
        || u64::from(rate.numerator.get()) * u64::from(num.parse::<u32>().map_err(|_| INVALID)?)
            != u64::from(rate.denominator.get())
                * u64::from(den.parse::<u32>().map_err(|_| INVALID)?)
    {
        return Err(INVALID);
    }
    if !matches!(
        profile.alpha_mode.to_ascii_lowercase().as_str(),
        "opaque" | "none" | ""
    ) || ["rgba", "argb", "abgr", "bgra", "yuva", "gbrap", "ya"]
        .iter()
        .any(|p| field("pix_fmt=").is_ok_and(|v| v.starts_with(p)))
        || matches!(field("color_transfer=")?, "smpte2084" | "arib-std-b67")
    {
        *explanation =
            "The available SDR proxy codecs cannot preserve this source. Retain the original."
                .into();
        return Err(UNAVAILABLE);
    }
    let matrix = source_info.split_once("|side_datum/").map(|(_, s)| s);
    let pixels = u64::from(width) * u64::from(height);
    let mapped_bytes = (timestamps.capacity() as u64)
        .saturating_mul(std::mem::size_of::<(Timestamp, Timestamp)>() as u64);
    if mapped_bytes.saturating_add(pixels.saturating_mul(4)) > budget.ram_bytes {
        return Err(UNAVAILABLE);
    }
    // CC-43.03. A strictly increasing ordinal clock avoids dropping an
    // occurrence when the source has repeated PTS or variable durations.
    if fresh {
        timestamps.sort_unstable_by_key(|pair| pair.1.ticks);
        let size = (timestamps.len() as u64) * 8 + source_info.len() as u64 + 36;
        if let Some(left) = available.checked_sub(size) {
            let mut temp = tempfile::NamedTempFile::new_in(cache).map_err(|_| UNAVAILABLE)?;
            let mut out = std::io::BufWriter::new(&mut temp);
            let header = (source_info.len() as u32).to_le_bytes();
            for bytes in [&header[..], source_info.as_bytes()] {
                seed.update(bytes);
                out.write_all(bytes).map_err(|_| UNAVAILABLE)?;
            }
            for (i, (_, t)) in timestamps.iter().enumerate() {
                if i.is_multiple_of(1024) {
                    check()?;
                }
                let b = t.ticks.to_le_bytes();
                seed.update(b);
                out.write_all(&b).map_err(|_| UNAVAILABLE)?;
            }
            out.write_all(&seed.finalize())
                .and_then(|_| out.flush())
                .map_err(|_| UNAVAILABLE)?;
            drop(out);
            stable()?;
            safe(&pts_path)?;
            temp.persist(&pts_path).map_err(|_| UNAVAILABLE)?;
            available = left;
        }
    }
    let proxy_rate = Rate {
        numerator: profile.fps.numerator,
        denominator: NonZeroU32::MIN,
    };
    let source_end = field("cc43_end=")?.parse::<i64>().map_err(|_| INVALID)?;
    let mut map_hash = Sha256::new();
    map_hash.update(source_end.to_le_bytes());
    for (n, pair) in timestamps.iter_mut().enumerate() {
        if n.is_multiple_of(1024) {
            check()?;
        }
        pair.0 = Timestamp {
            ticks: i64::try_from(n)
                .ok()
                .and_then(|v| v.checked_mul(profile.fps.denominator.get().into()))
                .ok_or(INVALID)?,
            rate: proxy_rate,
        };
        for t in [pair.0, pair.1] {
            map_hash.update(t.ticks.to_le_bytes());
            map_hash.update(t.rate.numerator.get().to_le_bytes());
            map_hash.update(t.rate.denominator.get().to_le_bytes());
        }
    }
    let map_hex = format!("{:x}", map_hash.finalize());
    // CC-43.07. Auto requires measured decoder evidence for the original
    // and candidate profiles. Do not infer support from a GPU name. The
    // manual path keeps the requested codec or reports failure.
    let auto = profile.codec.eq_ignore_ascii_case("auto");
    let measured = |c: &Capability| {
        c.stage == Stage::Decode
            && matches!(c.status, ProbeStatus::Measured | ProbeStatus::Verified(_))
            && c.median_ns.is_some_and(|v| v > 0)
    };
    let mut choices = Vec::new();
    if auto {
        let source_ns = measurements
            .iter()
            .filter(|c| {
                measured(c)
                    && c.profile.width == width
                    && c.profile.height == height
                    && c.profile.codec == selected.codec
                    && c.profile.fps == profile.fps
                    && c.profile.color_space == profile.color_space
            })
            .filter_map(|c| c.median_ns)
            .min();
        if let Some(cost) = source_ns {
            for c in measurements {
                check()?;
                let p = &c.profile;
                if !measured(c)
                    || !c.headroom_ok
                    || p.width > profile.width.min(width)
                    || p.height > profile.height.min(height)
                    || p.width < 2
                    || p.height < 2
                    || p.width % 2 != 0
                    || p.height % 2 != 0
                    || p.pixel_aspect != profile.pixel_aspect
                    || p.fps != profile.fps
                    || p.color_space != profile.color_space
                    || p.alpha_mode != profile.alpha_mode
                    || !matches!(p.codec.as_str(), "mjpeg" | "prores")
                    || (u64::from(p.width) * u64::from(height))
                        .abs_diff(u64::from(p.height) * u64::from(width))
                        > 2 * u64::from(width.max(height))
                {
                    continue;
                }
                let Some(ns) = c.median_ns.filter(|n| *n < cost) else {
                    continue;
                };
                choices.push((p.width, p.height, p.codec.as_str(), ns, cost));
            }
            choices.sort_unstable_by_key(|&(w, h, codec, ns, _)| {
                (std::cmp::Reverse(u64::from(w) * u64::from(h)), ns, codec)
            });
            choices.dedup();
        }
        if choices.is_empty() {
            *explanation="No measured proxy decoder improves on this source within the display bounds. Retain the original or choose a manual preset.".into();
            return Err(UNAVAILABLE);
        }
    } else {
        let codec = match profile.codec.to_ascii_lowercase().as_str() {
            "prores" | "prores_ks" => "prores",
            "mjpeg" => "mjpeg",
            _ => {
                *explanation = "This manual codec has no all-intra proxy encoder.".into();
                return Err(UNAVAILABLE);
            }
        };
        let w = width.min(profile.width);
        let h = height.min(profile.height);
        let (w, h) = if u64::from(w) * u64::from(height) <= u64::from(h) * u64::from(width) {
            (
                w,
                (u64::from(w) * u64::from(height) / u64::from(width)) as u32,
            )
        } else {
            (
                (u64::from(h) * u64::from(width) / u64::from(height)) as u32,
                h,
            )
        };
        if w < 2 || h < 2 {
            return Err(INVALID);
        }
        choices.push((w & !1, h & !1, codec, 0, 0));
    }
    check()?;
    let mut failed = false;
    for (w, h, codec, ns, cost) in choices {
        stable()?;
        let mut key = Sha256::new();
        key.update(b"CC-43/fragmented-intra-mov/2");
        key.update(source.original.sha256);
        key.update(index.to_le_bytes());
        key.update(map_hex.as_bytes());
        key.update(w.to_le_bytes());
        key.update(h.to_le_bytes());
        key.update(profile.pixel_aspect.numerator.get().to_le_bytes());
        key.update(profile.pixel_aspect.denominator.get().to_le_bytes());
        for part in [
            source_info.as_str(),
            codec,
            &profile.color_space,
            &profile.alpha_mode,
        ] {
            key.update((part.len() as u64).to_le_bytes());
            key.update(part.as_bytes());
        }
        let key = key.finalize();
        let stem = format!("cc43-{orig_hex}-{index}-{key:x}-{source_end:016x}-{map_hex}");
        let path = cache.join(format!("{stem}.mov"));
        let stamp = cache.join(format!("{stem}.idx"));
        let lock_path = cache.join(format!("{stem}.lock"));
        for name in [&path, &stamp, &lock_path] {
            safe(name)?;
        }
        let lock = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path)
            .map_err(|_| UNAVAILABLE)?;
        loop {
            check()?;
            match lock.try_lock() {
                Ok(()) => break,
                Err(fs::TryLockError::WouldBlock) => thread::sleep(Duration::from_millis(8)),
                Err(_) => return Err(UNAVAILABLE),
            }
        }
        let reason = if auto {
            format!(
                "Automatic {codec} {w}×{h}. Measured decode {ns} ns versus {cost} ns for the original.{}",
                if failed {
                    " A larger or faster preset exceeded the scratch budget or could not be encoded."
                } else {
                    ""
                }
            )
        } else {
            format!("Manual {codec} {w}×{h}. Automatic selection is disabled.")
        };
        // CC-43.02, .05. A stamp is the commit point. A crash cannot turn a
        // partial movie into a hit. No cached text can redirect file access.
        let seal = |bytes: u64, digest: Digest| {
            let mut h = Sha256::new();
            h.update(key);
            h.update(bytes.to_le_bytes());
            h.update(digest);
            Digest::from(h.finalize())
        };
        if let (Ok(file), Ok(mut receipt)) = (File::open(&path), File::open(&stamp)) {
            let mut stored = [0u8; 32];
            let bytes = file.metadata().map_err(|_| UNAVAILABLE)?.len();
            if bytes > 0
                && receipt.metadata().map_err(|_| UNAVAILABLE)?.len() == 32
                && receipt.read_exact(&mut stored).is_ok()
            {
                let sha256 = hash(&file)?;
                if stored == seal(bytes, sha256) {
                    stable()?;
                    *explanation = format!("{reason} Reused verified media.");
                    return Ok(ProxyIndex {
                        source: source.id,
                        proxy: FileRecord {
                            path,
                            sha256,
                            bytes,
                        },
                        timestamps,
                    });
                }
            }
        }
        failed = true;
        let Some(limit) = available.checked_sub(32).filter(|n| *n > 0) else {
            break;
        };
        let tmp = tempfile::NamedTempFile::new_in(cache).map_err(|_| UNAVAILABLE)?;
        let mut cmd = command("ffmpeg", original)?;
        let n = profile.fps.numerator;
        let d = profile.fps.denominator;
        let filter = format!("scale={w}:{h}:flags=fast_bilinear,settb={d}/{n},setpts=N");
        cmd.stdout(Stdio::from(
            tmp.as_file().try_clone().map_err(|_| UNAVAILABLE)?,
        ))
        .args([
            "-nostdin",
            "-xerror",
            "-copyts",
            "-noautorotate",
            "-max_pixels:v",
        ])
        // Some codecs also charge padded motion-vector workspaces
        // against max_pixels. Bound by admission, not the encoded crop.
        .arg(
            ((budget.ram_bytes - mapped_bytes) / 4)
                .min(i32::MAX as u64)
                .to_string(),
        )
        .args(["-i", "fd:", "-an", "-sn", "-dn", "-map"])
        .arg(format!("0:{index}"))
        .args([
            "-map_metadata",
            "-1",
            "-map_chapters",
            "-1",
            "-filter_threads",
            "1",
            "-vf",
            &filter,
            "-fps_mode",
            "passthrough",
            "-enc_time_base",
            &format!("{d}:{n}"),
            "-video_track_timescale",
            &n.to_string(),
            "-threads",
            "1",
        ]);
        if codec == "mjpeg" {
            cmd.args(["-c:v", "mjpeg", "-pix_fmt", "yuvj420p", "-q:v", "3"]);
        } else {
            cmd.args([
                "-c:v",
                "prores_ks",
                "-profile:v",
                "0",
                "-pix_fmt",
                "yuv422p10le",
            ]);
        }
        check()?;
        // CC-43.02. Flush complete MOV fragments at a one-second
        // derivative clock boundary or sooner under storage/RAM pressure.
        // Each sample is independently decodable. Keep the seek trailer.
        let fragment_bytes = limit
            .min(budget.ram_bytes.saturating_sub(mapped_bytes) / 4)
            .min(i32::MAX as u64);
        if fragment_bytes == 0 {
            continue;
        }
        let mut child = cmd
            .args([
                "-movflags",
                "+empty_moov+default_base_moof",
                "-frag_duration",
                "1000000",
                "-frag_size",
                &fragment_bytes.to_string(),
                "-fs",
                &limit.min(i64::MAX as u64).to_string(),
                "-f",
                "mov",
                "-fd",
                "1",
                "fd:",
            ])
            .spawn()
            .map_err(|_| UNAVAILABLE)?;
        drop(cmd);
        // The encoder produces one independently seekable intra packet at a
        // time directly to the temporary descriptor. Poll cancellation while
        // native code blocks. Never publish a prefix when the muxer hits -fs.
        let complete = loop {
            if check().is_err() || tmp.as_file().metadata().map_or(true, |m| m.len() > limit) {
                let _ = child.kill();
                let _ = child.wait();
                check()?;
                break false;
            }
            match child.try_wait() {
                Ok(Some(s)) => break s.success(),
                Ok(None) => thread::sleep(Duration::from_millis(4)),
                Err(_) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(UNAVAILABLE);
                }
            }
        };
        let bytes = tmp.as_file().metadata().map_err(|_| UNAVAILABLE)?.len();
        if !complete || bytes == 0 || bytes > limit {
            continue;
        }
        let (_, derived) = match probe(tmp.as_file(), 0, Some((&timestamps, w, h))) {
            Ok(result) => result,
            Err(Failure::Invalid(_)) => continue,
            Err(other) => return Err(other),
        };
        let expected_time = format!("time_base=1/{n}");
        let expected_codec = format!("codec_name={codec}");
        if !derived.split('|').any(|v| v == expected_time)
            || !derived.split('|').any(|v| v == expected_codec)
            || derived.split_once("|side_datum/").map(|(_, s)| s) != matrix
        {
            continue;
        }
        let sha256 = hash(tmp.as_file())?;
        let mut receipt = tempfile::NamedTempFile::new_in(cache).map_err(|_| UNAVAILABLE)?;
        receipt
            .write_all(&seal(bytes, sha256))
            .map_err(|_| UNAVAILABLE)?;
        receipt.as_file().sync_all().map_err(|_| UNAVAILABLE)?;
        tmp.as_file().sync_all().map_err(|_| UNAVAILABLE)?;
        stable()?;
        safe(&path)?;
        safe(&stamp)?;
        tmp.persist(&path).map_err(|_| UNAVAILABLE)?;
        receipt.persist(&stamp).map_err(|_| UNAVAILABLE)?;
        *explanation = format!(
            "{reason} Verified {} frames in {bytes} bytes.",
            timestamps.len()
        );
        return Ok(ProxyIndex {
            source: source.id,
            proxy: FileRecord {
                path,
                sha256,
                bytes,
            },
            timestamps,
        });
    }
    *explanation=if auto{"No verified derivative fit the available scratch storage and codecs. Retain the original."}else{"The manual preset could not be verified within the available codecs and scratch storage. The preset remains unchanged."}.into();
    Err(UNAVAILABLE)
}
