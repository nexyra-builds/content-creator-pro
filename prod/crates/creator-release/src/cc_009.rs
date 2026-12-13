//! CC-09 · Build each supported Rust target on a native runner
//! Assignment: planning/tickets/CC-09.md
//! Prerequisites: CC-01

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-09 · Build each supported Rust target on a native runner
///
/// Replace retired build hosts and prevent unsigned or stale development outputs from entering protected release jobs.
///
/// The same immutable revision and version compile across all four native target triples.
///
/// # Implementation checklist
/// - [ ] `CC-09.01` Define Linux x86_64-unknown-linux-gnu, Windows x86_64-pc-windows-msvc, aarch64-apple-darwin and x86_64-apple-darwin jobs.
/// - [ ] `CC-09.02` Replace macos-14 runners, recheck supported labels and assert native machine architecture.
/// - [ ] `CC-09.03` Pin actions and toolchains, require Cargo.lock and stop on unhandled nonzero exits.
/// - [ ] `CC-09.04` Use fresh staging and distribution directories with one version and revision.
/// - [ ] `CC-09.05` Separate pull request credentials from protected signing jobs.
/// - [ ] `CC-09.06` Reserve physical test targets and document OS support decisions separately from runner versions.
///
/// # Required behavior and failure handling
/// Inspect four target logs. Remove the lockfile or inject a mismatched Mac architecture and verify the job fails before signing. A pull request must lack release credentials.
///
/// # Evidence to close
/// Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.
pub fn build_native_target(
    ctx: &TaskContext,
    build: &BuildSpec,
    runner: Platform,
) -> Result<Payload, Failure> {
    use std::{
        env, fs,
        process::{Command, Stdio},
        sync::atomic::Ordering,
    };
    let invalid = || Failure::Invalid("CC-09");
    let unavailable = || Failure::Unavailable("CC-09");
    let check_cancel = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-09"))
        } else {
            Ok(())
        }
    };
    check_cancel()?;

    // CC-09.01–02. A runner label by itself is not proof of native execution.
    let (triple, machine) = match (&build.target, &runner) {
        (Platform::LinuxX64, Platform::LinuxX64)
            if cfg!(all(
                target_os = "linux",
                target_arch = "x86_64",
                target_env = "gnu"
            )) =>
        {
            ("x86_64-unknown-linux-gnu", "x86_64")
        }
        (Platform::WindowsX64, Platform::WindowsX64)
            if cfg!(all(
                target_os = "windows",
                target_arch = "x86_64",
                target_env = "msvc"
            )) =>
        {
            ("x86_64-pc-windows-msvc", "AMD64")
        }
        (Platform::MacArm64, Platform::MacArm64)
            if cfg!(all(target_os = "macos", target_arch = "aarch64")) =>
        {
            ("aarch64-apple-darwin", "arm64")
        }
        (Platform::MacX64, Platform::MacX64)
            if cfg!(all(target_os = "macos", target_arch = "x86_64")) =>
        {
            ("x86_64-apple-darwin", "x86_64")
        }
        _ => return Err(invalid()),
    };
    if build.version != env!("CARGO_PKG_VERSION")
        || !matches!(build.commit.len(), 40 | 64)
        || !build.commit.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(invalid());
    }

    // CC-09.03–05. This is the unsigned build step. Do not pass CI tokens,
    // signing variables, overrides or wrapper commands to Git or Cargo.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|_| unavailable())?;
    let command = |program: &str| {
        let mut cmd = Command::new(program);
        cmd.current_dir(&root).env_clear().stdin(Stdio::null());
        for name in [
            "PATH",
            "HOME",
            "USERPROFILE",
            "SystemRoot",
            "TEMP",
            "TMP",
            "TMPDIR",
            "CARGO_HOME",
            "RUSTUP_HOME",
            "INCLUDE",
            "LIB",
            "LIBPATH",
            "VCINSTALLDIR",
            "VCToolsInstallDir",
            "WindowsSdkDir",
            "WindowsSDKVersion",
            "ProgramFiles",
            "ProgramFiles(x86)",
            "ProgramData",
            "LOCALAPPDATA",
            "APPDATA",
            "DEVELOPER_DIR",
            "SDKROOT",
            "MACOSX_DEPLOYMENT_TARGET",
        ] {
            if let Some(value) = env::var_os(name) {
                cmd.env(name, value);
            }
        }
        cmd.env("LC_ALL", "C");
        cmd
    };
    let read = |program: &str, args: &[&str]| -> Result<String, Failure> {
        check_cancel()?;
        let output = command(program)
            .args(args)
            .output()
            .map_err(|_| unavailable())?;
        if !output.status.success() {
            return Err(unavailable());
        }
        String::from_utf8(output.stdout).map_err(|_| invalid())
    };
    if cfg!(windows) {
        if env::var("PROCESSOR_ARCHITECTURE").as_deref() != Ok(machine)
            || env::var_os("PROCESSOR_ARCHITEW6432").is_some()
        {
            return Err(invalid());
        }
    } else {
        let uname = if cfg!(target_os = "macos") {
            "/usr/bin/uname"
        } else {
            "/bin/uname"
        };
        if read(uname, &["-m"])?.trim() != machine {
            return Err(invalid());
        }
        // CC-09.02, .06. Reject the retired hosted image independently
        // of the operating systems supported by the finished application.
        if cfg!(target_os = "macos")
            && (read("/usr/sbin/sysctl", &["-in", "sysctl.proc_translated"])?.trim() == "1"
                || matches!(env::var("ImageOS").as_deref(), Ok("macos14" | "macos-14")))
        {
            return Err(invalid());
        }
    }
    // Use the native build host's SHA-256 tool. No staged program is a hashing tool.
    let digest = |path: &Path| -> Result<Digest, Failure> {
        let mut command = if cfg!(windows) {
            let system = std::env::var_os("SystemRoot")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .ok_or(unavailable())?;
            let mut cmd = Command::new(system.join("System32/certutil.exe"));
            cmd.env_clear().env("SystemRoot", system);
            cmd.arg("-hashfile").arg(path).arg("SHA256");
            cmd
        } else {
            let mut cmd = if cfg!(target_os = "macos") {
                let mut cmd = Command::new("/usr/bin/shasum");
                cmd.args(["-a", "256"]);
                cmd
            } else {
                Command::new("/usr/bin/sha256sum")
            };
            cmd.env_clear()
                .stdin(fs::File::open(path).map_err(|_| unavailable())?);
            cmd
        };
        let result = command.output().map_err(|_| unavailable())?;
        if !result.status.success() {
            return Err(unavailable());
        }
        let text = String::from_utf8_lossy(&result.stdout);
        let hex = text
            .lines()
            .filter_map(|line| line.split_ascii_whitespace().next())
            .find(|word| word.len() == 64 && word.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or(unavailable())?;
        let mut hash = [0; 32];
        for (index, byte) in hash.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16)
                .map_err(|_| unavailable())?;
        }
        Ok(hash)
    };
    let verify = || -> Result<(), Failure> {
        let lock = root.join("Cargo.lock");
        if !lock.symlink_metadata().is_ok_and(|m| m.is_file())
            || digest(&lock)? != build.lockfile
            || read(
                "git",
                &[
                    "ls-files",
                    "--error-unmatch",
                    "--",
                    "Cargo.lock",
                    "rust-toolchain.toml",
                ],
            )?
            .lines()
            .count()
                != 2
            || !read("git", &["rev-parse", "--verify", "HEAD"])?
                .trim()
                .eq_ignore_ascii_case(&build.commit)
            || !read(
                "git",
                &[
                    "status",
                    "--porcelain=v1",
                    "--untracked-files=all",
                    "--ignore-submodules=none",
                ],
            )?
            .is_empty()
        {
            return Err(invalid());
        }
        Ok(())
    };
    verify()?;
    let pin = fs::read_to_string(root.join("rust-toolchain.toml")).map_err(|_| unavailable())?;
    let pinned = pin
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(key, _)| key.trim() == "channel")
        .map(|(_, version)| version.trim().trim_matches('"'))
        .ok_or(invalid())?;
    if pinned.is_empty() || pinned != build.toolchain {
        return Err(invalid());
    }
    let compiler = read("rustc", &["-vV"])?;
    if !compiler
        .lines()
        .any(|line| line.strip_prefix("host: ") == Some(triple))
        || !compiler
            .lines()
            .any(|line| line.strip_prefix("release: ") == Some(pinned))
        || read("cargo", &["-V"])?.split_ascii_whitespace().nth(1) != Some(pinned)
    {
        return Err(invalid());
    }

    // CC-09.04. Only files produced by this invocation may enter its stage.
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(|_| unavailable())?
        .as_nanos();
    let private = env::temp_dir()
        .canonicalize()
        .map_err(|_| unavailable())?
        .join(format!(
            "creator-{}-{triple}-{}-{stamp}",
            build.version,
            std::process::id()
        ));
    let mut directory = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        directory.mode(0o700);
    }
    directory.create(&private).map_err(|_| unavailable())?;
    let result = (|| {
        let stage = private.join("stage");
        let target = private.join("target");
        for path in [&stage, &target, &private.join("dist")] {
            directory.create(path).map_err(|_| unavailable())?;
        }
        let mut names = vec![
            "creator-desktop",
            "creator-render",
            "creator-analysis",
            "creator-animation",
            "creator-capture",
        ];
        if matches!(runner, Platform::MacArm64) {
            names.push("creator-mlx");
        }
        let mut cargo = command("cargo");
        cargo
            .args([
                "build",
                "--locked",
                "--release",
                "--bins",
                "--target",
                triple,
                "--target-dir",
            ])
            .arg(&target);
        for name in &names {
            cargo.arg("-p").arg(format!("{name}@{}", build.version));
        }
        check_cancel()?;
        let mut child = cargo.spawn().map_err(|_| unavailable())?;
        loop {
            match child.try_wait() {
                Ok(Some(exit)) if exit.success() => break,
                Ok(Some(_)) => return Err(unavailable()),
                Ok(None) if !ctx.cancelled.load(Ordering::Acquire) => {
                    std::thread::sleep(Duration::from_millis(100))
                }
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    check_cancel()?;
                    return Err(unavailable());
                }
            }
        }
        verify()?;
        let mut files = Vec::with_capacity(names.len());
        for name in names {
            check_cancel()?;
            let binary = format!("{name}{}", env::consts::EXE_SUFFIX);
            let src = target.join(triple).join("release").join(&binary);
            let path = stage.join(&binary);
            if !src
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() > 0)
            {
                return Err(invalid());
            }
            let bytes = fs::copy(src, &path).map_err(|_| unavailable())?;
            let sha256 = digest(&path)?;
            eprintln!(
                "CC-09 {} {} {triple} {pinned} {binary} sha256={}",
                build.version,
                build.commit,
                sha256
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>()
            );
            files.push(FileRecord {
                path,
                sha256,
                bytes,
            });
        }
        fs::remove_dir_all(&target).map_err(|_| unavailable())?;
        check_cancel()?;
        Ok(Payload {
            build: BuildSpec {
                target: runner,
                version: build.version.clone(),
                commit: build.commit.clone(),
                toolchain: build.toolchain.clone(),
                lockfile: build.lockfile,
            },
            root: stage,
            files,
        })
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&private);
    }
    result
}
