//! CC-151 · Confine authored scenes in a signed macOS helper
//! Assignment: planning/tickets/CC-151.md
//! Prerequisites: CC-148

#[cfg(target_os = "macos")]
use creator_contracts::{Failure, domain::IsolationPolicy};

/// CC-151 · Confine authored scenes in a signed macOS helper
///
/// Both Intel and Apple silicon need independent isolation from the editor and its user grants.
///
/// A signed helper can render the selected project while unselected personal media stays inaccessible.
///
/// # Implementation checklist
/// - [ ] `CC-151.01` Use a dedicated sandboxed helper and minimal entitlements.
/// - [ ] `CC-151.02` Pass only scoped authorized inputs.
/// - [ ] `CC-151.03` Disallow undeclared network and inherited secrets.
/// - [ ] `CC-151.04` Control child lifetime and budgets.
/// - [ ] `CC-151.05` Verify nested signatures and native architecture.
/// - [ ] `CC-151.06` Prevent execution if controls are unavailable.
///
/// # Required behavior and failure handling
/// Try a denied path and network from the packaged helper on Intel and M1. Cancel an active render and verify all descendants stop.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[cfg(target_os = "macos")]
pub(crate) fn confine_macos_scene(
    policy: &IsolationPolicy,
    job: &crate::cc_152::Invocation<'_>,
    root: &std::path::Path,
    exe: &std::path::Path,
    media: &std::path::Path,
    args: &[String],
    _env: &[(&str, String)],
    tick: &mut dyn FnMut() -> Result<(), Failure>,
) -> Result<(), Failure> {
    use std::{
        fs,
        os::unix::process::CommandExt,
        process::{Command, Stdio},
    };
    let denied = Failure::Unavailable(
        "ISOLATION_UNAVAILABLE · A signed native scene worker and macOS sandbox are required.",
    );
    let io = |_| denied.clone();
    // Only a sealed app contains the XPC service. An unbundled worker
    // cannot safely execute authored Python.
    let contents = media
        .parent()
        .filter(|p| p.ends_with("MacOS"))
        .and_then(|p| p.parent())
        .filter(|p| p.ends_with("Contents"))
        .ok_or(denied.clone())?;
    let host = contents.join("Helpers/SceneHost.app");
    let helper = host.join("Contents/MacOS/SceneHost");
    let service = host.join("Contents/XPCServices/com.nexyra.contentcreatorpro.scene.renderer.xpc");
    let seal = contents
        .parent()
        .filter(|_| matches!(job.stage, "probe" | "community-probe"));
    let tex = job
        .runtime
        .filter(|_| matches!(job.stage, "render" | "community-render"))
        .map(|runtime| runtime.join("tex/bin"));
    let latex = tex.as_ref().map(|dir| dir.join("latex"));
    let svg = tex.as_ref().map(|dir| dir.join("dvisvgm"));
    for file in seal
        .into_iter()
        .chain([host.as_path(), service.as_path(), exe])
        .chain((media != exe).then_some(media))
        .chain(latex.as_deref())
        .chain(svg.as_deref())
    {
        tick()?;
        let nested = file == host || file == service || seal == Some(file);
        if !file
            .symlink_metadata()
            .is_ok_and(|m| if nested { m.is_dir() } else { m.is_file() })
        {
            return Err(denied);
        }
        let mut verify = Command::new("/usr/bin/codesign");
        if seal == Some(file) {
            verify.arg("--deep");
        }
        let mut verifier = verify
            .env_clear()
            // codesign is an OS utility. lipo would require installing the
            // developer command line tools on the user's Mac.
            .args([
                "--verify",
                "--strict",
                "--architecture",
                if cfg!(target_arch = "aarch64") {
                    "arm64"
                } else {
                    "x86_64"
                },
            ])
            .arg(file)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(io)?;
        loop {
            if let Err(error) = tick() {
                let _ = verifier.kill();
                let _ = verifier.wait();
                return Err(error);
            }
            match verifier.try_wait() {
                Ok(Some(status)) if status.success() => break,
                Ok(None) => std::thread::sleep(std::time::Duration::from_millis(20)),
                _ => {
                    let _ = verifier.kill();
                    let _ = verifier.wait();
                    return Err(denied);
                }
            }
        }
    }
    let work = root.join("work");
    let request = serde_json::json!({
        "program": exe.strip_prefix(contents).map_err(|_| denied.clone())?
            .to_str().ok_or(denied.clone())?,
        "args": args,
        "input": root.join("input").to_str().ok_or(denied.clone())?,
        "work": work.to_str().ok_or(denied.clone())?,
        "movie": match job.stage {
            "normalize" => "verified.mov",
            "join" | "render" | "community-render" => "scene.mov",
            _ => "",
        },
        "threads": policy.budget.threads.clamp(1, 256),
        "memory": policy.budget.ram_bytes.div_ceil(1024),
        "bytes": job.max_output.min(policy.budget.scratch_bytes),
        "scratch": policy.budget.scratch_bytes,
        "blocks": job.max_output.min(policy.budget.scratch_bytes).div_ceil(512),
        "seconds": policy.deadline.as_secs().max(1),
    });
    tick()?;
    let mut child = Command::new(helper)
        .env_clear()
        .current_dir(&work)
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(fs::File::create_new(root.join("stdout")).map_err(io)?)
        .stderr(
            fs::OpenOptions::new()
                .write(true)
                .open(root.join("stderr"))
                .map_err(io)?,
        )
        .arg(request.to_string())
        .spawn()
        .map_err(io)?;
    let group = format!("-{}", child.id());
    let result = loop {
        if let Err(e) = tick() {
            break Err(e);
        }
        match child.try_wait() {
            Ok(Some(s)) if s.success() => break Ok(()),
            Ok(Some(s)) if s.code() == Some(125) => break Err(denied),
            Ok(Some(_)) => break Err(Failure::Unavailable(job.failure)),
            Err(_) => break Err(denied),
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(25)),
        }
    };
    let _ = Command::new("/bin/kill")
        .env_clear()
        .args(["-KILL", "--", &group])
        .stderr(Stdio::null())
        .status();
    let _ = child.kill();
    let _ = child.wait();
    result
}
