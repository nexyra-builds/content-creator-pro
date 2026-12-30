//! CC-143 · Isolate an optional signed arm64 MLX worker
//! Assignment: planning/tickets/CC-143.md
//! Prerequisites: CC-19, CC-131, CC-132

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-143 · Isolate an optional signed arm64 MLX worker
///
/// Bind MLX through a narrow Rust ownership layer so optional acceleration cannot prevent the editor from launching.
///
/// Apple silicon can activate a verified local helper while Intel and the base app load without MLX.
///
/// # Implementation checklist
/// - [ ] `CC-143.01` Pin the MLX C binding, libraries and compatible Mac deployment target.
/// - [ ] `CC-143.02` Implement checked FFI handles with a single owner and one release per resource.
/// - [ ] `CC-143.03` Verify architecture, helper signature, runtime library paths and model-independent startup.
/// - [ ] `CC-143.04` Keep the editor free of strong MLX linkage and omit the helper from Intel builds.
/// - [ ] `CC-143.05` Surface missing or incompatible helper status without blocking ordinary editing.
///
/// # Required behavior and failure handling
/// Inspect the base binary load graph. On M1 remove or corrupt the helper and verify CPU startup, import and recording still work. Intel must never attempt to load it.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
pub fn activate_mlx_worker(
    ctx: &TaskContext,
    helper: &FileRecord,
    platform: Platform,
    signer: &SignerRef,
) -> Result<WorkerReport, Failure> {
    use sha2::{Digest as _, Sha256};
    use std::{
        process::{Command, Stdio},
        sync::atomic::Ordering,
        time::Instant,
    };
    let unavailable = || Failure::Unavailable("CC-143");
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-143"));
    }
    if !creator_ipc::WorkerKind::Mlx.eligible_target() || !matches!(platform, Platform::MacArm64) {
        return Err(unavailable());
    }
    let exe = std::env::current_exe().map_err(|_| unavailable())?;
    let contents = exe
        .parent()
        .and_then(Path::parent)
        .filter(|path| path.ends_with("Contents"))
        .ok_or_else(unavailable)?;
    let app = contents
        .parent()
        .filter(|p| p.extension().is_some_and(|ext| ext == "app"))
        .ok_or_else(unavailable)?;
    if signer.0 != "anchor apple generic"
        || helper.bytes == 0
        || helper.path != contents.join("MacOS/creator-mlx")
        || ["MacOS", "Frameworks", "Resources"].iter().any(|dir| {
            !contents
                .join(dir)
                .symlink_metadata()
                .is_ok_and(|m| m.is_dir())
        })
        || !helper
            .path
            .symlink_metadata()
            .is_ok_and(|meta| meta.is_file() && meta.len() == helper.bytes)
    {
        return Err(unavailable());
    }
    for file in [
        "Frameworks/libmlxc.dylib",
        "Frameworks/libmlx.dylib",
        "Resources/mlx.metallib",
    ] {
        if !contents
            .join(file)
            .symlink_metadata()
            .is_ok_and(|meta| meta.is_file() && meta.len() > 0)
        {
            return Err(unavailable());
        }
    }
    let mut header = [0u8; 4];
    let mut shader =
        std::fs::File::open(contents.join("Resources/mlx.metallib")).map_err(|_| unavailable())?;
    std::io::Read::read_exact(&mut shader, &mut header).map_err(|_| unavailable())?;
    if &header != b"MTLB" {
        return Err(unavailable());
    }
    // Authenticate the containing bundle before passing any data to a
    // sibling. The worker rechecks the seal before dynamic loading.
    let mut command = Command::new("/usr/bin/codesign");
    command
        .args([
            "--verify",
            "--deep",
            "--strict",
            "--architecture",
            "arm64",
            "-R=anchor apple generic",
        ])
        .arg(app);
    // Check the helper's slice explicitly. Verifying the containing app
    // alone does not rule out a translated executable on Apple silicon.
    let signatures = [
        helper.path.clone(),
        contents.join("Frameworks/libmlxc.dylib"),
        contents.join("Frameworks/libmlx.dylib"),
    ]
    .map(|path| {
        let mut signature = Command::new("/usr/bin/codesign");
        signature
            .args([
                "--verify",
                "--strict",
                "--architecture",
                "arm64",
                "-R=anchor apple generic",
            ])
            .arg(path);
        signature
    });
    let mut hash = Sha256::new();
    let mut file = std::fs::File::open(&helper.path).map_err(|_| unavailable())?;
    let mut bytes = 0u64;
    let mut buffer = vec![0; 256 * 1024];
    loop {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-143"));
        }
        let n = std::io::Read::read(&mut file, &mut buffer).map_err(|_| unavailable())?;
        if n == 0 {
            break;
        }
        bytes = bytes
            .checked_add(n as u64)
            .filter(|n| *n <= helper.bytes)
            .ok_or_else(unavailable)?;
        hash.update(&buffer[..n]);
    }
    if helper.bytes != bytes || helper.sha256 != <[u8; 32]>::from(hash.finalize()) {
        return Err(unavailable());
    }
    // Empty input opens the actual GPU stream without passing user pixels.
    // The caller still has to qualify the selected resolution and encoder.
    let mut probe = Command::new(&helper.path);
    probe.arg("--scale-1080p-2x");
    let started = Instant::now();
    for mut cmd in std::iter::once(command).chain(signatures).chain([probe]) {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-143"));
        }
        // Qualify the same sealed libraries that the encode worker uses.
        for (key, _) in std::env::vars_os() {
            if key.to_string_lossy().starts_with("DYLD_") {
                cmd.env_remove(key);
            }
        }
        let mut child = cmd
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| unavailable())?;
        loop {
            let cancelled = ctx.cancelled.load(Ordering::Acquire);
            if !cancelled && started.elapsed() < Duration::from_secs(10) {
                match child.try_wait() {
                    Ok(Some(status)) if status.success() => break,
                    Ok(Some(_)) => return Err(unavailable()),
                    Ok(None) => {
                        std::thread::sleep(Duration::from_millis(10));
                        continue;
                    }
                    Err(_) => {}
                }
            }
            let _ = child.kill();
            let _ = child.wait();
            return Err(if cancelled {
                Failure::Cancelled("CC-143")
            } else {
                unavailable()
            });
        }
    }
    Ok(WorkerReport {
        version: creator_ipc::PROTOCOL_VERSION,
        worker: WorkerKind::Mlx,
        binary: helper.sha256,
        ready: true,
        capabilities: Vec::new(),
    })
}
