//! CC-47 · Qualify the native Rust UI on every platform
//! Assignment: planning/tickets/CC-47.md
//! Prerequisites: CC-08

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-47 · Qualify the native Rust UI on every platform
///
/// A native window and real media surface must replace the current Tauri webview while preserving the editor interaction model.
///
/// Desktop users launch and edit without a browser runtime on Linux, Windows and both Mac architectures.
///
/// # Implementation checklist
/// - [ ] `CC-47.01` Pin and evaluate a released Iced version with wgpu and tiny-skia.
/// - [ ] `CC-47.02` Mount a live media surface and virtual timeline.
/// - [ ] `CC-47.03` Exercise native file drop, keyboard navigation, IME input and accessibility semantics.
/// - [ ] `CC-47.04` Test an AccessKit bridge if needed and compare alternatives against the same contract if qualification fails.
/// - [ ] `CC-47.05` Keep Rust in charge of application state and worker supervision.
/// - [ ] `CC-47.06` Record toolkit decision and remove browser runtime from the production window.
///
/// # Required behavior and failure handling
/// Launch the installed native shell without web dependencies and force software drawing. Reject the toolkit if input or assistive controls stop working.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
///
/// CC-47. Review immutable observations off the UI thread. Platform and
/// build identity travel with each record. Hashing a screenshot alone
/// cannot confirm working keyboard input, IME or assistive semantics.
pub fn review_native_window_support(
    ctx: &TaskContext,
    platforms: &[Platform],
    observations: &[Proof],
) -> Result<Review, Failure> {
    use sha2::{Digest as _, Sha256};
    use std::{collections::BTreeSet, fs::File, io::Read, sync::atomic::Ordering};
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-47"))
        } else {
            Ok(())
        }
    };
    check()?;
    let name = |p: &Platform| match p {
        Platform::LinuxX64 => "Linux x64",
        Platform::WindowsX64 => "Windows x64",
        Platform::MacArm64 => "macOS arm64",
        Platform::MacX64 => "macOS x64",
    };
    let mut requested = BTreeSet::new();
    for platform in platforms {
        check()?;
        requested.insert(name(platform));
    }
    let mut pending = Vec::new();
    let mut blocked = Vec::new();
    let mut seen = BTreeSet::new();
    let mut buffer = [0_u8; 65536];
    for proof in observations {
        check()?;
        let host = name(&proof.platform);
        if proof.ticket != "CC-47" || !requested.contains(host) {
            continue;
        }
        if proof.build == [0; 32] || proof.reviewer.trim().is_empty() {
            pending.push(format!("{host} needs build and reviewer identification."));
            continue;
        }
        let record = &proof.record;
        if record.bytes == 0
            || record.bytes > 4 * 1024 * 1024
            || !record
                .path
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() == record.bytes)
        {
            blocked.push(format!("{host} native observation missing or changed."));
            continue;
        }
        let Ok(mut file) = File::open(&record.path) else {
            blocked.push(format!("{host} native observation cannot be read."));
            continue;
        };
        let mut digest = Sha256::new();
        // The digest and the decision must cover exactly the same bytes.
        let mut report = Vec::new();
        let mut remaining = record.bytes;
        while remaining > 0 {
            check()?;
            let n = remaining.min(buffer.len() as u64) as usize;
            if file.read_exact(&mut buffer[..n]).is_err() {
                break;
            }
            digest.update(&buffer[..n]);
            report.extend_from_slice(&buffer[..n]);
            remaining -= n as u64;
        }
        if remaining != 0
            || !matches!(file.read(&mut buffer[..1]), Ok(0))
            || <[u8; 32]>::from(digest.finalize()) != record.sha256
        {
            blocked.push(format!(
                "{host} native observation failed its content check."
            ));
            continue;
        }
        let Ok(data) = serde_json::from_slice::<serde_json::Value>(&report) else {
            pending.push(format!(
                "{host} needs structured native observations, not an attachment alone."
            ));
            continue;
        };
        let build = proof
            .build
            .iter()
            .map(|n| format!("{n:02x}"))
            .collect::<String>();
        if data["platform"] != host
            || data["build"] != build
            || data["reviewer"] != proof.reviewer
            || data["toolkit"] != "iced-0.13.1"
        {
            blocked.push(format!(
                "{host} · mismatched native build or toolkit report"
            ));
            continue;
        }
        for renderer in ["wgpu", "tiny-skia"] {
            let run = &data[renderer];
            for feature in [
                "native_window",
                "live_media",
                "virtual_timeline",
                "file_drop",
                "keyboard",
                "ime",
                "screen_reader",
                "sustained_presentation",
                "responsive_input",
                "worker_supervision",
            ] {
                match run[feature].as_bool() {
                    Some(true)=>{},
                    Some(false)=>blocked.push(format!("{host} · {renderer} · {feature} failed. Compare a bridge or alternative against this same contract.")),
                    None=>pending.push(format!("{host} · {renderer} · {feature} unobserved")),
                }
            }
            for metric in ["duration_seconds", "frames_presented", "input_p95_ms"] {
                if !run[metric]
                    .as_f64()
                    .is_some_and(|n| n.is_finite() && n > 0.)
                {
                    pending.push(format!("{host} · {renderer} lacks {metric}"));
                }
            }
        }
        if data["decision"] != "retain"
            || !data["rationale"]
                .as_str()
                .is_some_and(|s| !s.trim().is_empty())
        {
            pending.push(format!(
                "{host} · record the toolkit decision and rationale"
            ));
        }
        if !seen.insert(host) {
            blocked.push(format!("{host} · select one reviewed build"));
        }
    }
    check()?;
    if !blocked.is_empty() {
        blocked.extend(pending);
        return Ok(Review::Blocked(blocked));
    }
    for host in ["Linux x64", "Windows x64", "macOS arm64"] {
        if !seen.contains(host) {
            pending.push(format!("{host} needs a reviewed native build."));
        }
    }
    if !pending.is_empty() {
        return Ok(Review::Pending(pending));
    }
    Ok(Review::Accepted(
        observations
            .iter()
            .filter(|p| p.ticket == "CC-47" && seen.contains(name(&p.platform)))
            .map(|p| Proof {
                ticket: p.ticket.clone(),
                build: p.build,
                reviewer: p.reviewer.clone(),
                record: p.record.clone(),
                platform: match p.platform {
                    Platform::LinuxX64 => Platform::LinuxX64,
                    Platform::WindowsX64 => Platform::WindowsX64,
                    Platform::MacArm64 => Platform::MacArm64,
                    Platform::MacX64 => Platform::MacX64,
                },
            })
            .collect(),
    ))
}
