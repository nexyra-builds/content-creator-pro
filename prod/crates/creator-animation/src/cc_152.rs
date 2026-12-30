//! CC-152 · Implement the pinned 3b1b ManimGL adapter
//! Assignment: planning/tickets/CC-152.md
//! Prerequisites: CC-148, CC-149, CC-150, CC-151

use creator_contracts::{Failure, TaskContext, domain::*};
use std::path::Path;

// Only trusted Rust code constructs invocations. Source data never selects a
// host executable, output location, network setting or sandbox arguments.
pub(crate) struct Invocation<'a> {
    pub stage: &'static str,
    pub args: &'a [&'a str],
    pub runtime: Option<&'a Path>,
    pub input: Option<&'a Path>,
    pub output: &'a Path,
    pub max_output: u64,
    pub failure: &'static str,
}

#[cfg(target_os = "linux")]
pub(crate) use crate::cc_149::confine_linux_scene as run;
#[cfg(any(windows, target_os = "macos"))]
pub(crate) fn run(
    ctx: &TaskContext,
    policy: &IsolationPolicy,
    job: &Invocation<'_>,
) -> Result<(), Failure> {
    #[cfg(windows)]
    use crate::cc_150::confine_windows_scene as confine;
    #[cfg(target_os = "macos")]
    use crate::cc_151::confine_macos_scene as confine;
    use std::{
        fs,
        io::{Read, Write},
        sync::atomic::Ordering,
        time::Instant,
    };
    let denied =
        Failure::Unavailable("ISOLATION_UNAVAILABLE · Cannot start a private animation session.");
    let io = |_| denied.clone();
    let start = Instant::now();
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) || policy.abort_group.load(Ordering::Acquire) {
            Err(Failure::Cancelled("Render stopped."))
        } else if start.elapsed() >= policy.deadline {
            Err(Failure::Unavailable(
                "Time limit reached. Reduce the scene length or complexity.",
            ))
        } else {
            Ok(())
        }
    };
    check()?;
    if policy.budget.threads == 0
        || policy.budget.ram_bytes == 0
        || job.max_output == 0
        || policy.budget.scratch_bytes == 0
    {
        return Err(denied);
    }
    let (program, phase) = match job.stage {
        "probe" | "community-probe" => ("python", "Starting the local renderer"),
        "render" | "community-render" => ("python", "Calculating scene timing"),
        "inspect" => ("ffprobe", "Checking rendered frames"),
        "normalize" => ("ffmpeg", "Encoding the transparent movie"),
        "verify" => ("ffprobe", "Verifying frame rate and duration"),
        "preview" => ("ffmpeg", "Preparing playback"),
        "edges" => ("ffmpeg", "Checking transparency over black and white"),
        "join" => ("ffmpeg", "Assembling animation segments"),
        _ => return Err(denied),
    };
    if policy.segment.is_none()
        && let Ok(mut p) = policy.progress.lock()
    {
        p.phase = phase;
    }
    let private = tempfile::Builder::new()
        .prefix("nexyra-")
        .tempdir()
        .map_err(io)?;
    let root = private.path();
    let work = root.join("work");
    let tools = root.join("tools");
    let src = root.join("input");
    fs::create_dir(&work).map_err(io)?;
    fs::create_dir(&tools).map_err(io)?;
    // Keep the project, the editor and their ACLs outside the worker. Windows
    // grants its per-job SID access only to private copies. macOS can constrain
    // reads to the exact authenticated pack and relocated media executables.
    let regular = |m: fs::Metadata| -> Result<fs::Metadata, Failure> {
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if m.file_attributes() & 0x400 != 0 {
                return Err(denied.clone());
            }
        }
        if !m.is_dir() && !m.is_file() {
            return Err(denied.clone());
        }
        Ok(m)
    };
    let mut pending = Vec::new();
    if let Some(input) = job.input {
        pending.push((input.to_owned(), src.clone()));
    }
    #[cfg(windows)]
    if let Some(runtime) = job.runtime {
        pending.push((runtime.to_owned(), root.join("runtime")));
    }
    while let Some((from, to)) = pending.pop() {
        check()?;
        if regular(from.symlink_metadata().map_err(io)?)?.is_dir() {
            fs::create_dir(&to).map_err(io)?;
            for entry in from.read_dir().map_err(io)? {
                let entry = entry.map_err(io)?;
                pending.push((entry.path(), to.join(entry.file_name())));
            }
        } else {
            fs::copy(from, to).map_err(io)?;
        }
    }
    let tool = |name: &str| -> Result<std::path::PathBuf, Failure> {
        let file = creator_probe::tool(name).map_err(|_| denied.clone())?;
        #[cfg(windows)]
        {
            let local = tools.join(format!("{name}.exe"));
            fs::copy(file, &local).map_err(io)?;
            Ok(local)
        }
        #[cfg(target_os = "macos")]
        Ok(file)
    };
    let exe = if program == "python" {
        let runtime = job.runtime.ok_or(denied.clone())?;
        if !regular(runtime.symlink_metadata().map_err(io)?)?.is_dir() {
            return Err(denied);
        }
        #[cfg(windows)]
        let runtime = {
            let copy = root.join("runtime");
            // CC-11 / CC-152. Never install an ICD or replace a system DLL.
            // Only this job's interpreter sees the verified CPU renderer.
            if policy.budget.gpu_bytes == 0 && !job.stage.starts_with("community-") {
                for dll in ["opengl32.dll", "libgallium_wgl.dll"] {
                    let from = copy.join("software-gl").join(dll);
                    if !regular(from.symlink_metadata().map_err(io)?)?.is_file() {
                        return Err(denied);
                    }
                    fs::rename(from, copy.join(dll)).map_err(io)?;
                }
            }
            copy
        };
        runtime.join(if cfg!(windows) {
            "python.exe"
        } else {
            "bin/python3.13"
        })
    } else {
        tool(program)?
    };
    if !regular(exe.symlink_metadata().map_err(io)?)?.is_file() {
        return Err(denied);
    }
    let media = if program == "python" {
        tool("ffmpeg")?
    } else {
        exe.clone()
    };
    let text = |p: &Path| p.to_str().map(str::to_owned).ok_or(denied.clone());
    let input = text(&src)?;
    let dir = text(&work)?;
    let mut output = root.join("stdout");
    let mut args = Vec::new();
    // The Linux shell wrapper and its virtual mount names never enter the
    // native command line. FFmpeg receives only adapter-owned options.
    match job.stage {
        "normalize" => {
            output = work.join("verified.mov");
            args.extend(
                [
                    "-v",
                    "error",
                    "-nostdin",
                    "-xerror",
                    "-threads",
                    "1",
                    "-f",
                    "mov",
                    "-i",
                    &input,
                    "-an",
                    "-map_metadata",
                    "-1",
                    "-map_chapters",
                    "-1",
                    "-map",
                    "0:v:0",
                    "-filter_threads",
                    "1",
                    "-vf",
                    job.args[4],
                    "-fps_mode",
                    "passthrough",
                    "-c:v",
                    "qtrle",
                    "-threads",
                    "1",
                    "-pix_fmt",
                    "argb",
                    "-color_primaries", "bt709",
                    "-color_trc", "bt709",
                    "-colorspace", "bt709",
                    "-movflags",
                    "+write_colr",
                    "verified.mov",
                ]
                .map(String::from),
            );
        }
        "join" => {
            output = work.join("scene.mov");
            args.extend(
                [
                    "-v",
                    "error",
                    "-nostdin",
                    "-xerror",
                    "-f",
                    "concat",
                    "-safe",
                    "1",
                    "-i",
                    &text(&src.join("order.ffconcat"))?,
                    "-map",
                    "0:v:0",
                    "-an",
                    "-c",
                    "copy",
                    "scene.mov",
                ]
                .map(String::from),
            );
        }
        stage => {
            let first = if matches!(stage, "render" | "community-render") {
                output = work.join("scene.mov");
                5
            } else {
                1
            };
            for &arg in &job.args[first..] {
                args.push(match arg {
                    "/work" => dir.clone(),
                    "/src" => input.clone(),
                    _ if arg.starts_with("/src/") => text(&src.join(&arg[5..]))?,
                    _ => arg.to_owned(),
                });
            }
        }
    }
    let threads = policy.budget.threads.clamp(1, 256).to_string();
    let env = [
        ("HOME", dir.clone()),
        ("TMPDIR", dir.clone()),
        ("TEMP", dir.clone()),
        ("TMP", dir.clone()),
        ("USERPROFILE", dir),
        ("PATH", text(media.parent().ok_or(denied.clone())?)?),
        ("NX_SCENE_INPUT", input),
        ("NX_MEDIA_TOOL", text(&media)?),
        ("LANG", "en_US.UTF-8".into()),
        ("OMP_NUM_THREADS", threads.clone()),
        ("OPENBLAS_NUM_THREADS", threads.clone()),
        #[cfg(windows)]
        ("LP_NUM_THREADS", threads.clone()),
        ("VECLIB_MAXIMUM_THREADS", threads),
    ];
    #[cfg(windows)]
    let env = {
        let mut vars = env.to_vec();
        if program == "python"
            && policy.budget.gpu_bytes == 0
            && !job.stage.starts_with("community-")
        {
            vars.push(("GALLIUM_DRIVER", "llvmpipe".into()));
        }
        vars
    };
    let err = root.join("stderr");
    let mut stream = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&err)
        .map_err(io)?;
    let mut line = Vec::with_capacity(128);
    let mut tick = || {
        check()?;
        // CC-150/151. FFmpeg and both scene engines can write directly
        // into work instead of stdout. Monitor the actual result during
        // execution, including diagnostics in the scratch allowance.
        let log_bytes = stream.metadata().map_err(io)?.len();
        let mut total = log_bytes;
        if !regular(work.symlink_metadata().map_err(io)?)?.is_dir() {
            return Err(denied.clone());
        }
        let stdout = root.join("stdout");
        for path in std::iter::once(&stdout).chain((output != stdout).then_some(&output)) {
            match path.symlink_metadata() {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => return Err(denied.clone()),
                Ok(metadata) => {
                    let metadata = regular(metadata)?;
                    if !metadata.is_file() {
                        return Err(denied.clone());
                    }
                    total = total.saturating_add(metadata.len());
                    if metadata.len() > job.max_output {
                        return Err(Failure::Unavailable(
                            "The animation exceeded its output budget.",
                        ));
                    }
                }
            }
        }
        if log_bytes > 16 << 20 || total > policy.budget.scratch_bytes {
            return Err(Failure::Unavailable(
                "The animation exceeded its temporary storage budget.",
            ));
        }
        if matches!(job.stage, "render" | "community-render") {
            let mut block = [0; 8192];
            let n = stream.read(&mut block).map_err(io)?;
            for &b in &block[..n] {
                if !matches!(b, b'\n' | b'\r') {
                    if line.len() < 128 {
                        line.push(b);
                    }
                    continue;
                }
                if let Ok(s) = std::str::from_utf8(&line)
                    && let Some((a, b)) =
                        s.strip_prefix("NX_FRAME ").and_then(|s| s.split_once(' '))
                    && let (Ok(f), Ok(t)) = (a.parse::<u32>(), b.parse::<u32>())
                    && f > 0
                    && let Ok(mut p) = policy.progress.lock()
                {
                    p.phase = "Rendering frames";
                    if let Some(i) = policy.segment {
                        if let Some(slot) = p.segments.get_mut(i) {
                            slot.frames = slot.frames.max(f.into());
                            slot.expected = t.into();
                        }
                        p.frames = p.segments.iter().map(|s| s.frames).sum();
                    } else if u64::from(f) > p.frames {
                        if p.frames == 0 {
                            p.started = Instant::now();
                        }
                        p.frames = f.into();
                        p.expected = t.into();
                    }
                }
                line.clear();
            }
        }
        Ok(())
    };
    confine(policy, job, root, &exe, &media, &args, &env, &mut tick)?;
    tick()?;
    // Never copy a worker-selected path or promote a link. All descendants
    // must have exited before reading the single expected result.
    if !regular(work.symlink_metadata().map_err(io)?)?.is_dir() {
        return Err(denied);
    }
    let meta = regular(output.symlink_metadata().map_err(io)?)?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > job.max_output {
        return Err(Failure::Invalid(job.failure));
    }
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.nlink() != 1 {
            return Err(denied);
        }
    }
    let source = fs::File::open(output).map_err(io)?;
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Storage::FileSystem::{
            BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
        };
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        // SAFETY: the file remains open and the API writes one complete record.
        #[allow(unsafe_code)]
        let success = unsafe { GetFileInformationByHandle(source.as_raw_handle(), &mut info) };
        if success == 0 || info.nNumberOfLinks != 1 {
            return Err(denied);
        }
    }
    let mut source = source.take(meta.len());
    // CC-150/151. A cancellation during the final bounded copy must not
    // leave a partial output, or replace a previous successful artifact.
    let mut dest = tempfile::NamedTempFile::new_in(job.output.parent().ok_or(denied.clone())?)
        .map_err(io)?;
    let mut buffer = vec![0; 262144];
    while source.limit() > 0 {
        check()?;
        let n = source.read(&mut buffer).map_err(io)?;
        if n == 0 {
            return Err(Failure::Invalid(job.failure));
        }
        dest.write_all(&buffer[..n]).map_err(io)?;
    }
    check()?;
    dest.persist_noclobber(job.output).map_err(|_| Failure::Unavailable(job.failure))?;
    Ok(())
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
pub(crate) fn run(_: &TaskContext, _: &IsolationPolicy, _: &Invocation<'_>) -> Result<(), Failure> {
    Err(Failure::Unavailable(
        "ISOLATION_UNAVAILABLE · This build has no qualified native scene helper.",
    ))
}

/// CC-152 · Implement the pinned 3b1b ManimGL adapter
///
/// The selected engine has its own manimlib API, windowless output and CLI semantics.
///
/// A custom ManimGL scene renders against the chosen commit with accurate capability reporting.
///
/// # Implementation checklist
/// - [ ] `CC-152.01` Probe CLI flags and renderer before advertising support.
/// - [ ] `CC-152.02` Select a named scene without interactive input.
/// - [ ] `CC-152.03` Qualify file and transparent output separately.
/// - [ ] `CC-152.04` Distinguish final still, animation index, frame sequence and time selection.
/// - [ ] `CC-152.05` Report actual native integer FPS and require explicit fractional conform.
/// - [ ] `CC-152.06` Never silently switch engines.
///
/// # Required behavior and failure handling
/// Render a known GL scene and request unsupported fractional native matching. Reject it clearly, then test approved conform and a missing graphics backend.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn render_pinned_manimgl(
    ctx: &TaskContext,
    request: &SceneRequest,
    policy: &IsolationPolicy,
    sources: &SceneSources,
    runtime: &Path,
    staging: &Path,
) -> Result<SceneArtifact, Failure> {
    use sha2::{Digest as _, Sha256};
    use std::{fs, io::Read, sync::atomic::Ordering};
    // CC-152 / CC-153 share authenticated staging, sandbox policy and output
    // identity. The selected engine owns its own CLI and render invocation.
    let bad = Failure::Invalid("Select a saved scene and check its source.");
    let community = matches!(request.pin.engine, SceneEngine::ManimCommunity);
    let pin_error = Failure::Unavailable(if community {
        "The approved Manim Community 0.22.1 runtime is missing or has changed."
    } else {
        "The approved ManimGL 1.7.2 runtime is missing or has changed."
    });
    let io = |_| Failure::Unavailable("Cannot stage animation. Check available storage.");
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("Render stopped."));
    }
    if request.pin.pin_id != (if community {"manim-0.22.1"} else {"manimgl-1.7.2"})
        || request.pin.version != (if community { "0.22.1" } else { "1.7.2" })
        || Some(request.source.revision.0) != ctx.revision
        || ctx.project.is_none_or(|id| id.to_string()!=request.source.project_id)
        || sources.scene.as_ref() != Some(&request.scene_id)
        || !sources.files.contains_key(&sources.active)
        || policy.inputs.len() != sources.files.len()+sources.resources.len()
        || !policy.inputs.iter().map(|v| &v.0).eq(sources.files.keys().chain(sources.resources.keys()))
    {
        return Err(bad);
    }
    if request.target.codec != "qtrle" || request.target.alpha_mode != "straight"
        || request.target.pixel_aspect.numerator != request.target.pixel_aspect.denominator
        || request.target.color_space != "bt709" {
        return Err(Failure::Invalid("Choose square pixels and BT.709 for a transparent animation movie."));
    }
    let fps = request.target.fps;
    let (w, h) = (request.target.width, request.target.height);
    let native = (fps.numerator.get() as f64 / fps.denominator.get() as f64).round() as u32;
    if fps.denominator.get() != 1 && !request.timing.allow_frame_resampling_preserving_duration
        || !(1..=240).contains(&native)
        || w == 0
        || h == 0
        || w > 8192
        || h > 8192
    {
        return Err(Failure::Invalid(
            "Choose an integer FPS for the scene. Fractional conform requires separate approval.",
        ));
    }
    let draft = crate::cc_147::open_animation_authoring(
        ctx,
        Selection::WholeVideo,
        None,
        None,
        Some(&sources.files[&sources.active]),
        Some(&request.pin.engine),
    )?;
    if !draft.classes.contains(&request.scene_id) {
        return Err(bad);
    }
    if !runtime.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return Err(pin_error);
    }
    // Authenticate the installed runtime independently of project-supplied
    // metadata. Reject added modules as well as modified or missing files.
    let manifest = fs::read(runtime.join("SHA256SUMS")).map_err(|_| pin_error.clone())?;
    if <[u8; 32]>::from(Sha256::digest(&manifest)) != request.pin.digest {
        return Err(pin_error);
    }
    let mut expected = std::collections::BTreeMap::new();
    for row in std::str::from_utf8(&manifest)
        .map_err(|_| pin_error.clone())?
        .lines()
    {
        let (digest, name) = row.split_once("  ").ok_or(pin_error.clone())?;
        if expected.insert(name, digest).is_some() {
            return Err(pin_error);
        }
    }
    let mut directories = vec![runtime.to_path_buf()];
    let mut files = Vec::with_capacity(expected.len());
    while let Some(dir) = directories.pop() {
        for item in dir.read_dir().map_err(|_| pin_error.clone())? {
            if ctx.cancelled.load(Ordering::Acquire) {
                return Err(Failure::Cancelled("Render stopped."));
            }
            let path = item.map_err(|_| pin_error.clone())?.path();
            let meta = path.symlink_metadata().map_err(|_| pin_error.clone())?;
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if meta.file_attributes() & 0x400 != 0 {
                    return Err(pin_error);
                }
            }
            if meta.is_dir() {
                directories.push(path);
                continue;
            }
            if !meta.is_file() {
                return Err(pin_error);
            }
            let name = path
                .strip_prefix(runtime)
                .ok()
                .and_then(Path::to_str)
                .ok_or(pin_error.clone())?
                .replace('\\', "/");
            if name == "SHA256SUMS" {
                continue;
            }
            let digest = expected.remove(name.as_str()).ok_or(pin_error.clone())?;
            files.push((path, digest, meta.len()));
        }
    }
    if !expected.is_empty() {
        return Err(pin_error);
    }
    // The package mixes tiny Python modules and large native objects. Read each
    // file sequentially and let available workers steal independent files.
    use rayon::prelude::*;
    files.sort_unstable_by_key(|item| std::cmp::Reverse(item.2));
    let verify = |block: &mut Vec<u8>,
                  (path, digest, _): &(std::path::PathBuf, &str, u64)|
     -> Result<(), Failure> {
        let mut file = fs::File::open(path).map_err(io)?;
        let mut hash = Sha256::new();
        loop {
            if ctx.cancelled.load(Ordering::Acquire) {
                return Err(Failure::Cancelled("Render stopped."));
            }
            let n = file.read(block).map_err(io)?;
            if n == 0 {
                break;
            }
            hash.update(&block[..n]);
        }
        if format!("{:x}", hash.finalize()) != *digest {
            return Err(pin_error.clone());
        }
        Ok(())
    };
    let mut block = vec![0u8; 262144];
    let workers = policy.budget.threads.min(8);
    if workers > 1
        && let Ok(pool) = rayon::ThreadPoolBuilder::new().num_threads(workers).build()
    {
        pool.install(|| {
            files
                .par_iter()
                .try_for_each_init(|| vec![0u8; 262144], verify)
        })?;
    } else {
        files.iter().try_for_each(|item| verify(&mut block, item))?;
    }
    let source_dir = staging.join("source");
    fs::create_dir(&source_dir).map_err(io)?;
    let mut resources = std::collections::BTreeSet::new();
    if request.broker_pass.is_some() && staging.join("assets").is_dir() {
        // The broker staged content-addressed bytes. Verify them again at
        // the renderer boundary before binding them to a receipt.
        for item in staging.join("assets").read_dir().map_err(io)? {
            let item = item.map_err(io)?;
            let name = item.file_name().into_string().map_err(|_|bad.clone())?;
            if !item.file_type().map_err(io)?.is_file() || name.len()!=64 {
                return Err(bad);
            }
            let path = item.path();
            verify(&mut block, &(path, name.as_str(), item.metadata().map_err(io)?.len()))?;
            resources.insert(name);
        }
        fs::rename(staging.join("assets"),source_dir.join("_nx_assets")).map_err(io)?;
    }
    for (name, text) in &sources.files {
        if !name.ends_with(".py")
            || name.contains(['\\', ':'])
            || name
                .split('/')
                .any(|v| matches!(v, "" | "." | "..") || (cfg!(windows) && v.ends_with([' ', '.'])))
        {
            return Err(bad);
        }
        let path = source_dir.join(name);
        fs::create_dir_all(path.parent().ok_or(bad.clone())?).map_err(io)?;
        fs::write(path, text).map_err(io)?;
    }
    let mut remaining = 8 * 1024 * 1024usize;
    for (name, encoded) in &sources.resources {
        use base64::Engine;
        if ctx.cancelled.load(Ordering::Acquire) {return Err(Failure::Cancelled("Render stopped."));}
        if name.contains(['\\',':']) || name.split('/').any(|s|matches!(s,""|"."|"..")||s.ends_with([' ','.']))
            || !name.rsplit_once('.').is_some_and(|(_,e)|matches!(e.to_ascii_lowercase().as_str(),
                "png"|"jpg"|"jpeg"|"webp"|"gif"|"svg"|"bmp"|"tif"|"tiff")) {
            return Err(bad);
        }
        remaining=remaining.checked_sub(encoded.len()).ok_or(bad.clone())?;
        let data=base64::engine::general_purpose::STANDARD.decode(encoded).map_err(|_|bad.clone())?;
        let path=source_dir.join(name);
        fs::create_dir_all(path.parent().ok_or(bad.clone())?).map_err(io)?;
        std::io::Write::write_all(&mut fs::File::create_new(path).map_err(io)?,&data).map_err(io)?;
        resources.insert(format!("{name}:{:x}",Sha256::digest(&data)));
    }
    let raw = staging.join("untrusted.mov");
    let renderer;
    if request.broker_pass == Some(BrokerPass::Inspect) {
        renderer = "inspection".to_owned();
        // CC-170/171. Same authenticated interpreter and OS containment as a render.
        // Only bounded JSON is consumed by the broker, never a movie or Python objects.
        let entry = format!("/src/{}",sources.active);
        run(ctx,policy,&Invocation {
            stage: if community {"community-probe"} else {"probe"},
            args:&["/runtime/bin/python3.13","-IB",&entry],
            runtime:Some(runtime), input:Some(&source_dir), output:&raw,
            max_output:(policy.budget.ram_bytes/64).min(1<<20),
            failure:"Isolated scene inspection failed.",
        })?;
    } else {
        let mut route = IsolationPolicy {
            budget: policy.budget,
            progress: policy.progress.clone(),
            inputs: policy.inputs.clone(),
            deadline: policy.deadline,
            cache: policy.cache.clone(),
            cache_bytes: policy.cache_bytes,
            segment: None,
            device: None,
            abort_group: Default::default(),
        };
        let probe = staging.join("help");
        let python = "/runtime/bin/python3.13";
        // CC-153 uses the same bounded scheduler after its own Cairo probe.
        let help = if community {
            route.budget.gpu_bytes = 0;
            crate::cc_153::render_pinned_manim_community(
                ctx,
                request,
                &route,
                runtime,
                None,
                &sources.active,
                &raw,
            )?;
            String::new()
        } else {
            // Exercise the actual private movie writer before importing any scene.
            let probe_args = [
                python,
                "-IB",
                "-c",
                r#"import os, runpy, subprocess, sys
tool = [os.environ.get("NX_MEDIA_TOOL", "/usr/bin/ffmpeg"), "-nostdin", "-v", "error"]
for name, alpha in (("FILE", 255), ("ALPHA", 127)):
    rgba = bytes([255,0,0,alpha, 0,255,0,255])*2
    path = name + ".mov"
    encode = subprocess.run(tool + ["-f","rawvideo","-s","2x2","-pix_fmt","rgba","-i","pipe:0",
        "-threads","1","-c:v","qtrle","-pix_fmt","argb",path], input=rgba)
    if encode.returncode == 0:
        decoded = subprocess.run(tool + ["-i",path,"-frames:v","1","-threads","1","-pix_fmt","rgba",
            "-f","rawvideo","pipe:1"], stdout=subprocess.PIPE)
        if decoded.returncode == 0 and decoded.stdout == rgba:
            print("NX_" + name, flush=True)
if sys.platform != "linux":
    import moderngl
    c = moderngl.create_standalone_context(require=330)
    f = c.simple_framebuffer((2, 2), components=4)
    f.use()
    f.clear(1, 0, 0, 0)
    if f.read(components=4) != bytes([255,0,0,0])*4:
        raise SystemExit(1)
    print("NX_GL", c.info["GL_VENDOR"], c.info["GL_RENDERER"], c.info["GL_VERSION"], flush=True)
    f.release()
    c.release()
runpy.run_module("manimlib", run_name="__main__", alter_sys=True)"#,
                "--help",
            ];
            let probe_job = Invocation {
                stage: "probe",
                runtime: Some(runtime),
                input: None,
                output: &probe,
                max_output: 1024 * 1024,
                args: &probe_args,
                failure: "Cannot initialize ManimGL. Check the local runtime and OpenGL 3.3 support.",
            };
            #[cfg(windows)]
            let probe_start = std::time::Instant::now();
            let result = run(ctx, &route, &probe_job);
            #[cfg(windows)]
            let result = match result {
                Err(Failure::Unavailable(message))
                    if message == probe_job.failure
                        && route.budget.gpu_bytes > 0
                        && !ctx.cancelled.load(Ordering::Acquire) =>
                {
                    // Retry only a failed renderer launch. Never relax isolation
                    // or bypass a failed integrity check to obtain a GL context.
                    route.budget.gpu_bytes = 0;
                    route.deadline = policy.deadline.saturating_sub(probe_start.elapsed());
                    run(ctx, &route, &probe_job)
                }
                other => other,
            };
            result?;
            let help = fs::read_to_string(probe).map_err(io)?;
            if !help.lines().any(|line| line == "NX_FILE") {
                return Err(Failure::Unavailable("The managed movie writer failed its file output check."));
            }
            if !help.lines().any(|line| line == "NX_ALPHA") {
                return Err(Failure::Unavailable("The managed movie writer did not preserve transparency."));
            }
            if [
                "--prerun",
                "--skip_animations",
                "--start_at_animation_number",
                "--write_file",
                "--resolution",
                "--fps",
                "--file_name",
                "--video_dir",
                "--transparent",
                "--vcodec",
                "--pix_fmt",
            ]
            .iter()
            .any(|flag| !help.contains(flag))
            {
                return Err(pin_error);
            }
            help
        };
        #[cfg(target_os = "linux")]
        let _ = help;
        // ManimGL 1.7.2 parses --fps as a string. Normalize the typed integer
        // before Camera reads it. Bind EGL explicitly in a windowless session.
        let bootstrap = r#"import os, sys, pathlib, functools, moderngl
# Only the authenticated runtime image can supply the TeX tools and font tree.
tex = pathlib.Path(sys.prefix) / "tex" / "bin"
suffix = ".exe" if os.name == "nt" else ""
if all((tex / (name + suffix)).is_file() for name in ("latex", "dvisvgm")):
    os.environ["TEXMFCNF"] = (tex.parent / "texmf-dist/web2c").as_posix()
    os.environ["PATH"] = str(tex) + os.pathsep + os.environ["PATH"]

if sys.platform.startswith("linux"):
    moderngl.create_standalone_context = functools.partial(moderngl.create_standalone_context, backend="egl")
from manimlib.__main__ import main
from manimlib.config import manim_config
manim_config.camera.fps = int(manim_config.camera.fps)
sys.path.append(os.environ.get("NX_SCENE_INPUT", "/src"))
from manimlib.scene.scene_file_writer import SceneFileWriter
from manimlib.scene.scene import Scene
from manimlib.utils.color import color_to_rgba
# Older authored scenes may call this convenience method. Keep the
# authored file intact and set the GL clear color in this worker only.
if not hasattr(Scene, "set_background_color"):
    Scene.set_background_color = lambda scene, color: setattr(scene.camera, "background_rgba", list(color_to_rgba(color)))
write = SceneFileWriter.write_frame
def report(writer, camera):
    write(writer, camera)
    if writer.write_to_movie:
        writer.nx_frames = getattr(writer, "nx_frames", 0) + 1
        if writer.nx_frames == 1 or writer.nx_frames % 4 == 0:
            print(f"\nNX_FRAME {writer.nx_frames} {writer.total_frames or 0}", file=sys.stderr, flush=True)
SceneFileWriter.write_frame = report
main()"#;
        let args = [
            "/bin/sh",
            "-c",
            r#""$@" >&2 && exec /usr/bin/cat /work/scene.mov"#,
            "render",
            python,
            "-IB",
            "-c",
            bootstrap,
            &format!("/src/{}", sources.active),
            &request.scene_id,
            "--write_file",
            "--prerun",
            "--fps",
            &native.to_string(),
            "--resolution",
            &format!("{w}x{h}"),
            "--video_dir",
            "/work",
            "--file_name",
            "scene",
            "--transparent",
            "--vcodec",
            "qtrle",
            "--pix_fmt",
            "argb",
        ];
        // CC-152/153/155. Split only at deterministic top-level scene boundaries.
        // The prefix reconstructs earlier objects in ManimGL's native skip
        // mode. A dynamic construct, shared module or updater stays serial.
        let source = &sources.files[&sources.active];
        let plan = || -> Option<Vec<(usize, usize, Vec<std::ops::Range<usize>>)>> {
            if sources.files.len() != 1
                || fps.denominator.get() != 1
                || request.frames != 0
                || source.len() > 1 << 20
                || source.contains('\t')
                || source.contains(';')
                || [
                    "updater",
                    "always_",
                    "random",
                    "setattr",
                    "eval(",
                    "exec(",
                    "__",
                    "get_image",
                    "self.get_time",
                    "vars(",
                    "self.renderer",
                    "config.from_animation_number",
                    "config.upto_animation_number",
                    "self.next_section",
                    "self.skip",
                    "self.file_writer",
                    "self.num_plays",
                    "self.wait_until",
                    "UpdateFrom",
                    "TracedPath",
                    "self.embed",
                    "override_",
                    "globals(",
                    "locals(",
                    "open(",
                    "time.time(",
                    "np.load",
                    "np.save",
                    "np.fromfile",
                    "np.memmap",
                ]
                .iter()
                .any(|word| source.contains(word))
            {
                return None;
            }
            let mut parser = tree_sitter::Parser::new();
            parser
                .set_language(&tree_sitter_python::LANGUAGE.into())
                .ok()?;
            let tree = parser.parse(source, None)?;
            let root = tree.root_node();
            let text = |n: tree_sitter::Node| &source[n.byte_range()];
            if root.has_error() {
                return None;
            }
            // Match identifiers exactly so e.g. timeline_objects remains eligible.
            let mut cursor = root.walk();
            loop {
                let node = cursor.node();
                // A fixed camera frame lookup is replayable. Reject arbitrary
                // reflection, camera buffers and frame-dependent callbacks.
                if node.kind() == "identifier"
                    && text(node) == "getattr"
                    && !node.parent().is_some_and(|p| {
                        !community
                            && matches!(
                                text(p),
                                "getattr(self, \"frame\", None)" | "getattr(self, 'frame', None)"
                            )
                    })
                {
                    return None;
                }
                if node.kind() == "attribute"
                    && text(node) == "self.camera"
                    && !node
                        .parent()
                        .is_some_and(|p| !community && text(p) == "self.camera.frame")
                {
                    return None;
                }
                if node.kind() == "identifier"
                    && matches!(
                        text(node),
                        "time"
                            | "datetime"
                            | "perf_counter"
                            | "monotonic"
                            | "urandom"
                            | "hash"
                            | "id"
                            | "uuid"
                    )
                    || matches!(
                        node.kind(),
                        "lambda" | "yield" | "await" | "while_statement"
                    )
                    || (node.parent().is_some_and(|p| p.kind() == "block")
                        && matches!(node.kind(), "import_statement" | "import_from_statement"))
                {
                    return None;
                }
                if cursor.goto_first_child() {
                    continue;
                }
                while !cursor.goto_next_sibling() {
                    if !cursor.goto_parent() {
                        break;
                    }
                }
                if cursor.node() == root {
                    break;
                }
            }
            let mut classes = Vec::new();
            for node in root.named_children(&mut root.walk()) {
                match node.kind() {
                    "comment" => (),
                    // Community scripts often specify these before the class.
                    // Only literal values can be replayed by each worker.
                    "expression_statement" if community => {
                        let assignment = node.named_child(0)?;
                        if assignment.kind() != "assignment"
                            || !matches!(
                                text(assignment.child_by_field_name("left")?),
                                "config.pixel_width"
                                    | "config.pixel_height"
                                    | "config.frame_rate"
                                    | "config.background_color"
                            )
                            || !matches!(
                                assignment.child_by_field_name("right")?.kind(),
                                "integer" | "float" | "string"
                            )
                        {
                            return None;
                        }
                    }
                    "import_statement" | "import_from_statement"
                        if text(node) == "import numpy as np"
                            || text(node)
                                == if community {
                                    "from manim import *"
                                } else {
                                    "from manimlib import *"
                                } =>
                    {
                        ()
                    }
                    "class_definition" => classes.push(node),
                    _ => return None,
                }
            }
            let [class] = classes.as_slice() else {
                return None;
            };
            if text(class.child_by_field_name("superclasses")?) != "(Scene)" {
                return None;
            }
            let body = class.child_by_field_name("body")?;
            let mut methods = std::collections::BTreeMap::new();
            for node in body.named_children(&mut body.walk()) {
                match node.kind() {
                    "comment" | "expression_statement" => continue,
                    "function_definition" => (),
                    _ => return None,
                }
                let name = text(node.child_by_field_name("name")?);
                if matches!(
                    name,
                    "setup" | "tear_down" | "play" | "wait" | "emit_frame" | "update_frame"
                ) || methods
                    .insert(name, node.child_by_field_name("body")?)
                    .is_some()
                {
                    return None;
                }
            }
            let construct = methods.remove("construct")?;
            // Manual scenes often put all actions inside construct. Keep
            // loops/conditionals intact. Skip the entire dependency prefix,
            // including any helper animations before the first direct play.
            let mut inline = Vec::new();
            let mut direct_play = false;
            for line in construct.named_children(&mut construct.walk()) {
                if line.kind() == "expression_statement"
                    && let Some(expr) = line.named_child(0)
                    && expr.kind() == "call"
                    && let Some(name) =
                        text(expr.child_by_field_name("function")?).strip_prefix("self.")
                {
                    if name == "play" {
                        direct_play = true;
                        inline.push(line.start_byte());
                    } else if text(expr.child_by_field_name("arguments")?) == "()"
                        && methods
                            .get(name)
                            .is_some_and(|method| text(*method).contains("self.play("))
                    {
                        inline.push(line.start_byte());
                    }
                }
            }
            if direct_play && inline.len() >= 2 {
                let first = construct.start_byte();
                let indent = construct.start_position().column;
                if indent == 0
                    || inline.iter().any(|&start| {
                        !source[..start]
                            .rsplit_once('\n')
                            .is_some_and(|(_, s)| s.len() == indent && s.trim().is_empty())
                    })
                {
                    return None;
                }
                inline[0] = first;
                return Some(
                    inline
                        .iter()
                        .enumerate()
                        .map(|(i, &start)| {
                            (
                                start,
                                inline.get(i + 1).copied().unwrap_or(construct.end_byte()),
                                Vec::new(),
                            )
                        })
                        .collect(),
                );
            }
            let mut calls = Vec::new();
            for line in construct.named_children(&mut construct.walk()) {
                if line.kind() == "comment" {
                    continue;
                }
                if line.kind() != "expression_statement" {
                    return None;
                }
                let expr = line.named_child(0)?;
                if expr.kind() == "call" {
                    let function = text(expr.child_by_field_name("function")?);
                    if let Some(name) = function.strip_prefix("self.") {
                        if let Some(method) = methods.get(name) {
                            if text(expr.child_by_field_name("arguments")?) != "()"
                                || source.matches(&format!(".{name}")).count() != 1
                                || !text(*method).contains("self.play(")
                            {
                                return None;
                            }
                            calls.push((line.start_byte(), method.byte_range()));
                            continue;
                        }
                    }
                }
                // Allow the initial background and labels, never split an
                // arbitrary statement or skip code between two chapter calls.
                if !calls.is_empty()
                    || text(line).contains("self.play(")
                    || text(line).contains("self.wait(")
                {
                    return None;
                }
            }
            if !(2..=32).contains(&calls.len()) {
                return None;
            }
            let end = construct.end_byte();
            Some(
                calls
                    .iter()
                    .enumerate()
                    .map(|(i, (start, _))| {
                        let stop = calls.get(i + 1).map_or(end, |c| c.0);
                        (
                            *start,
                            stop,
                            calls[i + 1..].iter().map(|c| c.1.clone()).collect(),
                        )
                    })
                    .collect(),
            )
        };
        let chapters = plan().unwrap_or_default();
        if let Ok(mut entries) = policy.cache.lock() {
            let mut bytes = entries.iter().map(|e| e.1.len() as u64).sum::<u64>();
            while bytes > policy.cache_bytes {
                let Some(entry) = entries.pop_front() else {
                    break;
                };
                bytes -= entry.1.len() as u64;
            }
        }
        // Probe the actual isolated GL context and an offscreen readback.
        // Management telemetry alone never qualifies the renderer.
        #[cfg(target_os = "linux")]
        let mut backend = String::from(if community { "Cairo" } else { "software EGL" });
        #[cfg(not(target_os = "linux"))]
        let backend = if community {
            "Cairo".to_owned()
        } else {
            help.lines()
                .find_map(|s| s.strip_prefix("NX_GL "))
                .filter(|s| !s.is_empty() && s.len() <= 512)
                .ok_or(Failure::Unavailable(
                    "The isolated OpenGL check did not return a renderer.",
                ))?
                .to_owned()
        };
        #[cfg(target_os = "linux")]
        if !community && policy.budget.gpu_bytes > 0 && !ctx.cancelled.load(Ordering::Acquire) {
            let device = (|| {
                let status = std::process::Command::new("/usr/bin/timeout")
                    .args([
                        "2",
                        "/usr/bin/nvidia-smi",
                        "--query-gpu=pci.bus_id,memory.free,utilization.gpu",
                        "--format=csv,noheader,nounits",
                    ])
                    .env_clear()
                    .output()
                    .ok()?;
                if !status.status.success() {
                    return None;
                }
                let listing = std::str::from_utf8(&status.stdout).ok()?;
                let (free, minor) = listing
                    .lines()
                    .filter_map(|line| {
                        let mut fields = line.split(',').map(str::trim);
                        let bus = fields.next()?.to_ascii_lowercase();
                        let bus = bus.get(bus.len().checked_sub(12)?..)?;
                        if !bus
                            .bytes()
                            .all(|b| b.is_ascii_hexdigit() || matches!(b, b':' | b'.'))
                        {
                            return None;
                        }
                        let info = fs::read_to_string(format!(
                            "/proc/driver/nvidia/gpus/{bus}/information"
                        ))
                        .ok()?;
                        let minor = info
                            .lines()
                            .find_map(|l| l.strip_prefix("Device Minor:"))?
                            .trim()
                            .parse::<u32>()
                            .ok()?;
                        let free = fields.next()?.parse::<u64>().ok()?.checked_mul(1 << 20)?;
                        let busy = fields.next()?.parse::<u32>().ok()?;
                        (busy < 90 && free >= 768 << 20).then_some((free, minor))
                    })
                    .max()?;
                Some((minor, free))
            })();
            if let Some((minor, free)) = device
                && policy.budget.gpu_bytes.min(free / 2)
                    >= (256 << 20) + u64::from(w) * u64::from(h) * 64
            {
                route.device = Some(minor);
                route.budget.gpu_bytes = policy.budget.gpu_bytes.min(free / 2);
            }
        }
        #[cfg(target_os = "linux")]
        if !community {
            loop {
                let gpu = route.device.is_some();
                if !gpu {
                    route.budget.gpu_bytes = 0;
                }
                let check = staging.join(if gpu { "gl-check" } else { "egl-check" });
                let result = run(ctx, &route, &Invocation {
                    stage: "gl-probe",
                    runtime: Some(runtime),
                    input: None,
                    output: &check,
                    max_output: 1 << 20,
                    args: &[python, "-IB", "-c", r#"import moderngl
c=moderngl.create_standalone_context(backend="egl",require=330)
f=c.simple_framebuffer((2,2),components=4)
f.use()
f.clear(1,0,0,0)
if f.read(components=4)!=bytes([255,0,0,0])*4:
    raise SystemExit(1)
print(c.info['GL_VENDOR'],c.info['GL_RENDERER'],c.info['GL_VERSION'])"#],
                    failure: "Cannot initialize offscreen OpenGL 3.3 with alpha. Check the EGL runtime.",
                });
                if gpu && matches!(result, Err(Failure::Unavailable(_))) {
                    route.device = None;
                    continue;
                }
                result?;
                let renderer = fs::read_to_string(check).map_err(io)?;
                if gpu && !renderer.contains("NVIDIA") {
                    route.device = None;
                    continue;
                }
                backend = renderer.trim().to_owned();
                break;
            }
        }
        #[cfg(not(target_os = "linux"))]
        let native_accelerated = route.budget.gpu_bytes > 0
            && ![
                "llvmpipe",
                "softpipe",
                "software",
                "gdi generic",
                "swiftshader",
            ]
            .iter()
            .any(|name| backend.to_ascii_lowercase().contains(name));
        let render = |isolation: &IsolationPolicy, input: &Path, output: &Path| {
            if community {
                return crate::cc_153::render_pinned_manim_community(
                    ctx,
                    request,
                    isolation,
                    runtime,
                    Some(input),
                    &sources.active,
                    output,
                );
            }
            // A duration prepass would replay the complete dependency prefix twice.
            let flags: Vec<_> = args
                .iter()
                .copied()
                .filter(|arg| isolation.segment.is_none() || *arg != "--prerun")
                .collect();
            run(
                ctx,
                isolation,
                &Invocation {
                    stage: "render",
                    runtime: Some(runtime),
                    input: Some(input),
                    output,
                    max_output: isolation.budget.scratch_bytes,
                    args: &flags,
                    failure: "ManimGL failed. Check the scene, imports, fonts and OpenGL availability.",
                },
            )
        };
        let begin = std::time::Instant::now();
        let mut retry_serial = false;
        loop {
            #[cfg(target_os = "linux")]
            let gpu = route.device.is_some();
            #[cfg(not(target_os = "linux"))]
            let gpu = native_accelerated && !retry_serial;
            let available = if retry_serial { 0 } else { chapters.len() };
            let pixels = u64::from(w) * u64::from(h);
            let memory_per_worker = (768 << 20) + pixels * 96;
            let cpu_slots = route.budget.threads / (if gpu || community { 2 } else { 4 });
            let gpu_slots = if gpu {
                (route.budget.gpu_bytes / ((256 << 20) + pixels * 64)) as usize
            } else {
                usize::MAX
            };
            let ram_slots = (route.budget.ram_bytes / memory_per_worker) as usize;
            let slots = cpu_slots
                .min(gpu_slots)
                .min(ram_slots)
                .min(available)
                .min(8)
                .max(1);
            // Coalesce inline actions to avoid starting a new Python process
            // per play. Preserve explicit chapter boundaries and cache keys.
            let pieces = if chapters.first().is_some_and(|c| c.2.is_empty()) {
                available.min(slots)
            } else {
                available
            };
            // Segment workers have isolated source trees without the asset directory.
            let split = resources.is_empty() && slots > 1 && pieces > 1;
            if let Ok(mut p) = policy.progress.lock() {
                p.started = std::time::Instant::now();
                p.workers = if split { slots } else { 1 };
                p.renderer = if community {
                    "CPU · Cairo"
                } else if cfg!(windows) && route.budget.gpu_bytes == 0 {
                    "CPU · Mesa OpenGL"
                } else if !cfg!(target_os = "linux") {
                    "Native OpenGL"
                } else if gpu {
                    "NVIDIA OpenGL"
                } else {
                    "CPU · software EGL"
                };
                p.live_size = (w, h, native);
                p.segments.clear();
                p.segments
                    .resize_with(if split { pieces } else { 0 }, SceneSegment::default);
                p.reused = 0;
                p.phase = "Calculating scene timing";
                p.frames = 0;
                p.expected = 0;
                p.line = None;
            }
            let result = (|| {
                if !split {
                    return render(&route, &source_dir, &raw);
                }
                let parts = staging.join(if gpu { "gpu-parts" } else { "cpu-parts" });
                fs::create_dir(&parts).map_err(io)?;
                let pool = rayon::ThreadPoolBuilder::new()
                    .num_threads(slots)
                    .build()
                    .map_err(|_| Failure::Unavailable("Cannot start animation workers."))?;
                let mut budget = route.budget;
                budget.threads /= slots;
                budget.ram_bytes /= slots as u64;
                budget.scratch_bytes /= slots as u64;
                budget.gpu_bytes /= slots as u64;

                // First chapter has priority. Other workers steal the next
                // chapter, so short chapters never wait for an entire batch.
                let next = std::sync::atomic::AtomicUsize::new(0);
                let chapter = |i: usize| -> Result<(), Failure> {
                    if ctx.cancelled.load(Ordering::Acquire)
                        || route.abort_group.load(Ordering::Acquire)
                    {
                        return Err(Failure::Cancelled("Render stopped."));
                    }
                    let task = IsolationPolicy {
                        budget,
                        segment: Some(i),
                        device: route.device,
                        progress: policy.progress.clone(),
                        cache: policy.cache.clone(),
                        cache_bytes: policy.cache_bytes,
                        inputs: policy.inputs.clone(),
                        abort_group: route.abort_group.clone(),
                        deadline: policy.deadline.saturating_sub(begin.elapsed()),
                    };
                    let (start, _, _) = &chapters[i * available / pieces];
                    let (_, stop, unused) = &chapters[(i + 1) * available / pieces - 1];
                    let directory = staging.join(format!("{}-{i}", if gpu { "gl" } else { "cpu" }));
                    let src = directory.join("src");
                    let script = src.join(&sources.active);
                    fs::create_dir_all(script.parent().ok_or(bad.clone())?).map_err(io)?;
                    let indent = " ".repeat(
                        source[..*start]
                            .rsplit_once('\n')
                            .ok_or(bad.clone())?
                            .1
                            .len(),
                    );
                    let mut fragment = source[..*stop].to_owned();
                    // Keep the class definitions after construct intact.
                    let tail = source[chapters.last().unwrap().1..].to_owned();
                    fragment.push_str(&tail);
                    if i != 0 && community {
                        fragment.insert_str(
                            *start,
                            &format!("config.from_animation_number = 0\n{indent}"),
                        );
                        fragment.insert_str(
                            chapters[0].0,
                            &format!("config.from_animation_number = 2147483647\n{indent}"),
                        );
                    } else if i != 0 {
                        fragment.insert_str(*start,&format!("self.skip_time = self.time\n{indent}if self.file_writer.write_to_movie: self.stop_skipping()\n{indent}"));
                        fragment.insert_str(
                            chapters[0].0,
                            &format!("self.skip_animations = True\n{indent}"),
                        );
                    }
                    // A chapter revision covers setup, helpers and the full
                    // dependency prefix. Only unreferenced later bodies drop out.
                    let mut prefix = source[..*stop].to_owned();
                    let mut spans = unused.clone();
                    spans.sort_by_key(|r| std::cmp::Reverse(r.start));
                    for span in spans {
                        if span.end <= *start {
                            prefix.replace_range(span, "pass");
                        }
                    }
                    let key: [u8; 32] = Sha256::digest(
                        serde_json::json!([
                            "cc-152-segment-v4",
                            request.source.revision.0,
                            request.frames,
                            request.timing.allow_frame_resampling_preserving_duration,
                            request.pin.pin_id,
                            request.pin.version,
                            request.budget_profile_id,
                            native,
                            start,
                            request.source.project_id,
                            request.pin.digest,
                            request.target,
                            request.scene_id,
                            sources.active,
                            i,
                            backend,
                            matches!(request.quality, SceneQuality::Final),
                            Sha256::digest(prefix.as_bytes()).as_slice(),
                            Sha256::digest(tail.as_bytes()).as_slice()
                        ])
                        .to_string(),
                    )
                    .into();
                    let path = parts.join(format!("{i}.mov"));
                    let hit = task.cache.lock().ok().and_then(|mut entries| {
                        let pos = entries.iter().position(|e| e.0 == key)?;
                        let entry = entries.remove(pos)?;
                        entries.push_back(entry.clone());
                        Some(entry)
                    });
                    let (count, digest) = if let Some((_, bytes, count, digest)) = hit
                        && bytes.len() as u64 <= budget.scratch_bytes
                        && Sha256::digest(&**bytes)[..] == digest
                    {
                        fs::write(&path, &**bytes).map_err(io)?;
                        if let Ok(mut p) = task.progress.lock() {
                            p.reused += 1;
                        }
                        (count, digest)
                    } else {
                        fs::write(&script, fragment).map_err(io)?;
                        let movie = directory.join("chapter.mov");
                        render(&task, &src, &movie)?;
                        let mut hash = Sha256::new();
                        let mut file = fs::File::open(&movie).map_err(io)?;
                        let size = file.metadata().map_err(io)?.len();
                        let mut buffer = vec![0; 262144];
                        loop {
                            if ctx.cancelled.load(Ordering::Acquire) {
                                return Err(Failure::Cancelled("Render stopped."));
                            }
                            let n = file.read(&mut buffer).map_err(io)?;
                            if n == 0 {
                                break;
                            }
                            hash.update(&buffer[..n]);
                        }
                        let artifact = SceneArtifact {
                            output_id: format!("{i}"),
                            source_digest: key,
                            media: FileRecord {
                                path: movie.clone(),
                                bytes: size,
                                sha256: hash.finalize().into(),
                            },
                        };
                        let (verified, count, ..) = crate::cc_155::verify_scene_output(
                            ctx, request, &artifact, &task, &directory,
                        )?;
                        let _ = fs::remove_file(movie);
                        fs::rename(directory.join("scene.mov"), &path).map_err(io)?;
                        let bytes = path.metadata().map_err(io)?.len();
                        if bytes <= task.cache_bytes.min(budget.ram_bytes / 8)
                            && let Ok(data) = fs::read(&path)
                            && let Ok(mut entries) = task.cache.lock()
                        {
                            let mut used: u64 = entries.iter().map(|e| e.1.len() as u64).sum();
                            while used + bytes > task.cache_bytes || entries.len() >= 64 {
                                let Some(entry) = entries.pop_front() else {
                                    break;
                                };
                                used -= entry.1.len() as u64;
                            }
                            entries.push_back((
                                key,
                                std::sync::Arc::new(data),
                                count,
                                verified.output_digest,
                            ));
                        }
                        (count, verified.output_digest)
                    };
                    let bytes = path.metadata().map_err(io)?.len();
                    if let Ok(mut p) = task.progress.lock() {
                        let slot = &mut p.segments[i];
                        slot.frames = count;
                        slot.expected = count;
                        slot.media = Some(FileRecord {
                            path,
                            bytes,
                            sha256: digest,
                        });
                        p.frames = p.segments.iter().map(|s| s.frames).sum();
                        if p.phase != "Rendering frames" {
                            p.started = std::time::Instant::now();
                        }
                        p.phase = "Rendering frames";
                    }
                    Ok(())
                };
                pool.install(|| {
                    (0..pieces).into_par_iter().try_for_each(|_| {
                        // Keep early playback ahead while one slot tackles the longest prefix.
                        let n = next.fetch_add(1, Ordering::Relaxed);
                        let i = if slots < 3 || n < slots - 1 {
                            n
                        } else if n == slots - 1 {
                            pieces - 1
                        } else {
                            n - 1
                        };
                        let outcome = chapter(i);
                        if outcome.is_err() {
                            route.abort_group.store(true, Ordering::Release);
                        }
                        outcome
                    })
                })?;
                let mut list = String::from("ffconcat version 1.0\n");
                for i in 0..pieces {
                    list.push_str(&format!("file {i}.mov\n"));
                }
                fs::write(parts.join("order.ffconcat"), list).map_err(io)?;
                run(
                    ctx,
                    &route,
                    &Invocation {
                        stage: "join",
                        runtime: None,
                        input: Some(&parts),
                        output: &raw,
                        max_output: policy.budget.scratch_bytes,
                        args: &[
                            "/bin/sh",
                            "-c",
                            r#"/usr/bin/ffmpeg -v error -nostdin -xerror -f concat -safe 1 -i /src/order.ffconcat -map 0:v:0 -an -c copy /work/scene.mov && exec /usr/bin/cat /work/scene.mov"#,
                            "join",
                        ],
                        failure: "Cannot assemble the verified animation segments.",
                    },
                )
            })();
            let Err(error) = result else { break };
            if ctx.cancelled.load(Ordering::Acquire)
                || (!split && matches!(error, Failure::Invalid(_)))
                || begin.elapsed() >= policy.deadline
                || ((!gpu || !cfg!(target_os = "linux")) && !split)
            {
                return Err(error);
            }
            // Do not mix backends or publish partial footage after a retry.
            if !gpu || !cfg!(target_os = "linux") {
                retry_serial = true;
            }
            route.device = None;
            route.budget.gpu_bytes = 0;
            route.abort_group = Default::default();
            route.deadline = policy.deadline.saturating_sub(begin.elapsed());
            #[cfg(target_os = "linux")]
            {
                backend = "software EGL".to_owned();
            }
            let _ = fs::remove_file(&raw);
        }
        renderer = backend;
    }
    let mut sha = Sha256::new();
    let mut file = fs::File::open(&raw).map_err(io)?;
    let bytes = file.metadata().map_err(io)?.len();
    if bytes == 0 || bytes > policy.budget.scratch_bytes {
        return Err(Failure::Invalid(
            "The renderer returned an empty or oversized movie.",
        ));
    }
    loop {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("Render stopped."));
        }
        let n = file.read(&mut block).map_err(io)?;
        if n == 0 {
            break;
        }
        sha.update(&block[..n]);
    }
    let source_digest = Sha256::digest(serde_json::to_vec(sources).map_err(|_| bad)?).into();
    let output_id = format!(
        "{:x}",
        Sha256::digest(
            serde_json::json!([
                if community {
                    "manim-0.22.1-cairo-v1"
                } else {
                    "manimgl-1.7.2-egl-v1"
                },
                request.pin.digest,
                request.pin.pin_id,
                request.pin.version,
                request.budget_profile_id,
                request.source.project_id,
                request.source.revision.0.to_string(),
                renderer,
                resources,
                request.scene_id,
                request.broker_pass == Some(BrokerPass::Sequence),
                source_digest,
                request.target,
                request.frames,
                native,
                request.timing.allow_frame_resampling_preserving_duration,
                match request.timing.length {
                    LengthPolicy::RequireExact => "authored",
                    LengthPolicy::Retime => "retime",
                    LengthPolicy::TrimEnd => "trim",
                    LengthPolicy::HoldLastFrame => "hold",
                },
                matches!(request.quality, SceneQuality::Final)
            ])
            .to_string()
        )
    );
    Ok(SceneArtifact {
        output_id,
        source_digest,
        media: FileRecord {
            path: raw,
            bytes,
            sha256: sha.finalize().into(),
        },
    })
}
