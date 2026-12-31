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
/// - [x] `CC-213.01` Keep source, 16:9, 9:16, 1:1, 4:5, 4:3 and custom layouts with separate settings.
/// - [x] `CC-213.02` Start with 1920×1080 landscape, 1080×1920 vertical, 1080×1350 feed, 1080×1080 square and lightweight chat choices.
/// - [x] `CC-213.03` Validate safe areas, camera position, readable captions, aspect and supported custom dimensions.
/// - [x] `CC-213.04` Show estimated bytes, duration, processing time, actual acceleration, upscale, crop and frame conversion.
/// - [x] `CC-213.05` Recheck destination guidance at release and generate local files without publishing.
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
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-213"));
    }
    if ctx
        .project
        .is_some_and(|id| id.to_string() != snapshot.project_id)
        || ctx
            .revision
            .is_some_and(|revision| revision != snapshot.revision.0)
    {
        return Err(Failure::Invalid("CC-213"));
    }
    // CC-213.04. The committed splice list supersedes the original
    // occurrences. Measure it on its own 48 kHz clock, even for a timeline
    // consisting solely of a generated layer. Round once to nanoseconds.
    const INVALID: Failure = Failure::Invalid("CC-213");
    let mut nanos = 0u128;
    if let Some(pieces) = &snapshot.settings.intent.splices {
        for piece in pieces {
            if ctx.cancelled.load(Ordering::Acquire) {
                return Err(Failure::Cancelled("CC-213"));
            }
            if piece.start < 0 || piece.len <= 0 {
                return Err(INVALID);
            }
            let end = piece.start.checked_add(piece.len).ok_or(INVALID)?;
            nanos = nanos.max((end as u128 * 1_000_000_000 + 24_000) / 48_000);
        }
    } else {
        for span in snapshot
            .clips
            .iter()
            .map(|clip| clip.sequence)
            .chain(snapshot.audio.iter().map(|track| track.scope))
        {
            if ctx.cancelled.load(Ordering::Acquire) {
                return Err(Failure::Cancelled("CC-213"));
            }
            let (a, b) = (span.start, span.end_exclusive);
            let start = u128::try_from(a.ticks).map_err(|_| INVALID)?
                * u128::from(a.rate.denominator.get());
            let end = u128::try_from(b.ticks).map_err(|_| INVALID)?
                * u128::from(b.rate.denominator.get());
            let rate = u128::from(b.rate.numerator.get());
            if start * rate >= end * u128::from(a.rate.numerator.get()) {
                return Err(INVALID);
            }
            nanos = nanos.max((end * 1_000_000_000 + rate / 2) / rate);
        }
    }
    let duration = if nanos == 0 {
        None
    } else {
        Some(Duration::new(
            u64::try_from(nanos / 1_000_000_000).map_err(|_| INVALID)?,
            (nanos % 1_000_000_000) as u32,
        ))
    };
    let seconds = nanos as f64 / 1_000_000_000.;
    profiles
        .iter()
        .map(|profile| {
            if ctx.cancelled.load(Ordering::Acquire) {
                return Err(Failure::Cancelled("CC-213"));
            }
            creator_compute::cc_131::plan_cpu_only_route(ctx, profile, &[Stage::Encode]).map_err(
                |err| match err {
                    Failure::Cancelled(_) => Failure::Cancelled("CC-213"),
                    _ => Failure::Invalid("CC-213"),
                },
            )?;
            // This portable contract has no audio bitrate or measured elapsed
            // render time. Keep those estimates unknown; the desktop's explicit
            // EncodingOptions supplies audio bitrate and live throughput separately.
            let bytes = if profile.audio_codec.is_none() {
                profile
                    .bitrate
                    .filter(|_| seconds > 0.)
                    .and_then(|bitrate| {
                        let bytes = bitrate as f64 * seconds / 8. * 1.03;
                        (bytes.is_finite() && bytes <= u64::MAX as f64)
                            .then_some(bytes.ceil() as u64)
                    })
            } else {
                None
            };
            let mut review = Vec::new();
            if let Some(video) = &profile.video {
                let (w, h) = (video.width, video.height);
                if [w, h]
                    .iter()
                    .any(|v| !(16..=8192).contains(v) || v % 2 != 0)
                {
                    return Err(INVALID);
                }
                let i = &snapshot.settings.intent;
                let margin = if w < h { 0.10 } else { 0.05 };
                let outside =
                    |x: f32, y: f32| x < margin || y < margin || x > 1. - margin || y > 1. - margin;
                let ratio = w as f32 / h as f32;
                let [sw, sh] = i.layouts_v1.size;
                if sh > 0 && u64::from(w) * u64::from(sh) != u64::from(h) * u64::from(sw) {
                    review
                        .push("Aspect changed. Check the framing or save a reflowed copy.".into());
                }
                if i.poses.values().any(|p| {
                    let [x, y, w, h] = p.rect;
                    outside(x, y) || outside(x + w, y + h)
                }) || i.scene_placements.iter().any(|(id, (_, x, y, s, _))| {
                    if i.poses.contains_key(id) {
                        return false;
                    }
                    let (x, y, r) = (
                        0.5 + *x as f32 / 100.,
                        0.5 + *y as f32 / 100.,
                        *s as f32 / 200.,
                    );
                    outside(x - r, y - r) || outside(x + r, y + r)
                }) {
                    review.push(
                        "An overlay extends outside the safe area. Check titles and camera insets."
                            .into(),
                    );
                }
                if let Some(style) = &i.caption_style {
                    if outside(style.position.x, style.position.y)
                        || style.size < 16.
                        || style.size > h as f32 * 0.15
                    {
                        review.push("Review caption size and margins before sharing.".into());
                    }
                }
                if i.captions.iter().any(|track| track.format != CAPTION_BAND
                    || track.cues.iter().any(|cue| cue.needs_alignment)) {
                    review.push("Some project captions are separate from this video. Check their timing.".into());
                }
                let f = i.frame_recipe.as_ref();
                if f.is_some_and(|v| v.fill || v.crop != [0; 4]) {
                    review
                        .push("Crop or Fill is active. Review the edges of the recording.".into());
                }
                if i.focus.values().any(|v| {
                    let [x, y, r, b] = v.2;
                    let [l, t, right, bottom] = f
                        .map_or([0; 4], |frame| frame.crop)
                        .map(|c| u16::from(c) * 100);
                    x < l
                        || y < t
                        || r > 10000 - right
                        || b > 10000 - bottom
                        || ratio < 1. && f.is_some_and(|v| v.fill) && (x < 2500 || r > 7500)
                }) {
                    review.push(
                        "The camera target may be cropped. Check the focus move in the preview."
                            .into(),
                    );
                }
            }
            Ok(DeliveryEstimate {
                review,
                profile: profile.clone(),
                bytes,
                duration,
            })
        })
        .collect()
}
