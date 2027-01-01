//! CC-45 CC-131 CC-133 CC-134 · Process-aware media budgets.
//!
//! Probe from a blocking executor at startup, on refresh and before heavy
//! work. Reuse the result across workers. The budget is shared, so spawning
//! another helper does not entitle it to another copy of the budget.
#![deny(unsafe_op_in_unsafe_fn)]
#![cfg_attr(
    not(any(target_os = "macos", target_os = "windows")),
    forbid(unsafe_code)
)]
pub mod file_access;
mod preferences;
pub use preferences::{Mode, Settings};
use serde::Serialize;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

/// CC-45. Effective logical CPUs and RAM visible to this process.
/// Memory includes no swap. Absolute limits include relevant host restrictions.
#[derive(Debug, Clone, Serialize)]
pub struct Hardware {
    pub threads: usize,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub warnings: Vec<String>,
}

/// CC-45 CC-134. The cache is a subset of memory_bytes, never an additional
/// allocation. All fields are planning ceilings, not upfront allocations.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Budget {
    pub threads: usize,
    pub requested_bytes: u64,
    pub memory_bytes: u64,
    pub cache_bytes: u64,
    pub pressure_limited: bool,
}

/// CC-45. Keep a failed probe distinct from an exhausted real machine.
#[derive(Default)]
struct Readings {
    total: Option<u64>,
    available: Option<u64>,
    threads: Option<usize>,
    warnings: Vec<String>,
}

fn percent(n: u64, fraction: u8) -> u64 {
    (u128::from(n) * u128::from(fraction.clamp(1, 100)) / 100) as u64
}

impl Hardware {
    /// CC-131 CC-133. Never loads GPU libraries, runs shell commands or
    /// inspects project media. Refresh on an I/O thread, never an audio callback.
    pub fn detect() -> Self {
        let mut info = Readings {
            threads: std::thread::available_parallelism().ok().map(usize::from),
            ..Default::default()
        };
        if info.threads.is_none() {
            info.warnings
                .push("CPU capacity unknown. Using one worker.".into());
        }
        #[cfg(target_os = "linux")]
        linux::detect(&mut info);
        #[cfg(target_os = "macos")]
        macos::detect(&mut info);
        #[cfg(target_os = "windows")]
        windows::detect(&mut info);

        // Choose a small fallback only for unavailable measurements. A
        // measured zero always stays zero, so allocation can be deferred.
        let total_bytes = info.total.unwrap_or_else(|| {
            info.warnings
                .push("RAM capacity unknown. Assuming up to 256 MiB.".into());
            256 * 1024 * 1024
        });
        let available_bytes = info
            .available
            .unwrap_or_else(|| {
                info.warnings
                    .push("Free RAM unknown. Assuming at most 64 MiB available.".into());
                (64 * 1024 * 1024).min(total_bytes / 4)
            })
            .min(total_bytes);
        Self {
            threads: info.threads.unwrap_or(1).max(1),
            total_bytes,
            available_bytes,
            warnings: info.warnings,
        }
    }

    /// CC-45 CC-134. Floor percentages on the effective resource limits.
    /// Keep 10% of available memory for concurrent demand and OS overhead.
    /// A zero byte budget is an explicit instruction to wait or return pressure.
    pub fn budget(&self, settings: &Settings) -> Budget {
        let requested_bytes = percent(self.total_bytes, settings.ram_percent);
        let memory_bytes = requested_bytes.min(percent(self.available_bytes, 90));
        Budget {
            threads: (percent(self.threads as u64, settings.cpu_percent) as usize).max(1),
            requested_bytes,
            memory_bytes,
            cache_bytes: memory_bytes / 4,
            pressure_limited: memory_bytes < requested_bytes,
        }
    }
}
