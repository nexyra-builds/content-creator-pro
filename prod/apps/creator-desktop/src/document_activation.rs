//! CC-08 / CC-50. Native `.ccpro` activation and explicit development registration.
//!
//! Registration is a user-requested CLI action, never an automatic startup
//! mutation. It connects this development build to the OS document launcher;
//! it does not build an installer or promote a release artifact.

use std::path::PathBuf;

/// CC-08. Wait without polling or rendering for a Finder document-open event.
/// The editor routes each returned path through CC-50's dirty-project guard.
pub async fn next_path() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        iced_winit::document_activation::next_path().await
    }
    #[cfg(not(target_os = "macos"))]
    {
        std::future::pending().await
    }
}

/// CC-08 / CC-50. Register `.ccpro` for the invoking user and current build.
/// This synchronous work runs only for `--register-document-type`, before UI
/// startup. Existing project files and unrelated document handlers are untouched.
/// The approved CC Pro mark supplies the app and saved-project icons; these
/// resources are registered only for this user's existing development handler.
pub fn register() -> Result<String, String> {
    let executable = std::env::current_exe()
        .and_then(std::fs::canonicalize)
        .map_err(|error| format!("Cannot locate the running executable: {error}"))?;

    // CC-08.06 / CC-50.01. Adapt the existing approved artwork to the native
    // document-icon formats. This bounded work runs only on explicit local
    // registration, never on Save, playback, export or the UI thread.
    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
    let icons = {
        let original = image::load_from_memory_with_format(
            include_bytes!("../../../assets/brand/cc-pro-v7.png"),
            image::ImageFormat::Png,
        )
        .map_err(|error| format!("Cannot read the embedded CC Pro icon: {error}"))?;
        let mut icons = Vec::new();
        for size in [16, 24, 32, 48, 64, 128, 256, 512, 1024] {
            let scaled = original.resize_exact(size, size, image::imageops::FilterType::Lanczos3);
            let mut png = std::io::Cursor::new(Vec::new());
            scaled
                .write_to(&mut png, image::ImageOutputFormat::Png)
                .map_err(|error| format!("Cannot encode the CC Pro icon: {error}"))?;
            icons.push((size, png.into_inner()));
        }
        icons
    };

    #[cfg(target_os = "linux")]
    {
        use std::{fs, process::Command};
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| {
                std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
            })
            .ok_or("Cannot determine the user's data directory.")?;
        let applications = data.join("applications");
        let mime = data.join("mime");
        let packages = mime.join("packages");
        fs::create_dir_all(&applications).map_err(|error| error.to_string())?;
        fs::create_dir_all(&packages).map_err(|error| error.to_string())?;
        let theme = data.join("icons/hicolor");
        for (context, name) in [
            ("apps", "content-creator-pro-development"),
            ("mimetypes", "application-x-nexyra-ccpro"),
        ] {
            let scalable = theme.join("scalable").join(context);
            fs::create_dir_all(&scalable).map_err(|error| error.to_string())?;
            write_registration(
                &scalable.join(format!("{name}.svg")),
                include_bytes!("../../../assets/brand/cc-pro-v7.svg"),
            )?;
            for (size, png) in &icons {
                // Standard hicolor directories provide raster fallbacks for
                // file managers without SVG support or at different scales.
                if *size > 512 {
                    continue;
                }
                let directory = theme.join(format!("{size}x{size}")).join(context);
                fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
                write_registration(&directory.join(format!("{name}.png")), png)?;
            }
        }
        let executable = executable
            .to_str()
            .ok_or("Desktop launch paths must be UTF-8.")?;
        if executable.contains(['\n', '\r', '=']) {
            return Err("Desktop launch paths cannot contain a newline or '='.".into());
        }
        // Desktop-entry string escaping precedes Exec argument unquoting.
        // %f is deliberately outside quotes: the desktop preserves it as one
        // argument, including paths containing spaces or non-ASCII characters.
        let escaped = executable
            .replace('\\', "\\\\\\\\")
            .replace('"', "\\\\\"")
            .replace('`', "\\\\`")
            .replace('$', "\\\\$")
            .replace('%', "%%");
        let desktop = format!(
            "[Desktop Entry]\nType=Application\nName=Content Creator Pro by Nexyra (Development)\nComment=Open a Content Creator Pro project\nExec=\"{escaped}\" %f\nIcon=content-creator-pro-development\nTerminal=false\nCategories=AudioVideo;Video;AudioVideoEditing;\nMimeType=application/x-nexyra-ccpro;\n"
        );
        write_registration(
            &applications.join("content-creator-pro-development.desktop"),
            desktop.as_bytes(),
        )?;
        write_registration(
            &packages.join("content-creator-pro-development.xml"),
            br#"<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-nexyra-ccpro">
    <comment>Content Creator Pro project</comment>
    <glob pattern="*.ccpro"/>
    <icon name="application-x-nexyra-ccpro"/>
  </mime-type>
</mime-info>
"#,
        )?;
        let output = Command::new("gtk-update-icon-cache")
            .args(["--force", "--ignore-theme-index"])
            .arg(&theme)
            .output()
            .map_err(|error| {
                format!("Icon registration requires gtk-update-icon-cache: {error}")
            })?;
        if !output.status.success() {
            return Err(format!(
                "Cannot refresh the CC Pro icon cache: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        for (tool, directory) in [
            ("update-mime-database", &mime),
            ("update-desktop-database", &applications),
        ] {
            let output = Command::new(tool)
                .arg(directory)
                .output()
                .map_err(|error| format!("Registration requires {tool}: {error}"))?;
            if !output.status.success() {
                return Err(format!(
                    "{tool} failed: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ));
            }
        }
        // Explicit registration opts this user into this app for its own type;
        // no unrelated MIME defaults or machine-wide configuration is modified.
        // xdg-mime implementations can silently fail their first touch when
        // the preference directory does not yet exist. Create only the user's
        // resolved configuration directory before requesting the association.
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
            .ok_or("Cannot determine the user's configuration directory.")?;
        fs::create_dir_all(&config).map_err(|error| error.to_string())?;
        let output = Command::new("xdg-mime")
            .env("XDG_CONFIG_HOME", &config)
            .args([
                "default",
                "content-creator-pro-development.desktop",
                "application/x-nexyra-ccpro",
            ])
            .output()
            .map_err(|error| format!("Cannot set the project-file handler: {error}"))?;
        if !output.status.success() {
            return Err(format!(
                "Cannot set the project-file handler: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        Ok("Registered .ccpro and its CC Pro icon for this user. Double-click a project to open this development build. Refresh the file-manager view if an old icon remains. Re-register after an icon update or if the executable moves.".into())
    }

    #[cfg(target_os = "windows")]
    {
        use image::codecs::ico::{IcoEncoder, IcoFrame};
        use std::process::Command;
        let settings = creator_resources::Settings::path()?;
        let directory = settings
            .parent()
            .ok_or("The user icon directory is unavailable.")?
            .join("icons");
        std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        let icon = directory.join("ccpro-project.ico");
        let frames = icons
            .iter()
            .filter(|(size, _)| *size <= 256)
            .map(|(size, png)| {
                IcoFrame::with_encoded(png.as_slice(), *size, *size, image::ColorType::Rgba8)
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())?;
        let mut encoded = Vec::new();
        IcoEncoder::new(&mut encoded)
            .encode_images(&frames)
            .map_err(|error| error.to_string())?;
        write_registration(&icon, &encoded)?;
        let icon = format!(
            "\"{}\",0",
            icon.to_str().ok_or("The icon path is not valid Unicode.")?
        );
        let system = std::env::var_os("SystemRoot").ok_or("Windows SystemRoot is unavailable.")?;
        let registry = PathBuf::from(system).join("System32/reg.exe");
        let executable = executable
            .to_str()
            .ok_or("The executable path is not valid Unicode.")?;
        let command = format!("\"{executable}\" --open \"%1\"");
        let base = r"HKCU\Software\Classes";
        let progid = "Nexyra.ContentCreatorPro.Project";
        let entries = [
            (
                format!(r"{base}\{progid}"),
                None,
                "Content Creator Pro project".to_owned(),
            ),
            (
                format!(r"{base}\{progid}\shell\open\command"),
                None,
                command.clone(),
            ),
            (format!(r"{base}\{progid}\DefaultIcon"), None, icon.clone()),
            (
                format!(r"{base}\.ccpro\OpenWithProgids"),
                Some(progid),
                String::new(),
            ),
            (
                format!(r"{base}\Applications\creator-desktop.exe"),
                Some("FriendlyAppName"),
                "Content Creator Pro by Nexyra".to_owned(),
            ),
            (
                format!(r"{base}\Applications\creator-desktop.exe\DefaultIcon"),
                None,
                icon,
            ),
            (
                format!(r"{base}\Applications\creator-desktop.exe\SupportedTypes"),
                Some(".ccpro"),
                String::new(),
            ),
            (
                format!(r"{base}\Applications\creator-desktop.exe\shell\open\command"),
                None,
                command,
            ),
        ];
        for (key, name, value) in entries {
            let mut add = Command::new(&registry);
            add.arg("add").arg(key);
            if let Some(name) = name {
                add.args(["/v", name]);
            } else {
                add.arg("/ve");
            }
            let output = add
                .args(["/t", "REG_SZ", "/d", &value, "/f"])
                .output()
                .map_err(|error| format!("Cannot register the project handler: {error}"))?;
            if !output.status.success() {
                return Err(format!(
                    "Cannot register the project handler: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ));
            }
        }
        // Supply an initial association only when none exists. Windows' protected
        // UserChoice remains owned by the user and is never rewritten here.
        let extension = format!(r"{base}\.ccpro");
        let existing = Command::new(&registry)
            .args(["query", &extension, "/ve"])
            .output()
            .map_err(|error| error.to_string())?;
        if !existing.status.success() {
            let output = Command::new(registry)
                .args(["add", &extension, "/ve", "/t", "REG_SZ", "/d", progid, "/f"])
                .output()
                .map_err(|error| error.to_string())?;
            if !output.status.success() {
                return Err(format!(
                    "Cannot associate project files: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ));
            }
        }
        // CC-08.06. Notify Explorer about this user's association/icon update;
        // UserChoice and unrelated extension registrations remain untouched.
        #[expect(unsafe_code, reason = "Windows shell file association notification ABI")]
        #[link(name = "shell32")]
        unsafe extern "system" {
            fn SHChangeNotify(
                event: i32,
                flags: u32,
                first: *const std::ffi::c_void,
                second: *const std::ffi::c_void,
            );
        }
        // SAFETY: SHCNE_ASSOCCHANGED + SHCNF_IDLIST require both unused pointers null.
        #[expect(unsafe_code, reason = "Notify Explorer after explicit document registration")]
        unsafe {
            SHChangeNotify(0x0800_0000, 0, std::ptr::null(), std::ptr::null());
        }
        Ok("Registered .ccpro and its CC Pro icon for this user. If Windows asks, select Content Creator Pro as the default app for .ccpro. Re-register after an icon update or if the executable moves.".into())
    }

    #[cfg(target_os = "macos")]
    {
        use std::{fs, process::Command};
        let home = std::env::var_os("HOME").ok_or("Cannot determine the user's home directory.")?;
        let bundle = PathBuf::from(home).join("Applications/Content Creator Pro Development.app");
        let contents = bundle.join("Contents");
        let binaries = contents.join("MacOS");
        let resources = contents.join("Resources");
        let plist = contents.join("Info.plist");
        let source = executable
            .parent()
            .ok_or("The build directory is unavailable.")?;
        let required = [
            "creator-analysis",
            "creator-render",
            "creator-animation",
            "creator-capture",
            "ffmpeg",
            "ffprobe",
        ];
        for worker in required {
            let target = source.join(worker);
            if !target.is_file() {
                return Err(format!(
                    "Development app registration needs {} beside the build executable. Build the workspace and copy the actual FFmpeg/ffprobe executables as documented in CONTRIBUTORS.md, then retry.",
                    target.display()
                ));
            }
        }
        if bundle.exists() {
            let old = fs::read_to_string(&plist)
                .map_err(|_| "Refusing to replace an unrelated application bundle.")?;
            if !old.contains("com.nexyra.content-creator-pro-development") {
                return Err("Refusing to replace an unrelated application bundle.".into());
            }
        }
        fs::create_dir_all(&binaries).map_err(|error| error.to_string())?;
        fs::create_dir_all(&resources).map_err(|error| error.to_string())?;
        let info = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>com.nexyra.content-creator-pro-development</string>
<key>CFBundleName</key><string>Content Creator Pro by Nexyra</string>
<key>CFBundleExecutable</key><string>creator-desktop</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleIconFile</key><string>ccpro-project.icns</string>
<key>CFBundleVersion</key><string>{}</string>
<key>NSHighResolutionCapable</key><true/>
<key>NSCameraUsageDescription</key><string>Use the selected webcam for picture-in-picture recording.</string>
<key>NSMicrophoneUsageDescription</key><string>Record narration with your selected microphone.</string>
<key>NSAudioCaptureUsageDescription</key><string>Include computer audio when you enable it for a recording.</string>
<key>CFBundleDocumentTypes</key><array><dict>
<key>CFBundleTypeName</key><string>Content Creator Pro project</string>
<key>CFBundleTypeIconFile</key><string>ccpro-project.icns</string>
<key>CFBundleTypeRole</key><string>Editor</string>
<key>LSHandlerRank</key><string>Owner</string>
<key>LSItemContentTypes</key><array><string>com.nexyra.ccpro-project</string></array>
</dict></array>
<key>UTExportedTypeDeclarations</key><array><dict>
<key>UTTypeIdentifier</key><string>com.nexyra.ccpro-project</string>
<key>UTTypeDescription</key><string>Content Creator Pro project</string>
<key>UTTypeIconFile</key><string>ccpro-project.icns</string>
<key>UTTypeConformsTo</key><array><string>public.data</string></array>
<key>UTTypeTagSpecification</key><dict>
<key>public.filename-extension</key><array><string>ccpro</string></array>
<key>public.mime-type</key><string>application/x-nexyra-ccpro</string>
</dict></dict></array>
</dict></plist>
"#,
            env!("CARGO_PKG_VERSION")
        );
        // Record ownership before copies so a failed copy can be retried safely.
        write_registration(&plist, info.as_bytes())?;
        let staging = tempfile::tempdir_in(&resources).map_err(|error| error.to_string())?;
        let iconset = staging.path().join("CCPro.iconset");
        fs::create_dir(&iconset).map_err(|error| error.to_string())?;
        for size in [16, 32, 128, 256, 512] {
            for scale in [1, 2] {
                let (_, png) = icons
                    .iter()
                    .find(|(pixels, _)| *pixels == size * scale)
                    .ok_or("The embedded icon is missing a required macOS size.")?;
                let suffix = if scale == 2 { "@2x" } else { "" };
                write_registration(
                    &iconset.join(format!("icon_{size}x{size}{suffix}.png")),
                    png,
                )?;
            }
        }
        let converted = staging.path().join("ccpro-project.icns");
        let conversion = Command::new("/usr/bin/iconutil")
            .args(["--convert", "icns", "--output"])
            .arg(&converted)
            .arg(&iconset)
            .output()
            .map_err(|error| format!("Cannot create the native CC Pro icon: {error}"))?;
        if !conversion.status.success() {
            return Err(format!(
                "Cannot create the native CC Pro icon: {}",
                String::from_utf8_lossy(&conversion.stderr).trim()
            ));
        }
        write_registration(
            &resources.join("ccpro-project.icns"),
            &fs::read(&converted).map_err(|error| error.to_string())?,
        )?;
        let destination = binaries.join("creator-desktop");
        if executable != destination {
            let staged =
                tempfile::NamedTempFile::new_in(&binaries).map_err(|error| error.to_string())?;
            fs::copy(&executable, staged.path()).map_err(|error| error.to_string())?;
            staged
                .as_file()
                .sync_all()
                .map_err(|error| error.to_string())?;
            staged
                .persist(&destination)
                .map_err(|error| error.to_string())?;
        }
        // Sibling worker/media resolution rejects symlinks. Copy the actual
        // existing development executables; no release payload is assembled.
        for worker in required.into_iter().chain(
            source
                .join("creator-mlx")
                .is_file()
                .then_some("creator-mlx"),
        ) {
            let target = source.join(worker);
            let destination = binaries.join(worker);
            if target == destination {
                continue;
            }
            let staged =
                tempfile::NamedTempFile::new_in(&binaries).map_err(|error| error.to_string())?;
            fs::copy(target, staged.path()).map_err(|error| error.to_string())?;
            staged
                .as_file()
                .sync_all()
                .map_err(|error| error.to_string())?;
            staged
                .persist(destination)
                .map_err(|error| error.to_string())?;
        }
        let output = Command::new("/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister")
            .arg("-f").arg(&bundle).output()
            .map_err(|error| format!("Cannot register the development application with Launch Services: {error}"))?;
        if !output.status.success() {
            return Err(format!(
                "Launch Services registration failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        Ok(format!(
            "Registered .ccpro and its CC Pro icon with {}. Re-run this command from the build executable after rebuilding to refresh the development app and icons. If another handler is selected, use Finder Get Info > Open with to choose this app.",
            bundle.display()
        ))
    }

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        let _ = executable;
        Err("Native project registration is supported on Linux, Windows and macOS.".into())
    }
}

/// CC-08. Replace only this development app's registration files atomically.
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
fn write_registration(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let parent = path
        .parent()
        .ok_or("Registration directory is unavailable.")?;
    let mut staged = tempfile::NamedTempFile::new_in(parent).map_err(|error| error.to_string())?;
    staged.write_all(bytes).map_err(|error| error.to_string())?;
    staged
        .as_file()
        .sync_all()
        .map_err(|error| error.to_string())?;
    staged.persist(path).map_err(|error| error.to_string())?;
    Ok(())
}
