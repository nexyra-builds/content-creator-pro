//! CC-213 · Create editable destination variants with honest estimates
//! Assignment: planning/tickets/CC-213.md
//! Prerequisites: CC-08, CC-102

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-213 · Create editable destination variants with honest estimates
///
/// Turn one approved sequence into independent LinkedIn, YouTube, Shorts, Reels, square and chat deliverables without modifying the source composition.
///
/// Changing one destination retains other layouts and previews the exact conversion before export.
///
/// # Implementation checklist
/// - [ ] `CC-213.01` Keep source, 16:9, 9:16, 1:1, 4:5, 4:3 and custom layouts with separate settings.
/// - [ ] `CC-213.02` Start with 1920×1080 landscape, 1080×1920 vertical, 1080×1350 feed, 1080×1080 square and lightweight chat choices.
/// - [ ] `CC-213.03` Validate safe areas, camera position, readable captions, aspect and supported custom dimensions.
/// - [ ] `CC-213.04` Show estimated bytes, duration, processing time, actual acceleration, upscale, crop and frame conversion.
/// - [ ] `CC-213.05` Recheck destination guidance at release and generate local files without publishing.
///
/// # Required behavior and failure handling
/// Prepare a landscape master and vertical copy, edit the crop on one and reopen both. Force an invalid codec size and verify the user can correct it before a render starts.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn estimate_delivery_variants(
    ctx: &TaskContext,
    snapshot: &ProjectSnapshot,
    profiles: &[DeliveryProfile],
    _samples: &[TimingReport],
) -> Result<Vec<DeliveryEstimate>, Failure> {
    use std::sync::atomic::Ordering;
    if ctx.cancelled.load(Ordering::Acquire){return Err(Failure::Cancelled("CC-213"));}
    if ctx.revision.is_some_and(|revision|revision!=snapshot.revision.0){return Err(Failure::Invalid("CC-213"));}
    let mut seconds=0_f64;
    for span in snapshot.clips.iter().map(|clip|clip.sequence).chain(snapshot.audio.iter().map(|track|track.scope)) {
        let start=span.start.ticks as f64*f64::from(span.start.rate.denominator.get())/f64::from(span.start.rate.numerator.get());
        let end=span.end_exclusive.ticks as f64*f64::from(span.end_exclusive.rate.denominator.get())/f64::from(span.end_exclusive.rate.numerator.get());
        if start<0.||end<=start||!end.is_finite(){return Err(Failure::Invalid("CC-213"));}
        seconds=seconds.max(end);
    }
    let duration=if seconds>0.{Some(Duration::try_from_secs_f64(seconds).map_err(|_|Failure::Invalid("CC-213"))?)}else{None};
    profiles.iter().map(|profile|{
        if ctx.cancelled.load(Ordering::Acquire){return Err(Failure::Cancelled("CC-213"));}
        let video=profile.video.as_ref().ok_or(Failure::Invalid("CC-213"))?;
        let fps=f64::from(video.fps.numerator.get())/f64::from(video.fps.denominator.get());
        if video.width<16||video.height<16||video.width>8192||video.height>8192
            ||video.width%2!=0||video.height%2!=0||!(1.0..=240.0).contains(&fps){return Err(Failure::Invalid("CC-213"));}
        // This portable contract has no audio bitrate or measured elapsed
        // render time. Keep those estimates unknown; the desktop's explicit
        // EncodingOptions supplies audio bitrate and live throughput separately.
        let bytes=if profile.audio_codec.is_none(){profile.bitrate.filter(|_|seconds>0.).and_then(|bitrate|{
            let bytes=bitrate as f64*seconds/8.*1.03;
            (bytes.is_finite()&&bytes<=u64::MAX as f64).then_some(bytes.ceil()as u64)
        })}else{None};
        Ok(DeliveryEstimate{profile:profile.clone(),bytes,duration})
    }).collect()
}
