//! CC-08 · Content Creator Pro by Nexyra. Diagnostic commands only.
#![forbid(unsafe_code)]

use creator_ipc::{WorkerKind, diagnostic_main};
use std::process::ExitCode;

/// CC-08 · Report this worker's compiled target without opening a device or project.
/// CC-143 · Before accepting work, verify the optional signed Apple silicon helper before loading MLX.
fn main() -> ExitCode {
    diagnostic_main(WorkerKind::Mlx)
}
