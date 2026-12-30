//! CC-149 · Confine arbitrary Python execution on Linux
//! Assignment: planning/tickets/CC-149.md
//! Prerequisites: CC-148

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-149 · Confine arbitrary Python execution on Linux
///
/// Runtime discovery and render must use an enforced Linux isolation boundary.
///
/// An imported script cannot access an unrelated recording, provider secrets or a network by default.
///
/// # Implementation checklist
/// - [ ] `CC-149.01` Qualify restricted namespaces and filesystem mounts.
/// - [ ] `CC-149.02` Mount allowed inputs read-only and output in a private scratch directory.
/// - [ ] `CC-149.03` Deny default network and child escapes.
/// - [ ] `CC-149.04` Scrub environment and pass argument arrays.
/// - [ ] `CC-149.05` Apply resource budgets and reap descendants on Stop.
/// - [ ] `CC-149.06` Return ISOLATION_UNAVAILABLE before executing if isolation fails.
///
/// # Required behavior and failure handling
/// Use controlled probes for unauthorized file read, network and child survival. Disable the sandbox and verify syntax-only inspection still works.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
/// Only the trusted adapter chooses commands, files and mounts. No model
/// response is ever used as a shell program or a host path.
pub(crate) fn confine_linux_scene(
    ctx: &TaskContext,
    policy: &IsolationPolicy,
    job: &crate::cc_152::Invocation<'_>,
) -> Result<(), Failure> {
    use std::{
        process::{Command, Stdio},
        sync::atomic::Ordering,
        time::Instant,
    };
    let unavailable = Failure::Unavailable(
        "ISOLATION_UNAVAILABLE · Check Bubblewrap, user namespaces and the systemd user session.",
    );
    if ctx.cancelled.load(Ordering::Acquire) || policy.abort_group.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("Render stopped."));
    }
    if !cfg!(target_os = "linux")
        || job.max_output == 0
        || policy.budget.threads == 0
        || policy.budget.ram_bytes == 0
        || policy.budget.scratch_bytes == 0
        || policy.deadline.is_zero()
        || job.args.is_empty()
    {
        return Err(unavailable);
    }
    let id = ctx.job.ok_or(unavailable.clone())?;
    let slot = match policy.segment {
        Some(i) => i.checked_add(1).ok_or(unavailable.clone())?,
        None => 0,
    };
    let unit = format!("nexyra-scene-{id:x}-{slot}-{}.scope", job.stage);
    let limit = policy.budget.threads.min(256);
    let manager = |name: &str| {
        let mut cmd = Command::new(name);
        cmd.env_clear()
            .current_dir("/")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        for var in ["XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS"] {
            if let Some(v) = std::env::var_os(var) {
                cmd.env(var, v);
            }
        }
        cmd.arg("--user");
        cmd
    };
    // systemd owns the process tree, including forked children. Use both a
    // cgroup deadline and a parent deadline for interrupted startup.
    // Use the same app-local tools as the proxy viewer. Only these two
    // executables enter the sandbox, never the containing app directory.
    let media_tool = |name: &str| creator_probe::tool(name).map_err(|_| unavailable.clone());
    // Jammy's system bwrap predates --disable-userns. Newer desktops
    // grant user namespaces through the system executable's AppArmor profile.
    let system = std::path::PathBuf::from("/usr/bin/bwrap");
    let sandbox = if matches!(system.try_exists(), Ok(false))
        || std::fs::read_to_string("/etc/os-release")
            .is_ok_and(|s| s.lines().any(|l| matches!(l, "VERSION_ID=\"22.04\"" | "VERSION_ID=22.04")))
    {
        media_tool("bwrap")?
    } else {
        system
    };
    let mut cmd = manager("/usr/bin/systemd-run");
    cmd.args(["--quiet", "--scope", "--collect", "--unit", &unit])
        .arg(format!("--property=MemoryMax={}", policy.budget.ram_bytes))
        .arg(format!("--property=CPUQuota={}%", limit * 100))
        .arg(format!("--property=TasksMax={}", 64 + limit * 8))
        .arg(format!(
            "--property=RuntimeMaxSec={}s",
            policy.deadline.as_secs().max(1)
        ))
        // A user manager can accept properties without delegation of the
        // controller. Read the kernel values from inside the new scope
        // before executing the sandbox. Arguments never become shell text.
        .args(["/usr/bin/dash", "-c", r#"
            IFS= read -r cg < /proc/self/cgroup || exit 125
            case "$cg" in 0::*/"$1") ;; *) exit 125 ;; esac
            dir=/sys/fs/cgroup${cg#0::}
            read -r mem < "$dir/memory.max" &&
            read -r quota period < "$dir/cpu.max" &&
            read -r tasks < "$dir/pids.max" &&
            [ "$mem" -gt 0 ] && [ "$mem" -le "$2" ] &&
            [ "$quota" -gt 0 ] && [ "$quota" -le "$((period * $3))" ] &&
            [ "$tasks" -gt 0 ] && [ "$tasks" -le "$4" ] || exit 125
            shift 4
            exec "$@"
        "#, "scene-scope", &unit])
        .arg(policy.budget.ram_bytes.checked_next_multiple_of(4096).ok_or(unavailable.clone())?.to_string())
        .arg(limit.to_string())
        .arg((64 + limit * 8).to_string())
        .args(["/usr/bin/prlimit", "--core=0:0", "--nofile=256:256"])
        .arg(format!("--fsize={0}:{0}", job.max_output.min(policy.budget.scratch_bytes)))
        .arg("--")
        .arg(sandbox)
        .args([
            "--unshare-user",
            "--unshare-all",
            "--disable-userns",
            "--die-with-parent",
            "--new-session",
            "--clearenv",
            "--cap-drop",
            "ALL",
            "--ro-bind",
            "/usr/lib",
            "/usr/lib",
            "--ro-bind",
            "/usr/lib64",
            "/usr/lib64",
            "--symlink",
            "usr/lib",
            "/lib",
            "--symlink",
            "usr/lib64",
            "/lib64",
            "--ro-bind",
        ])
        .arg(media_tool("ffmpeg")?)
        .args(["/usr/bin/ffmpeg", "--ro-bind"])
        .arg(media_tool("ffprobe")?)
        .args([
            "/usr/bin/ffprobe",
            "--ro-bind",
            "/usr/bin/dash",
            "/bin/sh",
            "--ro-bind",
            "/usr/bin/cat",
            "/usr/bin/cat",
            "--proc",
            "/proc",
            "--dev",
            "/dev",
            "--size",
        ])
        .arg(policy.budget.scratch_bytes.to_string())
        .args([
            "--tmpfs",
            "/work",
            "--symlink",
            "work",
            "/tmp",
            "--chdir",
            "/work",
            "--setenv",
            "HOME",
            "/work",
            "--setenv",
            "PATH",
            "/usr/bin",
            "--setenv",
            "LANG",
            "C.UTF-8",
            "--setenv",
            "OPENBLAS_NUM_THREADS",
            "1",
            "--setenv",
            "OMP_NUM_THREADS",
            "1",
            "--setenv",
            "LP_NUM_THREADS",
            &limit.to_string(),
        ]);
    if let Some(runtime) = job.runtime {
        // CC-11.02 / CC-149.02. The private native dependencies live beside
        // the media tools. Never pass a host library path or the app root.
        let ffmpeg = media_tool("ffmpeg")?;
        let libs = ffmpeg.with_file_name("lib");
        if ffmpeg.with_file_name("runtime-manifest.json").is_file() {
            if !libs.symlink_metadata().is_ok_and(|m| m.is_dir()) {
                return Err(unavailable);
            }
            cmd.arg("--ro-bind").arg(libs).args([
                "/app-lib", "--setenv", "LD_LIBRARY_PATH", "/runtime/lib:/app-lib",
            ]);
        }
        cmd.args([
            "--ro-bind",
            "/etc/fonts",
            "/etc/fonts",
            "--ro-bind",
            "/usr/share/fonts",
            "/usr/share/fonts",
            "--ro-bind",
            "/usr/share/glvnd",
            "/usr/share/glvnd",
            "--ro-bind",
            "/usr/share/fontconfig",
            "/usr/share/fontconfig",
            "--setenv",
            "PYGLET_HEADLESS",
            "true",
            "--setenv",
            "EGL_PLATFORM",
            "surfaceless",
        ]);
        // CC-149. Only the probed GL job gets the selected device. Never
        // grant a desktop socket, display/modeset device or the host /dev.
        #[cfg(target_os="linux")]
        if let Some(minor)=policy.device.filter(|_|policy.budget.gpu_bytes>0
            && matches!(job.stage,"gl-probe"|"render")) {
            use std::os::unix::fs::FileTypeExt;
            let device=format!("/dev/nvidia{minor}");
            for node in [device.as_str(),"/dev/nvidiactl"] {
                if !std::fs::symlink_metadata(node).is_ok_and(|m|m.file_type().is_char_device()) {
                    return Err(Failure::Unavailable("Graphics device unavailable."));
                }
                cmd.args(["--dev-bind",node,node]);
            }
            cmd.args(["--setenv","__EGL_VENDOR_LIBRARY_FILENAMES",
                "/usr/share/glvnd/egl_vendor.d/10_nvidia.json",
                "--setenv","__GL_SHADER_DISK_CACHE","0"]);
        } else {
            cmd.args(["--setenv","LIBGL_ALWAYS_SOFTWARE","1"]);
        }
        cmd.arg("--ro-bind").arg(runtime).arg("/runtime");
    }
    if let Some(input) = job.input {
        cmd.arg("--ro-bind").arg(input).arg("/src");
    }
    cmd.args(["--remount-ro", "/", "--", "/bin/sh", "-c", r#"
        [ -w /work ] && [ ! -w / ] || exit 125
        for mount in /runtime /src /app-lib /usr/lib; do
            if [ -e "$mount" ] && [ -w "$mount" ]; then exit 125; fi
        done
        exec "$@"
    "#, "scene-mounts"]).args(job.args);
    let out = std::fs::File::create_new(job.output)
        .map_err(|_| Failure::Unavailable("Cannot create private scene output."))?;
    cmd.stdout(Stdio::from(out));
    if ctx.cancelled.load(Ordering::Acquire) || policy.abort_group.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("Render stopped."));
    }
    let render = matches!(job.stage, "render" | "community-render");
    if policy.segment.is_none() && let Ok(mut progress) = policy.progress.lock() {
        progress.phase = match job.stage {
            "gl-probe" => "Checking offscreen OpenGL rendering",
            "join" => "Assembling animation segments",
            "probe" | "community-probe" => "Starting the local renderer",
            "render" | "community-render" => "Calculating scene timing",
            "inspect" => "Checking rendered frames",
            "normalize" => "Encoding the transparent movie",
            "verify" => "Verifying frame rate and duration",
            "preview" => "Preparing playback",
            "edges" => "Checking transparency over black and white",
            _ => "Checking the animation",
        };
    }
    // Isolation setup can fail at any stage, including the verifier.
    cmd.stderr(Stdio::piped());
    let start = Instant::now();
    let mut child = cmd.spawn().map_err(|_| unavailable.clone())?;
    // Drain concurrently, including excessive scene output. Never forward
    // arbitrary Python text, paths or terminal escapes to logs or the editor.
    let reader = child.stderr.take().map(|mut stream| {
        let progress = policy.progress.clone();
        let segment=policy.segment;
        std::thread::spawn(move || {
            use std::io::Read;
            let mut buf = [0; 8192];
            let mut line = Vec::with_capacity(512);
            let mut reason = None;
            let mut isolation_failed = false;
            while let Ok(n) = stream.read(&mut buf) {
                if n == 0 { break; }
                for &byte in &buf[..n] {
                    if !matches!(byte, b'\n' | b'\r') {
                        if line.len() < 512 { line.push(byte); }
                        continue;
                    }
                    if let Ok(text) = std::str::from_utf8(&line) {
                        let text = text.trim();
                        if text.starts_with("bwrap:") || text.starts_with("prlimit:")
                            || text.starts_with("Failed to start transient scope")
                            || text.starts_with("Failed to connect to bus") {
                            isolation_failed = true;
                        }
                        if !render {
                            line.clear();
                            continue;
                        }
                        if let Some(pair) = text.strip_prefix("NX_FRAME ")
                            && let Some((f, t)) = pair.split_once(' ')
                            && let (Ok(f), Ok(t)) = (f.parse::<u32>(), t.parse::<u32>())
                            && let Ok(mut p) = progress.lock()
                            && f>0 {
                            if let Some(i)=segment {
                                if let Some(slot)=p.segments.get_mut(i) {
                                    slot.frames=slot.frames.max(f.into());
                                    slot.expected=t.into();
                                }
                                p.phase="Rendering frames";
                                p.frames=p.segments.iter().map(|s|s.frames).sum();
                            } else if u64::from(f)>p.frames {
                                if p.frames == 0 { p.started = Instant::now(); }
                                p.phase = "Rendering frames";
                                p.frames = f.into();
                                p.expected = t.into();
                            }
                        } else if text.starts_with("File \"/src/")
                            && let Some((_, suffix)) = text.split_once("\", line ")
                            && let Ok(num) = suffix.split(',').next().unwrap_or("").parse::<u32>()
                            && let Ok(mut p) = progress.lock() {
                            p.line = Some(num);
                        }
                        reason = match text.split(':').next().unwrap_or("") {
                            "AttributeError" => Some("AttributeError · Check that the method exists in the chosen Manim edition."),
                            "TypeError" => Some("TypeError · Check the arguments to the animation or object."),
                            "NameError" => Some("NameError · Check for an undefined name or missing import."),
                            "ValueError" => Some("ValueError · Check scene parameter values."),
                            "SyntaxError" | "IndentationError" => Some("Python syntax error. Check punctuation and indentation."),
                            "ImportError" | "ModuleNotFoundError" => Some("Import failed. Check the Manim edition and available libraries."),
                            "FileNotFoundError" if text.contains("latex") || text.contains("dvisvgm") =>
                                Some("Select a managed runtime with latex and dvisvgm or use Text."),
                            "FileNotFoundError" => Some("A required file or tool is missing from the local renderer."),
                            "MemoryError" => Some("Renderer ran out of memory. Reduce complexity or increase the Performance memory budget."),
                            "PermissionError" => Some("The scene requested access outside its permitted files."),
                            "IndexError" => Some("IndexError · The scene referenced a missing item."),
                            "BrokenPipeError" => Some("The movie encoder stopped accepting frames."),
                            _ if text.contains("No space left on device") => Some("The render exceeded available scratch space."),
                            _ if text.contains("EGL_NOT_INITIALIZED") => Some("The local EGL graphics context failed to initialize."),
                            _ => reason,
                        };
                    }
                    line.clear();
                }
            }
            (reason, isolation_failed)
        })
    });
    loop {
        let status = child.try_wait();
        let cancelled = ctx.cancelled.load(Ordering::Acquire) || policy.abort_group.load(Ordering::Acquire);
        if cancelled || start.elapsed() >= policy.deadline || status.is_err() {
            let _ = child.kill();
            // The user bus may itself be unavailable. Do not block Stop
            // indefinitely waiting for a reply from the scope manager.
            if let Ok(mut stop) = manager("/usr/bin/systemctl")
                .args(["kill", "--signal=KILL", &unit])
                .spawn()
            {
                let sent = Instant::now();
                while matches!(stop.try_wait(), Ok(None))
                    && sent.elapsed() < std::time::Duration::from_secs(2)
                {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                let _ = stop.kill();
                let _ = stop.wait();
            }
            let _ = child.wait();
            return Err(if cancelled {
                Failure::Cancelled("Render stopped.")
            } else {
                Failure::Unavailable(if start.elapsed() >= policy.deadline {
                    "Time limit reached. Reduce the scene length or complexity."
                } else { "Cannot read the scene worker status." })
            });
        }
        if let Ok(Some(status)) = status {
            let (reason, isolation_failed) = reader.and_then(|h| h.join().ok())
                .ok_or(unavailable.clone())?;
            if !status.success() {
                if isolation_failed || matches!(status.code(), Some(125..=127)) {
                    return Err(unavailable);
                }
                if start.elapsed() + std::time::Duration::from_secs(1) >= policy.deadline {
                    return Err(Failure::Unavailable("Time limit reached. Reduce scene length or complexity."));
                }
                if let Some(reason) = reason { return Err(Failure::Invalid(reason)); }
                if status.code() == Some(137) {
                    return Err(Failure::Unavailable("The system killed the render worker. Check memory and resource limits."));
                }
                return Err(if job.stage == "probe" {
                    unavailable
                } else {
                    Failure::Unavailable(job.failure)
                });
            }
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}
