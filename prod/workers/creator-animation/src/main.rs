//! CC-08 · Content Creator Pro by Nexyra. Diagnostic commands only.
#![forbid(unsafe_code)]

use creator_ipc::{WorkerKind, diagnostic_main};
use std::process::ExitCode;

/// CC-08 · Report this worker's compiled target without opening a device or project.
/// CC-146 · Before accepting work, resolve immutable scene resources in an isolated worker.
fn main() -> ExitCode {
    // CC-151. Keep hard limits and sandbox activation inside the signed
    // helper. No user source or path is interpreted as shell syntax.
    #[cfg(target_os = "macos")]
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--confined-scene")) {
        use std::os::unix::process::CommandExt;
        let _ = std::process::Command::new("/bin/sh")
            .args(["-c", r#"ulimit -c 0 && ulimit -n 256 && ulimit -d "$1" && ulimit -f "$2" && ulimit -t "$3" || exit 125
shift 3
exec /usr/bin/sandbox-exec "$@""#, "scene"])
            .args(std::env::args_os().skip(2)).exec();
        return ExitCode::from(125);
    }
    diagnostic_main(WorkerKind::Animation)
}
