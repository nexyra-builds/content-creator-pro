//! CC-139 · Probe CUDA speech and analysis on Linux and Windows
//! Assignment: planning/tickets/CC-139.md
//! Prerequisites: CC-107, CC-133, CC-134, CC-135

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-139 · Probe CUDA speech and analysis on Linux and Windows
///
/// Allow local NVIDIA compute independent of the encoding and decoding engines.
///
/// A compatible device runs qualified inference while machines without CUDA retain local speech and analysis.
///
/// # Implementation checklist
/// - [ ] `CC-139.01` Load vendor dependencies only inside the optional worker.
/// - [ ] `CC-139.02` Run whisper.cpp CUDA against installed verified model data and the same narration as the CPU baseline.
/// - [ ] `CC-139.03` Compare word timing and transcription quality on labeled audio.
/// - [ ] `CC-139.04` Probe optional frame-analysis compute separately and require CPU agreement.
/// - [ ] `CC-139.05` Apply memory reservations and local-only fallback without cloud calls.
///
/// # Required behavior and failure handling
/// Run on both OS families with CUDA unavailable but NVENC working, then force CUDA out-of-memory during inference. Preserve completed segments and resume or retry locally without duplicated words.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
/// CC-139.04. The analysis process owns the driver session. Only the
/// synchronized plane operation crosses this boundary, never a driver handle.
pub fn probe_cuda_analysis(
    ctx: &TaskContext,
    model: Option<&ModelPack>,
    budget: &ResourceBudget,
    stage: Stage,
    adapter: &str,
    profile: &VideoProfile,
    planes: (&[f32], &[f32]),
    mut execute: impl FnMut(&[f32], &[f32]) -> Result<f32, String>,
) -> Result<Capability, Failure> {
    use crate::cc_142::{SAMPLES, delta};
    use std::{sync::atomic::Ordering, time::Instant};
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-139"))
        } else {
            Ok(())
        }
    };
    check()?;
    // A luma exercise can never qualify speech or a codec.
    if stage == Stage::Speech {
        return Err(Failure::Unavailable("CC-139"));
    }
    let (a, b) = planes;
    if stage != Stage::SceneAnalysis
        || model.is_some()
        || adapter.trim().is_empty()
        || (profile.width, profile.height) != (160, 90)
        || profile.codec != "gray-f32"
        || profile.color_space != "BT.709 full-range luma"
        || profile.alpha_mode != "opaque"
        || a.len() != SAMPLES
        || b.len() != SAMPLES
        || !a.iter().chain(b).all(|v| (0.0..=1.0).contains(v))
    {
        return Err(Failure::Invalid("CC-139"));
    }
    let mut probe = Capability {
        adapter: adapter.to_owned(),
        stage,
        backend: Backend::Cuda,
        profile: profile.clone(),
        median_ns: None,
        headroom_ok: false,
        status: ProbeStatus::Untested,
    };
    if !cfg!(all(
        target_arch = "x86_64",
        any(windows, target_os = "linux")
    )) {
        probe.status =
            ProbeStatus::Unavailable("CUDA analysis requires a supported NVIDIA host.".into());
        return Ok(probe);
    }
    // Driver allocation has its own live free-memory gate. Respect any
    // tighter worker ceiling too. Never load a fallback model over the network.
    if budget.threads == 0
        || budget.ram_bytes < 256 << 20
        || budget.gpu_bytes < 2 * SAMPLES as u64 * 4
    {
        probe.status = ProbeStatus::Busy;
        return Ok(probe);
    }
    let expected = delta(a, b);
    let mut samples = [0u64; 11];
    for i in 0..=samples.len() {
        check()?;
        let start = Instant::now();
        let score = execute(a, b);
        let elapsed = start.elapsed();
        check()?;
        if !score.is_ok_and(|v| (0.0..=1.0).contains(&v) && (expected - v).abs() <= 0.00001) {
            probe.status = ProbeStatus::Failed(
                "CUDA scoring failed or differed from the CPU reference.".into(),
            );
            return Ok(probe);
        }
        if i != 0 {
            samples[i - 1] = elapsed
                .as_nanos()
                .try_into()
                .map_err(|_| Failure::Unavailable("CC-139"))?;
        }
    }
    samples.sort_unstable();
    probe.headroom_ok = true;
    probe.status = ProbeStatus::Measured;
    probe.median_ns = Some(samples[samples.len() / 2]);
    Ok(probe)
}
