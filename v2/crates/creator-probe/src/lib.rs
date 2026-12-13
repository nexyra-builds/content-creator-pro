//! CC-04, CC-08, CC-84. Only the sibling worker opens selected media.
//! This synchronous client belongs on a blocking executor, never the UI thread.
//! One request per process. Responses contain no paths or source text.
#![forbid(unsafe_code)]

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const PROTOCOL: &str = "CCP-PROBE/1";
pub const HEALTH: &str = "CCP-PROBE/1 ready metadata=iso-bmff,wav render=unavailable";

/// CC-84. Container duration and declared display size. Zero by zero means audio only.
/// These fields make no promise of decode, thumbnail or playback support.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MediaInfo {
    pub duration_ms: u64,
    pub width: u32,
    pub height: u32,
    pub format: String,
}

/// CC-08. Require a live, compatible worker, independent of project paths.
pub fn self_check() -> Result<(), String> {
    if invoke(None)? == HEALTH {
        Ok(())
    } else {
        Err("Incompatible media worker.".into())
    }
}

/// CC-84. Return metadata only after verifying the entire one-line reply.
pub fn inspect(path: &Path) -> Result<MediaInfo, String> {
    let reply = invoke(Some(path))?;
    let invalid = "Invalid metadata received from the media worker.";
    let parts: Vec<_> = reply.split_ascii_whitespace().collect();
    let [
        PROTOCOL,
        kind @ ("MP4" | "MOV" | "M4A" | "WAV"),
        duration,
        w,
        h,
    ] = parts.as_slice()
    else {
        return Err(invalid.into());
    };
    let info = MediaInfo {
        duration_ms: duration.parse().map_err(|_| invalid)?,
        width: w.parse().map_err(|_| invalid)?,
        height: h.parse().map_err(|_| invalid)?,
        format: (*kind).to_owned(),
    };
    if info.duration_ms == 0 || (info.width == 0) != (info.height == 0) {
        return Err(invalid.into());
    }
    Ok(info)
}

/// CC-04 / CC-08. Avoid shell parsing, PATH searches and lossy path conversion.
/// The child has a short fixed response. Even if a faulty writer fills the pipe,
/// polling precedes reading so it cannot leave the caller waiting for an exit.
fn invoke(path: Option<&Path>) -> Result<String, String> {
    let missing = "Media worker missing. Build or install creator-render beside the desktop app.";
    let worker = std::env::current_exe()
        .map_err(|_| missing)?
        .with_file_name(format!("creator-render{}", std::env::consts::EXE_SUFFIX));
    let mut command = Command::new(worker);
    match path {
        Some(source) => {
            command.arg("--probe").arg(source.as_os_str());
        }
        None => {
            command.arg("--self-check");
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| missing)?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(status)) => return Err(match status.code() {
                Some(3) => "Select an accessible regular media file.",
                Some(4) => "Unsupported or incomplete file. Choose a standard MP4, MOV, M4A or PCM/float WAV.",
                _ => "The media worker could not complete this request.",
            }.into()),
            Ok(None) if start.elapsed() < Duration::from_secs(8) =>
                std::thread::sleep(Duration::from_millis(12)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("The media worker stopped responding.".into());
            }
        }
    }
    let invalid = "Unreadable reply from media worker.";
    let mut output = String::new();
    child
        .stdout
        .take()
        .ok_or(invalid)?
        .take(257)
        .read_to_string(&mut output)
        .map_err(|_| invalid)?;
    if output.len() > 256 || output.lines().count() != 1 {
        return Err(invalid.into());
    }
    Ok(output.trim_end().to_owned())
}
