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
const BAD: &str = "Cannot read this media stream with the installed decoder.";

/// CC-08 / CC-84. Explicit diagnostic only: qualify the same software import
/// baseline on every platform. GPU SDKs and drivers cannot satisfy this gate.
pub fn verify_runtime() -> Result<std::collections::BTreeSet<String>, String> {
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
        ("QuickTime Animation", &["qtrle"]),
        ("Apple ProRes", &["prores"]),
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
    // CC-197. Report compiled video decoders separately from qualification.
    let mut readers = decoders
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let flags = fields.next()?;
            let name = fields.next()?;
            (flags.starts_with('V') && flags.len() == 6 && name != "=").then(|| name.to_owned())
        })
        .collect::<std::collections::BTreeSet<_>>();
    if let Ok(exe) = tool("oiiotool") {
        let mut cmd = Command::new(exe);
        cmd.arg("--help")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .env_remove("OIIO_LIBRARY_PATH");
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        if let Ok(help) = output(cmd, 256 * 1024, &stopped)
            && let Some((_, formats)) = String::from_utf8_lossy(&help)
                .split_once("Input formats supported:")
            && let Some((list, _)) = formats.split_once("Output formats supported:")
        {
            readers.extend(
                list.split(',')
                    .map(str::trim)
                    .filter(|entry| matches!(*entry, "raw" | "heif" | "fits" | "targa"))
                    .map(str::to_owned),
            );
        }
    }
    Ok(readers)
}

/// CC-11 / CC-84. The viewer, animation sandbox and workers share one
/// executable-relative toolchain. Never resolve a caller-supplied path.
pub fn tool(name: &str) -> Result<PathBuf, String> {
    use sha2::{Digest, Sha256};
    use std::collections::BTreeMap;
    use std::sync::Mutex;
    let worker = matches!(
        name,
        "creator-render"
            | "creator-capture"
            | "creator-animation"
            | "creator-analysis"
            | "creator-mlx"
    );
    let pin = matches!(name, "manimgl-1.7.2.sha256" | "manim-0.22.1.sha256");
    let cuda = match std::env::consts::OS {
        "linux" => matches!(name, "libcublas.so.12" | "libcublasLt.so.12" | "libcublas.so.13" | "libcublasLt.so.13"),
        "windows" => matches!(name, "cublas64_12.dll" | "cublasLt64_12.dll" | "cublas64_13.dll" | "cublasLt64_13.dll"),
        _ => false,
    };
    let registry = cfg!(target_os = "linux") && matches!(name, "pw-dump" | "bwrap");
    let openmp = cfg!(target_os = "linux") && name == "libgomp.so.1";
    if !worker
        && !pin
        && !cuda
        && !openmp
        && !registry
        && !matches!(name, "ffmpeg" | "ffprobe" | "oiiotool")
    {
        return Err("Unknown media tool.".into());
    }
    let exe = std::env::current_exe().map_err(|_| "Cannot locate media tools.")?;
    let root = exe.parent().ok_or("Cannot locate media tools.")?;
    let regular = |path: &Path| {
        path.symlink_metadata().is_ok_and(|m| {
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if m.file_attributes() & 0x400 != 0 {
                    return false;
                }
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if !pin && !cuda && !openmp && m.permissions().mode() & 0o111 == 0 {
                    return false;
                }
            }
            m.is_file()
        })
    };
    let sibling = |tool: &str| root.join(format!("{tool}{}", std::env::consts::EXE_SUFFIX));
    // CC-11.03. Only an unstaged Cargo tree may operate without an inventory.
    // Missing manifests, broken links and unreadable inventories are distinct.
    let cargo = if root.ends_with("deps") {
        root.parent().unwrap_or(root)
    } else {
        root
    };
    let contents = root.parent().filter(|p| {
        cfg!(target_os = "macos") && root.ends_with("MacOS") && p.ends_with("Contents")
    });
    let inventory = contents.map_or_else(
        || root.join("runtime-manifest.json"),
        |p| p.join("Resources/runtime-manifest.json"),
    );
    let target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-gnu",
        ("windows", "x86_64") => "x86_64-pc-windows-msvc",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        _ => return Err("Unsupported runtime architecture.".into()),
    };
    let invalid = || "The application runtime inventory is missing or invalid.".to_owned();
    let absent = |path: &Path| {
        path.symlink_metadata()
            .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
    };
    let development =
        contents.is_none() && cargo.join(".cargo-lock").is_file() && absent(&inventory);
    let relative = if cuda || openmp {
        let dir = if cuda { "cuda" } else { "lib" };
        if development || !root.join(dir).symlink_metadata().is_ok_and(|m| m.is_dir()) {
            return Err(invalid());
        }
        format!("{dir}/{name}")
    } else if pin {
        format!(
            "runtimes/{}-{}/{name}",
            std::env::consts::OS,
            std::env::consts::ARCH
        )
    } else {
        format!("{name}{}", std::env::consts::EXE_SUFFIX)
    };
    let path = if pin && let Some(base) = contents {
        base.join("Resources").join(&relative)
    } else {
        root.join(&relative)
    };
    let pair = matches!(name, "ffmpeg" | "ffprobe");
    if regular(&path) && (!pair || regular(&sibling("ffmpeg")) && regular(&sibling("ffprobe"))) {
        if development {
            return Ok(path);
        }
        // Parse once per process. The loaded candidate stays pinned until restart.
        // Never cache a missing, unreadable or partially staged inventory.
        type Inventory = BTreeMap<String, (u64, String)>;
        static FILES: OnceLock<Inventory> = OnceLock::new();
        if FILES.get().is_none() {
            let meta = inventory.symlink_metadata().map_err(|_| invalid())?;
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if meta.file_attributes() & 0x400 != 0 {
                    return Err(invalid());
                }
            }
            if !meta.is_file() || meta.len() > 32 << 20 {
                return Err(invalid());
            }
            #[derive(serde::Deserialize)]
            struct Entry {
                path: String,
                size: u64,
                sha256: String,
            }
            #[derive(serde::Deserialize)]
            struct Manifest {
                schema: u32,
                target: String,
                files: Vec<Entry>,
            }
            let input = File::open(&inventory).map_err(|_| invalid())?;
            let doc: Manifest =
                serde_json::from_reader(std::io::BufReader::new(input.take((32 << 20) + 1)))
                    .map_err(|_| invalid())?;
            if doc.schema != 1 || doc.target != target {
                return Err(invalid());
            }
            let mut files = Inventory::new();
            for entry in doc.files {
                // Keep executable and pin rows. CC-152 streams the complete
                // engine inventory only when an animation is requested.
                if entry.path.contains('/')
                    && !entry.path.ends_with(".sha256")
                    && !entry.path.starts_with("cuda/")
                    && entry.path != "lib/libgomp.so.1"
                {
                    continue;
                }
                if entry.sha256.len() != 64
                    || !entry.sha256.bytes().all(|b| b.is_ascii_hexdigit())
                    || files
                        .insert(entry.path, (entry.size, entry.sha256.to_ascii_lowercase()))
                        .is_some()
                {
                    return Err(invalid());
                }
            }
            let _ = FILES.set(files);
        }
        let mismatch =
            || format!("Runtime integrity check failed for {name}. Restore the application files.");
        let (size, expected) = FILES
            .get()
            .and_then(|m| m.get(&relative))
            .ok_or_else(mismatch)?;
        // Bound the cache to the fixed list of executable and pin names. Unix
        // tracks inode and change time. Windows retains a non-writable handle
        // denying replacement or mutation until this process exits.
        #[cfg(unix)]
        type Identity = (u64, u64, i64, i64);
        #[cfg(windows)]
        type Identity = File;
        static VERIFIED: Mutex<BTreeMap<PathBuf, Identity>> = Mutex::new(BTreeMap::new());
        #[cfg(unix)]
        let identity = |m: &std::fs::Metadata| {
            use std::os::unix::fs::MetadataExt;
            (m.dev(), m.ino(), m.ctime(), m.ctime_nsec())
        };
        let mut options = File::options();
        options.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.share_mode(1);
        }
        let mut handle = options.open(&path).map_err(|_| mismatch())?;
        let meta = handle.metadata().map_err(|_| mismatch())?;
        if *size == 0 || *size != meta.len() || !meta.is_file() {
            return Err(mismatch());
        }
        #[cfg(unix)]
        let key = identity(&meta);
        #[cfg(unix)]
        if VERIFIED.lock().map_err(|_| invalid())?.get(&path) == Some(&key) {
            return Ok(path);
        }
        #[cfg(windows)]
        if VERIFIED.lock().map_err(|_| invalid())?.contains_key(&path) {
            return Ok(path);
        }
        let mut digest = Sha256::new();
        let bytes = std::io::copy(&mut handle, &mut digest).map_err(|_| mismatch())?;
        if bytes != *size || format!("{:x}", digest.finalize()) != *expected {
            return Err(mismatch());
        }
        #[cfg(unix)]
        if identity(&path.symlink_metadata().map_err(|_| mismatch())?) != key {
            return Err(mismatch());
        }
        #[cfg(windows)]
        let key = handle;
        VERIFIED
            .lock()
            .map_err(|_| invalid())?
            .insert(path.clone(), key);
        return Ok(path);
    }
    // Only unstaged Linux Cargo runs may use the development toolchain.
    // A partial pack, link or unreadable marker must never trigger fallback.
    #[cfg(target_os = "linux")]
    {
        let absent = |p: PathBuf| {
            p.symlink_metadata()
                .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
        };
        if development
            && !worker
            && !pin
            && (registry || absent(cargo.join("runtimes")))
            && absent(sibling(name))
            && (registry || name == "oiiotool" || absent(sibling("ffmpeg")) && absent(sibling("ffprobe")))
        {
            let system = Path::new("/usr/bin").join(name);
            if regular(&system) {
                return Ok(system);
            }
        }
    }
    Err(format!(
        "Missing or invalid local media runtime ({name}). Restore the app's media tools."
    ))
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

/// CC-84 / CC-197. Only pass a private copy with a fixed name to
/// supplemental still readers. Never resolve filenames embedded in SVG.
fn rasterize(
    file: &mut File,
    format: &str,
    cancelled: &AtomicBool,
) -> Result<(u32, u32, Vec<u8>), String> {
    if format != "SVG" {
        let (reader, name) = match format {
            "RAW" => ("raw", "input.raw"),
            "TGA" => ("targa", "input.tga"),
            "FITS" => ("fits", "input.fits"),
            "HEIF-OIIO" => ("heif", "input.heic"),
            _ => return Err(BAD.into()),
        };
        let unavailable = format!(
            "This {reader} image needs a compatible OpenImageIO {reader} reader. You can also import a TIFF or PNG copy from the source application."
        );
        let exe = tool("oiiotool").map_err(|_| unavailable.clone())?;
        if file.metadata().map_err(|_| BAD)?.len() > MAX_IMAGE as u64 {
            return Err("Supplemental image exceeds the 128 MiB input limit.".into());
        }
        let folder = tempfile::tempdir().map_err(|_| BAD)?;
        let mut copy = File::create_new(folder.path().join(name)).map_err(|_| BAD)?;
        file.rewind().map_err(|_| BAD)?;
        if std::io::copy(&mut file.take(MAX_IMAGE as u64 + 1), &mut copy).map_err(|_| BAD)?
            > MAX_IMAGE as u64
        {
            return Err(BAD.into());
        }
        drop(copy);
        let command = || {
            let mut cmd = Command::new(&exe);
            cmd.current_dir(folder.path())
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .env_remove("OIIO_LIBRARY_PATH")
                .env("OMP_NUM_THREADS", "1")
                .args([
                    "--threads",
                    "1",
                    "--wildcardoff",
                    "--no-autopremult",
                    "--autoorient",
                ]);
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x0800_0000);
            }
            cmd
        };
        let input = format!("-i:type={reader}");
        let mut probe = command();
        probe.args(["--info", &input, name]);
        let header = output(probe, 4096, cancelled).map_err(|_| unavailable.clone())?;
        let header = std::str::from_utf8(&header).map_err(|_| BAD)?;
        // A TIFF thumbnail is not a decoded RAW photograph.
        if header.split_whitespace().last() != Some(reader) {
            return Err(unavailable);
        }
        let mut parts = header.split_once(':').ok_or(BAD)?.1.split_whitespace();
        let width = parts
            .next()
            .and_then(|v| v.parse::<u32>().ok())
            .ok_or(BAD)?;
        if parts.next() != Some("x") {
            return Err(BAD.into());
        }
        let height = parts
            .next()
            .and_then(|v| v.trim_end_matches(',').parse::<u32>().ok())
            .ok_or(BAD)?;
        if width == 0
            || height == 0
            || width > 16384
            || height > 16384
            || u64::from(width) * u64::from(height) * 4 > MAX_IMAGE as u64
        {
            return Err(BAD.into());
        }
        let mut convert = command();
        convert.args([&input, name, "-d", "uint8", "-o", "decoded.png"]);
        output(convert, 4096, cancelled)?;
        let png = File::open(folder.path().join("decoded.png")).map_err(|_| BAD)?;
        let mut decoder = png::Decoder::new(png);
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let mut decoder = decoder.read_info().map_err(|_| BAD)?;
        if !matches!(decoder.info().size(), (w,h) if (w,h)==(width,height) || (h,w)==(width,height))
            || decoder.output_buffer_size() > MAX_IMAGE
        {
            return Err(BAD.into());
        }
        let mut pixels = vec![0; decoder.output_buffer_size()];
        let frame = decoder.next_frame(&mut pixels).map_err(|_| BAD)?;
        if frame.color_type == png::ColorType::Rgba {
            return Ok((frame.width, frame.height, pixels));
        }
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for p in pixels.chunks_exact(frame.color_type.samples()) {
            rgba.extend_from_slice(&match p {
                &[r, g, b] => [r, g, b, 255],
                &[v, a] => [v, v, v, a],
                &[v] => [v, v, v, 255],
                _ => return Err(BAD.into()),
            });
        }
        return Ok((frame.width, frame.height, rgba));
    }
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
    if matches!(
        info.format.as_str(),
        "SVG" | "TGA" | "FITS" | "RAW" | "HEIF-OIIO"
    ) {
        let (width, height, bytes) = rasterize(file, &info.format, cancelled)?;
        if (width, height) != (info.width, info.height) {
            return Err("Image dimensions changed after import.".into());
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

/// CC-84.01–04. Inspect content in the worker. For an already verified animated
/// WebP grant, optionally stream the same composited frames to a private APNG.
/// This preserves millisecond timing and alpha without replacing the original.
pub fn inspect_local(
    path: &Path,
    animation: Option<(&File, &mut File, &AtomicBool)>,
) -> Result<MediaInfo, String> {
    let mut options = File::options();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK);
    }
    let mut file = match &animation {
        Some((grant, _, _)) => grant.try_clone(),
        #[cfg(target_os = "macos")]
        None if path == Path::new("/dev/fd/0") => {
            use std::os::fd::AsFd;
            std::io::stdin().as_fd().try_clone_to_owned().map(File::from)
        }
        None => options.open(path),
    }
    .map_err(|_| "Select an accessible regular media file.")?;
    file.rewind().map_err(|_| BAD)?;
    let before = file.metadata().map_err(|_| BAD)?;
    if !before.is_file() || before.len() == 0 {
        return Err("Select a nonempty regular media file.".into());
    }
    let mut magic = [0_u8; 4096];
    let read = file.read(&mut magic).map_err(|_| BAD)?;
    file.rewind().map_err(|_| BAD)?;
    let stopped = AtomicBool::new(false);
    if read >= 30 && &magic[..4] == b"RIFF" && &magic[8..16] == b"WEBPVP8X" && magic[20] & 2 != 0 {
        const INVALID: &str = "Cannot decode the animated WebP frame data.";
        let u24 = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], 0]);
        let width = 1 + u24(&magic[24..]);
        let height = 1 + u24(&magic[27..]);
        // Check dimensions before entering the native decoder. Its animation
        // API holds previous and current canvases to resolve blend/disposal.
        if width > 16384
            || height > 16384
            || u64::from(width) * u64::from(height) > 3840 * 2160
            || before.len() > MAX_IMAGE as u64
        {
            return Err("Animated WebP exceeds the decoder canvas or input memory limit.".into());
        }
        let mut data = Vec::with_capacity(before.len() as usize);
        (&mut file)
            .take(before.len())
            .read_to_end(&mut data)
            .map_err(|_| INVALID)?;
        if data.len() as u64 != before.len()
            || u64::from(u32::from_le_bytes(magic[4..8].try_into().unwrap())) + 8 != before.len()
        {
            return Err(INVALID.into());
        }
        // Count declared frames independently. The decoder iterator also
        // returns EOF on error, so a readable prefix alone is insufficient.
        let mut rest = &data[12..];
        let mut frames = 0u32;
        let mut samples = 0u32;
        let mut duration = 0u64;
        while !rest.is_empty() {
            let header = rest.get(..8).ok_or(INVALID)?;
            let n = u32::from_le_bytes(header[4..].try_into().unwrap()) as usize;
            if &header[..4] == b"ANMF" {
                if n < 16 {
                    return Err(INVALID.into());
                }
                let delay = u24(rest.get(20..23).ok_or(INVALID)?).max(1);
                duration += u64::from(delay);
                frames += 1;
                samples += delay.div_ceil(u16::MAX as u32);
            }
            rest = rest.get(8 + n + (n & 1)..).ok_or(INVALID)?;
        }
        if frames == 0 || duration > i32::MAX as u64 {
            return Err(INVALID.into());
        }
        let decoder = webp_animation::Decoder::new_with_options(
            &data,
            webp_animation::DecoderOptions {
                use_threads: false,
                ..Default::default()
            },
        )
        .map_err(|_| INVALID)?;
        if decoder.dimensions() != (width, height) {
            return Err(INVALID.into());
        }
        let mut decoded = decoder.into_iter();
        if let Some((_, dest, cancel)) = animation {
            let space = fs4::available_space(std::env::temp_dir())
                .map_err(|_| "Cannot check animation storage.")?;
            let write_error = "Cannot stage animated WebP. Check temporary disk space.";
            let check = dest.try_clone().map_err(|_| write_error)?;
            let mut encoder = png::Encoder::new(&mut *dest, width, height);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.set_compression(png::Compression::Fast);
            encoder.set_animated(samples, 1).map_err(|_| INVALID)?;
            let mut writer = encoder.write_header().map_err(|_| write_error)?;
            let mut last = 0;
            let mut total = 0u64;
            for _ in 0..frames {
                if cancel.load(Ordering::Acquire) {
                    return Err("WebP decode cancelled.".into());
                }
                let frame = decoded.next().ok_or(INVALID)?;
                let mut delay = frame
                    .timestamp()
                    .checked_sub(last)
                    .filter(|v| *v >= 0)
                    .ok_or(INVALID)?
                    .max(1) as u32;
                last = frame.timestamp();
                total += u64::from(delay);
                while delay > 0 {
                    if cancel.load(Ordering::Acquire) {
                        return Err("WebP decode cancelled.".into());
                    }
                    if check.metadata().map_err(|_| write_error)?.len() + frame.data().len() as u64
                        > space / 4
                    {
                        return Err(write_error.into());
                    }
                    let span = delay.min(u16::MAX as u32);
                    writer
                        .set_frame_delay(span as u16, 1000)
                        .map_err(|_| INVALID)?;
                    writer
                        .write_image_data(frame.data())
                        .map_err(|_| write_error)?;
                    delay -= span;
                }
            }
            if total != duration || decoded.next().is_some() {
                return Err(INVALID.into());
            }
            writer.finish().map_err(|_| write_error)?;
        } else {
            for _ in 0..frames {
                decoded.next().ok_or(INVALID)?;
            }
            if decoded.next().is_some() {
                return Err(INVALID.into());
            }
        }
        if file.metadata().map_err(|_| INVALID)?.modified().ok() != before.modified().ok() {
            return Err("The WebP changed during inspection.".into());
        }
        return Ok(MediaInfo {
            duration_ms: duration,
            width,
            height,
            format: "WEBP-ANIM".into(),
            streams: vec![StreamInfo {
                index: 0,
                kind: "video".into(),
                codec: "webp".into(),
                time_base_num: 1,
                time_base_den: 1000,
                duration_ts: Some(duration),
                width,
                height,
                frame_rate_num: 0,
                frame_rate_den: 1,
                sample_rate: 0,
                channels: 0,
                rotation: 0,
                premultiplied: Some(false),
                alpha: magic[20] & 16 != 0,
            }],
        });
    }
    if animation.is_some() {
        return Err("Expected an animated WebP source.".into());
    }
    let prefix = String::from_utf8_lossy(&magic[..read]);
    let mut footer = [0; 18];
    let heif = &magic[4..8] == b"ftyp"
        && matches!(
            &magic[8..12],
            b"heic" | b"heix" | b"mif1" | b"heim" | b"heis"
        )
        && !magic[..read]
            .windows(4)
            .take(64)
            .any(|word| word == b"avif");
    let supplemental = if magic.starts_with(b"SIMPLE  =") {
        Some("FITS")
    } else if magic.starts_with(b"FUJIFILMCCD-RAW")
        || magic.starts_with(b"IIRO")
        || magic.starts_with(b"IIU\0")
        || &magic[4..12] == b"ftypcrx "
        || (magic.starts_with(b"II*\0") && &magic[8..12] == b"CR\x02\0")
    {
        Some("RAW")
    } else if before.len() >= 26
        && magic[1] <= 1
        && matches!(magic[2], 1..=3 | 9..=11)
        && file.seek(std::io::SeekFrom::End(-18)).is_ok()
        && file.read_exact(&mut footer).is_ok()
        && &footer == b"TRUEVISION-XFILE.\0"
    {
        Some("TGA")
    } else if prefix
        .trim_start_matches('\u{feff}')
        .trim_start()
        .starts_with('<')
    {
        Some("SVG")
    } else {
        None
    };
    let supplemental_info = |file: &mut File, format: &str| -> Result<MediaInfo, String> {
        let (width, height, _) = rasterize(file, format, &stopped)?;
        return Ok(MediaInfo {
            duration_ms: 0,
            width,
            height,
            format: format.into(),
            streams: vec![StreamInfo {
                index: 0,
                kind: "video".into(),
                codec: format.to_ascii_lowercase(),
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
                premultiplied: Some(false),
                alpha: true,
            }],
        });
    };
    if let Some(format) = supplemental {
        return supplemental_info(&mut file, format);
    }
    let mut probe = command("ffprobe", &mut file)?;
    probe.args(["-show_entries", "format=format_name,duration:format_tags=major_brand,compatible_brands:stream=index,codec_name,codec_type,width,height,time_base,avg_frame_rate,r_frame_rate,sample_rate,channels,duration,duration_ts,nb_frames,pix_fmt,alpha_mode:stream_disposition=attached_pic:stream_tags=rotate,alpha_mode,ALPHA_MODE:stream_side_data=rotation",
        "-of", "json", "fd:"]);
    let bytes = match output(probe, 65_536, &stopped) {
        Err(_) if heif => return supplemental_info(&mut file, "HEIF-OIIO"),
        result => result?,
    };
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
        if width > 16_384 || height > 16_384 {
            return Err("Image dimensions exceed the decoder surface limit.".into());
        }
        if kind == "video" && (width == 0 || height == 0) {
            return Err(format!("Cannot read the {codec} frame dimensions."));
        }
        if let Some(seconds) = seconds(&stream["duration"]) {
            duration = duration.max(seconds);
        }
        if let Some(ticks) = number(&stream["duration_ts"]) {
            duration = duration.max(ticks as f64 * f64::from(time_base_num) / f64::from(time_base_den));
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
            rational(&stream["avg_frame_rate"])
                .filter(|(n, _)| *n != 0)
                .or_else(|| rational(&stream["r_frame_rate"]))
                .unwrap_or((0, 1));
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
            premultiplied: match stream["alpha_mode"].as_str() {
                Some("premultiplied") => Some(true),
                Some("straight") => Some(false),
                _ => None,
            },
            alpha: matches!(stream["alpha_mode"].as_str(), Some("straight" | "premultiplied"))
                || stream["tags"]["alpha_mode"] == "1"
                || stream["tags"]["ALPHA_MODE"] == "1"
                || pix.starts_with("ya")
                || pix.contains("rgba")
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
    let info_label;
    let format = match names.split(',').next().ok_or(BAD)? {
        "mov" => {
            if magic[..read]
                .windows(4)
                .take(64)
                .any(|word| word == b"avif")
            {
                "AVIF"
            } else if magic.get(4..8) == Some(b"ftyp")
                && matches!(
                    &magic[8..12],
                    b"heic" | b"heix" | b"mif1" | b"heim" | b"heis"
                )
            {
                "HEIF"
            } else if width == 0 {
                "M4A"
            } else if data["format"]["tags"]["major_brand"] == "qt  "
                || data["format"]["tags"]["compatible_brands"]
                    .as_str()
                    .is_some_and(|brands| brands.as_bytes().chunks_exact(4).any(|b| b == b"qt  "))
                // QuickTime movies predating ftyp may start with a movie,
                // wide or media-data atom. Require a decoded MOV-family stream.
                || (data["format"]["tags"]["major_brand"].is_null()
                    && matches!(&magic[4..8], b"moov" | b"wide" | b"mdat"))
            {
                "MOV"
            } else if let Some(brand) = data["format"]["tags"]["major_brand"].as_str()
                && brand.starts_with("3g")
            {
                if brand.starts_with("3g2") { "3G2" } else { "3GP" }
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
        "ico" => "ICO",
        name if name.ends_with("_pipe") && DEMUXERS.split(',').any(|v| v == name) => {
            let label = name.trim_end_matches("_pipe").to_ascii_uppercase();
            if !is_still(&label) {
                return Err(BAD.into());
            }
            info_label = label;
            &info_label
        }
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
        if u64::from(width) * u64::from(height) * 4 > MAX_IMAGE as u64 {
            return Err("The decoded image exceeds the 128 MiB surface limit.".into());
        }
        if let Err(error) = decode_still(&mut file, &info, &stopped) {
            if heif {
                return supplemental_info(&mut file, "HEIF-OIIO");
            }
            return Err(error);
        }
    } else {
        // Elementary streams can omit both movie and track durations. Only
        // count decoded frames for these single, fixed-rate video sources.
        // Keep the same descriptor, single decoder thread and probe deadline.
        if duration == 0.
            && let [video] = info.streams.as_slice()
            && video.kind == "video"
            && video.frame_rate_num > 0
            && matches!(names, "h261" | "h263" | "h264" | "hevc" | "vvc" | "av1" | "obu"
                | "mpegvideo" | "m4v" | "dnxhd" | "dirac" | "vc1" | "mjpeg" | "mjpeg_2000"
                | "apv" | "dv" | "yuv4mpegpipe" | "ivf" | "avs2" | "avs3" | "cavsvideo")
        {
            let count = if let Some(n) = frames.filter(|n| *n > 0) {
                n
            } else {
                let mut scan = command("ffprobe", &mut file)?;
                scan.args(["-max_pixels", "33554432", "-select_streams", "v:0", "-count_frames",
                    "-show_entries", "stream=nb_read_frames", "-of", "json", "fd:"]);
                let result: Value = serde_json::from_slice(&output(scan, 4096, &stopped)?)
                    .map_err(|_| BAD)?;
                number(&result["streams"][0]["nb_read_frames"]).ok_or(BAD)?
            };
            duration = count as f64 * f64::from(video.frame_rate_den) / f64::from(video.frame_rate_num);
        }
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
