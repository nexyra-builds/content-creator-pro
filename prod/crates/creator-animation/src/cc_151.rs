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
    env: &[(&str, String)],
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
    let helper = creator_probe::tool("creator-animation").map_err(|_| denied.clone())?;
    for file in [&helper, exe, media] {
        tick()?;
        if !Command::new("/usr/bin/codesign")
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
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(io)?
            .success()
        {
            return Err(denied);
        }
    }
    // Parameter bindings keep filenames out of the sandbox policy language.
    // The signed helper replaces itself in its own process group. No inherited
    // user grants, network services, arbitrary executables or editor data.
    let profile = r#"(version 1)
(deny default)
(allow sysctl-read process-fork)
(allow process-exec (literal (param "PROGRAM")) (literal (param "MEDIA")))
(allow file-read-metadata)
(allow file-read* (subpath "/System/Library") (subpath "/usr/lib")
    (subpath "/Library/Fonts") (subpath "/usr/share") (literal "/dev/urandom")
    (literal "/dev/random") (literal (param "PROGRAM")) (literal (param "MEDIA"))
    (subpath (param "FRAMEWORKS")) (subpath (param "RUNTIME")) (subpath (param "INPUT")))
(allow file-read* file-write* (subpath (param "WORK")) (literal "/dev/null"))
(allow mach-lookup (global-name "com.apple.FontObjectsServer")
    (global-name "com.apple.CoreServices.coreservicesd")
    (global-name "com.apple.system.logger") (global-name "com.apple.MTLCompilerService"))
(allow iokit-open (iokit-user-client-class "AGXDeviceUserClient")
    (iokit-user-client-class "AGXSharedUserClient") (iokit-user-client-class "IOSurfaceRootUserClient"))
"#;
    let work = root.join("work").canonicalize().map_err(io)?;
    let input = root.join("input");
    let folder = media.parent().ok_or(denied.clone())?;
    let frameworks = if folder.ends_with("MacOS") {
        folder.parent().ok_or(denied.clone())?
    } else {
        folder
    };
    let mut cmd = Command::new(helper);
    cmd.env_clear()
        .envs(env.iter().map(|(k, v)| (*k, v)))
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
        .arg("--confined-scene")
        .arg((policy.budget.ram_bytes / 1024).to_string())
        .arg(job.max_output.div_ceil(512).max(2048).to_string())
        .arg(policy.deadline.as_secs().max(1).to_string());
    for (name, path) in [
        ("WORK", work.clone()),
        (
            "INPUT",
            if job.input.is_some() {
                input
            } else {
                work.clone()
            },
        ),
        ("FRAMEWORKS", frameworks.join("Frameworks")),
        ("PROGRAM", exe.to_owned()),
        ("MEDIA", media.to_owned()),
        ("RUNTIME", job.runtime.unwrap_or(&work).to_owned()),
    ] {
        let path = path.canonicalize().map_err(io)?;
        cmd.arg("-D")
            .arg(format!("{name}={}", path.to_str().ok_or(denied.clone())?));
    }
    tick()?;
    let mut child = cmd
        .args(["-p", profile])
        .arg(exe)
        .args(args)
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
