//! CC-11 / CC-12 / CC-13. Linux x64 DEB for development builds only.
//! Stage the five Rust executables, icon and notices, with no installer scripts.
//! This tool does not stage release codecs, verify signed payload manifests,
//! qualify the minimum ABI, sign APT metadata or certify an installed operation.
//! Those remain open. Keep this unsigned build outside the release inventory.
#![forbid(unsafe_code)]

/// CC-13. This helper deliberately offers no candidate publishing entry point.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn main() -> std::process::ExitCode {
    if let Err(error) = deb::package() {
        eprintln!("Development DEB failed: {error}");
        std::process::ExitCode::FAILURE
    } else {
        std::process::ExitCode::SUCCESS
    }
}

/// CC-12. Keep workspace builds portable and reject the wrong packaging host.
#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
fn main() -> std::process::ExitCode {
    eprintln!("Development DEB staging requires an amd64 Linux build host.");
    std::process::ExitCode::FAILURE
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod deb {
    use std::{
        env, fs,
        io::{self, Read, Write},
        os::unix::fs::{DirBuilderExt, PermissionsExt, symlink},
        path::{Path, PathBuf},
        process::Command,
    };

    const PACKAGE: &str = "content-creator-pro-development";
    const VERSION: &str = "0.3.0~dev52";
    const BINARIES: [&str; 5] = [
        "creator-desktop",
        "creator-analysis",
        "creator-render",
        "creator-animation",
        "creator-capture",
    ];
    const DPKG: &str = "/usr/bin/dpkg-deb";
    const USAGE: &str =
        "Use creator-pack --linux-deb <binary-folder> <output-directory> [verified-media-folder].";
    const DESKTOP: &str = "[Desktop Entry]
Type=Application
Name=Content Creator Pro by Nexyra (Development)
Comment=Native editor preview and local media inspection
Exec=/usr/bin/content-creator-pro-development
Icon=content-creator-pro-development
Terminal=false
Categories=AudioVideo;Video;AudioVideoEditing;
";
    const NOTICE: &str = "Content Creator Pro by Nexyra — development build
Copyright 2026 Nexyra contributors
License: GPL-3.0-or-later. The accompanying LICENSE contains the GPL text.
The matching Rust source workspace, Cargo.lock and build instructions must
accompany this local development package. Run Cargo from that workspace.
Third-party dependencies retain their respective licenses. See the font
notices included here. Complete the source and license audit in CC-10 before
distribution. This package is unsigned and not approved for production.
";

    struct Stage(PathBuf);
    impl Drop for Stage {
        /// CC-11. Only remove the private directory this process actually created.
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// CC-11. Create new regular files only, with known nonprivileged modes.
    fn put(path: &Path, bytes: &[u8], mode: u32) -> io::Result<()> {
        let mut file = fs::File::create_new(path)?;
        file.write_all(bytes)?;
        file.set_permissions(fs::Permissions::from_mode(mode))
    }

    /// CC-12. Read ELF headers without executing input binaries. Measure the
    /// highest required glibc symbol version across the five executable files.
    fn stage_binary(src: &Path, dst: &Path, glibc: &mut (u32, u32, u32)) -> io::Result<()> {
        let meta = fs::symlink_metadata(src)?;
        if !meta.is_file() || meta.permissions().mode() & 0o111 == 0 {
            return Err(io::Error::other(
                "Expected a regular executable in the build directory.",
            ));
        }
        let mut source = fs::File::open(src)?;
        let mut head = [0; 20];
        source.read_exact(&mut head)?;
        if &head[..7] != b"\x7fELF\x02\x01\x01" || !matches!(&head[16..20], [2 | 3, 0, 62, 0]) {
            return Err(io::Error::other(
                "An input is not an amd64 Linux executable.",
            ));
        }
        let mut file = fs::File::create_new(dst)?;
        file.write_all(&head)?;
        io::copy(&mut source, &mut file)?;
        file.set_permissions(fs::Permissions::from_mode(0o755))?;
        drop(file);
        let details = Command::new("/usr/bin/readelf")
            .args(["--wide", "--version-info", "--dynamic"])
            .arg(dst)
            .env("LC_ALL", "C")
            .output()?;
        if !details.status.success() {
            return Err(io::Error::other("ELF dependency inspection failed."));
        }
        let output = String::from_utf8_lossy(&details.stdout);
        for line in output.lines() {
            if line.contains("(NEEDED)") {
                eprintln!(
                    "{} {}",
                    dst.file_name().unwrap_or_default().to_string_lossy(),
                    line.trim()
                );
            }
            for name in line
                .split_ascii_whitespace()
                .filter_map(|s| s.strip_prefix("GLIBC_"))
            {
                let mut digits = name.split('.').map(str::parse::<u32>);
                if let (Some(Ok(major)), Some(Ok(minor))) = (digits.next(), digits.next()) {
                    *glibc = (*glibc).max((
                        major,
                        minor,
                        digits.next().and_then(Result::ok).unwrap_or(0),
                    ));
                }
            }
        }
        Ok(())
    }

    /// CC-13. Use the host's package builder, inspect its metadata and payload,
    /// then publish using an atomic no-overwrite hard link on the same volume.
    pub(super) fn package() -> io::Result<()> {
        let args: Vec<_> = env::args_os().skip(1).collect();
        if !(3..=4).contains(&args.len())
            || args[0] != "--linux-deb"
            || args[1].is_empty()
            || args[2].is_empty()
        {
            return Err(io::Error::other(USAGE));
        }
        let bin = Path::new(&args[1]).canonicalize()?;
        if !bin.is_dir() {
            return Err(io::Error::other(USAGE));
        }
        fs::create_dir_all(&args[2])?;
        let output = Path::new(&args[2]).canonicalize()?;
        let dest = output.join(format!("{PACKAGE}_{VERSION}_amd64.deb"));
        if dest.try_exists()? {
            return Err(io::Error::other(
                "Output already exists. Choose a new empty destination.",
            ));
        }
        let temporary = output.join(format!(".ccp-stage-{}", std::process::id()));
        fs::DirBuilder::new().mode(0o700).create(&temporary)?;
        let staging = Stage(temporary);
        let tree = staging.0.join("root");
        let lib = tree.join("usr/lib").join(PACKAGE);
        let doc = tree.join("usr/share/doc").join(PACKAGE);
        // CC-11.02 / CC-12.02. Share the window and header's Revision 7 source.
        let icons = tree.join("usr/share/icons/hicolor/scalable/apps");
        let applications = tree.join("usr/share/applications");
        for path in [
            &lib,
            &doc,
            &icons,
            &applications,
            &tree.join("DEBIAN"),
            &tree.join("usr/bin"),
        ] {
            fs::create_dir_all(path)?;
            for parent in path.ancestors().take_while(|p| p.starts_with(&tree)) {
                fs::set_permissions(parent, fs::Permissions::from_mode(0o755))?;
            }
        }
        let mut glibc = (2, 17, 0);
        for name in BINARIES {
            stage_binary(&bin.join(name), &lib.join(name), &mut glibc)?;
        }
        // CC-11.02–03 / CC-13.01. The test edition can carry the exact
        // x86_64 media tools beside the workers. Check the staged copies,
        // before any invocation, and reject mixed or partial tool sets.
        let media_dependency = if let Some(folder) = args.get(3) {
            let media = Path::new(folder).canonicalize()?;
            for (tool, digest) in [
                (
                    "ffmpeg",
                    "e57276e592fe29ac2cf1052c93ca8c00d35f95a463306b8fd3f2401e582c9b10",
                ),
                (
                    "ffprobe",
                    "2f9881e4c848f97724ec4d94a0ff458a623c6adb942c89d2e1a81908558ba297",
                ),
            ] {
                let dst = lib.join(tool);
                stage_binary(&media.join(tool), &dst, &mut glibc)?;
                let actual = Command::new("/usr/bin/sha256sum")
                    .arg("--")
                    .arg(tool)
                    .current_dir(&lib)
                    .output()?;
                if !actual.status.success()
                    || actual.stdout != format!("{digest}  {tool}\n").as_bytes()
                {
                    return Err(io::Error::other(
                        "Media tool does not match the development inventory.",
                    ));
                }
            }
            let notices = doc.join("ffmpeg");
            fs::create_dir(&notices)?;
            fs::set_permissions(&notices, fs::Permissions::from_mode(0o755))?;
            for name in [
                "BtbN-LICENSE.txt",
                "COPYING.GPLv2",
                "COPYING.GPLv3",
                "COPYING.LGPLv2.1",
                "COPYING.LGPLv3",
                "CREDITS",
                "LICENSE.md",
                "README.md",
                "versions.txt",
            ] {
                let src = media.join("notices").join(name);
                let meta = fs::symlink_metadata(&src)?;
                if !meta.is_file() || meta.len() == 0 || meta.len() > 4 * 1024 * 1024 {
                    return Err(io::Error::other("Invalid media notice."));
                }
                put(&notices.join(name), &fs::read(src)?, 0o644)?;
            }
            put(&notices.join("SOURCE.txt"),b"FFmpeg-Builds Linux x64 GPL n9.1-34-g0cad0744d7 (2026-12-11)\nhttps://github.com/FFmpeg/FFmpeg/tree/0cad0744d7b8346c4100412f72cf338f814862d9\nhttps://github.com/FFmpeg-Builds/FFmpeg-Builds\n",0o644)?;
            ""
        } else {
            ", ffmpeg (>= 7:7)"
        };
        symlink(
            format!("../lib/{PACKAGE}/creator-desktop"),
            tree.join("usr/bin").join(PACKAGE),
        )?;
        put(
            &applications.join(format!("{PACKAGE}.desktop")),
            DESKTOP.as_bytes(),
            0o644,
        )?;
        put(
            &icons.join(format!("{PACKAGE}.svg")),
            include_bytes!("../../../assets/brand/cc-pro-v7.svg"),
            0o644,
        )?;
        put(&doc.join("copyright"), NOTICE.as_bytes(), 0o644)?;
        put(
            &doc.join("LICENSE"),
            include_bytes!("../../../LICENSE"),
            0o644,
        )?;
        put(
            &doc.join("OFL.txt"),
            include_bytes!("../../../assets/brand/concept-04/type/OFL.txt"),
            0o644,
        )?;
        put(
            &doc.join("FONT_NOTICES.txt"),
            include_bytes!("../../../assets/brand/concept-04/type/FONT_NOTICES.txt"),
            0o644,
        )?;
        put(
            &doc.join("MONTSERRAT_LICENSE.txt"),
            include_bytes!("../../../assets/brand/concept-04/type/MONTSERRAT_LICENSE.txt"),
            0o644,
        )?;
        let (major, minor, patch) = glibc;
        let mut minimum = format!("{major}.{minor}");
        if patch != 0 {
            minimum.push_str(&format!(".{patch}"));
        }
        // CC-13.01. The desktop links ALSA directly. Let APT resolve the
        // distribution's ABI package. Development headers are build-only.
        let control = format!("Package: {PACKAGE}
Version: {VERSION}
Architecture: amd64
Section: video
Priority: optional
Maintainer: Nexyra contributors <noreply@nexyra.invalid>
Depends: libc6 (>= {minimum}), libgcc-s1, libasound2t64 | libasound2, libxkbcommon0, libxkbcommon-x11-0, libx11-6, libx11-xcb1, libxcb1, libxcursor1, libxi6, libxrandr2, libwayland-client0, libwayland-cursor0, libfontconfig1, xdg-desktop-portal, curl, ca-certificates, libpulse0, pipewire-bin, libpipewire-0.3-0t64 | libpipewire-0.3-0{media_dependency}
Recommends: xdg-desktop-portal-gtk, libgomp1
Description: Content Creator Pro by Nexyra (development preview)
 Native desktop, streaming scene and waveform analysis.
 Unsigned development build. Recording and export are incomplete.
");
        put(&tree.join("DEBIAN/control"), control.as_bytes(), 0o644)?;
        let draft = staging.0.join("development.deb");
        let status = Command::new(DPKG)
            .args(["--root-owner-group", "-Zxz", "-z3", "--build"])
            .arg(&tree)
            .arg(&draft)
            .status()?;
        if !status.success() {
            return Err(io::Error::other("dpkg-deb failed to build the package."));
        }
        for flag in ["--info", "--contents"] {
            let report = Command::new(DPKG).arg(flag).arg(&draft).output()?;
            if !report.status.success() {
                return Err(io::Error::other("Package inspection failed."));
            }
            let listing = String::from_utf8_lossy(&report.stdout);
            if flag == "--contents"
                && !BINARIES
                    .iter()
                    .chain(["ffmpeg", "ffprobe"].iter().filter(|_| args.len() == 4))
                    .all(|name| listing.contains(&format!("./usr/lib/{PACKAGE}/{name}")))
            {
                return Err(io::Error::other("Incomplete package payload."));
            }
            println!("{listing}");
        }
        fs::set_permissions(&draft, fs::Permissions::from_mode(0o644))?;
        fs::hard_link(&draft, &dest)?;
        println!("Development only: {}", dest.display());
        Ok(())
    }
}
