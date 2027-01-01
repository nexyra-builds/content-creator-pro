//! CC-45 CC-131 CC-133 · Versioned per-user performance preferences.
//! Disk operations belong on the application's blocking executor.
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    Auto,
    Cpu,
    Accelerated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub cpu_percent: u8,
    pub ram_percent: u8,
    pub mode: Mode,
}
impl Default for Settings {
    /// CC-133.05. Fresh profiles compare qualified routes. Preserve saved policies.
    fn default() -> Self {
        Self {
            cpu_percent: 80,
            ram_percent: 80,
            mode: Mode::Auto,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u16,
    settings: Settings,
    // CC-61.10. Older v1 profiles keep their budgets and get setup once.
    #[serde(default)]
    setup_complete: bool,
}

fn absolute_env(name: &str) -> Option<PathBuf> {
    env::var_os(name)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}
fn location() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    if crate::file_access::sandboxed() {
        // The signed application's container is authoritative, even when
        // launched with a different HOME in the parent environment.
        let home = PathBuf::from(objc2_foundation::NSHomeDirectory().to_string());
        return home.is_absolute().then(|| home.join("Library/Application Support/Nexyra/Content Creator Pro"));
    }
    if cfg!(target_os = "windows") {
        absolute_env("LOCALAPPDATA").map(|p| p.join("Nexyra").join("Content Creator Pro"))
    } else if cfg!(target_os = "macos") {
        absolute_env("HOME")
            .map(|p| p.join("Library/Application Support/Nexyra/Content Creator Pro"))
    } else {
        absolute_env("XDG_CONFIG_HOME")
            .or_else(|| absolute_env("HOME").map(|p| p.join(".config")))
            .map(|p| p.join("nexyra/content-creator-pro"))
    }
}

/// CC-133. Skip missing preferences. Do not follow linked preference files
/// or intentionally open a named pipe, device or socket as JSON.
fn exists(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(md) if md.is_file() => Ok(true),
        Ok(_) => Err("The performance preferences path is not a regular file.".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("Cannot inspect performance preferences ({e}).")),
    }
}

/// CC-133. Also check the opened handle. A substituted FIFO must not
/// leave a settings request waiting forever for a writer.
fn open_preferences(path: &Path) -> std::io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(std::io::Error::other("Expected a regular settings file."));
    }
    Ok(file)
}

impl Settings {
    pub fn path() -> Result<PathBuf, String> {
        location()
            .map(|p| p.join("performance.json"))
            .ok_or_else(|| "No absolute user settings directory is configured.".into())
    }

    pub fn validate(&self) -> Result<(), String> {
        if !(1..=100).contains(&self.cpu_percent) || !(1..=100).contains(&self.ram_percent) {
            return Err("Choose CPU and RAM percentages between 1 and 100.".into());
        }
        Ok(())
    }

    /// CC-133. Explicit corruption and version errors allow the UI to
    /// keep working in memory without silently replacing the original.
    pub fn load() -> Result<Self, String> {
        Self::load_with_setup().map(|(settings, _)| settings)
    }

    /// CC-61.10 / CC-133. Read (settings, setup_pending) from one snapshot.
    /// Reading preferences or probing hardware never acknowledges setup.
    pub fn load_with_setup() -> Result<(Self, bool), String> {
        const MAX: u64 = 16 * 1024;
        let path = Self::path()?;
        if !exists(&path)? {
            return Ok((Self::default(), true));
        }
        let mut bytes = Vec::new();
        open_preferences(&path)
            .and_then(|file| file.take(MAX + 1).read_to_end(&mut bytes))
            .map_err(|e| format!("Cannot read performance preferences ({e})."))?;
        if bytes.len() > MAX as usize {
            return Err("Performance preferences exceed the document size limit.".into());
        }
        let doc: Document = serde_json::from_slice(&bytes)
            .map_err(|_| "Invalid performance preferences.".to_owned())?;
        if doc.version != 1 {
            return Err("Unsupported performance preferences version.".into());
        }
        doc.settings.validate()?;
        Ok((doc.settings, !doc.setup_complete))
    }

    /// CC-61.10 / CC-133. Publish preferences and setup acknowledgment in
    /// one synced replacement. Pass active settings on dismissal and the
    /// user's draft on Apply.
    pub fn save(&self) -> Result<(), String> {
        self.validate()?;
        let path = Self::path()?;
        let dir = path.parent().ok_or("Missing settings directory.")?;
        let data = serde_json::to_vec_pretty(&Document {
            version: 1,
            settings: *self,
            setup_complete: true,
        })
        .map_err(|_| "Cannot serialize performance preferences.")?;
        fs::create_dir_all(dir)
            .map_err(|e| format!("Cannot create the settings directory ({e})."))?;
        exists(&path)?;
        let mut temp = NamedTempFile::new_in(dir)
            .map_err(|e| format!("Cannot create a settings file ({e})."))?;
        temp.write_all(&data)
            .and_then(|_| temp.as_file().sync_all())
            .map_err(|e| format!("Cannot write performance preferences ({e})."))?;
        temp.persist(&path)
            .map_err(|e| format!("Cannot replace performance preferences ({}).", e.error))?;
        #[cfg(unix)]
        fs::File::open(dir)
            .and_then(|file| file.sync_all())
            .map_err(|e| format!("Preferences were replaced but directory sync failed ({e})."))?;
        Ok(())
    }
}
