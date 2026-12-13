//! CC-185 · Synchronize camera angles using timecode and waveform alignment
//! Assignment: planning/tickets/CC-185.md
//! Prerequisites: CC-28, CC-29, CC-66

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-185.01. Elapsed ticks at the source in-point, with the timecode
/// epoch unwrapped by the source reader. Rates need not match frame rates.
#[derive(Clone, Copy)]
pub struct AngleCode {
    pub epoch: u64,
    pub at_start: Timestamp,
    pub reliable: bool,
}

/// CC-185.01–04. Audio PTS, corrections and half-open gaps are source
/// positions. The caller supplies original PCM, never a second copy of a
/// retimed waveform. The reference clip alone supplies sequence placement.
pub struct AngleInput<'a> {
    pub clip: &'a Occurrence,
    pub waveform: Option<&'a AudioBuffer>,
    pub code: Option<AngleCode>,
    pub dropped: &'a [TimeSpan],
    pub corrections: &'a [AnglePoint],
}

/// CC-185.04–05. A review result has no usable map. After correction, keep
/// sync in project intent and store the returned clip and map together.
/// Subsequent edits transform the map while preserving source calibration.
pub struct SyncedAngle {
    pub sync: AngleSync,
    pub clip: Occurrence,
    pub map: Option<TimeMap>,
    pub needs_correction: bool,
}

/// CC-185 · Synchronize camera angles using timecode and waveform alignment
///
/// Resolve time offsets and gradual clock drift before grouping different recording devices into one multicamera scene.
///
/// Aligned camera views and a chosen reference microphone share a common timeline, with uncertain regions visible for correction.
///
/// # Implementation checklist
/// - [ ] `CC-185.01` Prefer compatible source timecode and validate units.
/// - [ ] `CC-185.02` Correlate waveform windows when timecode is absent or unreliable.
/// - [ ] `CC-185.03` Estimate offset and drift at several positions and expose confidence.
/// - [ ] `CC-185.04` Represent dropped spans and allow manual corrections.
/// - [ ] `CC-185.05` Retain angle metadata and corrected mappings after save and retime.
///
/// # Required behavior and failure handling
/// Use four angles with mixed frame rates, one drifting recorder, a dropped section and ambiguous repeated sound. Check the alignment across the take and require correction where confidence is low.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// Search bounds the absolute waveform lag from the two source in-points.
/// Manual pairs override automatic estimates. One pair sets offset alone,
/// two or more define a continuous piecewise linear clock correction.
pub fn synchronize_angles(
    ctx: &TaskContext,
    reference: &AngleInput<'_>,
    cameras: &[AngleInput<'_>],
    search: Timestamp,
) -> Result<Vec<SyncedAngle>, Failure> {
    use creator_core::{cc_026::rescale_media_ticks, cc_028::compile_time_map};
    use rayon::prelude::*;
    use std::{collections::HashSet, sync::atomic::Ordering};

    const BAD: Failure = Failure::Invalid("CC-185");
    const CANCEL: Failure = Failure::Cancelled("CC-185");
    const NS: i64 = 1_000_000_000;
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(CANCEL)
        } else {
            Ok(())
        }
    };
    let domain = |err: Failure| match err {
        Failure::Cancelled(_) => CANCEL,
        Failure::Unavailable(_) => Failure::Unavailable("CC-185"),
        _ => BAD,
    };
    check()?;
    let nano = Rate {
        numerator: NonZeroU32::new(NS as u32).ok_or(BAD)?,
        denominator: NonZeroU32::MIN,
    };
    let stamp = |ticks| Timestamp { ticks, rate: nano };
    let ns = |at: Timestamp| {
        rescale_media_ticks(ctx, at, nano, Rounding::NearestEven)
            .map(|t| t.ticks)
            .map_err(domain)
    };
    let duration = |span: TimeSpan| {
        if span.start.rate != span.end_exclusive.rate {
            return Err(BAD);
        }
        ns(span.end_exclusive)?
            .checked_sub(ns(span.start)?)
            .filter(|&v| v > 0)
            .ok_or(BAD)
    };
    // Checked rational interpolation for long takes, mixed clocks and
    // negative preroll. Round once on the CC-66 nanosecond position grid.
    let scale = |value: i64, n: i64, d: i64| -> Result<i64, Failure> {
        if d <= 0 {
            return Err(BAD);
        }
        let v = i128::from(value) * i128::from(n);
        let divisor = i128::from(d);
        let base = v.div_euclid(divisor);
        let r = v.rem_euclid(divisor) * 2;
        i64::try_from(base + i128::from(r > divisor || r == divisor && base % 2 != 0))
            .map_err(|_| BAD)
    };
    let radius = ns(search)?;
    if cameras.is_empty() || search.ticks < 0 || !reference.corrections.is_empty() {
        return Err(BAD);
    }
    let master = reference.clip;
    let origin = ns(master.original.start)?;
    let program = ns(master.sequence.start)?;
    let master_len = duration(master.original)?;
    let program_len = duration(master.sequence)?;
    let mut ids = HashSet::with_capacity(cameras.len());
    let mut mic_gaps = Vec::with_capacity(reference.dropped.len());
    for angle in std::iter::once(reference).chain(cameras) {
        check()?;
        if !ids.insert(angle.clip.id.0) {
            return Err(BAD);
        }
        let span = angle.clip.original;
        duration(span)?;
        let mut last = span.start.ticks;
        for &gap in angle.dropped {
            check()?;
            if gap.start.rate != span.start.rate
                || gap.start.ticks < last
                || gap.end_exclusive.ticks > span.end_exclusive.ticks
            {
                return Err(BAD);
            }
            duration(gap)?;
            if angle.clip.id == master.id {
                // The microphone is shared by every search. Index it once,
                // outside the potentially long loop over candidate lags.
                mic_gaps.push((
                    ns(gap.start)?.checked_sub(origin).ok_or(BAD)?,
                    ns(gap.end_exclusive)?.checked_sub(origin).ok_or(BAD)?,
                ));
            }
            last = gap.end_exclusive.ticks;
        }
        if let Some(code) = angle.code
            && code.reliable
        {
            ns(code.at_start)?;
        }
        if let Some(wave) = angle.waveform {
            if wave.channels == 0 || wave.samples.len() % usize::from(wave.channels) != 0 {
                return Err(BAD);
            }
            ns(wave.pts)?;
        }
    }

    // CC-185.02. Integrate PCM across each destination sample interval
    // instead of skipping native samples. This reduces aliasing and lets
    // 44.1 and 48 kHz guides share the same lag grid. Only the currently
    // searched tile is materialized, independent of the full take length.
    let read = |pcm: &AudioBuffer,
                start: i64,
                step: i64,
                count: usize,
                dst: &mut Vec<f64>|
     -> Result<(), Failure> {
        let channels = usize::from(pcm.channels);
        let sr = i128::from(pcm.sample_rate.get());
        let den = i128::from(NS);
        let mut pos = i128::from(start) * sr;
        let stride = i128::from(step) * sr;
        if pos < 0 || pos + stride * (count as i128) > (pcm.samples.len() / channels) as i128 * den
        {
            return Err(BAD);
        }
        dst.clear();
        dst.reserve(count);
        let sample = |idx: usize| {
            if channels == 1 {
                return f64::from(pcm.samples[idx]);
            }
            pcm.samples[idx * channels..(idx + 1) * channels]
                .iter()
                .map(|&v| f64::from(v))
                .sum::<f64>()
                / channels as f64
        };
        for i in 0..count {
            if i % 128 == 0 {
                check()?;
            }
            let end = pos + stride;
            let first = (pos / den) as usize;
            let last = ((end - 1) / den) as usize;
            let value = if first == last {
                sample(first)
            } else {
                let mut v = sample(first) * (den - pos % den) as f64;
                if channels == 1 {
                    v += pcm.samples[first + 1..last]
                        .iter()
                        .map(|&s| f64::from(s))
                        .sum::<f64>()
                        * NS as f64;
                } else {
                    for k in first + 1..last {
                        v += sample(k) * NS as f64;
                    }
                }
                v += sample(last) * (end - last as i128 * den) as f64;
                v / stride as f64
            };
            if !value.is_finite() {
                return Err(BAD);
            }
            dst.push(value);
            pos = end;
        }
        Ok(())
    };
    let available = |wave: &AudioBuffer, base: i64| -> Result<(i64, i64), Failure> {
        let start = ns(wave.pts)?.checked_sub(base).ok_or(BAD)?;
        let samples = wave.samples.len() / usize::from(wave.channels);
        let len =
            i64::try_from((samples as i128) * i128::from(NS) / i128::from(wave.sample_rate.get()))
                .map_err(|_| BAD)?;
        Ok((start, start.checked_add(len).ok_or(BAD)?))
    };
    let calibrate = |angle: &AngleInput<'_>| -> Result<SyncedAngle, Failure> {
        check()?;
        let mut clip = angle.clip.clone();
        let input = clip.original;
        let base = ns(input.start)?;
        let len = duration(input)?;
        let trusted = match (reference.code, angle.code) {
            (Some(a), Some(b)) if a.reliable && b.reliable && a.epoch == b.epoch => {
                Some(ns(b.at_start)?.checked_sub(ns(a.at_start)?).ok_or(BAD)?)
            }
            _ => None,
        };
        let manual = !angle.corrections.is_empty();
        let mut sync = AngleSync {
            clip: clip.id,
            master: master.source,
            master_stream: master.stream,
            camera: clip.source,
            offset: stamp(0),
            drift_ppb: 0,
            confidence: 0.,
            method: if manual {
                AngleMethod::Manual
            } else if trusted.is_some() {
                AngleMethod::Timecode
            } else {
                AngleMethod::Waveform
            },
            points: vec![],
            dropped: angle.dropped.to_vec(),
            uncertain: vec![],
        };
        let mut pairs = Vec::<(i64, i64)>::new();
        if manual {
            for &point in angle.corrections {
                check()?;
                let x = ns(point.camera)?.checked_sub(base).ok_or(BAD)?;
                let y = ns(point.reference)?.checked_sub(origin).ok_or(BAD)?;
                if !(0..=len).contains(&x)
                    || !(0..=master_len).contains(&y)
                    || pairs.last().is_some_and(|&(a, b)| x <= a || y <= b)
                    || !(0.0..=1.0).contains(&point.confidence)
                {
                    return Err(BAD);
                }
                pairs.push((x, y));
                sync.points.push(point);
            }
            sync.confidence = 1.;
        } else {
            if let Some(offset) = trusted {
                sync.offset = stamp(offset);
                sync.confidence = 1.;
            }
            if let (Some(mic), Some(cam)) = (reference.waveform, angle.waveform) {
                // CC-185.02–03. Measure distributed, independent windows.
                // First find an unambiguous peak on a 1 ms grid, then refine
                // near it at 125 µs. The second peak excludes the same lobe.
                const WINDOW: i64 = 256_000_000;
                const COARSE: i64 = 1_000_000;
                const FINE: i64 = 125_000;
                const TILE: i64 = 4096;
                let (mic_in, mic_out) = available(mic, origin)?;
                let (cam_in, cam_out) = available(cam, base)?;
                let mut guide = Vec::new();
                let mut signal = Vec::new();
                let mut observations = Vec::<(i64, i64, f64)>::new();
                let mut uncertain = Vec::new();
                let first = cam_in.max(0);
                let end = cam_out.min(len);
                let count = (end.saturating_sub(first) / WINDOW).clamp(0, 11);
                let mut gaps = angle.dropped.iter().peekable();
                for i in 0..count {
                    check()?;
                    let center = first + scale(2 * i + 1, end - first, 2 * count)?;
                    let x = center - WINDOW / 2;
                    while let Some(gap) = gaps.peek() {
                        if ns(gap.end_exclusive)? > base + x {
                            break;
                        }
                        gaps.next();
                    }
                    if let Some(gap) = gaps.peek()
                        && ns(gap.start)? < base + x + WINDOW
                    {
                        continue;
                    }
                    let expected = x.saturating_add(trusted.unwrap_or(0));
                    let lower = expected.saturating_sub(radius).max(mic_in).max(0);
                    let upper = expected
                        .saturating_add(radius)
                        .min(mic_out.min(master_len).saturating_sub(WINDOW));
                    if upper < lower {
                        continue;
                    }
                    let mut target = expected;
                    let mut reliable = true;
                    let mut weight = 0.;
                    for step in [COARSE, FINE] {
                        let n = (WINDOW / step) as usize;
                        read(cam, x.checked_sub(cam_in).ok_or(BAD)?, step, n, &mut guide)?;
                        let mean = guide.iter().sum::<f64>() / n as f64;
                        let mut norm = 0.;
                        for s in &mut guide {
                            *s -= mean;
                            norm += *s * *s;
                        }
                        if norm <= f64::EPSILON {
                            reliable = false;
                            break;
                        }
                        let (left, right) = if step == COARSE {
                            (lower, upper)
                        } else {
                            (
                                (target - 2 * COARSE).max(lower),
                                target.saturating_add(2 * COARSE).min(upper),
                            )
                        };
                        let mut best = (0_f64, left);
                        let mut other = 0_f64;
                        let mut pos = left;
                        while pos <= right {
                            check()?;
                            let k = ((right - pos) / step + 1).min(TILE);
                            read(
                                mic,
                                pos.checked_sub(mic_in).ok_or(BAD)?,
                                step,
                                n + k as usize - 1,
                                &mut signal,
                            )?;
                            let mut sum = signal[..n].iter().sum::<f64>();
                            let mut power = signal[..n].iter().map(|s| s * s).sum::<f64>();
                            for (j, chunk) in signal.windows(n).enumerate() {
                                if j > 0 {
                                    let a = signal[j - 1];
                                    let b = chunk[n - 1];
                                    sum += b - a;
                                    power += b * b - a * a;
                                }
                                let var = power - sum * sum / n as f64;
                                if var <= f64::EPSILON {
                                    continue;
                                }
                                let at = pos + (j as i64) * step;
                                if !mic_gaps.is_empty() {
                                    let next = mic_gaps.partition_point(|&(_, end)| end <= at);
                                    if mic_gaps
                                        .get(next)
                                        .is_some_and(|&(start, _)| start < at + WINDOW)
                                    {
                                        continue;
                                    }
                                }
                                // Independent partial sums let LLVM vectorize
                                // the inner dot product without relaxed math.
                                let mut dot = [0_f64; 4];
                                for (a, b) in guide.chunks_exact(4).zip(chunk.chunks_exact(4)) {
                                    for k in 0..4 {
                                        dot[k] += a[k] * b[k];
                                    }
                                }
                                let score =
                                    (dot.iter().sum::<f64>().abs() / (norm * var).sqrt()).min(1.);
                                let independent = (at - best.1).abs() > 12 * COARSE;
                                if score > best.0 {
                                    if independent {
                                        other = other.max(best.0);
                                    }
                                    best = (score, at);
                                } else if independent {
                                    other = other.max(score);
                                }
                            }
                            if k < TILE {
                                break;
                            }
                            pos = pos.checked_add(k * step).ok_or(BAD)?;
                        }
                        target = best.1;
                        weight = best.0;
                        if best.0 < 0.35 || (step == COARSE && other >= best.0 * 0.90) {
                            reliable = false;
                            break;
                        }
                    }
                    if reliable {
                        observations.push((center, target - x, weight));
                    } else {
                        uncertain.push(TimeSpan {
                            start: stamp(base + x),
                            end_exclusive: stamp(base + x + WINDOW),
                        });
                    }
                }

                // CC-185.03. Median pair slope and intercept give a robust
                // starting fit. Reject displaced peaks before a centred
                // least-squares fit of lag against camera elapsed time.
                if observations.len() >= 3 {
                    let mut slopes = Vec::new();
                    for (i, &(x, y, _)) in observations.iter().enumerate() {
                        for &(u, v, _) in &observations[..i] {
                            slopes.push((i128::from(y) - i128::from(v)) as f64 / (x - u) as f64);
                        }
                    }
                    let median = |v: &mut [f64]| {
                        v.sort_unstable_by(f64::total_cmp);
                        (v[(v.len() - 1) / 2] + v[v.len() / 2]) / 2.
                    };
                    let initial = median(&mut slopes);
                    let mut offsets = observations
                        .iter()
                        .map(|&(x, y, _)| y as f64 - initial * x as f64)
                        .collect::<Vec<_>>();
                    let shift = median(&mut offsets);
                    let total = observations.len();
                    observations.retain(|&(x, y, _)| {
                        let inlier = (y as f64 - initial * x as f64 - shift).abs() <= COARSE as f64;
                        if !inlier {
                            // A displaced peak can be a cut or an unmarked
                            // dropout. Do not silently fit across it.
                            uncertain.push(TimeSpan {
                                start: stamp(base + x - WINDOW / 2),
                                end_exclusive: stamp(base + x + WINDOW / 2),
                            });
                        }
                        inlier
                    });
                    let k = observations.len();
                    if k >= 3
                        && k * 2 > total
                        && observations[k - 1].0 - observations[0].0 >= len / 3
                    {
                        let (cx, cy) = if let Some(v) = trusted {
                            (0., v as f64)
                        } else {
                            (
                                observations.iter().map(|p| p.0 as f64).sum::<f64>() / k as f64,
                                observations.iter().map(|p| p.1 as f64).sum::<f64>() / k as f64,
                            )
                        };
                        let (xx, xy) =
                            observations.iter().fold((0., 0.), |(xx, xy), &(x, y, _)| {
                                let a = x as f64 - cx;
                                (xx + a * a, xy + a * (y as f64 - cy))
                            });
                        let slope = xy / xx;
                        let bias = cy - cx * slope;
                        if slope.abs() < 1.
                            && bias.abs() < i64::MAX as f64
                            && trusted.is_none_or(|v| (shift - v as f64).abs() <= 1_000_000.)
                        {
                            sync.offset =
                                stamp(trusted.unwrap_or_else(|| bias.round_ties_even() as i64));
                            sync.drift_ppb = (slope * NS as f64).round_ties_even() as i64;
                            let mean = observations.iter().map(|p| p.2).sum::<f64>() / k as f64;
                            sync.confidence = (mean * k as f64 / total as f64).clamp(0., 1.) as f32;
                            for (x, y, w) in observations {
                                sync.points.push(AnglePoint {
                                    camera: stamp(base + x),
                                    reference: stamp(
                                        origin
                                            .checked_add(x.checked_add(y).ok_or(BAD)?)
                                            .ok_or(BAD)?,
                                    ),
                                    confidence: w as f32,
                                });
                            }
                        }
                    }
                }
                if trusted.is_none() {
                    uncertain.sort_unstable_by_key(|span| span.start.ticks);
                    sync.uncertain = uncertain;
                }
            }
            if trusted.is_none() && (sync.points.is_empty() || !sync.uncertain.is_empty()) {
                if sync.points.is_empty() {
                    sync.uncertain = vec![input];
                }
                sync.confidence = 0.;
                return Ok(SyncedAngle {
                    sync,
                    clip,
                    map: None,
                    needs_correction: true,
                });
            }
        }
        // CC-185.04. One manual pair translates. Each additional pair
        // corrects the intervening drift, with the nearest slope extended
        // to the ends. Never interpolate across a missing source span.
        let offset = sync.offset.ticks;
        let drift = sync.drift_ppb;
        let reference_at = |x: i64| -> Result<i64, Failure> {
            match pairs.as_slice() {
                [] => offset
                    .checked_add(scale(x, NS.checked_add(drift).ok_or(BAD)?, NS)?)
                    .ok_or(BAD),
                &[(a, b)] => (x - a).checked_add(b).ok_or(BAD),
                pairs => {
                    let k = pairs
                        .partition_point(|p| p.0 <= x)
                        .clamp(1, pairs.len() - 1);
                    let (a, b) = pairs[k - 1];
                    let (u, v) = pairs[k];
                    b.checked_add(scale(x - a, v - b, u - a)?).ok_or(BAD)
                }
            }
        };
        if manual {
            sync.offset = stamp(reference_at(0)?);
            let elapsed = reference_at(len)?
                .checked_sub(sync.offset.ticks)
                .ok_or(BAD)?;
            sync.drift_ppb = scale(elapsed, NS, len)?.checked_sub(NS).ok_or(BAD)?;
        }
        let sequence = |t: Timestamp| -> Result<Timestamp, Failure> {
            let x = ns(t)?.checked_sub(base).ok_or(BAD)?;
            let delta = scale(reference_at(x)?, program_len, master_len)?;
            Ok(stamp(program.checked_add(delta).ok_or(BAD)?))
        };
        clip.sequence = TimeSpan {
            start: sequence(input.start)?,
            end_exclusive: sequence(input.end_exclusive)?,
        };
        duration(clip.sequence)?;
        let mut boundaries = Vec::new();
        for p in angle.corrections {
            let t = rescale_media_ticks(ctx, p.camera, input.start.rate, Rounding::ExactOnly)
                .map_err(domain)?;
            if t.ticks > input.start.ticks && t.ticks < input.end_exclusive.ticks {
                boundaries.push(Timestamp {
                    ticks: t.ticks,
                    rate: input.start.rate,
                });
            }
        }
        let mut next = boundaries.into_iter().peekable();
        let mut segments = Vec::new();
        let mut from = input.start;
        for gap in angle
            .dropped
            .iter()
            .copied()
            .chain(std::iter::once(TimeSpan {
                start: input.end_exclusive,
                end_exclusive: input.end_exclusive,
            }))
        {
            check()?;
            while from.ticks < gap.start.ticks {
                check()?;
                while next.peek().is_some_and(|t| t.ticks <= from.ticks) {
                    next.next();
                }
                let to = next
                    .peek()
                    .copied()
                    .filter(|v| v.ticks < gap.start.ticks)
                    .unwrap_or(gap.start);
                segments.push(TimeSegment {
                    sequence: TimeSpan {
                        start: sequence(from)?,
                        end_exclusive: sequence(to)?,
                    },
                    from,
                    to,
                    knots: vec![],
                });
                from = to;
            }
            from = gap.end_exclusive;
        }
        if segments.is_empty() {
            return Err(BAD);
        }
        // CC-185.05. CC-28 validates exact native handles and half-open
        // sequence order before exposing anything to a project revision.
        let map = compile_time_map(ctx, &clip, &segments).map_err(domain)?;
        Ok(SyncedAngle {
            sync,
            clip,
            map: Some(map),
            needs_correction: false,
        })
    };
    // Use the caller's pool for independent guide searches. Timecode and
    // manual-only paths avoid a parallel dispatch and remain source-ordered.
    if cameras.len() > 1
        && reference.waveform.is_some()
        && cameras
            .iter()
            .filter(|c| c.waveform.is_some() && c.corrections.is_empty())
            .nth(1)
            .is_some()
    {
        cameras.par_iter().map(calibrate).collect()
    } else {
        cameras.iter().map(calibrate).collect()
    }
}
