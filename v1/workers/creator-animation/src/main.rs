//! CC-08 · Content Creator Pro by Nexyra. Diagnostic commands only.
#![forbid(unsafe_code)]

use creator_ipc::{WorkerKind, diagnostic_main};
use std::process::ExitCode;

/// CC-08 · Report this worker's compiled target without opening a device or project.
/// CC-146 · Before accepting work, resolve immutable scene resources in an isolated worker.
fn main() -> ExitCode {
    diagnostic_main(WorkerKind::Animation)
}
