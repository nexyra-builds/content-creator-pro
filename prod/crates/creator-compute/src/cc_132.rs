//! CC-132 · Replace one-frame checks with per-profile probes
//! Assignment: planning/tickets/CC-132.md
//! Prerequisites: CC-131

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-132 · Replace one-frame checks with per-profile probes
///
/// Probe actual hardware behavior asynchronously so unavailable devices never appear ready based on a build flag.
///
/// The diagnostic panel distinguishes supported, unavailable, busy, failed and untested stages for the exact requested profile.
///
/// # Implementation checklist
/// - [ ] `CC-132.01` Start CPU processing before optional probes.
/// - [ ] `CC-132.02` Key results by stage, OS, driver, device ID, worker digest, codec, profile, pixel format, dimensions and rational frame rate.
/// - [ ] `CC-132.03` Exercise real decode, transfer, filter, encode and mux operations and confirm device use and playable output.
/// - [ ] `CC-132.04` Invalidate results on driver or binary changes, memory failure or device loss.
/// - [ ] `CC-132.05` Include copy and initialization cost in measured throughput.
///
/// # CC-135-sub-1 implementation checklist
/// - [ ] `CC-135-sub-1.01` Discover actual adapter identity, runtime and driver on the existing background startup/configuration path; support Windows/Linux NVIDIA or AMD and native Apple silicon M1 onward without inferring backend from OS or vendor alone.
/// - [ ] `CC-135-sub-1.02` Extend Backend, Capability and saved settings compatibly with explicit AMD media/compute identities and operation profiles: video codec/format/size/rate, speech verified model digest/precision/audio format, and graphics or audio operation/version/input properties.
/// - [ ] `CC-135-sub-1.03` Qualify draw, decode, compose, scene analysis, speech, eligible audio processing and encode independently; a codec engine must not require CUDA/ROCm compute eligibility and a failed operation must not disable unrelated qualified routes.
/// - [ ] `CC-135-sub-1.04` Add persisted per-stage device/backend preferences and preferred-versus-actual diagnostics in the existing Performance page; migrate existing settings without resetting CPU/RAM percentages, mode or saved choices.
/// - [ ] `CC-135-sub-1.05` Retain fresh-profile 80% CPU/80% RAM and Prefer device defaults. CPU only skips optional processing runtime loads; Auto requires a complete-operation benefit; Prefer device still requires correctness, resources and an exact qualified profile.
/// - [ ] `CC-135-sub-1.06` Represent untested, unavailable, busy and failed separately; preserve a stale saved preference for user visibility when hardware disappears, select a safe actual route and explain why.
/// - [ ] `CC-135-sub-1.07` Bound optional discovery/probe work, publish usable CPU state independently and reject stale asynchronous results after settings or device changes; never load GPU runtimes on the UI or real-time audio thread.
///
/// # Required behavior and failure handling
/// Supply a device that accepts 64×64 but fails at 4K. Confirm only the tested profile is enabled, and changing the driver invalidates its old result.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
///
/// CC-132.03. The delivery worker supplies its existing grant-bound sample
/// operation. Keep native codecs and media handles on that worker and never
/// reuse a measurement outside this dispatch or as signed release evidence.
pub fn probe_stage_profile(
    ctx: &TaskContext,
    platform: Platform,
    stage: Stage,
    backend: Backend,
    profile: &VideoProfile,
    adapter: &str,
    frames: u64,
    budget: &ResourceBudget,
    exercise: impl FnOnce() -> Result<(u64, serde_json::Value), String>,
) -> Result<Capability, Failure> {
    use std::sync::atomic::Ordering;
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-132"));
    }
    let pixels = u64::from(profile.width) * u64::from(profile.height);
    if pixels == 0 || frames == 0 || adapter.trim().is_empty() || profile.codec.trim().is_empty() {
        return Err(Failure::Invalid("CC-132"));
    }
    let native = match platform {
        Platform::LinuxX64 => cfg!(all(target_os = "linux", target_arch = "x86_64")),
        Platform::WindowsX64 => cfg!(all(windows, target_arch = "x86_64")),
        Platform::MacArm64 => cfg!(all(target_os = "macos", target_arch = "aarch64")),
        Platform::MacX64 => false,
    };
    let supported = match &backend {
        Backend::Cpu => true,
        Backend::Nvenc => matches!(platform, Platform::WindowsX64 | Platform::LinuxX64),
        Backend::VideoToolbox => matches!(platform, Platform::MacArm64),
        Backend::Graphics(name) => match platform {
            Platform::LinuxX64 => name == &format!("{}_vaapi", profile.codec),
            Platform::WindowsX64 => name == &format!("{}_amf", profile.codec),
            _ => false,
        },
        _ => false,
    };
    let mut result = Capability {
        adapter: adapter.to_owned(),
        stage,
        backend,
        profile: profile.clone(),
        status: ProbeStatus::Untested,
        headroom_ok: false,
        median_ns: None,
    };
    if !native {
        result.status = ProbeStatus::Unavailable("No native worker for this target.".into());
    } else if stage != Stage::Encode {
        // A successful encoder never qualifies decode, graphics or inference.
    } else if !supported
        || !matches!(profile.codec.as_str(), "h264" | "hevc")
            && !(result.backend == Backend::Cpu && profile.codec == "vp9")
        || profile.alpha_mode != "opaque"
        || profile.color_space != "bt709"
        || profile.width % 2 != 0
        || profile.height % 2 != 0
    {
        result.status = ProbeStatus::Unavailable("No matching native encoder route.".into());
    } else if budget.threads == 0 || pixels.saturating_mul(96) > budget.ram_bytes {
        result.status = ProbeStatus::Busy;
    } else {
        // This measurement includes initialisation, transfer, codec and mux
        // work. FFprobe decodes the resulting stream before admission.
        let sample = exercise();
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-132"));
        }
        match sample {
            Err(reason) => result.status = ProbeStatus::Failed(reason),
            Ok((elapsed, stream)) => {
                let matches_rate = |key: &str, separator: char, rate: &Rate| {
                    stream[key]
                        .as_str()
                        .and_then(|s| s.split_once(separator))
                        .and_then(|(a, b)| Some((a.parse::<u64>().ok()?, b.parse::<u64>().ok()?)))
                        .is_some_and(|(a, b)| {
                            b > 0
                                && u128::from(a) * u128::from(rate.denominator.get())
                                    == u128::from(b) * u128::from(rate.numerator.get())
                        })
                };
                if elapsed > 0
                    && stream["codec_name"] == profile.codec
                    && stream["width"] == profile.width
                    && stream["height"] == profile.height
                    && stream["pix_fmt"] == "yuv420p"
                    && stream["color_space"] == profile.color_space
                    && stream["color_primaries"] == "bt709"
                    && stream["color_transfer"] == "bt709"
                    && stream["color_range"] != "pc"
                    && matches_rate("avg_frame_rate", '/', &profile.fps)
                    && matches_rate("sample_aspect_ratio", ':', &profile.pixel_aspect)
                    && stream["nb_read_frames"]
                        .as_str()
                        .and_then(|s| s.parse::<u64>().ok())
                        == Some(frames)
                {
                    result.status = ProbeStatus::Measured;
                    result.headroom_ok = true;
                    result.median_ns = Some(elapsed);
                } else {
                    result.status = ProbeStatus::Failed(
                        "Decoded sample did not match the requested video profile.".into(),
                    );
                }
            }
        }
    }
    Ok(result)
}
