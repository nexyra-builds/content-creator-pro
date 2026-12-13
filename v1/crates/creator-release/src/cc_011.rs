//! CC-11 · Stage a self-contained native payload for each target
//! Assignment: planning/tickets/CC-11.md
//! Prerequisites: CC-08, CC-09, CC-10

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-11 · Stage a self-contained native payload for each target
///
/// Replace development PATH lookup and Tauri bundling with a target-aware installation layout.
///
/// GUI launch locates the correct runtime and workers from a clean profile without developer utilities.
///
/// # Implementation checklist
/// - [ ] `CC-11.01` Implement packaging/stage with target, revision, version and empty-directory inputs.
/// - [ ] `CC-11.02` Select matching editor, workers, FFmpeg, ffprobe, libraries, plugins, fonts, icons, translations and notices.
/// - [ ] `CC-11.03` Verify digests and resolve executable paths relative to the installed application.
/// - [ ] `CC-11.04` Inspect trusted dynamic dependencies using ldd, dumpbin or otool.
/// - [ ] `CC-11.05` Exclude webview dependencies and avoid reliance on global plugins or Python for normal operation.
/// - [ ] `CC-11.06` Isolate optional helpers so their absence never breaks CPU startup.
///
/// # Required behavior and failure handling
/// Launch from the desktop with developer PATH stripped. A substituted worker or wrong architecture must fail integrity checks without silently executing a system copy.
///
/// # Evidence to close
/// Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.
pub fn stage_offline_payload(
    ctx: &TaskContext,
    build: &BuildSpec,
    files: &[FileRecord],
) -> Result<Payload, Failure> {
    use std::{
        collections::BTreeSet,
        fs,
        io::{self, Read, Seek, SeekFrom},
        path::Component,
        process::Command,
        sync::atomic::Ordering,
    };
    let invalid = || Failure::Invalid("CC-11");
    let unavailable = || Failure::Unavailable("CC-11");
    let check_cancel = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-11"))
        } else {
            Ok(())
        }
    };
    check_cancel()?;

    // CC-11.01. Native inspection requires the matching build host. The caller
    // supplies the selected file records, including the audited media runtime.
    let target = match build.target {
        Platform::LinuxX64
            if cfg!(all(
                target_os = "linux",
                target_arch = "x86_64",
                target_env = "gnu"
            )) =>
        {
            Platform::LinuxX64
        }
        Platform::WindowsX64
            if cfg!(all(
                target_os = "windows",
                target_arch = "x86_64",
                target_env = "msvc"
            )) =>
        {
            Platform::WindowsX64
        }
        Platform::MacArm64 if cfg!(all(target_os = "macos", target_arch = "aarch64")) => {
            Platform::MacArm64
        }
        Platform::MacX64 if cfg!(all(target_os = "macos", target_arch = "x86_64")) => {
            Platform::MacX64
        }
        _ => return Err(unavailable()),
    };
    if build.version != env!("CARGO_PKG_VERSION")
        || !matches!(build.commit.len(), 40 | 64)
        || !build.commit.bytes().all(|b| b.is_ascii_hexdigit())
        || build.toolchain.trim().is_empty()
        || build.lockfile == [0; 32]
        || files.is_empty()
    {
        return Err(invalid());
    }
    let mac = matches!(target, Platform::MacArm64 | Platform::MacX64);
    let windows = matches!(target, Platform::WindowsX64);
    let names = [
        "creator-desktop",
        "creator-render",
        "creator-animation",
        "creator-capture",
        "creator-analysis",
        "ffmpeg",
        "ffprobe",
    ];
    let suffix = std::env::consts::EXE_SUFFIX;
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

    // Each attempt owns a fresh tree. Never empty a caller's directory.
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(|_| unavailable())?
        .as_nanos();
    let root = std::env::temp_dir()
        .canonicalize()
        .map_err(|_| unavailable())?
        .join(format!(
            "creator-stage-{}-{}-{}-{stamp}",
            build.version,
            &build.commit[..12],
            std::process::id()
        ));
    let mut directory = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        directory.mode(0o700);
    }
    directory.create(&root).map_err(|_| unavailable())?;
    let result = (|| {
        let bin = if mac {
            root.join("Contents/MacOS")
        } else {
            root.clone()
        };
        let resources = if mac {
            root.join("Contents/Resources")
        } else {
            root.clone()
        };
        let mut staged = Vec::with_capacity(files.len());
        let mut binaries = Vec::new();
        let mut included = BTreeSet::new();

        // CC-11.02–03. Workers and media executables are always siblings of
        // current_exe(). Retain relative names in plugin, library and data trees.
        for entry in files {
            check_cancel()?;
            let src = &entry.path;
            if src.components().any(|c| c == Component::ParentDir)
                || !src
                    .symlink_metadata()
                    .is_ok_and(|m| m.is_file() && m.len() == entry.bytes)
            {
                return Err(invalid());
            }
            let name = src.file_name().and_then(|s| s.to_str()).ok_or(invalid())?;
            let lower = name.to_ascii_lowercase();
            let stem = name.strip_suffix(suffix);
            let executable = stem.is_some_and(|s| names.contains(&s) || s == "creator-mlx");
            let so = lower.ends_with(".so") || lower.contains(".so.");
            let dll = lower.ends_with(".dll");
            let dylib = lower.ends_with(".dylib") || lower.ends_with(".bundle");
            let library = so || dll || dylib;
            if (so && (mac || windows))
                || (dll && !windows)
                || (dylib && !mac)
                || (!executable && lower.ends_with(".exe"))
                || ((stem == Some("creator-mlx") || lower.starts_with("libmlx"))
                    && !matches!(target, Platform::MacArm64))
                || [
                    "libcuda.so",
                    "libnvidia-",
                    "nvcuda.dll",
                    "libnvcuvid",
                    "libpython",
                    "libwebkit",
                    "webview2",
                    "msedgewebview2",
                ]
                .iter()
                .any(|s| lower.starts_with(s))
            {
                return Err(invalid());
            }
            let group = src.ancestors().skip(1).find(|d| {
                d.file_name().is_some_and(|n| {
                    matches!(
                        n.to_str(),
                        Some(
                            "plugins"
                                | "assets"
                                | "fonts"
                                | "icons"
                                | "translations"
                                | "locales"
                                | "licenses"
                                | "notices"
                                | "lib"
                                | "Frameworks"
                        )
                    )
                })
            });
            let relative = match group {
                Some(folder) => src
                    .strip_prefix(folder.parent().ok_or(invalid())?)
                    .map_err(|_| invalid())?,
                None => Path::new(name),
            };
            if relative.components().any(|c| {
                !matches!(c, Component::Normal(_))
                    || (windows && c.as_os_str().to_string_lossy().contains(':'))
            }) {
                return Err(invalid());
            }
            let path = if executable {
                bin.join(name)
            } else if library && mac {
                if relative.starts_with("Frameworks") || relative.starts_with("plugins") {
                    root.join("Contents").join(relative)
                } else {
                    root.join("Contents/Frameworks").join(name)
                }
            } else if dll && !relative.starts_with("plugins") {
                bin.join(name)
            } else {
                resources.join(relative)
            };
            fs::create_dir_all(path.parent().ok_or(invalid())?).map_err(|_| unavailable())?;
            let mut input = fs::File::open(src).map_err(|_| unavailable())?;
            if !input
                .metadata()
                .is_ok_and(|m| m.is_file() && m.len() == entry.bytes)
            {
                return Err(invalid());
            }
            let mut out = fs::File::create_new(&path).map_err(|e| {
                if e.kind() == io::ErrorKind::AlreadyExists {
                    invalid()
                } else {
                    unavailable()
                }
            })?;
            let mut buf = [0u8; 64 * 1024];
            let mut bytes = 0u64;
            loop {
                use io::Write;
                check_cancel()?;
                let n = input.read(&mut buf).map_err(|_| unavailable())?;
                if n == 0 {
                    break;
                }
                bytes = bytes
                    .checked_add(n as u64)
                    .filter(|b| *b <= entry.bytes)
                    .ok_or(invalid())?;
                out.write_all(&buf[..n]).map_err(|_| unavailable())?;
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                out.set_permissions(fs::Permissions::from_mode(if executable {
                    0o755
                } else {
                    0o644
                }))
                .map_err(|_| unavailable())?;
            }
            drop(out);
            if bytes != entry.bytes || digest(&path)? != entry.sha256 {
                return Err(invalid());
            }
            if bytes > 0 {
                included.insert(name);
            }
            if executable || library {
                // Reject mismatched objects before invoking native dependency tools.
                let mut file = fs::File::open(&path).map_err(|_| unavailable())?;
                let mut h = [0u8; 64];
                file.read_exact(&mut h).map_err(|_| invalid())?;
                match target {
                    Platform::LinuxX64 => {
                        if &h[..7] != b"\x7fELF\x02\x01\x01"
                            || !matches!(&h[16..20], [2 | 3, 0, 62, 0])
                            || (executable && h[24..32] == [0; 8])
                            || (library && h[16] != 3)
                        {
                            return Err(invalid());
                        }
                    }
                    Platform::WindowsX64 => {
                        if &h[..2] != b"MZ" {
                            return Err(invalid());
                        }
                        let pe = u32::from_le_bytes([h[60], h[61], h[62], h[63]]);
                        file.seek(SeekFrom::Start(u64::from(pe)))
                            .map_err(|_| invalid())?;
                        file.read_exact(&mut h).map_err(|_| invalid())?;
                        if &h[..6] != b"PE\0\0\x64\x86"
                            || h[24..26] != [0x0b, 2]
                            || ((h[23] & 0x20) != 0) != dll
                        {
                            return Err(invalid());
                        }
                    }
                    Platform::MacArm64 | Platform::MacX64 => {
                        let arch = if matches!(target, Platform::MacArm64) {
                            "arm64"
                        } else {
                            "x86_64"
                        };
                        if !Command::new("/usr/bin/lipo")
                            .arg(&path)
                            .args(["-verify_arch", arch])
                            .output()
                            .map_err(|_| unavailable())?
                            .status
                            .success()
                        {
                            return Err(invalid());
                        }
                    }
                }
                binaries.push(path.clone());
            }
            staged.push(FileRecord {
                path,
                bytes,
                sha256: entry.sha256,
            });
        }
        if !names
            .iter()
            .all(|name| bin.join(format!("{name}{suffix}")).is_file())
            || ![
                "cc-pro-v7.svg",
                "Montserrat-Medium.otf",
                "LICENSE",
                "FONT_NOTICES.txt",
                "MONTSERRAT_LICENSE.txt",
                "OFL.txt",
            ]
            .iter()
            .all(|name| included.contains(name))
        {
            return Err(invalid());
        }

        // CC-11.04–06. Inspect only after the entire input set has matched the
        // manifest. Never invoke a worker or search the user's PATH for codecs.
        for path in &binaries {
            check_cancel()?;
            let mut inspect = match target {
                Platform::LinuxX64 => {
                    // Do not hand a non-system interpreter to ldd. A fully
                    // static executable has no dynamic dependencies to resolve.
                    let headers = Command::new("/usr/bin/readelf")
                        .env_clear()
                        .env("LC_ALL", "C")
                        .args(["--wide", "--program-headers", "--dynamic"])
                        .arg(path)
                        .output()
                        .map_err(|_| unavailable())?;
                    if !headers.status.success() || !headers.stderr.is_empty() {
                        return Err(invalid());
                    }
                    let headers = std::str::from_utf8(&headers.stdout).map_err(|_| invalid())?;
                    let mut interpreter = false;
                    for line in headers.lines().map(str::trim) {
                        if let Some(loader) = line.strip_prefix("[Requesting program interpreter: ")
                        {
                            if interpreter
                                || !matches!(
                                    loader,
                                    "/lib64/ld-linux-x86-64.so.2]"
                                        | "/lib/x86_64-linux-gnu/ld-linux-x86-64.so.2]"
                                )
                            {
                                return Err(invalid());
                            }
                            interpreter = true;
                        }
                    }
                    if headers
                        .lines()
                        .any(|line| line.trim_start().starts_with("INTERP"))
                        != interpreter
                    {
                        return Err(invalid());
                    }
                    if !interpreter && !headers.contains("(NEEDED)") {
                        continue;
                    }
                    let mut cmd = Command::new("/usr/bin/ldd");
                    cmd.env_clear()
                        .env("LC_ALL", "C")
                        .env("PATH", "/usr/bin:/bin");
                    cmd
                }
                Platform::WindowsX64 => {
                    let tools = std::env::var_os("VCToolsInstallDir")
                        .map(PathBuf::from)
                        .filter(|p| p.is_absolute())
                        .ok_or(unavailable())?;
                    let mut cmd = Command::new(tools.join("bin/Hostx64/x64/dumpbin.exe"));
                    cmd.args(["/NOLOGO", "/DEPENDENTS"]);
                    cmd
                }
                Platform::MacArm64 | Platform::MacX64 => {
                    let mut cmd = Command::new("/usr/bin/otool");
                    cmd.env_clear().args([
                        "-arch",
                        if matches!(target, Platform::MacArm64) {
                            "arm64"
                        } else {
                            "x86_64"
                        },
                        "-L",
                    ]);
                    cmd
                }
            };
            let output = inspect.arg(path).output().map_err(|_| unavailable())?;
            if !output.status.success() || output.stdout.is_empty() {
                return Err(invalid());
            }
            let lines = String::from_utf8_lossy(&output.stdout);
            for line in lines.lines().map(str::trim) {
                if line.is_empty() {
                    continue;
                }
                let dependency = match target {
                    Platform::LinuxX64 => {
                        if line.ends_with(" => not found") {
                            return Err(invalid());
                        }
                        let Some((name, location)) = line.split_once(" => ") else {
                            continue;
                        };
                        let resolved = location.rsplit_once(" (0x").map_or(location, |pair| pair.0);
                        let lib = Path::new(resolved);
                        if !lib.is_absolute() || !lib.is_file() {
                            return Err(invalid());
                        }
                        let lib = lib.canonicalize().map_err(|_| invalid())?;
                        if !lib.starts_with(&root)
                            && (included.contains(name)
                                || [
                                    "libavcodec",
                                    "libavformat",
                                    "libavutil",
                                    "libavdevice",
                                    "libavfilter",
                                    "libswresample",
                                    "libswscale",
                                    "libpostproc",
                                    "libgst",
                                ]
                                .iter()
                                .any(|s| name.starts_with(s)))
                        {
                            return Err(invalid());
                        }
                        name
                    }
                    Platform::WindowsX64 => {
                        if line.starts_with("Dump of file ")
                            || !line.to_ascii_lowercase().ends_with(".dll")
                        {
                            continue;
                        }
                        if !matches!(
                            Path::new(line).components().next(),
                            Some(Component::Normal(_))
                        ) || line.contains(['/', '\\', ':'])
                        {
                            return Err(invalid());
                        }
                        let system = std::env::var_os("SystemRoot")
                            .map(PathBuf::from)
                            .filter(|p| p.is_absolute())
                            .ok_or(unavailable())?
                            .join("System32");
                        let name = line.to_ascii_lowercase();
                        if !name.starts_with("api-ms-")
                            && !name.starts_with("ext-ms-")
                            && !bin.join(line).is_file()
                            && !system.join(line).is_file()
                        {
                            return Err(invalid());
                        }
                        line
                    }
                    Platform::MacArm64 | Platform::MacX64 => {
                        let Some((location, _)) = line.split_once(" (compatibility version") else {
                            continue;
                        };
                        let name = Path::new(location)
                            .file_name()
                            .and_then(|s| s.to_str())
                            .ok_or(invalid())?;
                        if !location.starts_with("/usr/lib/")
                            && !location.starts_with("/System/Library/")
                        {
                            let resolved = if let Some(rest) =
                                location.strip_prefix("@loader_path/")
                            {
                                path.parent().ok_or(invalid())?.join(rest)
                            } else if let Some(rest) = location.strip_prefix("@executable_path/") {
                                bin.join(rest)
                            } else if let Some(rest) = location.strip_prefix("@rpath/") {
                                root.join("Contents/Frameworks").join(rest)
                            } else {
                                return Err(invalid());
                            };
                            let resolved = resolved.canonicalize().map_err(|_| invalid())?;
                            if !resolved.starts_with(&root) || !binaries.contains(&resolved) {
                                return Err(invalid());
                            }
                        }
                        name
                    }
                };
                let dep = dependency.to_ascii_lowercase();
                if ["webkit", "webview2", "python"]
                    .iter()
                    .any(|s| dep.contains(s))
                    || ([
                        "libmlx",
                        "libcuda",
                        "libcublas",
                        "nvcuda",
                        "cudart",
                        "cublas",
                        "libnvidia-",
                    ]
                    .iter()
                    .any(|s| dep.starts_with(s))
                        && !path.file_name().is_some_and(|n| {
                            n == "creator-mlx" || n.to_string_lossy().starts_with("libmlx")
                        }))
                {
                    return Err(invalid());
                }
            }
        }
        check_cancel()?;
        Ok(Payload {
            root: root.clone(),
            files: staged,
            build: BuildSpec {
                target,
                version: build.version.clone(),
                commit: build.commit.clone(),
                toolchain: build.toolchain.clone(),
                lockfile: build.lockfile,
            },
        })
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&root);
    }
    result
}
