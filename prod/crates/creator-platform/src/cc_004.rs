//! CC-04 · Define typed Rust commands and supervision across workers
//! Assignment: planning/tickets/CC-04.md
//! Prerequisites: CC-02

use creator_contracts::{Failure, TaskContext, domain::*};
use creator_ipc::{PROTOCOL_VERSION, WorkerKind as Service};
use std::{
    env,
    fs::{self, File},
    io::{BufRead, BufReader, Read},
    process::{Command, Stdio},
    sync::atomic::Ordering,
    time::Instant,
};

/// CC-04 · Define typed Rust commands and supervision across workers
///
/// Keep desktop state authoritative in Rust while capture, render, analysis and animation processes work independently.
///
/// # Intended outcome
/// Worker failure has a defined owner and cannot corrupt edits or block interface input.
///
/// # Implementation checklist
/// - [ ] `CC-04.01` Separate the app, creator-core, media, capture, storage and analysis modules.
/// - [ ] `CC-04.02` Version request, result and error types with project and job IDs.
/// - [ ] `CC-04.03` Make request queues bounded and define cancellation and deadlines per stage.
/// - [ ] `CC-04.04` Confine native pointers to audited worker FFI wrappers with explicit destruction and thread rules.
/// - [ ] `CC-04.05` Implement handshake, health report and supervised restart.
/// - [ ] `CC-04.06` Keep file selection and access scoped to authorized media.
/// - [ ] `CC-04.07` Reconnect a restarted worker to a persisted job only after a validated lease and revision check.
///
/// # Required behavior and failure handling
/// Kill one busy worker and send an incompatible message on restart. Confirm a typed error, released buffers, a responsive UI and no cross-project write.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn supervise_worker(
    ctx: &TaskContext,
    request: &WorkerRequest,
    lease: &Lease,
) -> Result<WorkerReport, Failure> {
    // CC-04.03. Both attempts share the caller's stage and lease deadline.
    let expires = request.deadline.min(lease.expires);
    let started = Instant::now();
    let budget = expires
        .duration_since(SystemTime::now())
        .unwrap_or_default();
    let remaining = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-04"));
        }
        let left = budget.saturating_sub(started.elapsed());
        if left.is_zero() || SystemTime::now() >= expires {
            return Err(Failure::Unavailable("CC-04"));
        }
        Ok(left)
    };
    remaining()?;
    let service = match request.worker {
        WorkerKind::Render => Service::Render,
        WorkerKind::Analysis => Service::Analysis,
        WorkerKind::Animation => Service::Animation,
        WorkerKind::Capture => Service::Capture,
        WorkerKind::Mlx => Service::Mlx,
    };
    if !service.eligible_target() {
        return Err(Failure::Unavailable("CC-04"));
    }
    // CC-04.06. The diagnostic accepts no media grant, project path or user
    // arguments. Resolve only an installed sibling, never a helper on PATH.
    let path = env::current_exe()
        .map_err(|_| Failure::Unavailable("CC-04"))?
        .with_file_name(format!(
            "{}{}",
            service.binary_name(),
            env::consts::EXE_SUFFIX
        ));
    let mut previous = None;
    loop {
        remaining()?;
        // CC-04.02, .07. Match the job, revision, generation and scheduler's lease.
        let job = &request.job;
        if request.version != PROTOCOL_VERSION
            || request.demand.threads == 0
            || job.project_id.is_empty()
            || job.job_id.is_empty()
            || *job != lease.job
            || lease.generation != request.generation
            || lease.owner != format!("{:?}", request.worker)
            || ctx
                .project
                .is_some_and(|id| job.project_id != id.to_string())
            || ctx.job.is_some_and(|id| job.job_id != id.to_string())
            || ctx
                .revision
                .is_some_and(|revision| revision != job.revision.0)
        {
            return Err(Failure::Invalid("CC-04"));
        }

        let metadata = fs::symlink_metadata(&path).map_err(|_| Failure::Unavailable("CC-04"))?;
        if !metadata.is_file() {
            return Err(Failure::Invalid("CC-04"));
        }
        let file = File::open(&path).map_err(|_| Failure::Unavailable("CC-04"))?;
        // CC-04.05. SHA-256 identifies the exact worker build. Check the
        // stage deadline while streaming the binary, including on restart.
        let binary = {
            const K: [u32; 64] = [
                0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
                0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
                0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
                0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
                0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
                0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
                0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
                0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
                0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
                0xc67178f2,
            ];
            let mut state: [u32; 8] = [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ];
            let mut input = BufReader::new(file);
            let mut unread = metadata.len();
            let bits = unread.checked_mul(8).ok_or(Failure::Invalid("CC-04"))?;
            let mut length_only = false;
            loop {
                remaining()?;
                let mut block = [0u8; 64];
                let count = unread.min(64) as usize;
                input
                    .read_exact(&mut block[..count])
                    .map_err(|_| Failure::Unavailable("CC-04"))?;
                unread -= count as u64;
                let last = count < 56;
                if count < 64 && !length_only {
                    block[count] = 0x80;
                    length_only = !last;
                }
                if last {
                    // Reject trailing bytes even if the file grew after metadata().
                    if !input
                        .fill_buf()
                        .map_err(|_| Failure::Unavailable("CC-04"))?
                        .is_empty()
                    {
                        return Err(Failure::Invalid("CC-04"));
                    }
                    block[56..].copy_from_slice(&bits.to_be_bytes());
                }

                let mut w = [0u32; 64];
                for (slot, word) in w.iter_mut().zip(block.as_chunks::<4>().0) {
                    *slot = u32::from_be_bytes(*word);
                }
                for t in 16..64 {
                    let x = w[t - 15];
                    let y = w[t - 2];
                    let s0 = x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3);
                    let s1 = y.rotate_right(17) ^ y.rotate_right(19) ^ (y >> 10);
                    w[t] = w[t - 16]
                        .wrapping_add(s0)
                        .wrapping_add(w[t - 7])
                        .wrapping_add(s1);
                }
                let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
                for (k, word) in K.into_iter().zip(w) {
                    let sum1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
                    let choose = (e & f) ^ (!e & g);
                    let t1 = h
                        .wrapping_add(sum1)
                        .wrapping_add(choose)
                        .wrapping_add(k)
                        .wrapping_add(word);
                    let sum0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
                    let majority = (a & b) ^ (a & c) ^ (b & c);
                    let t2 = sum0.wrapping_add(majority);
                    [a, b, c, d, e, f, g, h] =
                        [t1.wrapping_add(t2), a, b, c, d.wrapping_add(t1), e, f, g];
                }
                for (slot, word) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
                    *slot = slot.wrapping_add(word);
                }
                if last {
                    break;
                }
            }
            let mut digest = [0u8; 32];
            for (out, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(state) {
                *out = word.to_be_bytes();
            }

            digest
        };
        if previous.is_some_and(|digest| digest != binary) {
            return Err(Failure::Invalid("CC-04"));
        }
        remaining()?;
        let mut command = Command::new(&path);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let mut child = command
            .arg("--self-check")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| Failure::Unavailable("CC-04"))?;
        let status = loop {
            match remaining().and_then(|left| {
                child
                    .try_wait()
                    .map(|status| (status, left))
                    .map_err(|_| Failure::Unavailable("CC-04"))
            }) {
                Ok((Some(status), _)) => break status,
                Ok((None, left)) => std::thread::sleep(left.min(Duration::from_millis(12))),
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(error);
                }
            }
        };
        remaining()?;
        // CC-04.05. A fresh pipe belongs to each attempt. Only a crash can
        // restart the diagnostic. Never replay a media command or a bad reply.
        if !status.success() {
            let crash = matches!(status.code(), None | Some(101))
                || cfg!(windows) && status.code().is_some_and(|code| code < 0);
            if crash && previous.is_none() {
                previous = Some(binary);
                continue;
            }
            return Err(if status.code() == Some(2) {
                Failure::Invalid("CC-04")
            } else {
                Failure::Unavailable("CC-04")
            });
        }
        // CC-04.03, .05. Exiting does not imply EOF. A descendant may
        // still own a copy of stdout. Keep that read off the supervisor
        // and within the same cancellation and deadline as the process.
        use std::sync::{atomic::AtomicUsize, mpsc};
        let pipe = child.stdout.take().ok_or(Failure::Unavailable("CC-04"))?;
        // One outstanding diagnostic reader per service. A leaked writer
        // cannot grow a thread backlog or consume another service's slot.
        static READERS: AtomicUsize = AtomicUsize::new(0);
        let bit = 1usize << service as usize;
        while READERS.fetch_or(bit, Ordering::AcqRel) & bit != 0 {
            std::thread::sleep(remaining()?.min(Duration::from_millis(12)));
        }
        let (send, recv) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .spawn(move || {
                let mut reply = String::new();
                let result = pipe
                    .take(257)
                    .read_to_string(&mut reply)
                    .map(|_| reply)
                    .map_err(|_| Failure::Invalid("CC-04"));
                READERS.fetch_and(!bit, Ordering::Release);
                let _ = send.try_send(result);
            })
            .map_err(|_| {
                READERS.fetch_and(!bit, Ordering::Release);
                Failure::Unavailable("CC-04")
            })?;
        let reply = loop {
            match recv.recv_timeout(remaining()?.min(Duration::from_millis(12))) {
                Ok(result) => break result?,
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err(Failure::Unavailable("CC-04"));
                }
            }
        };
        remaining()?;
        if reply.len() > 256 || reply.lines().count() != 1 || !reply.ends_with('\n') {
            return Err(Failure::Invalid("CC-04"));
        }
        // CC-04.05. Distinguish a recognized diagnostic from actual support
        // for the stage. The analysis wire protocol is versioned separately.
        let line = reply.trim_end_matches(['\r', '\n']);
        let ready = match service {
            Service::Render if line == creator_probe::HEALTH => false,
            Service::Analysis
                if line
                    == "CCP-ANALYSIS/2 streaming=rgb24,f32le scenes=cpu optional=cuda,mlx speech=unavailable leased=1" =>
            {
                matches!(request.stage, Stage::SceneAnalysis)
            }
            Service::Capture if line == creator_ipc::capture::HEALTH => matches!(request.stage, Stage::Capture),
            Service::Capture | Service::Animation | Service::Mlx => {
                // Match the fixed diagnostic produced by creator_ipc::diagnostic_main.
                let name = service.binary_name();
                let os = env::consts::OS;
                let arch = env::consts::ARCH;
                let diagnostic = format!(
                    r#"{{"worker":"{name}","protocol":{PROTOCOL_VERSION},"os":"{os}","arch":"{arch}","status":"unimplemented","processing_available":false}}"#
                );
                if line != diagnostic {
                    return Err(Failure::Invalid("CC-04"));
                }
                false
            }
            _ => return Err(Failure::Invalid("CC-04")),
        };
        remaining()?;
        return Ok(WorkerReport {
            version: PROTOCOL_VERSION,
            worker: request.worker,
            binary,
            ready,
            // Diagnostics carry no profile-specific measurements.
            capabilities: Vec::new(),
        });
    }
}
