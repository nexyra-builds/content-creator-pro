//! CC-08 · Content Creator Pro by Nexyra. Diagnostics and isolated Metal processing.
#![forbid(unsafe_code)]

use creator_ipc::{WorkerKind, diagnostic_main};
use std::process::ExitCode;

/// CC-08 · Report this worker's compiled target without opening a device or project.
/// CC-143 · Before accepting work, verify the optional signed Apple silicon helper before loading MLX.
fn main() -> ExitCode {
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    if std::env::args_os()
        .skip(1)
        .eq([std::ffi::OsString::from("--scale-1080p-2x")])
    {
        return match creator_accelerate::scale_1080p_2x() {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        };
    }
    diagnostic_main(WorkerKind::Mlx)
}
