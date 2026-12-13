//! CC-37 · Qualify one CPU-capable composition engine
//! Assignment: planning/tickets/CC-37.md
//! Prerequisites: CC-26, CC-28

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-37 · Qualify one CPU-capable composition engine
///
/// Prototype MLT in an isolated worker and compare fallback options only if the same fixture fails agreed integration or packaging checks.
///
/// A recorded engineering decision identifies one sustainable shared render engine for every OS.
///
/// # Implementation checklist
/// - [ ] `CC-37.01` Compile producers, playlists, tracks, filters and transitions from a two-clip fixture.
/// - [ ] `CC-37.02` Exercise fractional seeks, text, PiP, alpha, float audio and ducking.
/// - [ ] `CC-37.03` Measure CPU 4K60 file output, thread safety, native plugin footprint and redistribution on all OS targets.
/// - [ ] `CC-37.04` If necessary repeat with a Rust compositor over FFmpeg or GES.
/// - [ ] `CC-37.05` Document the chosen adapter, dependency pins and unresolved blockers.
///
/// # Required behavior and failure handling
/// Publish matching fixture results for each CPU platform and a failure record for rejected paths. A missing required codec or incompatible runtime must leave the decision open.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// CC-37.01–05 · Run the native lab explicitly with MLT, FFmpeg and ffprobe.
/// The test exercises the actual worker processes and never signs a review.
/// ```rust
/// use creator_contracts::{domain::Review, TaskContext, Failure};
/// use creator_media::cc_037::review_cpu_compositor;
/// let ctx = TaskContext::default();
/// assert!(matches!(review_cpu_compositor(&ctx,"unqualified",&[]), Ok(Review::Blocked(_))));
/// match review_cpu_compositor(&ctx,"mlt",&[]).unwrap() {
///     Review::Pending(results) => {
///         let report:serde_json::Value = serde_json::from_str(&results[0]).unwrap();
///         assert_eq!(report["frames"],60);
///         assert_eq!(report["samples"],48000);
///         assert_eq!(report["seek_pcm_match"],true);
///         assert_eq!(report["threaded_match"],true);
///         println!("{}",results[0]);
///     },
///     Review::Blocked(details) => panic!("{details:?}"),
///     Review::Accepted(_) => panic!("Native test must not approve missing CPU targets"),
/// }
/// ctx.cancelled.store(true, std::sync::atomic::Ordering::Release);
/// assert!(matches!(review_cpu_compositor(&ctx,"mlt",&[]),Err(Failure::Cancelled("CC-37"))));
/// ```
pub fn review_cpu_compositor(
    ctx: &TaskContext,
    engine: &str,
    render_evidence: &[Proof],
) -> Result<Review, Failure> {
    use serde_json::{Value, json};
    use sha2::{Digest as _, Sha256};
    use std::{
        collections::BTreeMap,
        fs,
        io::{Read, Seek},
        process::{Command, Stdio},
        sync::atomic::Ordering,
        thread,
        time::Instant,
    };

    let cancelled = || ctx.cancelled.load(Ordering::Acquire);
    if cancelled() {
        return Err(Failure::Cancelled("CC-37"));
    }
    // CC-37.04. The adapter name is never interpreted as a program or shell argument.
    // A different engine needs the documented failed comparison on this same fixture.
    if !engine.eq_ignore_ascii_case("mlt") {
        return Ok(Review::Blocked(vec![
            "CC-37.04 No matching MLT rejection and fallback comparison for this adapter.".into(),
        ]));
    }

    // CC-37.01. The two virtual producers use 90 source pictures each. Playlist
    // out-points in MLT are inclusive. The graph has exactly 60 output frames.
    const GRAPH: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<mlt LC_NUMERIC="C" producer="scene">
 <profile width="3840" height="2160" progressive="1" sample_aspect_num="1" sample_aspect_den="1" display_aspect_num="16" display_aspect_den="9" frame_rate_num="60" frame_rate_den="1" colorspace="709"/>
 <producer id="bed" in="0" out="89">
  <property name="resource">base.mov</property>
  <property name="mlt_service">avformat</property>
 </producer>
 <producer id="narrator" in="0" out="89">
  <property name="resource">pip.mov</property>
  <property name="mlt_service">avformat</property>
 </producer>
 <playlist id="background">
  <entry producer="bed" in="7" out="66"/>
  <filter in="20" out="39">
   <property name="mlt_service">avfilter.volume</property>
   <property name="av.volume">0.25</property>
   <property name="av.precision">float</property>
  </filter>
 </playlist>
 <playlist id="foreground">
  <entry producer="narrator" in="13" out="72"/>
 </playlist>
 <tractor id="scene" in="0" out="59">
  <track producer="background"/>
  <track producer="foreground"/>
  <transition in="0" out="59">
   <property name="mlt_service">affine</property>
   <property name="a_track">0</property>
   <property name="b_track">1</property>
   <property name="rect">65%/65%:25%x25%:50%</property>
   <property name="fill">1</property>
  </transition>
  <transition in="0" out="59">
   <property name="mlt_service">mix</property>
   <property name="a_track">0</property>
   <property name="b_track">1</property>
   <property name="sum">1</property>
   <property name="start">1</property>
  </transition>
  <filter in="0" out="59">
   <property name="mlt_service">avfilter.drawtext</property>
   <property name="av.fontfile">font.otf</property>
   <property name="av.text">CC-37</property>
   <property name="av.fontcolor">white</property>
   <property name="av.fontsize">96</property>
   <property name="av.x">96</property>
   <property name="av.y">96</property>
  </filter>
 </tractor>
</mlt>
"#;
    // CC-37.02. The native composition lab uses the original brand font
    // when it is installed locally. Source-only builds may use a regular
    // system sans-serif for this isolated engineering fixture, never a
    // silent substitute for a final authored project's missing typeface.
    let font = fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/brand/concept-04/type/Montserrat-Medium.otf"))
        .or_else(|_| {
            let mut db = cosmic_text::fontdb::Database::new();
            db.load_system_fonts();
            let face = db.query(&cosmic_text::fontdb::Query {
                families: &[cosmic_text::fontdb::Family::SansSerif],
                ..Default::default()
            }).ok_or_else(|| std::io::Error::other("No suitable local font"))?;
            db.with_face_data(face, |data, _| data.to_vec())
                .ok_or_else(|| std::io::Error::other("Cannot open local font"))
        })
        .map_err(|_| Failure::Unavailable("CC-37"))?;
    const BASE: &str = "color=black:s=640x360:r=60:d=1.5,drawbox=x=64:y=128:w=64:h=64:c=white:t=fill:enable='eq(n,31)'";
    const INSET: &str = "color=white:s=640x360:r=60:d=1.5";
    const MUSIC: &str = "sine=frequency=300:sample_rate=48000:duration=1.5";
    // The narrator starts at source frame 33. Trimming 13 frames places it
    // at sequence frame 20, exactly over the graph's music attenuation.
    const VOICE: &str =
        "aevalsrc=exprs='0.125*sin(2*PI*900*t)*between(t,0.550,0.883333)':s=48000:d=1.5";
    let mut fixture = Sha256::new();
    for bytes in [
        GRAPH.as_bytes(),
        font.as_slice(),
        BASE.as_bytes(),
        INSET.as_bytes(),
        MUSIC.as_bytes(),
        VOICE.as_bytes(),
    ] {
        fixture.update((bytes.len() as u64).to_be_bytes());
        fixture.update(bytes);
    }
    let fixture_id = format!("{:x}", fixture.finalize());
    let native = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "linux-x64",
        ("windows", "x86_64") => "windows-x64",
        ("macos", "aarch64") => "mac-arm64",
        ("macos", "x86_64") => "mac-x64",
        _ => return Err(Failure::Unavailable("CC-37")),
    };
    // CC-37.01–03. The native compositor is a child process. No media,
    // plugin paths or program flags come from serialized evidence.
    let measure = || -> Result<Value, String> {
        let dir = tempfile::Builder::new()
            .prefix("cc37-")
            .tempdir()
            .map_err(|_| "Cannot create a private fixture directory.")?;
        let root = dir.path();
        fs::write(root.join("fixture.mlt"), GRAPH).map_err(|_| "Cannot stage the MLT graph.")?;
        fs::write(root.join("font.otf"), &font).map_err(|_| "Cannot stage the fixture font.")?;
        let tool = |name: &str| -> Result<PathBuf, String> {
            std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
                .filter(|p| p.is_absolute())
                .map(|p| p.join(format!("{name}{}", std::env::consts::EXE_SUFFIX)))
                .find(|p| p.is_file())
                .ok_or_else(|| format!("Missing native tool {name}."))
        };
        let ffmpeg = tool("ffmpeg")?;
        let probe = tool("ffprobe")?;
        let melt = tool("melt")?;
        let run =
            |program: &Path, args: &[&str], stage: &str, limit: u64| -> Result<Vec<u8>, String> {
                if cancelled() {
                    return Err("Cancelled".into());
                }
                let mut out =
                    tempfile::tempfile_in(root).map_err(|_| "Cannot stage worker output.")?;
                let mut err =
                    tempfile::tempfile_in(root).map_err(|_| "Cannot stage worker diagnostics.")?;
                let mut child = Command::new(program)
                    .current_dir(root)
                    .args(args)
                    .env("LC_ALL", "C")
                    .env("QT_QPA_PLATFORM", "offscreen")
                    .stdin(Stdio::null())
                    .stdout(
                        out.try_clone()
                            .map_err(|_| "Cannot collect worker output.")?,
                    )
                    .stderr(
                        err.try_clone()
                            .map_err(|_| "Cannot collect worker diagnostics.")?,
                    )
                    .spawn()
                    .map_err(|_| format!("{stage} could not start."))?;
                let start = Instant::now();
                let status = loop {
                    // A failed child or a cancellation must not leave an encoder
                    // writing into a directory whose owner has already returned.
                    let mut failed = None;
                    if cancelled() {
                        failed = Some("cancelled");
                    } else if start.elapsed() > Duration::from_secs(300) {
                        failed = Some("worker timed out");
                    } else if out.metadata().map_or(true, |m| m.len() > limit)
                        || err.metadata().map_or(true, |m| m.len() > 1_048_576)
                    {
                        failed = Some("invalid worker output length");
                    }
                    if failed.is_none() {
                        match child.try_wait() {
                            Ok(Some(status)) => break status,
                            Ok(None) => {
                                thread::sleep(Duration::from_millis(10));
                                continue;
                            }
                            Err(_) => failed = Some("lost worker"),
                        }
                    }
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!(
                        "{stage} failed ({})",
                        failed.unwrap_or("worker error")
                    ));
                };
                if !status.success() {
                    return Err(format!("{stage} failed ({status})."));
                }
                err.rewind().map_err(|_| "Cannot read diagnostics.")?;
                let mut log = Vec::new();
                err.take(1_048_576)
                    .read_to_end(&mut log)
                    .map_err(|_| "Cannot read diagnostics.")?;
                let log = String::from_utf8_lossy(&log).to_ascii_lowercase();
                if [
                    "unrecognised - ignoring",
                    "unknown encoder",
                    "failed to load",
                    "no such filter",
                    "invalid data found",
                ]
                .iter()
                .any(|m| log.contains(m))
                {
                    return Err(format!(
                        "{stage} reported a missing or incompatible service or codec."
                    ));
                }
                out.rewind().map_err(|_| "Cannot read worker output.")?;
                let mut data = Vec::new();
                out.take(limit + 1)
                    .read_to_end(&mut data)
                    .map_err(|_| "Cannot collect worker bytes.")?;
                if data.len() as u64 > limit {
                    return Err(format!("{stage} exceeded its expected output size."));
                }
                Ok(data)
            };
        let mut pins = BTreeMap::new();
        for (name, program, arg) in [
            ("mlt", &melt, "--version"),
            ("ffmpeg", &ffmpeg, "-version"),
            ("ffprobe", &probe, "-version"),
        ] {
            let bytes = run(program, &[arg], name, 65536)?;
            let text = String::from_utf8_lossy(&bytes);
            let version = text
                .lines()
                .next()
                .filter(|s| !s.is_empty())
                .ok_or_else(|| format!("Missing {name} version."))?;
            pins.insert(name, version.to_owned());
        }
        for (image, sound, name) in [(BASE, MUSIC, "base.mov"), (INSET, VOICE, "pip.mov")] {
            run(
                &ffmpeg,
                &[
                    "-nostdin",
                    "-v",
                    "error",
                    "-f",
                    "lavfi",
                    "-i",
                    image,
                    "-f",
                    "lavfi",
                    "-i",
                    sound,
                    "-c:v",
                    "libx264",
                    "-preset",
                    "ultrafast",
                    "-threads",
                    "2",
                    "-crf",
                    "10",
                    "-pix_fmt",
                    "yuv420p",
                    "-c:a",
                    "pcm_f32le",
                    "-ac",
                    "2",
                    "-ar",
                    "48000",
                    name,
                ],
                "Two-clip CPU fixture generation",
                0,
            )?;
        }
        let render = |name: &str, span: &[&str], workers: &str| -> Result<Duration, String> {
            let resource = format!("avformat:{name}");
            let mut args = vec!["-silent", "-profile", "uhd_2160p_60", "fixture.mlt"];
            args.extend_from_slice(span);
            args.extend([
                "-consumer",
                resource.as_str(),
                "f=mov",
                "vcodec=libx264",
                "preset=ultrafast",
                "threads=4",
                "crf=16",
                "pix_fmt=yuv420p",
                "acodec=pcm_f32le",
                "channels=2",
                "frequency=48000",
                "mlt_audio_format=f32le",
                "sample_fmt=flt",
                workers,
                "terminate_on_pause=1",
            ]);
            let start = Instant::now();
            run(&melt, &args, "MLT CPU composition", 65536)?;
            let elapsed = start.elapsed();
            let meta = run(
                &probe,
                &[
                    "-v",
                    "error",
                    "-show_entries",
                    "stream=codec_name,width,height,sample_fmt,avg_frame_rate,sample_rate,channels,codec_type",
                    "-of",
                    "json",
                    name,
                ],
                "Inspect encoded streams",
                65536,
            )?;
            let meta: Value =
                serde_json::from_slice(&meta).map_err(|_| "Invalid stream metadata.")?;
            let streams = meta["streams"].as_array().ok_or("Missing streams.")?;
            // MLT can exit successfully after silently omitting a codec.
            if streams.len() != 2
                || !streams.iter().any(|s| {
                    s["codec_type"] == "video"
                        && s["codec_name"] == "h264"
                        && s["width"] == 3840
                        && s["height"] == 2160
                        && s["avg_frame_rate"] == "60/1"
                })
                || !streams.iter().any(|s| {
                    s["codec_type"] == "audio"
                        && s["codec_name"] == "pcm_f32le"
                        && s["sample_fmt"] == "flt"
                        && s["sample_rate"] == "48000"
                        && s["channels"] == 2
                })
            {
                return Err("Missing H.264 UHD60 video or 48 kHz stereo float audio.".into());
            }
            Ok(elapsed)
        };
        // CC-37.02. Measure the decoded sequence, not the requested options.
        // A 1/12 scale tap samples the marker, overlay, empty bed and type.
        let decode =
            |name: &str, first: usize, count: usize| -> Result<(Vec<u8>, Vec<u8>), String> {
                let frame = 320 * 180;
                let pixels = run(
                    &ffmpeg,
                    &[
                        "-nostdin",
                        "-v",
                        "error",
                        "-i",
                        name,
                        "-an",
                        "-vf",
                        "scale=320:180:flags=area,format=gray",
                        "-fps_mode",
                        "passthrough",
                        "-f",
                        "rawvideo",
                        "-",
                    ],
                    "Decode picture",
                    (frame * count) as u64,
                )?;
                let pcm = run(
                    &ffmpeg,
                    &[
                        "-nostdin", "-v", "error", "-i", name, "-map", "0:a:0", "-f", "f32le", "-",
                    ],
                    "Decode sound",
                    (count * 800 * 8) as u64,
                )?;
                if pixels.len() != frame * count || pcm.len() != count * 800 * 8 {
                    return Err("Incorrect decoded picture or sample count.".into());
                }
                for (i, p) in pixels.chunks_exact(frame).enumerate() {
                    // Black bed + 50% white inset, distinct from an uncomposited white clip.
                    if p[90 * 320 + 160] >= 32
                        || !(112..=144).contains(&p[135 * 320 + 240])
                        || (p[80 * 320 + 48] > 128) != (i + first == 24)
                        || !(6..18).any(|y| p[y * 320 + 6..y * 320 + 50].iter().any(|l| *l > 120))
                    {
                        return Err(format!(
                            "Incorrect source trim, title, PiP or alpha at frame {}.",
                            first + i
                        ));
                    }
                }
                Ok((pixels, pcm))
            };
        let elapsed = render("full.mov", &[], "real_time=-1")?;
        let (video, pcm) = decode("full.mov", 0, 60)?;
        let mut tones = [[0.0f64; 2]; 3];
        let mut fractional = false;
        for chunk in pcm.chunks_exact(4) {
            let value = f32::from_le_bytes(chunk.try_into().map_err(|_| "Malformed PCM.")?);
            if !value.is_finite() {
                return Err("Non-finite PCM.".into());
            }
            fractional |= (value * 32768.0).fract() != 0.0;
        }
        if !fractional {
            return Err("Float samples were quantized to a 16-bit grid.".into());
        }
        for channel in 0..2 {
            for (window, at) in [4000, 20000, 36000].into_iter().enumerate() {
                for (tone, hz) in [300.0, 900.0].into_iter().enumerate() {
                    let (mut sin, mut cos) = (0.0, 0.0);
                    for (n, sample) in pcm[at * 8..(at + 8000) * 8].chunks_exact(8).enumerate() {
                        let x = f32::from_le_bytes(
                            sample[channel * 4..channel * 4 + 4]
                                .try_into()
                                .map_err(|_| "Malformed stereo PCM.")?,
                        ) as f64;
                        let phase = std::f64::consts::TAU * hz * n as f64 / 48000.0;
                        let (s, c) = phase.sin_cos();
                        sin += x * s;
                        cos += x * c;
                    }
                    tones[window][tone] = sin.hypot(cos) / 4000.0;
                }
            }
            let [[before, quiet], [during, voice], [after, tail]] = tones;
            if before < 0.01
                || voice < 0.01
                || quiet >= voice / 10.0
                || tail >= voice / 10.0
                || (after / before - 1.0).abs() > 0.02
                || (during / before - 0.25).abs() > 0.01
            {
                return Err(
                    "Narration, ducking or music recovery disagrees with the fixture.".into(),
                );
            }
        }
        // CC-37.03. Compare identical CPU plans under different scheduling.
        // A single-frame MOV request can lose its audio at EOS. Seek with a
        // bounded four-picture window and compare every corresponding sample.
        let parallel = render("threaded.mov", &[], "real_time=-2")?;
        let (second, second_pcm) = decode("threaded.mov", 0, 60)?;
        if video != second || pcm != second_pcm {
            return Err("Threaded CPU output differs from serial output.".into());
        }
        let windows = [("before.mov", 23), ("marker.mov", 24), ("after.mov", 25)];
        thread::scope(|scope| -> Result<(), String> {
            let mut joins = Vec::new();
            for (name, at) in windows {
                let render = &render;
                joins.push(
                    thread::Builder::new()
                        .spawn_scoped(scope, move || {
                            render(
                                name,
                                &[&format!("in={at}"), &format!("out={}", at + 3)],
                                "real_time=-1",
                            )
                        })
                        .map_err(|_| "Cannot start isolated seek.")?,
                );
            }
            for j in joins {
                j.join().map_err(|_| "Failed seek worker.")??;
            }
            Ok(())
        })?;
        for (name, at) in windows {
            let (_, samples) = decode(name, at, 4)?;
            if samples != pcm[at * 6400..(at + 4) * 6400] {
                return Err(format!(
                    "Audio at seek {at}/60 differs from the uninterrupted render."
                ));
            }
        }
        // CC-37.03. Measure the installed plugin files when the actual MLT
        // repository is identifiable. Never infer a license from file names.
        let repo = std::env::var_os("MLT_REPOSITORY")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| {
                melt.parent()?.parent().and_then(|prefix| {
                    [
                        "lib/mlt-7",
                        "lib/x86_64-linux-gnu/mlt-7",
                        "lib64/mlt-7",
                        "lib/mlt",
                    ]
                    .into_iter()
                    .map(|p| prefix.join(p))
                    .find(|d| d.is_dir())
                })
            });
        let mut plugins = BTreeMap::new();
        if let Some(path) = repo {
            for file in fs::read_dir(path).map_err(|_| "Cannot measure the MLT repository.")? {
                if cancelled() {
                    return Err("Cancelled".into());
                }
                let file = file.map_err(|_| "Cannot enumerate MLT modules.")?;
                let path = file.path();
                if !matches!(
                    path.extension().and_then(|p| p.to_str()),
                    Some("so" | "dylib" | "dll")
                ) {
                    continue;
                }
                let info = file.metadata().map_err(|_| "Cannot inspect MLT module.")?;
                if info.is_file() {
                    plugins.insert(file.file_name().to_string_lossy().into_owned(), info.len());
                }
            }
        }
        let size = fs::metadata(root.join("full.mov"))
            .map_err(|_| "Missing render file.")?
            .len();
        Ok(json!({
            "ticket":"CC-37","engine":"mlt","platform":native,"fixture_sha256":fixture_id,
            "pins":pins,"plugin_bytes":plugins,
            "profile":"3840x2160p60 H.264 / stereo PCM F32 48000","frames":60,"samples":48000,
            "output_bytes":size,"serial_ms":elapsed.as_millis(),"parallel_ms":parallel.as_millis(),
            "seek_frames":[23,24,25],"seek_window":4,"flash_frame":24,
            "alpha_pip_gray":video[135*320+240],"title_visible":true,"tone_amplitudes":tones,
            "threaded_match":true,"seek_pcm_match":true,"decoded_pcm_sha256":format!("{:x}",Sha256::digest(&pcm)),
            "redistribution":null
        }))
    };
    let local = measure();
    if cancelled() {
        return Err(Failure::Cancelled("CC-37"));
    }
    let local = match local {
        Ok(v) => v,
        Err(reason) => {
            return Ok(Review::Blocked(vec![format!(
                "CC-37.01–04 MLT on {native}, fixture {fixture_id}: {reason} Keep the decision open."
            )]));
        }
    };
    // CC-37.03–05. A local render alone can never approve the other CPU
    // builds. Review evidence refers to this exact graph, inputs and font.
    let mut pending = vec![local.to_string()];
    let mut accepted = Vec::new();
    let mut reviewed = std::collections::BTreeSet::new();
    for proof in render_evidence {
        if cancelled() {
            return Err(Failure::Cancelled("CC-37"));
        }
        if proof.ticket != "CC-37" {
            continue;
        }
        let (platform, tag) = match proof.platform {
            Platform::LinuxX64 => (Platform::LinuxX64, "linux-x64"),
            Platform::WindowsX64 => (Platform::WindowsX64, "windows-x64"),
            Platform::MacX64 => (Platform::MacX64, "mac-x64"),
            Platform::MacArm64 => (Platform::MacArm64, "mac-arm64"),
        };
        let blocked = |why: &str| Ok(Review::Blocked(vec![format!("CC-37 {tag}: {why}")]));
        let record = &proof.record;
        if !reviewed.insert(tag) {
            return blocked("Duplicate CPU target.");
        }
        if proof.reviewer.trim().is_empty()
            || proof.build == [0; 32]
            || record.bytes == 0
            || record.bytes > 1_048_576
            || !record
                .path
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() == record.bytes)
        {
            return blocked("Missing or invalid render record, build identity or reviewer.");
        }
        let mut bytes = Vec::new();
        let Ok(file) = fs::File::open(&record.path) else {
            return blocked("Cannot open render record.");
        };
        if file.take(record.bytes + 1).read_to_end(&mut bytes).is_err()
            || bytes.len() as u64 != record.bytes
            || <[u8; 32]>::from(Sha256::digest(&bytes)) != record.sha256
        {
            return blocked("Render record has changed.");
        }
        let Ok(r) = serde_json::from_slice::<Value>(&bytes) else {
            return blocked("Malformed render record.");
        };
        if r["platform"] != tag
            || r["build_sha256"]
                != proof
                    .build
                    .iter()
                    .map(|x| format!("{x:02x}"))
                    .collect::<String>()
            || [
                "ticket",
                "engine",
                "fixture_sha256",
                "profile",
                "frames",
                "samples",
                "seek_frames",
                "seek_window",
                "flash_frame",
                "title_visible",
                "threaded_match",
                "seek_pcm_match",
            ]
            .iter()
            .any(|k| r[*k] != local[*k])
        {
            return blocked("Build, fixture, media, seek or threading result does not match.");
        }
        if ["output_bytes", "serial_ms", "parallel_ms"]
            .iter()
            .any(|k| r[*k].as_u64().unwrap_or_default() == 0)
            || !r["alpha_pip_gray"]
                .as_u64()
                .is_some_and(|y| (112..=144).contains(&y))
            || !r["decoded_pcm_sha256"]
                .as_str()
                .is_some_and(|d| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit()))
            || !r["plugin_bytes"].as_object().is_some_and(|m| {
                !m.is_empty() && m.values().all(|n| n.as_u64().unwrap_or_default() > 0)
            })
            || ["mlt", "ffmpeg", "ffprobe"]
                .iter()
                .any(|k| r["pins"][*k].as_str().is_none_or(|s| s.trim().is_empty()))
        {
            return blocked("Incomplete measured output, module inventory or version pins.");
        }
        let Ok([[a, b], [c, d], [e, f]]) =
            serde_json::from_value::<[[f64; 2]; 3]>(r["tone_amplitudes"].clone())
        else {
            return blocked("Incomplete float audio measurements.");
        };
        if a < 0.01
            || d < 0.01
            || b < 0.0
            || f < 0.0
            || b >= d / 10.0
            || f >= d / 10.0
            || (e / a - 1.0).abs() > 0.02
            || (c / a - 0.25).abs() > 0.01
        {
            return blocked("Audio mix does not match the fixture.");
        }
        if tag == native
            && ["pins", "decoded_pcm_sha256", "plugin_bytes"]
                .iter()
                .any(|k| r[*k] != local[*k])
        {
            return blocked("Reviewed runtime differs from this CPU run.");
        }
        if r["redistribution"]["cleared"] == false {
            return blocked("Redistribution rejected for this adapter.");
        }
        if r["redistribution"]["cleared"] != true
            || !r["redistribution"]["basis"]
                .as_str()
                .is_some_and(|s| !s.trim().is_empty())
        {
            pending.push(format!("{tag}: redistribution review is still open."));
            continue;
        }
        accepted.push(Proof {
            ticket: proof.ticket.clone(),
            build: proof.build,
            platform,
            record: record.clone(),
            reviewer: proof.reviewer.clone(),
        });
    }
    for tag in ["linux-x64", "windows-x64", "mac-arm64", "mac-x64"] {
        if !reviewed.contains(tag) {
            pending.push(format!(
                "Missing reviewed MLT fixture and redistribution record for {tag}."
            ));
        }
    }
    if cancelled() {
        return Err(Failure::Cancelled("CC-37"));
    }
    if accepted.len() == 4 {
        Ok(Review::Accepted(accepted))
    } else {
        Ok(Review::Pending(pending))
    }
}
