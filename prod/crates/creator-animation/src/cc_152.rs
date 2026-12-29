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
#[cfg(not(target_os = "linux"))]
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
    if request.pin.version != (if community { "0.22.1" } else { "1.7.2" })
        || request.source.revision.0 != ctx.revision.unwrap_or_default()
        || request.source.project_id != ctx.project.unwrap_or_default().to_string()
        || sources.scene.as_ref() != Some(&request.scene_id)
        || !sources.files.contains_key(&sources.active)
        || policy.inputs.len() != sources.files.len()
        || !policy.inputs.iter().map(|v| &v.0).eq(sources.files.keys())
    {
        return Err(bad);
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
    for (name, text) in &sources.files {
        if !name.ends_with(".py")
            || name.contains(['\\', ':'])
            || name.split('/').any(|v| matches!(v, "" | "." | ".."))
        {
            return Err(bad);
        }
        let path = source_dir.join(name);
        fs::create_dir_all(path.parent().ok_or(bad.clone())?).map_err(io)?;
        fs::write(path, text).map_err(io)?;
    }
    let draft = crate::cc_147::open_animation_authoring(
        ctx,
        Selection::WholeVideo,
        None,
        None,
        Some(&sources.files[&sources.active]),
    )?;
    if !draft.classes.contains(&request.scene_id) {
        return Err(bad);
    }
    let raw = staging.join("untrusted.mov");
    if community {
        crate::cc_153::render_pinned_manim_community(
            ctx,
            request,
            policy,
            runtime,
            &source_dir,
            &sources.active,
            &raw,
        )?;
    } else {
        let probe = staging.join("help");
        let python = "/runtime/bin/python3.13";
        run(
            ctx,
            policy,
            &Invocation {
                stage: "probe",
                runtime: Some(runtime),
                input: None,
                output: &probe,
                max_output: 1024 * 1024,
                args: &[python, "-IB", "-m", "manimlib", "--help"],
                failure: "Cannot probe this ManimGL runtime.",
            },
        )?;
        let help = fs::read_to_string(probe).map_err(io)?;
        if [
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
        // ManimGL 1.7.2 parses --fps as a string. Normalize the typed integer
        // before Camera reads it. Bind EGL explicitly in a windowless session.
        let bootstrap = r#"import sys, functools, moderngl
moderngl.create_standalone_context = functools.partial(moderngl.create_standalone_context, backend="egl")
from manimlib.__main__ import main
from manimlib.config import manim_config
manim_config.camera.fps = int(manim_config.camera.fps)
sys.path.append("/src")
from manimlib.scene.scene_file_writer import SceneFileWriter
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
        // CC-152/155. Partition only direct, deterministic Scene chapters.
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
                    "getattr",
                    "setattr",
                    "eval(",
                    "exec(",
                    "__",
                    "get_image",
                    "self.camera",
                    "self.get_time",
                    "vars(",
                    "self.skip",
                    "self.file_writer",
                    "self.frame",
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
                    || matches!(node.kind(), "lambda" | "yield" | "await")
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
                    "import_statement" | "import_from_statement"
                        if matches!(
                            text(node),
                            "from manimlib import *" | "import numpy as np"
                        ) =>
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
        // Probe the actual isolated GL context and an offscreen readback.
        // Management telemetry alone never qualifies the renderer.
        let mut backend = String::from("software EGL");
        #[cfg(target_os = "linux")]
        if policy.budget.gpu_bytes > 0 && !ctx.cancelled.load(Ordering::Acquire) {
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
                let check = staging.join("gl-check");
                let probe = run(
                    ctx,
                    &route,
                    &Invocation {
                        stage: "gl-probe",
                        runtime: Some(runtime),
                        input: None,
                        output: &check,
                        max_output: 1 << 20,
                        args: &[
                            python,
                            "-IB",
                            "-c",
                            r#"import moderngl
c=moderngl.create_standalone_context(backend="egl",require=330)
f=c.simple_framebuffer((2,2),components=4)
f.use()
f.clear(1,0,0,1)
if f.read(components=4)!=bytes([255,0,0,255])*4 or 'NVIDIA' not in c.info['GL_VENDOR']:
    raise SystemExit(1)
print(c.info['GL_RENDERER'],c.info['GL_VERSION'])"#,
                        ],
                        failure: "GPU rendering unavailable.",
                    },
                );
                if probe.is_ok()
                    && let Ok(name) = fs::read_to_string(check)
                    && name.contains("NVIDIA")
                {
                    backend = name;
                } else {
                    route.device = None;
                }
            }
        }
        if route.device.is_none() {
            route.budget.gpu_bytes = 0;
        }
        let render = |isolation: &IsolationPolicy, input: &Path, output: &Path| {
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
                    failure: "ManimGL failed. Check the scene, imports, fonts and EGL availability.",
                },
            )
        };
        let begin = std::time::Instant::now();
        let mut retry_serial = false;
        loop {
            let gpu = route.device.is_some();
            let pieces = if retry_serial { 0 } else { chapters.len() };
            let pixels = u64::from(w) * u64::from(h);
            let memory_per_worker = (768 << 20) + pixels * 96;
            let cpu_slots = route.budget.threads / (if gpu { 2 } else { 4 });
            let gpu_slots = if gpu {
                (route.budget.gpu_bytes / ((256 << 20) + pixels * 64)) as usize
            } else {
                usize::MAX
            };
            let ram_slots = (route.budget.ram_bytes / memory_per_worker) as usize;
            let slots = cpu_slots
                .min(gpu_slots)
                .min(ram_slots)
                .min(pieces)
                .min(8)
                .max(1);
            let split = pieces > 1 && ram_slots > 0;
            if let Ok(mut p) = policy.progress.lock() {
                p.started = std::time::Instant::now();
                p.workers = if split { slots } else { 1 };
                p.renderer = if gpu {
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
                    let (start, stop, unused) = &chapters[i];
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
                    if i != 0 {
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
                            "cc-152-segment-v1",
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
                || begin.elapsed() >= policy.deadline
                || (!gpu && !split)
            {
                return Err(error);
            }
            // Do not mix backends or publish partial footage after a retry.
            if !gpu {
                retry_serial = true;
            }
            route.device = None;
            route.budget.gpu_bytes = 0;
            route.abort_group = Default::default();
            route.deadline = policy.deadline.saturating_sub(begin.elapsed());
            backend = "software EGL".to_owned();
            let _ = fs::remove_file(&raw);
        }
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
                request.source.project_id,
                request.source.revision.0.to_string(),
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
