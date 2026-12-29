//! CC-12 · Prepare a relocatable Linux runtime and launcher
//! Assignment: planning/tickets/CC-12.md
//! Prerequisites: CC-11

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-12 · Prepare a relocatable Linux runtime and launcher
///
/// Stage common Linux resources against the oldest qualified ABI and preserve desktop session integration.
///
/// The same verified payload can be installed or relocated without bundling the host graphics and desktop services.
///
/// # Implementation checklist
/// - [ ] `CC-12.01` Check linked symbols and dependency versions against the supported Linux baseline.
/// - [ ] `CC-12.02` Install private libraries, a launcher under /usr/bin for installed formats, desktop entry, icons and MIME data.
/// - [ ] `CC-12.03` Resolve workers from the executable even when paths contain spaces.
/// - [ ] `CC-12.04` Leave host drivers, session portals and PipeWire outside the application payload.
/// - [ ] `CC-12.05` Verify architecture and modes for each staging tree.
///
/// # Required behavior and failure handling
/// Start a staged GUI on the baseline and a newer distribution. Simulate a missing host service and verify it reports the affected capture path while imported clips remain editable.
///
/// # Evidence to close
/// Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.
pub fn stage_linux_runtime(
    ctx: &TaskContext,
    payload: &Payload,
    required_abi: &str,
) -> Result<Payload, Failure> {
    use std::sync::atomic::Ordering;

    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-12"));
    }
    if !matches!(payload.build.target, Platform::LinuxX64) {
        return Err(Failure::Invalid("CC-12"));
    }
    #[cfg(not(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu")))]
    {
        let _ = required_abi;
        Err(Failure::Unavailable("CC-12"))
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
    {
        use std::{
            fs::{self, File, Permissions},
            io::{self, Read, Write},
            os::unix::fs::{DirBuilderExt, PermissionsExt, symlink},
            path::Component,
            process::Command,
        };

        const INVALID: Failure = Failure::Invalid("CC-12");
        const UNAVAILABLE: Failure = Failure::Unavailable("CC-12");
        const EXECUTABLES: [&str; 7] = [
            "creator-desktop",
            "creator-analysis",
            "creator-animation",
            "creator-render",
            "creator-capture",
            "ffmpeg",
            "ffprobe",
        ];
        // CC-12.01. Compare numeric symbol versions, never the build host's libc version.
        let version = |s: &str| {
            let mut numbers = s.split('.').map(|v| v.parse::<u32>().map_err(|_| INVALID));
            let major = numbers.next().ok_or(INVALID)??;
            let minor = numbers.next().ok_or(INVALID)??;
            let patch = numbers.next().transpose()?.unwrap_or(0);
            if numbers.next().is_some() || major == 0 {
                return Err(INVALID);
            }
            Ok((major, minor, patch))
        };
        let baseline = version(required_abi.strip_prefix("GLIBC_").unwrap_or(required_abi))?;
        let source = payload.root.canonicalize().map_err(|_| UNAVAILABLE)?;
        if !source.is_dir() || source != payload.root || payload.files.is_empty() {
            return Err(INVALID);
        }
        let nonce = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_err(|_| UNAVAILABLE)?
            .as_nanos();
        let private = std::env::temp_dir()
            .canonicalize()
            .map_err(|_| UNAVAILABLE)?
            .join(format!(".ccp-linux-{}-{nonce}", std::process::id()));
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&private)
            .map_err(|_| UNAVAILABLE)?;
        let result = (|| {
            let root = private.join("root");
            let lib = root.join("usr/lib/content-creator-pro");
            let bin = root.join("usr/bin");
            let apps = root.join("usr/share/applications");
            let icons = root.join("usr/share/icons/hicolor/scalable/apps");
            let mime = root.join("usr/share/mime/packages");
            let mkdir = |dir: &Path| {
                fs::create_dir_all(dir).map_err(|_| UNAVAILABLE)?;
                for parent in dir.ancestors().take_while(|p| p.starts_with(&root)) {
                    fs::set_permissions(parent, Permissions::from_mode(0o755))
                        .map_err(|_| UNAVAILABLE)?;
                }
                Ok::<_, Failure>(())
            };
            for dir in [&lib, &bin, &apps, &icons, &mime] {
                mkdir(dir)?;
            }

            // CC-12.05. Inventory the copies and generated metadata, never the input paths.
            let record = |path: PathBuf, mode: u32| {
                let file = File::open(&path).map_err(|_| UNAVAILABLE)?;
                file.set_permissions(Permissions::from_mode(mode))
                    .map_err(|_| UNAVAILABLE)?;
                let meta = file.metadata().map_err(|_| UNAVAILABLE)?;
                if !meta.is_file() || meta.permissions().mode() & 0o7777 != mode {
                    return Err(INVALID);
                }
                let output = Command::new("/usr/bin/sha256sum")
                    .env_clear()
                    .stdin(file)
                    .output()
                    .map_err(|_| UNAVAILABLE)?;
                if !output.status.success() {
                    return Err(UNAVAILABLE);
                }
                let hex = std::str::from_utf8(&output.stdout)
                    .map_err(|_| UNAVAILABLE)?
                    .split_ascii_whitespace()
                    .next()
                    .ok_or(UNAVAILABLE)?;
                if hex.len() != 64 || !hex.is_ascii() {
                    return Err(UNAVAILABLE);
                }
                let mut sha256 = [0; 32];
                for (i, byte) in sha256.iter_mut().enumerate() {
                    *byte =
                        u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).map_err(|_| UNAVAILABLE)?;
                }
                Ok(FileRecord {
                    path,
                    sha256,
                    bytes: meta.len(),
                })
            };

            // CC-12.04. Reject both file names and ELF identities of host components.
            let host_component = |name: &str| {
                let lower = name.to_ascii_lowercase();
                [
                    "libcuda.so",
                    "libnvidia",
                    "libnvcuvid",
                    "libdrm",
                    "libegl",
                    "libgl.so",
                    "libglx",
                    "libgles",
                    "libgldispatch",
                    "libgbm",
                    "libvulkan",
                    "libva.so",
                    "libvdpau",
                    "libpipewire",
                    "libspa-",
                    "pipewire",
                    "wireplumber",
                    "xdg-desktop-portal",
                    "xdg-document-portal",
                    "org.freedesktop.impl.portal.",
                ]
                .iter()
                .any(|prefix| lower.starts_with(prefix))
                    || lower.ends_with("_dri.so")
            };
            let mut files = Vec::new();
            let mut objects = Vec::new();
            let icon = icons.join("content-creator-pro.svg");
            for entry in &payload.files {
                if ctx.cancelled.load(Ordering::Acquire) {
                    return Err(Failure::Cancelled("CC-12"));
                }
                let rel = if entry.path.is_absolute() {
                    entry.path.strip_prefix(&source).map_err(|_| INVALID)?
                } else {
                    &entry.path
                };
                if !rel.components().all(|c| matches!(c, Component::Normal(_))) {
                    return Err(INVALID);
                }
                let name = rel.file_name().and_then(|s| s.to_str()).ok_or(INVALID)?;
                let src = source.join(rel);
                if src.canonicalize().map_err(|_| UNAVAILABLE)? != src
                    || !fs::symlink_metadata(&src)
                        .map_err(|_| UNAVAILABLE)?
                        .is_file()
                {
                    return Err(INVALID);
                }

                if host_component(name) {
                    return Err(INVALID);
                }
                let interpreter = rel.starts_with("runtimes/linux-x86_64")
                    && rel.parent().is_some_and(|dir| dir.ends_with("bin"))
                    && matches!(name, "python" | "python3" | "python3.13");
                let is_exe = interpreter || EXECUTABLES.contains(&name);
                let is_lib = name.ends_with(".so") || name.contains(".so.");
                let dst = if name == "cc-pro-v7.svg" {
                    icon.clone()
                } else {
                    lib.join(rel)
                };
                if (is_exe && !interpreter && dst != lib.join(name)) || dst.exists() {
                    return Err(INVALID);
                }
                mkdir(dst.parent().ok_or(INVALID)?)?;
                let input = File::open(src).map_err(|_| UNAVAILABLE)?;
                if is_exe
                    && input
                        .metadata()
                        .map_err(|_| UNAVAILABLE)?
                        .permissions()
                        .mode()
                        & 0o111
                        == 0
                {
                    return Err(INVALID);
                }
                let mut out = File::create_new(&dst).map_err(|_| UNAVAILABLE)?;
                let count = io::copy(&mut input.take(entry.bytes.saturating_add(1)), &mut out)
                    .map_err(|_| UNAVAILABLE)?;
                drop(out);
                if count != entry.bytes {
                    return Err(INVALID);
                }
                let copied = record(dst, if is_exe { 0o755 } else { 0o644 })?;
                if copied.sha256 != entry.sha256 || copied.bytes != entry.bytes {
                    return Err(INVALID);
                }
                let mut header = [0u8; 32];
                let mut file = File::open(&copied.path).map_err(|_| UNAVAILABLE)?;
                if count >= 4 {
                    file.read_exact(&mut header[..4]).map_err(|_| UNAVAILABLE)?;
                }
                if &header[..4] == b"\x7fELF" {
                    file.read_exact(&mut header[4..]).map_err(|_| INVALID)?;
                    if &header[4..7] != b"\x02\x01\x01"
                        || !matches!(&header[16..20], [2 | 3, 0, 62, 0])
                        || (is_exe && header[24..32] == [0; 8])
                        || (!is_exe && header[16] != 3)
                    {
                        return Err(INVALID);
                    }
                    objects.push(copied.path.clone());
                } else if is_exe || is_lib {
                    return Err(INVALID);
                }
                files.push(copied);
            }
            if !icon.is_file() || !EXECUTABLES.iter().all(|name| lib.join(name).is_file()) {
                return Err(INVALID);
            }
            for path in &objects {
                if ctx.cancelled.load(Ordering::Acquire) {
                    return Err(Failure::Cancelled("CC-12"));
                }
                let info = Command::new("/usr/bin/readelf")
                    .env_clear()
                    .env("LC_ALL", "C")
                    .args(["--wide", "--version-info", "--dynamic"])
                    .arg(path)
                    .output()
                    .map_err(|_| UNAVAILABLE)?;
                if !info.status.success() || !info.stderr.is_empty() {
                    return Err(INVALID);
                }
                let text = std::str::from_utf8(&info.stdout).map_err(|_| INVALID)?;
                let mut needed = Vec::new();
                let mut search = Vec::new();
                if path.starts_with(lib.join("runtimes/linux-x86_64")) {
                    // CC-149 passes only these two private library directories
                    // into the namespace. Neither can resolve via a developer PATH.
                    let pack = path
                        .ancestors()
                        .find(|p| {
                            p.parent()
                                .is_some_and(|dir| dir.ends_with("runtimes/linux-x86_64"))
                        })
                        .ok_or(INVALID)?;
                    search.extend([pack.join("lib"), lib.join("lib")]);
                } else if path.starts_with(lib.join("lib")) {
                    search.push(lib.join("lib"));
                }
                let mut needs = false;
                for line in text.lines() {
                    if line.starts_with("Version ") {
                        needs = line.starts_with("Version needs section");
                    }
                    if needs && let Some((_, tail)) = line.split_once("Name: GLIBC_") {
                        let symbol = tail.split_ascii_whitespace().next().ok_or(INVALID)?;
                        let minimum = match symbol {
                            "ABI_DT_RELR" => (2, 36, 0),
                            _ => version(symbol)?,
                        };
                        if minimum > baseline {
                            return Err(INVALID);
                        }
                    }
                    if line.contains("(SONAME)")
                        || line.contains("(NEEDED)")
                        || line.contains("(RUNPATH)")
                        || line.contains("(RPATH)")
                    {
                        let (_, value) = line
                            .trim_end()
                            .strip_suffix(']')
                            .and_then(|s| s.split_once('['))
                            .ok_or(INVALID)?;
                        if line.contains("(SONAME)") {
                            if host_component(value) {
                                return Err(INVALID);
                            }
                        } else if line.contains("(NEEDED)") {
                            if let Some(relative) = value.strip_prefix("$ORIGIN/") {
                                let resolved = path
                                    .parent()
                                    .ok_or(INVALID)?
                                    .join(relative)
                                    .canonicalize()
                                    .map_err(|_| INVALID)?;
                                if !resolved.starts_with(&lib) || !objects.contains(&resolved) {
                                    return Err(INVALID);
                                }
                            } else if value.is_empty() || value.contains('/') {
                                return Err(INVALID);
                            } else {
                                needed.push(value);
                            }
                        } else {
                            for item in value.split(':') {
                                let suffix = item
                                    .strip_prefix("$ORIGIN")
                                    .or_else(|| item.strip_prefix("${ORIGIN}"))
                                    .ok_or(INVALID)?;
                                let dir = if suffix.is_empty() {
                                    ""
                                } else {
                                    suffix.strip_prefix('/').ok_or(INVALID)?
                                };
                                let resolved = path
                                    .parent()
                                    .ok_or(INVALID)?
                                    .join(dir)
                                    .canonicalize()
                                    .map_err(|_| INVALID)?;
                                if !resolved.starts_with(&lib) || !resolved.is_dir() {
                                    return Err(INVALID);
                                }
                                search.push(resolved);
                            }
                        }
                    }
                }
                // Bundled dependencies must be found by the relocated object without LD_LIBRARY_PATH.
                for name in needed {
                    if objects
                        .iter()
                        .any(|f| f.file_name().is_some_and(|s| s == name))
                        && !search.iter().any(|d| d.join(name).is_file())
                    {
                        return Err(INVALID);
                    }
                }
            }

            // CC-12.02–03. The relative link keeps current_exe() and all sibling workers together.
            let launcher = bin.join("content-creator-pro");
            symlink("../lib/content-creator-pro/creator-desktop", &launcher)
                .map_err(|_| UNAVAILABLE)?;
            if launcher.canonicalize().map_err(|_| UNAVAILABLE)? != lib.join("creator-desktop") {
                return Err(INVALID);
            }
            // Match the native window's Wayland ID. No %f handler until the GUI accepts file arguments.
            let desktop = "[Desktop Entry]
Type=Application
Name=Content Creator Pro by Nexyra
Exec=/usr/bin/content-creator-pro
Icon=content-creator-pro
Terminal=false
Categories=AudioVideo;Video;AudioVideoEditing;
";
            let media_list = r#"<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-content-creator-pro-media-list">
    <comment>Content Creator Pro media list</comment>
    <glob pattern="*.ccplist"/>
  </mime-type>
</mime-info>
"#;
            for (path, contents) in [
                (
                    apps.join("content-creator-pro-development.desktop"),
                    desktop,
                ),
                (mime.join("content-creator-pro.xml"), media_list),
            ] {
                File::create_new(&path)
                    .and_then(|mut f| f.write_all(contents.as_bytes()))
                    .map_err(|_| UNAVAILABLE)?;
                files.push(record(path, 0o644)?);
            }
            if ctx.cancelled.load(Ordering::Acquire) {
                return Err(Failure::Cancelled("CC-12"));
            }
            Ok(Payload {
                root,
                files,
                build: BuildSpec {
                    target: Platform::LinuxX64,
                    version: payload.build.version.clone(),
                    commit: payload.build.commit.clone(),
                    toolchain: payload.build.toolchain.clone(),
                    lockfile: payload.build.lockfile,
                },
            })
        })();
        if result.is_err() {
            let _ = fs::remove_dir_all(private);
        }
        result
    }
}
