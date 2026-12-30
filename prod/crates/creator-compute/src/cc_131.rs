//! CC-131 · Guarantee a complete forced CPU path
//! Assignment: planning/tickets/CC-131.md
//! Prerequisites: CC-08, CC-37, CC-41

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-131 · Guarantee a complete forced CPU path
///
/// Separate optional acceleration from the media and application baseline so no supported operation requires a vendor compute runtime.
///
/// A CPU-only machine can complete each released workflow at the requested output settings.
///
/// # Implementation checklist
/// - [ ] `CC-131.01` Implement CPU drawing, capture readback, software decode, full effect composition, audio mixing and software encoding.
/// - [ ] `CC-131.02` Retain CPU speech, frame analysis and software-capable motion graphics paths with installed optional packs.
/// - [ ] `CC-131.03` Ensure CPU-only selection avoids vendor codec and compute libraries while allowing ordinary OS display and capture services.
/// - [ ] `CC-131.04` Preserve all effects, frame rates and output sizes even when processing takes longer.
/// - [ ] `CC-131.05` Surface genuine unsupported profiles without lowering settings.
///
/// # Required behavior and failure handling
/// Run the agreed workflows without a discrete GPU and with optional runtimes removed. Verify a 4K60 CPU export retains all effects and unsupported parameters return an actionable error.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
pub fn plan_cpu_only_route(
    ctx: &TaskContext,
    profile: &DeliveryProfile,
    stages: &[Stage],
) -> Result<Vec<StageRoute>, Failure> {
    use std::sync::atomic::Ordering;
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-131"));
    }
    if stages.is_empty() {
        return Err(Failure::Invalid("CC-131"));
    }
    // CC-131.03–05. Plan against the software sink before any driver
    // discovery. The plan never substitutes a different output profile.
    if stages.contains(&Stage::Encode) {
        let v = profile.video.as_ref().ok_or(Failure::Invalid("CC-131"))?;
        let fps = u64::from(v.fps.numerator.get());
        let base = u64::from(v.fps.denominator.get());
        if !(16..=8192).contains(&v.width)
            || !(16..=8192).contains(&v.height)
            || v.width % 2 != 0
            || v.height % 2 != 0
            || !(base..=240 * base).contains(&fps)
            || v.pixel_aspect.numerator != v.pixel_aspect.denominator
            || v.alpha_mode != "opaque"
            || v.color_space != "bt709"
            || !matches!(
                (profile.container.as_str(), v.codec.as_str()),
                ("mp4" | "mov", "h264" | "hevc") | ("webm", "vp9")
            )
        {
            return Err(Failure::Unavailable("CC-131"));
        }
        match (
            profile.container.as_str(),
            profile.audio_codec.as_deref(),
            profile.audio_rate.map(NonZeroU32::get),
        ) {
            (_, None, None) | ("webm", Some("opus"), Some(48000)) => {}
            ("mp4" | "mov", Some("aac"), Some(rate))
            | ("mov", Some("pcm_s16le" | "pcm_s24le" | "alac"), Some(rate))
            | ("webm", Some("vorbis"), Some(rate))
                if matches!(
                    rate,
                    8000 | 16000 | 22050 | 24000 | 32000 | 44100 | 48000 | 88200 | 96000
                ) => {}
            _ => return Err(Failure::Unavailable("CC-131")),
        }
    }
    let mut routes = Vec::new();
    for &stage in stages {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-131"));
        }
        if routes.iter().any(|route: &StageRoute| route.stage == stage) {
            return Err(Failure::Invalid("CC-131"));
        }
        routes.push(StageRoute {
            stage,
            selected: Backend::Cpu,
            preferred: Backend::Cpu,
            reason: match stage {
                Stage::Capture => "CPU readback through native capture services.",
                Stage::Speech | Stage::Animate => "CPU only. Requires the installed local pack.",
                _ => "CPU only. Original settings retained.",
            }
            .into(),
        });
    }
    Ok(routes)
}
