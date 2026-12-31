//! CC-216 · Qualify MOV and WebM container combinations
//! Assignment: planning/tickets/CC-216.md
//! Prerequisites: CC-131, CC-213

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-216 · Qualify MOV and WebM container combinations
///
/// Expose container-specific choices based on the capabilities in each installed build.
///
/// Every offered MOV or WebM combination yields a decodable file with its declared streams.
///
/// # Implementation checklist
/// - [ ] `CC-216.01` Define supported video, audio, pixel format and alpha combinations per container.
/// - [ ] `CC-216.02` Probe the exact bundled codecs and retain platform results.
/// - [ ] `CC-216.03` Bind requested audio layout, rate, duration and metadata to the shared evaluator.
/// - [ ] `CC-216.04` Reject incompatible container and stream combinations before queueing.
/// - [ ] `CC-216.05` Test independent players and preserve the previous successful destination.
///
/// # Required behavior and failure handling
/// Export a layered sample with sound to both formats on each OS. Request an unsupported alpha or audio combination and verify a preflight explanation without writing a broken output.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn review_mov_webm_profiles(
    ctx: &TaskContext,
    profiles: &[DeliveryProfile],
    options: &crate::cc_214::EncodingOptions,
    decodes: &[Proof],
) -> Result<Review, Failure> {
    use std::sync::atomic::Ordering;
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-216"));
    }
    if profiles.is_empty() {
        return Err(Failure::Invalid("CC-216"));
    }
    let encoders = match crate::cc_214::available_encoders(ctx) {
        Ok(encoders) => encoders,
        Err(error) => return Ok(Review::Blocked(vec![error])),
    };
    use crate::cc_214::{audio_encoder, capture, tool};
    use sha2::{Digest as _, Sha256};
    use std::{fs, io::Read, process::Command, time::Duration};
    let mut blocked = Vec::new();
    let mut evidence = Vec::new();
    let mut pending = Vec::new();
    let mut tools = None;
    for profile in profiles {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-216"));
        }
        if let Err(error) = options.validate(profile) {
            blocked.push(error);
            continue;
        }
        if let Err(reason) =
            creator_compute::cc_131::plan_cpu_only_route(ctx, profile, &[Stage::Encode])
        {
            if matches!(reason, Failure::Cancelled(_)) {
                return Err(reason);
            }
            blocked.push("Select opaque BT.709 video and a matching audio rate, or disable audio and its sample rate.".into());
            continue;
        }
        let video = options
            .video_encoder(profile)
            .map_err(|_| Failure::Invalid("CC-216"))?;
        let audio = profile
            .audio_codec
            .as_deref()
            .map(audio_encoder)
            .transpose()
            .map_err(|_| Failure::Invalid("CC-216"))?;
        if let Some(missing) = std::iter::once(video)
            .chain(audio)
            .find(|v| !encoders.contains(*v))
        {
            blocked.push(format!(
                "The installed FFmpeg does not provide {missing}. Choose an available codec."
            ));
            continue;
        }
        if profile.container == "mp4" {
            pending.push("MP4 uses the separate MP4 delivery verifier.".to_owned());
            continue;
        }
        let v = profile.video.as_ref().ok_or(Failure::Invalid("CC-216"))?;
        let io = |_| Failure::Unavailable("Cannot inspect the installed media tools.");
        if tools.is_none() {
            let ffmpeg = tool("ffmpeg").map_err(|_| Failure::Unavailable("Missing FFmpeg."))?;
            let ffprobe = tool("ffprobe").map_err(|_| Failure::Unavailable("Missing FFprobe."))?;
            let mut runtime = Sha256::new();
            let mut block = vec![0; 262144];
            for path in [&ffmpeg, &ffprobe] {
                let mut file = fs::File::open(path).map_err(io)?;
                let mut hash = Sha256::new();
                loop {
                    if ctx.cancelled.load(Ordering::Acquire) {
                        return Err(Failure::Cancelled("CC-216"));
                    }
                    let n = file.read(&mut block).map_err(io)?;
                    if n == 0 {
                        break;
                    }
                    hash.update(&block[..n]);
                }
                runtime.update(hash.finalize());
            }
            tools = Some((ffmpeg, ffprobe, <[u8; 32]>::from(runtime.finalize())));
        }
        let (encoder, probe, build) = tools
            .as_ref()
            .ok_or(Failure::Unavailable("Missing media tools."))?;
        let os = std::env::consts::OS;
        let arch = std::env::consts::ARCH;
        let key = serde_json::json!({
            "schema":1,"os":os,"arch":arch,"tools":build,"profile":profile,
            "pixel_format":"yuv420p","video_encoder":video,"audio_encoder":audio,
            "channels":audio.map(|_|options.channels),"audio_bitrate":audio.map(|_|options.audio_bitrate),
            "audio_quality":audio.map(|_|options.audio_quality)
        });
        let id = format!("{:x}", Sha256::digest(key.to_string()));
        // Reuse only a successful probe from this process. Retained diagnostics
        // and external player evidence can never authorize a codec on another OS.
        static QUALIFIED: std::sync::Mutex<std::collections::VecDeque<String>> =
            std::sync::Mutex::new(std::collections::VecDeque::new());
        if !QUALIFIED.lock().is_ok_and(|q| q.contains(&id)) {
            let result = (|| -> Result<serde_json::Value, String> {
                let tmp = tempfile::tempdir()
                    .map_err(|_| "Cannot reserve temporary storage for container preflight.")?;
                let output = tmp.path().join(format!("profile.{}", profile.container));
                let mut cmd = Command::new(encoder);
                // A short private stream exercises the actual muxer and layout
                // without opening the destination or reading project media.
                let clock = v.fps;
                let seconds = (3.0 * f64::from(clock.denominator.get())
                    / f64::from(clock.numerator.get()))
                .max(0.125);
                cmd.args([
                    "-nostdin",
                    "-v",
                    "error",
                    "-xerror",
                    "-filter_threads",
                    "1",
                    "-f",
                    "lavfi",
                    "-i",
                ])
                .arg(format!(
                    "color=black:s={}x{}:r={}/{}",
                    v.width, v.height, clock.numerator, clock.denominator
                ));
                if let (Some(codec), Some(rate)) = (audio, profile.audio_rate) {
                    let layout = if options.channels == 1 {
                        "mono"
                    } else {
                        "stereo"
                    };
                    cmd.args(["-f", "lavfi", "-i"])
                        .arg(format!("anullsrc=r={rate}:cl={layout}"))
                        .args([
                            "-map",
                            "0:v:0",
                            "-map",
                            "1:a:0",
                            "-c:a",
                            codec,
                            "-threads:a",
                            "1",
                        ]);
                    if !codec.starts_with("pcm_") && codec != "alac" {
                        cmd.arg("-b:a").arg(options.audio_bitrate.to_string());
                    }
                    if codec == "libopus" {
                        cmd.arg("-compression_level")
                            .arg(options.audio_quality.to_string());
                    }
                } else {
                    cmd.args(["-map", "0:v:0", "-an"]);
                }
                cmd.args([
                    // Match the timeline renderer. MOV takes color tags from the input frames too.
                    "-vf",
                    "setparams=range=tv:color_primaries=bt709:color_trc=bt709:colorspace=bt709",
                    "-c:v",
                    video,
                    "-threads:v",
                    "1",
                    "-pix_fmt",
                    "yuv420p",
                    "-colorspace",
                    "bt709",
                    "-color_primaries",
                    "bt709",
                    "-color_trc",
                    "bt709",
                    "-color_range",
                    "tv",
                    "-map_metadata",
                    "-1",
                ]);
                if video == "libx265" {
                    cmd.args(["-x265-params", "pools=none:frame-threads=1:log-level=error"]);
                }
                if video == "libvpx-vp9" {
                    cmd.args(["-deadline", "realtime", "-cpu-used", "8"]);
                }
                cmd.arg("-t")
                    .arg(format!("{seconds:.9}"))
                    .arg("-f")
                    .arg(&profile.container)
                    .arg(&output);
                capture(ctx, cmd, 4096, Duration::from_secs(90), None)?;
                let mut inspect = Command::new(probe);
                inspect.args(["-v","error","-threads","1","-count_frames","-show_entries",
                    "stream=codec_type,codec_name,width,height,pix_fmt,color_space,color_primaries,color_transfer,channels,sample_rate,nb_read_frames:format=format_name,duration","-of","json"]).arg(&output);
                let bytes = capture(ctx, inspect, 32768, Duration::from_secs(45), None)?;
                let data: serde_json::Value = serde_json::from_slice(&bytes)
                    .map_err(|_| "Cannot inspect the local codec result.")?;
                let streams = data["streams"].as_array().ok_or("Missing streams.")?;
                let pic = &data["streams"][0];
                let sound = &data["streams"][1];
                if streams.len() != 1 + usize::from(audio.is_some())
                    || pic["codec_type"] != "video"
                    || pic["codec_name"] != v.codec
                    || pic["pix_fmt"] != "yuv420p"
                    || pic["width"] != v.width
                    || pic["height"] != v.height
                    || streams.iter().any(|s| {
                        s["nb_read_frames"]
                            .as_str()
                            .and_then(|x| x.parse::<u64>().ok())
                            .unwrap_or(0)
                            == 0
                    })
                    || !data["format"]["format_name"]
                        .as_str()
                        .is_some_and(|s| s.split(',').any(|c| c == profile.container))
                    || !data["format"]["duration"]
                        .as_str()
                        .and_then(|s| s.parse::<f64>().ok())
                        .is_some_and(|s| s.is_finite() && s > 0.)
                {
                    return Err("The sample did not decode with the requested container, dimensions or video format.".into());
                }
                if ["color_space", "color_transfer", "color_primaries"]
                    .iter()
                    .any(|&attr| pic[attr] != "bt709")
                {
                    return Err("The video sample did not preserve BT.709 color metadata.".into());
                }
                if profile.audio_codec.as_ref().is_some_and(|codec| {
                    sound["codec_type"] != "audio"
                        || sound["codec_name"] != *codec
                        || sound["channels"] != options.channels
                        || sound["sample_rate"] != profile.audio_rate.unwrap().to_string()
                }) {
                    return Err("Check the audio codec, rate and channel layout.".into());
                }
                Ok(data)
            })();
            if ctx.cancelled.load(Ordering::Acquire) {
                return Err(Failure::Cancelled("CC-216"));
            }
            // Device-local diagnostic only. Save no user paths or media.
            if let Ok(settings) = creator_resources::Settings::path() {
                let path =
                    settings.with_file_name(format!("last-{}-profile-v1.json", profile.container));
                let record = serde_json::json!({"profile_id":id,"configuration":key,"decoded":result.as_ref().ok(),"passed":result.is_ok()});
                if let Some(dir) = path.parent()
                    && fs::create_dir_all(dir).is_ok()
                    && let Ok(mut tmp) = tempfile::NamedTempFile::new_in(dir)
                    && serde_json::to_writer(&mut tmp, &record).is_ok()
                    && tmp.as_file().sync_all().is_ok()
                {
                    let _ = tmp.persist(path);
                }
            }
            if let Err(error) = result {
                blocked.push(format!("{} preflight failed with {video}. {error}",profile.container));
                continue;
            }
            if let Ok(mut q) = QUALIFIED.lock() {
                if q.len() >= 32 {
                    q.pop_front();
                }
                q.push_back(id.clone());
            }
        }
        // Independent player approval requires a reviewed record for this exact
        // platform and profile. Successful local decoding cannot create one.
        let accepted = decodes.iter().find(|proof| {
            if proof.ticket != "CC-216"
                || proof.reviewer.trim().is_empty()
                || proof.build != *build
                || !matches!(
                    (&proof.platform, os, arch),
                    (Platform::LinuxX64, "linux", "x86_64")
                        | (Platform::WindowsX64, "windows", "x86_64")
                        | (Platform::MacArm64, "macos", "aarch64")
                )
                || proof.record.bytes > 65536
                || !proof
                    .record
                    .path
                    .symlink_metadata()
                    .is_ok_and(|m| m.is_file() && m.len() == proof.record.bytes)
            {
                return false;
            }
            let mut data = Vec::new();
            if !fs::File::open(&proof.record.path)
                .is_ok_and(|file| file.take(65537).read_to_end(&mut data).is_ok())
                || data.len() as u64 != proof.record.bytes
                || <[u8; 32]>::from(Sha256::digest(&data)) != proof.record.sha256
            {
                return false;
            }
            serde_json::from_slice::<serde_json::Value>(&data).is_ok_and(|r| {
                r["profile_id"] == id
                    && r["reviewer"] == proof.reviewer
                    && r["playback"] == "passed"
                    && r["player"].as_str().is_some_and(|p| !p.trim().is_empty())
            })
        });
        if let Some(p) = accepted {
            evidence.push(Proof {
                ticket: p.ticket.clone(),
                reviewer: p.reviewer.clone(),
                build: p.build,
                record: p.record.clone(),
                platform: match p.platform {
                    Platform::LinuxX64 => Platform::LinuxX64,
                    Platform::WindowsX64 => Platform::WindowsX64,
                    Platform::MacArm64 => Platform::MacArm64,
                    Platform::MacX64 => Platform::MacX64,
                },
            });
        } else {
            pending.push(format!(
                "{} decoded locally. Independent player approval is outstanding for {id}.",
                profile.container
            ));
        }
    }
    Ok(if !blocked.is_empty() {
        Review::Blocked(blocked)
    } else if !pending.is_empty() {
        Review::Pending(pending)
    } else {
        Review::Accepted(evidence)
    })
}
