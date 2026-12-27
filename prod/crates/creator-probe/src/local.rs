//! CC-84. Content-based media detection and bounded decoding through explicit
//! file descriptors. Originals never become output paths or network requests.
use super::{DEMUXERS, MediaInfo, StreamInfo, is_still};
use serde_json::Value;
use std::{
    fs::File,
    io::{Read, Seek},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

const MAX_IMAGE: usize = 128 * 1024 * 1024;
const BAD: &str = "The media is corrupt, unsupported by the installed decoder, or exceeds the image memory limit.";

/// CC-08 / CC-84. Explicit diagnostic only: qualify the same software import
/// baseline on every platform. GPU SDKs and drivers cannot satisfy this gate.
pub fn verify_runtime() -> Result<(), String> {
    let stopped = AtomicBool::new(false);
    let listing = |name: &str, option: &str| -> Result<String, String> {
        let mut command = Command::new(tool(name)?);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .env_remove("FFREPORT")
            .args(["-hide_banner", "-v", "error", option]);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000);
        }
        String::from_utf8(output(command, 256 * 1024, &stopped)?)
            .map_err(|_| "Invalid decoder capability response.".into())
    };
    for executable in ["ffmpeg", "ffprobe"] {
        if !listing(executable, "-protocols")?
            .lines()
            .any(|line| line.trim() == "fd")
        {
            return Err(format!(
                "The installed {executable} lacks seekable fd input; install the complete media runtime."
            ));
        }
    }
    let decoders = listing("ffmpeg", "-decoders")?;
    let names = decoders
        .lines()
        .filter_map(|line| line.split_ascii_whitespace().nth(1))
        .collect::<std::collections::BTreeSet<_>>();
    let required: &[(&str, &[&str])] = &[
        ("PNG", &["png"]),
        ("JPEG", &["mjpeg"]),
        ("WebP", &["webp"]),
        ("GIF", &["gif"]),
        ("APNG", &["apng"]),
        ("TIFF", &["tiff"]),
        ("BMP", &["bmp"]),
        ("AVIF/AV1 software", &["libdav1d", "libaom-av1"]),
        ("H.264", &["h264"]),
        ("HEVC", &["hevc"]),
        ("MPEG-4", &["mpeg4"]),
        ("MPEG-1/2", &["mpeg2video", "mpegvideo"]),
        ("VP8", &["vp8", "libvpx"]),
        ("VP9", &["vp9", "libvpx-vp9"]),
        ("MP3", &["mp3float", "mp3"]),
        ("AAC", &["aac"]),
        ("FLAC", &["flac"]),
        ("Vorbis", &["vorbis", "libvorbis"]),
        ("Opus", &["opus", "libopus"]),
        ("WAV PCM", &["pcm_s16le"]),
        ("AIFF PCM", &["pcm_s16be"]),
    ];
    let absent = required
        .iter()
        .filter(|(_, alternatives)| !alternatives.iter().any(|name| names.contains(name)))
        .map(|(label, _)| *label)
        .collect::<Vec<_>>();
    if !absent.is_empty() {
        return Err(format!(
            "The installed FFmpeg lacks required CPU decoders: {}. GPU acceleration is optional; install the complete software media runtime.",
            absent.join(", ")
        ));
    }
    let demuxers = listing("ffprobe", "-demuxers")?;
    let names = demuxers
        .lines()
        .filter_map(|line| line.split_ascii_whitespace().nth(1))
        .flat_map(|line| line.split(','))
        .collect::<std::collections::BTreeSet<_>>();
    let absent = [
        "mov",
        "matroska",
        "avi",
        "mpeg",
        "mpegts",
        "ogg",
        "mp3",
        "aac",
        "wav",
        "aiff",
        "flac",
        "gif",
        "apng",
        "png_pipe",
        "jpeg_pipe",
        "webp_pipe",
        "tiff_pipe",
        "bmp_pipe",
    ]
    .into_iter()
    .filter(|name| !names.contains(name))
    .collect::<Vec<_>>();
    if !absent.is_empty() {
        return Err(format!(
            "The installed FFprobe lacks required container readers: {}.",
            absent.join(", ")
        ));
    }
    Ok(())
}

fn tool(name: &str) -> Result<PathBuf, String> {
    let sibling = std::env::current_exe()
        .map_err(|_| "Cannot locate media tools.")?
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
    Err(
        "A compatible FFmpeg/FFprobe with fd input support is required beside the application."
            .into(),
    )
}

/// CC-84. Restrict both protocol and container selection; a disguised playlist
/// cannot request another file, a URL or an image sequence through a filename.
fn command(name: &str, file: &mut File) -> Result<Command, String> {
    file.rewind()
        .map_err(|_| "Cannot rewind the selected media.")?;
    let mut command = Command::new(tool(name)?);
    command
        .stdin(Stdio::from(
            file.try_clone()
                .map_err(|_| "Cannot read the selected media.")?,
        ))
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .env_remove("FFREPORT")
        .env_remove("AV_LOG_FORCE_COLOR")
        .env("OMP_NUM_THREADS", "1")
        .env("OMP_THREAD_LIMIT", "1")
        .env("OMP_WAIT_POLICY", "PASSIVE")
        .env("OPENBLAS_NUM_THREADS", "1")
        .env("MKL_NUM_THREADS", "1")
        .args([
            "-hide_banner",
            "-v",
            "error",
            "-threads",
            "1",
            "-protocol_whitelist",
            "fd",
            "-format_whitelist",
            DEMUXERS,
            "-probesize",
            "8388608",
            "-analyzeduration",
            "5000000",
        ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    Ok(command)
}

/// CC-04 / CC-84. The bounded reader runs only for one admitted operation.
/// Deadline/cancellation always terminate and reap the decoder before return.
fn output(mut command: Command, limit: usize, cancelled: &AtomicBool) -> Result<Vec<u8>, String> {
    if cancelled.load(Ordering::Acquire) {
        return Err("Media import cancelled.".into());
    }
    let mut child = command
        .spawn()
        .map_err(|_| "Cannot start the installed media decoder.")?;
    let Some(pipe) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(BAD.into());
    };
    let supervisor = std::thread::current();
    let reader = match std::thread::Builder::new()
        .name("media-decode-output".into())
        .spawn(move || {
            let mut bytes = Vec::with_capacity(limit.saturating_add(1));
            let result = pipe
                .take(limit.saturating_add(1) as u64)
                .read_to_end(&mut bytes)
                .map(|_| bytes);
            // CC-04 / CC-84. EOF is a completion event. Wake the existing
            // supervisor instead of adding the rest of its polling interval.
            supervisor.unpark();
            result
        }) {
        Ok(reader) => reader,
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Cannot receive decoded media.".into());
        }
    };
    let started = Instant::now();
    let result = loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break Ok(()),
            Ok(Some(_)) => break Err(BAD),
            Ok(None)
                if !cancelled.load(Ordering::Acquire)
                    && started.elapsed() < Duration::from_secs(10) =>
            {
                // EOF can precede process exit briefly. Reap promptly while
                // retaining the deadline when a child closes stdout early.
                std::thread::park_timeout(Duration::from_millis(if reader.is_finished() {
                    1
                } else {
                    10
                }))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break Err(if cancelled.load(Ordering::Acquire) {
                    "Media import cancelled."
                } else {
                    "Media inspection exceeded its time limit; the current project was kept."
                });
            }
        }
    };
    let bytes = reader.join().map_err(|_| BAD)?.map_err(|_| BAD)?;
    result?;
    if bytes.len() > limit {
        return Err(BAD.into());
    }
    Ok(bytes)
}

/// CC-84.03. Parse a bounded document, explicitly reject executable/external
/// resources, and override both usvg resource resolvers before tree creation.
fn svg(file: &mut File, cancelled: &AtomicBool) -> Result<(u32, u32, Vec<u8>), String> {
    if file.metadata().map_err(|_| BAD)?.len() > 8 * 1024 * 1024 {
        return Err("SVG exceeds the 8 MiB source limit.".into());
    }
    file.rewind().map_err(|_| BAD)?;
    let mut bytes = Vec::new();
    file.take(8 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| BAD)?;
    let text = std::str::from_utf8(&bytes).map_err(|_| "SVG must contain valid UTF-8 XML.")?;
    let document = roxmltree::Document::parse(text)
        .map_err(|_| "SVG is malformed or contains unsupported XML entities.")?;
    if document.root_element().tag_name().name() != "svg" || document.descendants().count() > 20_000
    {
        return Err("SVG is invalid or exceeds the vector complexity limit.".into());
    }
    for node in document.descendants() {
        if cancelled.load(Ordering::Acquire) {
            return Err("Image preview cancelled.".into());
        }
        if matches!(
            node.tag_name().name(),
            "script" | "foreignObject" | "animate" | "animateTransform" | "animateMotion" | "set"
        ) {
            return Err("SVG scripts, foreign objects and scripted/SMIL animation are unsupported; use self-contained static artwork.".into());
        }
        for attribute in node.attributes() {
            if attribute.name().starts_with("on")
                || (attribute.name() == "href" && !attribute.value().starts_with('#'))
            {
                return Err("SVG external and embedded resource references are blocked. Use self-contained vector artwork.".into());
            }
        }
        for value in node
            .attributes()
            .map(|attribute| attribute.value())
            .chain(node.text().into_iter())
        {
            let lower = value.to_ascii_lowercase();
            if lower.contains("@import") || lower.contains("@font-face") {
                return Err("SVG external styles and fonts are blocked.".into());
            }
            for reference in lower.split("url(").skip(1) {
                if !reference
                    .trim_start()
                    .trim_start_matches(['\'', '"'])
                    .starts_with('#')
                {
                    return Err("SVG external resource resolution is blocked.".into());
                }
            }
        }
    }
    static FONTS: OnceLock<Arc<resvg::usvg::fontdb::Database>> = OnceLock::new();
    let fonts = FONTS.get_or_init(|| {
        let mut fonts = resvg::usvg::fontdb::Database::new();
        fonts.load_system_fonts();
        Arc::new(fonts)
    });
    let options = resvg::usvg::Options {
        resources_dir: None,
        fontdb: fonts.clone(),
        image_href_resolver: resvg::usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _| None),
            resolve_string: Box::new(|_, _| None),
        },
        ..Default::default()
    };
    let tree = resvg::usvg::Tree::from_data(&bytes, &options)
        .map_err(|_| "SVG cannot be rendered safely.")?;
    let size = tree.size().to_int_size();
    let (width, height) = (size.width(), size.height());
    if width == 0
        || height == 0
        || width > 16_384
        || height > 16_384
        || u64::from(width) * u64::from(height) * 4 > MAX_IMAGE as u64
    {
        return Err(BAD.into());
    }
    let mut image = resvg::tiny_skia::Pixmap::new(width, height).ok_or(BAD)?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::identity(),
        &mut image.as_mut(),
    );
    let mut rgba = image.take();
    // Resvg produces premultiplied RGBA; Iced's image handle expects straight RGBA.
    for pixel in rgba.chunks_exact_mut(4) {
        let alpha = u32::from(pixel[3]);
        if alpha != 0 {
            for value in &mut pixel[..3] {
                *value = ((u32::from(*value) * 255 + alpha / 2) / alpha).min(255) as u8;
            }
        }
    }
    Ok((width, height, rgba))
}

/// CC-84. Decode a fully authorized still to original-size straight RGBA. The
/// caller retains its file hash/grant; no temporary conversion replaces it.
pub fn decode_still(
    file: &mut File,
    info: &MediaInfo,
    cancelled: &AtomicBool,
) -> Result<Vec<u8>, String> {
    let size = u64::from(info.width) * u64::from(info.height) * 4;
    if !is_still(&info.format)
        || info.width == 0
        || info.height == 0
        || info.width > 16_384
        || info.height > 16_384
        || size > MAX_IMAGE as u64
    {
        return Err(BAD.into());
    }
    if info.format == "SVG" {
        let (width, height, bytes) = svg(file, cancelled)?;
        if (width, height) != (info.width, info.height) {
            return Err("SVG dimensions changed after import.".into());
        }
        return Ok(bytes);
    }
    let mut command = command("ffmpeg", file)?;
    command.args([
        "-nostdin",
        "-xerror",
        "-filter_threads",
        "1",
        "-noautorotate",
        "-max_pixels",
        "33554432",
        "-i",
        "fd:",
        "-map",
        "0:v:0",
        "-frames:v",
        "1",
        "-an",
        "-sn",
        "-dn",
        "-pix_fmt",
        "rgba",
        "-c:v",
        "rawvideo",
        "-threads",
        "1",
        "-f",
        "rawvideo",
        "pipe:1",
    ]);
    let bytes = output(command, size as usize, cancelled)?;
    if bytes.len() != size as usize {
        return Err(BAD.into());
    }
    Ok(bytes)
}

/// CC-84.01–04. Called only inside the isolated render worker. Metadata comes
/// from the container and codecs, never the supplied filename extension.
pub fn inspect_local(path: &Path) -> Result<MediaInfo, String> {
    let mut options = File::options();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK);
    }
    let mut file = options
        .open(path)
        .map_err(|_| "Select an accessible regular media file.")?;
    let before = file.metadata().map_err(|_| BAD)?;
    if !before.is_file() || before.len() == 0 {
        return Err("Select a nonempty regular media file.".into());
    }
    let mut magic = [0_u8; 4096];
    let read = file.read(&mut magic).map_err(|_| BAD)?;
    file.rewind().map_err(|_| BAD)?;
    let stopped = AtomicBool::new(false);
    let prefix = String::from_utf8_lossy(&magic[..read]);
    if prefix
        .trim_start_matches('\u{feff}')
        .trim_start()
        .starts_with('<')
    {
        let (width, height, _) = svg(&mut file, &stopped)?;
        return Ok(MediaInfo {
            duration_ms: 0,
            width,
            height,
            format: "SVG".into(),
            streams: vec![StreamInfo {
                index: 0,
                kind: "video".into(),
                codec: "svg".into(),
                time_base_num: 1,
                time_base_den: 1,
                duration_ts: None,
                width,
                height,
                frame_rate_num: 0,
                frame_rate_den: 1,
                sample_rate: 0,
                channels: 0,
                rotation: 0,
                alpha: true,
            }],
        });
    }
    let mut probe = command("ffprobe", &mut file)?;
    probe.args(["-show_entries", "format=format_name,duration:stream=index,codec_name,codec_type,width,height,time_base,avg_frame_rate,sample_rate,channels,duration,duration_ts,nb_frames,pix_fmt:stream_disposition=attached_pic:stream_tags=rotate:stream_side_data=rotation",
        "-of", "json", "fd:"]);
    let bytes = output(probe, 65_536, &stopped)?;
    let data: Value = serde_json::from_slice(&bytes).map_err(|_| BAD)?;
    let number =
        |value: &Value| -> Option<u64> { value.as_u64().or_else(|| value.as_str()?.parse().ok()) };
    let rational = |value: &Value| -> Option<(u32, u32)> {
        let (a, b) = value.as_str()?.split_once('/')?;
        let (a, b) = (a.parse::<u32>().ok()?, b.parse::<u32>().ok()?);
        (b > 0).then_some((a, b))
    };
    let seconds = |value: &Value| -> Option<f64> {
        value
            .as_f64()
            .or_else(|| value.as_str()?.parse().ok())
            .filter(|value| value.is_finite() && *value >= 0.)
    };
    let raw = data["streams"]
        .as_array()
        .filter(|streams| streams.len() <= 64)
        .ok_or(BAD)?;
    let mut streams = Vec::new();
    let mut duration = seconds(&data["format"]["duration"]).unwrap_or(0.);
    let mut frames = None;
    for stream in raw {
        let kind = stream["codec_type"].as_str().unwrap_or("");
        if !matches!(kind, "audio" | "video")
            || number(&stream["disposition"]["attached_pic"]) == Some(1)
        {
            continue;
        }
        let codec = stream["codec_name"]
            .as_str()
            .filter(|codec| !codec.is_empty() && codec.len() <= 64 && *codec != "unknown")
            .ok_or(BAD)?;
        let (time_base_num, time_base_den) = rational(&stream["time_base"])
            .filter(|(num, _)| *num != 0)
            .ok_or(BAD)?;
        let (width, height) = if kind == "video" {
            (
                number(&stream["width"]).ok_or(BAD)?,
                number(&stream["height"]).ok_or(BAD)?,
            )
        } else {
            (0, 0)
        };
        if width > 16_384 || height > 16_384 || (kind == "video" && (width == 0 || height == 0)) {
            return Err(BAD.into());
        }
        if let Some(seconds) = seconds(&stream["duration"]) {
            duration = duration.max(seconds);
        }
        if kind == "video" {
            frames = number(&stream["nb_frames"]);
        }
        let rotation = stream["side_data_list"]
            .as_array()
            .and_then(|values| values.iter().find_map(|value| value["rotation"].as_f64()))
            .or_else(|| {
                stream["tags"]["rotate"]
                    .as_str()
                    .and_then(|value| value.parse().ok())
            })
            .unwrap_or(0.);
        if !rotation.is_finite() {
            return Err(BAD.into());
        }
        let pix = stream["pix_fmt"].as_str().unwrap_or("");
        let (frame_rate_num, frame_rate_den) =
            rational(&stream["avg_frame_rate"]).unwrap_or((0, 1));
        streams.push(StreamInfo {
            index: u32::try_from(number(&stream["index"]).ok_or(BAD)?).map_err(|_| BAD)?,
            kind: kind.into(),
            codec: codec.into(),
            time_base_num,
            time_base_den,
            duration_ts: stream["duration_ts"].as_u64().filter(|n| *n > 0),
            width: width as u32,
            height: height as u32,
            frame_rate_num,
            frame_rate_den,
            sample_rate: number(&stream["sample_rate"])
                .unwrap_or(0)
                .try_into()
                .map_err(|_| BAD)?,
            channels: number(&stream["channels"])
                .unwrap_or(0)
                .try_into()
                .map_err(|_| BAD)?,
            rotation: rotation.round() as i32,
            alpha: pix.contains("rgba")
                || pix.contains("bgra")
                || pix.contains("argb")
                || pix.contains("abgr")
                || pix.contains("yuva")
                || pix.contains("gbrap")
                || pix == "pal8",
        });
    }
    if streams.is_empty() {
        return Err("No usable audio or video stream was found.".into());
    }
    let video = streams.iter().find(|stream| stream.kind == "video");
    let (width, height) = video.map_or((0, 0), |stream| (stream.width, stream.height));
    let names = data["format"]["format_name"].as_str().ok_or(BAD)?;
    let format = match names.split(',').next().ok_or(BAD)? {
        "mov" => {
            if magic[..read]
                .windows(4)
                .take(64)
                .any(|word| word == b"avif")
            {
                "AVIF"
            } else if width == 0 {
                "M4A"
            } else if magic[..read]
                .windows(4)
                .take(64)
                .any(|word| word == b"qt  ")
            {
                "MOV"
            } else {
                "MP4"
            }
        }
        "matroska" | "webm" => {
            if magic[..read].windows(4).any(|word| word == b"webm") {
                "WEBM"
            } else {
                "MKV"
            }
        }
        "png_pipe" => "PNG",
        "jpeg_pipe" => "JPEG",
        "webp_pipe" => "WEBP",
        "tiff_pipe" => "TIFF",
        "bmp_pipe" => "BMP",
        "avif" => "AVIF",
        "gif" => {
            if frames == Some(1) {
                "GIF-STILL"
            } else {
                "GIF"
            }
        }
        "apng" => "APNG",
        "wav" => "WAV",
        "aiff" => "AIFF",
        "mp3" => "MP3",
        "aac" => "AAC",
        "flac" => "FLAC",
        "ogg" => {
            if width == 0 && streams.iter().any(|stream| stream.codec == "opus") {
                "OPUS"
            } else {
                "OGG"
            }
        }
        "avi" => "AVI",
        "mpeg" => "MPEG",
        "mpegts" => "MPEG-TS",
        // New local A/V families share the same bounded stream validation
        // and initial decode. No extension can opt into another demuxer.
        name if DEMUXERS.split(',').any(|allowed| allowed == name) => name,
        _ => return Err("This container is not supported for safe local import.".into()),
    }
    .to_owned();
    let mut info = MediaInfo {
        duration_ms: 0,
        width,
        height,
        format,
        streams,
    };
    if is_still(&info.format) {
        decode_still(&mut file, &info, &stopped)?;
    } else {
        if !duration.is_finite() || duration <= 0. || duration * 1000. > u64::MAX as f64 {
            return Err("The source has no finite, readable duration.".into());
        }
        // Match existing saved display metadata's nearest-millisecond rounding;
        // exact editing clocks remain in the retained stream time bases.
        info.duration_ms = (duration * 1000.).round().max(1.) as u64;
        // Require an actual initial decode, not merely plausible headers.
        let mut decode = command("ffmpeg", &mut file)?;
        decode.args([
            "-nostdin",
            "-xerror",
            "-filter_threads",
            "1",
            "-max_pixels",
            "33554432",
            "-i",
            "fd:",
            "-map",
            "0:V:0?",
            "-map",
            "0:a:0?",
            "-t",
            "0.05",
            "-threads",
            "1",
            "-f",
            "null",
            "-",
        ]);
        output(decode, 0, &stopped)?;
    }
    let after = file.metadata().map_err(|_| BAD)?;
    if before.len() != after.len() || before.modified().ok() != after.modified().ok() {
        return Err("The original changed during inspection. Import it again.".into());
    }
    Ok(info)
}
