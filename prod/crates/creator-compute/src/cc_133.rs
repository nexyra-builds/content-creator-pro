//! CC-133 · Route each processing stage independently
//! Assignment: planning/tickets/CC-133.md
//! Prerequisites: CC-132

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-133 · Route each processing stage independently
///
/// Implement a platform-neutral Rust selection policy plus simple Auto, CPU only and Advanced controls.
///
/// Users can inspect the preferred and actual backend per stage and understand each fallback.
///
/// # Implementation checklist
/// - [ ] `CC-133.01` Represent typed stages, backend capabilities, memory budget, measured cost and fallback reasons separately from worker libraries.
/// - [ ] `CC-133.02` Validate CPU profile compatibility before considering optional devices.
/// - [ ] `CC-133.03` Allowlist stage and host pairs and forbid MLX as a codec.
/// - [ ] `CC-133.04` In Auto rank only matching successful probes with memory headroom and real speed advantage.
/// - [ ] `CC-133.05` Honor CPU only and expose stage preferences and actual selections under Advanced.
///
/// # Required behavior and failure handling
/// Unit-test an empty list, forced CPU, slower GPU, low-memory result and failed NVDEC with working NVENC. Verify the encoder can remain accelerated while decoding uses CPU.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
///
/// CC-214-sub-1 · Production MP4 encoder dispatch
/// - [ ] `CC-214-sub-1.01` Keep encode_cpu_mp4 a CPU-only, independently working baseline; explicitly add a separate hardware encoder adapter/dispatch extension in creator-delivery and connect it through existing render/delivery consumers.
/// - [ ] `CC-214-sub-1.02` Resolve requested output profile against qualified NVENC, AMD AMF/VAAPI or VideoToolbox encode capabilities independently of decode, compositor and scene/speech choices; honor CPU-only and Performance overrides.
/// - [ ] `CC-214-sub-1.03` Use original media and the same frozen scene/audio/caption interpretation as CPU. Preserve exact chosen dimensions/rational rate, VFR mapping, frame conversion, color/precision and selected quality policy.
/// - [ ] `CC-214-sub-1.04` Accept compatible device surfaces only when the full pipeline qualifies; support CPU-rendered input to a hardware encoder and safe transfers without pretending all stages run on GPU.
/// - [ ] `CC-214-sub-1.05` Encode/mux the same audio intent and preserve timestamps, synchronization, duration and complete required frame delivery. Produce a unique staged artifact and cancellation state for the downstream CC-221 validation/publication contract; never overwrite the last successful destination in the encoder.
/// - [ ] `CC-214-sub-1.06` On busy encoder, unsupported profile or device loss use the documented recoverable CPU route once, preserving requested result, or explain a specific nonrecoverable incompatibility. Show requested versus actual backend in estimates and job progress.
pub fn choose_stage_routes(
    ctx: &TaskContext,
    profile: &VideoProfile,
    probes: &[Capability],
    preference: RoutingMode,
) -> Result<Vec<StageRoute>, Failure> {
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-133"));
    }
    if profile.width == 0
        || profile.height == 0
        || profile.codec.trim().is_empty()
        || matches!(&preference, RoutingMode::Preferred(pairs)
            if pairs.iter().enumerate().any(|(i, (stage, _))|
                pairs[..i].iter().any(|p| p.0 == *stage)))
    {
        return Err(Failure::Invalid("CC-133"));
    }
    let mut result = Vec::new();
    for stage in [
        Stage::Capture,
        Stage::Decode,
        Stage::Draw,
        Stage::Compose,
        Stage::Mix,
        Stage::Speech,
        Stage::SceneAnalysis,
        Stage::Animate,
        Stage::Encode,
        Stage::Publish,
    ] {
        let matches = |p: &&Capability| p.stage == stage && p.profile == *profile;
        // CC-06. Borrow just this stage's alternatives, including the
        // independent CPU recovery path. Never reprobe or clone adapters.
        use creator_platform::cc_006::{evaluate_local_access, LocalRequirement};
        let mut routes = probes.iter().filter(matches).peekable();
        if routes.peek().is_none() {
            continue;
        }
        match evaluate_local_access(ctx, "Media processing", LocalRequirement::Routes(&mut routes))? {
            AccessDecision::Available => {}
            _ => return Err(Failure::Unavailable("CC-133")),
        }
        let usable = |p: &&Capability| {
            matches(p)
                && p.headroom_ok
                && !p.adapter.trim().is_empty()
                && p.median_ns != Some(0)
                && (!matches!(p.status, ProbeStatus::Measured) || p.median_ns.is_some())
                && matches!(p.status, ProbeStatus::Verified(_) | ProbeStatus::Measured)
        };
        let cpu = probes
            .iter()
            .filter(usable)
            .filter(|p| p.backend == Backend::Cpu)
            .min_by_key(|p| p.median_ns.unwrap_or(u64::MAX));
        let wanted = match &preference {
            RoutingMode::CpuOnly => Some(&Backend::Cpu),
            RoutingMode::Preferred(pairs) => pairs.iter().find(|p| p.0 == stage).map(|p| &p.1),
            RoutingMode::Automatic => None,
        };
        let candidate = probes
            .iter()
            .filter(usable)
            .filter(|p| allowed(stage, &p.backend))
            .filter(|p| match (&p.backend, stage) {
                (Backend::Graphics(name), Stage::Encode) => name
                    .split_once('_')
                    .is_some_and(|(codec, _)| codec == profile.codec),
                (Backend::Nvenc | Backend::VideoToolbox, Stage::Encode) => {
                    matches!(profile.codec.as_str(), "h264" | "hevc")
                }
                _ => true,
            })
            .filter(|p| match wanted {
                Some(name) => name == &p.backend,
                None => matches!((p.median_ns,cpu.and_then(|c| c.median_ns)),(Some(a),Some(b)) if a > 0 && a < b),
            })
            .min_by_key(|p| p.median_ns.unwrap_or(u64::MAX));
        let selected = match (cpu, candidate) {
            (Some(cpu), choice) => choice.unwrap_or(cpu),
            // CC-214 validates the CPU recovery plan separately. An explicit
            // encoder preference needs no competing software benchmark.
            (None, Some(device)) if stage == Stage::Encode && wanted.is_some()
                && matches!(device.status, ProbeStatus::Measured) => device,
            _ => return Err(Failure::Unavailable("CC-133")),
        };
        let reason = match (wanted, candidate) {
            (Some(Backend::Cpu), _) => "CPU only.",
            (Some(_), Some(_)) => "Verified device requested for this stage.",
            (Some(_), None) => "The selected device did not qualify. Using CPU.",
            (None, Some(_)) => "The verified device was faster including transfers.",
            (None, None) => "CPU retained. No faster verified device for this profile.",
        };
        result.push(StageRoute {
            stage,
            selected: selected.backend.clone(),
            preferred: wanted.unwrap_or(&selected.backend).clone(),
            reason: reason.into(),
        });
    }
    if result.is_empty() {
        return Err(Failure::Unavailable("CC-133"));
    }
    Ok(result)
}

/// CC-133. Scope each capability to a supported OS, architecture and
/// operation. Backend presence alone never constitutes a successful probe.
fn allowed(stage: Stage, backend: &Backend) -> bool {
    use Stage::*;
    let nvidia = cfg!(all(
        target_arch = "x86_64",
        any(target_os = "windows", target_os = "linux")
    ));
    match backend {
        Backend::Cpu => false, // accounted for separately
        Backend::Cuda => nvidia && matches!(stage, SceneAnalysis | Speech),
        Backend::Nvenc => nvidia && stage == Encode,
        Backend::Nvdec => nvidia && stage == Decode,
        Backend::Mlx => {
            cfg!(all(target_os = "macos", target_arch = "aarch64"))
                && matches!(stage, Speech | SceneAnalysis)
        }
        Backend::Metal => cfg!(target_os = "macos") && matches!(stage, Draw | Compose | Speech),
        Backend::VideoToolbox => cfg!(target_os = "macos") && matches!(stage, Encode | Decode),
        Backend::Graphics(name) if stage == Encode => {
            (matches!(name.as_str(), "h264_amf" | "hevc_amf")
                && cfg!(all(target_os = "windows", target_arch = "x86_64")))
                || (matches!(name.as_str(), "h264_vaapi" | "hevc_vaapi")
                    && cfg!(all(target_os = "linux", target_arch = "x86_64")))
        }
        Backend::Graphics(_) => matches!(stage, Draw | Compose),
    }
}
