//! CC-90 · Reconstruct editable pointer movement in source space
//! Assignment: planning/tickets/CC-90.md
//! Prerequisites: CC-74, CC-81, CC-84

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-90.02. Geometry is sampled with the pointer, never inferred from
/// the current desktop. The crop uses source pixels after origin removal.
#[derive(PartialEq)]
pub struct PointerView {
    pub origin: Point,
    pub pixels_per_unit: f32,
    pub crop: Rect,
    pub turns_clockwise: u8,
    pub output: Rect,
}
#[derive(Clone, Copy)]
pub enum PointerStyle {
    Original,
    Arrow,
    LargeArrow,
    Dot,
}
pub struct PointerOptions {
    pub style: PointerStyle,
    pub size: f32,
    pub steady_size: bool,
    pub smoothing: f32,
    /// Idle delay and fade duration in seconds, on the edited clock.
    pub idle: Option<(f32, f32)>,
}
pub struct PointerPlacement {
    pub sample: PointerSample,
    pub opacity: f32,
}

/// CC-90 · Reconstruct editable pointer movement in source space
///
/// Cursor replacement requires reliable coordinates and clean input pixels through every transformation.
///
/// The pointer stays on the demonstrated control after a mixed-DPI move, crop, zoom or retime.
///
/// # Implementation checklist
/// - [ ] `CC-90.01` Consume timed position, shape, visibility, hotspot and optional click events per source occurrence.
/// - [ ] `CC-90.02` Translate window origin, display scale, crop, orientation and sequence time before output mapping.
/// - [ ] `CC-90.03` Smooth motion while pinning meaningful click coordinates and times.
/// - [ ] `CC-90.04` Provide original shape, clean arrow, large arrow, dot, size and idle fade.
/// - [ ] `CC-90.05` Support screen-scaled and steady output-size drawing.
/// - [ ] `CC-90.06` Offer manual halo or spotlight only for baked arrows and avoid double rendering.
///
/// # Required behavior and failure handling
/// Move across mixed-scale displays during capture and zoom a cropped clip. Check alignment on click frames, then import a baked pointer and confirm no second arrow appears.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn reconstruct_pointer_path(
    ctx: &TaskContext,
    samples: &[PointerSample],
    mapping: &TimeMap,
    clip: &Occurrence,
    views: &[PointerView],
    options: &PointerOptions,
) -> Result<Vec<PointerPlacement>, Failure> {
    use creator_core::cc_028::{MapQuery, Projections, compile_time_map};
    let bad = Failure::Invalid("CC-90");
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-90"));
    }
    let smoothing = options.smoothing;
    if !(0.0..=1.).contains(&smoothing)
        || options.size <= 0.
        || !options.size.is_finite()
        || options.idle.is_some_and(|(delay, duration)| {
            !delay.is_finite() || delay < 0. || !duration.is_finite() || duration <= 0.
        })
        || clip.id != mapping.clip
        || !(views.len() == 1 || views.len() == samples.len())
    {
        return Err(bad);
    }
    let view = |index: usize| &views[if views.len() == 1 { 0 } else { index }];
    for v in views {
        if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-90"));
        }
        if !v.pixels_per_unit.is_finite()
            || v.pixels_per_unit <= 0.
            || v.turns_clockwise > 3
            || !v.origin.x.is_finite()
            || !v.origin.y.is_finite()
        {
            return Err(bad);
        }
        for r in [&v.crop, &v.output] {
            if r.width <= 0.
                || r.height <= 0.
                || ![r.width, r.height, r.origin.x, r.origin.y]
                    .into_iter()
                    .all(f32::is_finite)
            {
                return Err(bad);
            }
        }
    }
    let mut queries = Vec::with_capacity(samples.len());
    let mut previous = None;
    for p in samples {
        if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-90"));
        }
        if p.shape == "embedded" {
            return Err(Failure::Unavailable("CC-90"));
        }
        if p.shape.is_empty()
            || p.scale <= 0.
            || ![p.tip.x, p.tip.y, p.scale, p.hotspot.x, p.hotspot.y]
                .into_iter()
                .all(f32::is_finite)
            || previous.is_some_and(|at: Timestamp| at.rate != p.at.rate || at.ticks > p.at.ticks)
        {
            return Err(bad);
        }
        previous = Some(p.at);
        queries.push(MapQuery::Marker(p.at));
    }
    let mut hits = Vec::new();
    compile_time_map(
        ctx,
        clip,
        (
            &mapping.segments,
            Projections {
                pts: &[],
                sink: clip.sequence.start.rate,
                queries: &queries,
                results: &mut hits,
            },
        ),
    )?;
    hits.sort_by_key(|hit| (hit.sequence.ticks, hit.segment, hit.query));
    let mut result = Vec::with_capacity(hits.len());
    let mut last_motion = None;
    for (i, h) in hits.iter().enumerate() {
        if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-90"));
        }
        let p = &samples[h.query];
        let mut tip = p.tip.clone();
        if p.click.is_none() && p.shape != "hidden" && smoothing > 0. && i > 0 && i + 1 < hits.len()
        {
            let (a, b) = (&hits[i - 1], &hits[i + 1]);
            let (left, right) = (&samples[a.query], &samples[b.query]);
            if view(a.query) == view(h.query)
                && view(b.query) == view(h.query)
                && a.segment == h.segment
                && b.segment == h.segment
                && left.shape == p.shape
                && right.shape == p.shape
                && left.scale == p.scale
                && right.scale == p.scale
                && a.sequence.ticks < h.sequence.ticks
                && h.sequence.ticks < b.sequence.ticks
            {
                let dt = |v: i64| (i128::from(v) - i128::from(a.sequence.ticks)) as f64;
                let t = dt(h.sequence.ticks) / dt(b.sequence.ticks);
                let smooth = |l: f32, x: f32, r: f32| {
                    (f64::from(x) * (1. - f64::from(smoothing))
                        + f64::from(smoothing) * (f64::from(l) * (1. - t) + f64::from(r) * t))
                        as f32
                };
                tip.x = smooth(left.tip.x, p.tip.x, right.tip.x);
                tip.y = smooth(left.tip.y, p.tip.y, right.tip.y);
            }
        }
        let v = view(h.query);
        let x = (tip.x - v.origin.x) * v.pixels_per_unit - v.crop.origin.x;
        let y = (tip.y - v.origin.y) * v.pixels_per_unit - v.crop.origin.y;
        let (w, hgt) = (v.crop.width, v.crop.height);
        let visible = p.shape != "hidden" && (0.0..w).contains(&x) && (0.0..hgt).contains(&y);
        let (u, t, width, height) = match v.turns_clockwise {
            0 => (x, y, w, hgt),
            1 => (hgt - 1. - y, x, hgt, w),
            2 => (w - 1. - x, hgt - 1. - y, w, hgt),
            _ => (y, w - 1. - x, hgt, w),
        };
        let (sx, sy) = (v.output.width / width, v.output.height / height);
        let origin = Point { x: 0., y: 0. };
        let mapped = if visible {
            Point {
                x: v.output.origin.x + (u + 0.5) * sx - 0.5,
                y: v.output.origin.y + (t + 0.5) * sy - 0.5,
            }
        } else {
            origin.clone()
        };
        let (shape, hotspot, size) = match options.style {
            _ if !visible => ("hidden", origin, 1.),
            PointerStyle::Original => (p.shape.as_str(), p.hotspot.clone(), 1.),
            PointerStyle::Arrow => ("arrow", origin, 1.),
            PointerStyle::LargeArrow => ("arrow", origin, 2.),
            PointerStyle::Dot => ("dot", origin, 1.),
        };
        let scale = size
            * options.size
            * if options.steady_size {
                1.
            } else {
                p.scale * sx.min(sy)
            };
        if !mapped.x.is_finite() || !mapped.y.is_finite() || !scale.is_finite() || scale <= 0. {
            return Err(bad);
        }
        if !visible
            || p.click.is_some()
            || i == 0
            || hits[i - 1].segment != h.segment
            || samples[hits[i - 1].query].tip != p.tip
            || samples[hits[i - 1].query].shape != p.shape
        {
            last_motion = Some(h.sequence.ticks);
        }
        let opacity = if !visible {
            0.
        } else if let Some((delay, duration)) = options.idle {
            let rate = h.sequence.rate;
            let age = (i128::from(h.sequence.ticks)
                - i128::from(last_motion.unwrap_or(h.sequence.ticks))) as f64
                * f64::from(rate.denominator.get())
                / f64::from(rate.numerator.get());
            (1. - (age - delay as f64) / duration as f64).clamp(0., 1.) as f32
        } else {
            1.
        };
        result.push(PointerPlacement {
            opacity,
            sample: PointerSample {
                at: h.sequence,
                tip: mapped,
                hotspot,
                shape: shape.into(),
                scale,
                click: if visible { p.click } else { None },
            },
        });
    }
    Ok(result)
}
