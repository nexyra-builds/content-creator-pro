//! CC-04 · Value contracts and process-local scheduling for native workers.
//!
//! A process supervisor must encode the payload and envelope, re-establish a
//! local deadline from the remaining time, and relay cancellation. The queue
//! itself never crosses process boundaries. Worker binaries only expose diagnostics.
#![forbid(unsafe_code)]

use std::{env, io::Write, process::ExitCode};

/// CC-63 · Pure recorder transitions, independent of native device lifetimes.
pub mod capture;
/// CC-04 · Nonblocking producer and cancellable request/reply pairs.
pub mod queue;
/// CC-38 · Typed immutable render inputs and owned CPU results.
pub mod render;

/// CC-04 · Increment before introducing an incompatible contract.
pub const PROTOCOL_VERSION: u16 = 1;

/// CC-08 · Process identities. MLX stays outside the required payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerKind {
    Render,
    Capture,
    Analysis,
    Animation,
    Mlx,
}

impl WorkerKind {
    /// CC-08 · Return the executable stem without a platform suffix.
    pub const fn binary_name(self) -> &'static str {
        match self {
            Self::Render => "creator-render",
            Self::Capture => "creator-capture",
            Self::Analysis => "creator-analysis",
            Self::Animation => "creator-animation",
            Self::Mlx => "creator-mlx",
        }
    }

    /// CC-131, CC-143 · Exclude unsupported targets before considering acceleration.
    /// This only describes compile-time eligibility. No driver or codec is probed.
    pub const fn eligible_target(self) -> bool {
        match self {
            Self::Mlx => cfg!(all(target_os = "macos", target_arch = "aarch64")),
            _ => cfg!(any(
                target_os = "linux",
                target_os = "windows",
                target_os = "macos"
            )),
        }
    }
}

/// CC-08, CC-143 · Report an executable responding to a diagnostic separately
/// from its media readiness. Only controlled constant strings reach stdout.
pub fn diagnostic_main(worker: WorkerKind) -> ExitCode {
    let mut args = env::args_os().skip(1);
    let name = worker.binary_name();
    if args.next().as_deref() != Some(std::ffi::OsStr::new("--self-check")) || args.next().is_some()
    {
        eprintln!("Content Creator Pro by Nexyra · {name} --self-check");
        return ExitCode::from(2);
    }
    let status = if worker.eligible_target() {
        "unimplemented"
    } else {
        "unsupported_target"
    };
    let result = writeln!(
        std::io::stdout().lock(),
        r#"{{"worker":"{name}","protocol":{PROTOCOL_VERSION},"os":"{}","arch":"{}","status":"{status}","processing_available":false}}"#,
        env::consts::OS,
        env::consts::ARCH
    );
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

/// CC-04, CC-34, CC-38 · The scheduler issues a fresh job per request.
/// A lease and a worker generation prevent replies from superseded jobs
/// being attached to a new project revision or a restarted worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Envelope {
    pub protocol: u16,
    pub worker: WorkerKind,
    pub project_id: u128,
    pub revision: u64,
    pub job_id: u128,
    pub lease_id: u128,
    pub worker_generation: u64,
}

/// CC-04 · Commands carry value data or IDs resolved through a separate grant store.
#[derive(Debug)]
pub struct Request<T> {
    pub envelope: Envelope,
    pub payload: T,
}

/// CC-04 · Errors inherit the job, project and protocol from the reply.
#[derive(Debug)]
pub struct Reply<R> {
    pub envelope: Envelope,
    pub result: Result<R, Fault>,
}

/// CC-04, CC-135 · Keep device faults separate from cancellation and content errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    ProtocolMismatch,
    WrongWorker,
    StaleRequest,
    QueueFull,
    Disconnected,
    Cancelled,
    DeadlineExceeded,
    MissingGrant,
    InvalidInput,
    Unsupported,
    DeviceLost,
    StorageFailure,
}

impl Envelope {
    /// CC-04 · Compare with the live lease again at the irreversible commit point.
    pub fn validate_against(self, current: Self) -> Result<(), Fault> {
        if self.protocol != PROTOCOL_VERSION || current.protocol != PROTOCOL_VERSION {
            Err(Fault::ProtocolMismatch)
        } else if self.worker != current.worker {
            Err(Fault::WrongWorker)
        } else if self != current {
            Err(Fault::StaleRequest)
        } else {
            Ok(())
        }
    }
}
