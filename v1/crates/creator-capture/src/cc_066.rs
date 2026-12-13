//! CC-66 · Synchronize device clocks through pauses and reconnects
//! Assignment: planning/tickets/CC-66.md
//! Prerequisites: CC-26, CC-65

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-66.01–06. Allocate one owner per take on the capture worker. Only the
/// current fit, fractional sample position and merged pauses survive a call.
/// Append the returned records to the stream ledger as they arrive.
#[derive(Default)]
pub struct CaptureClocks {
    origin: Option<Timestamp>,
    streams: std::collections::HashMap<u32, DeviceFit>,
    pauses: Vec<Pause>,
    // One past the latest host position committed by any stream.
    published: i64,
}

#[derive(Clone, Copy)]
struct Pause {
    start: i64,
    end: i64,
    removed_before: i64,
}

struct DeviceFit {
    clock_id: u64,
    epoch: u64,
    device: Timestamp,
    host_ns: i64,
    project_ns: i64,
    pairs: std::collections::VecDeque<(i64, i64)>,
    audio: Option<SamplePhase>,
}

#[derive(Clone)]
struct SamplePhase {
    sample_rate: NonZeroU32,
    previous_frame: Vec<f32>,
    device_end: i128,
    expected_tick: Option<i64>,
    sealed: bool,
    anchor_ns: i64,
    emitted: i64,
    next: i64,
    fraction: i64,
    step: i64,
}

/// CC-66.01, .03, .05. The host stamp corresponds to the raw PTS of the
/// first sample. Supply every contiguous PCM block on an audio stream.
/// Use the adapter's resampling bound in parts per million. Other sources
/// supply no PCM. Signal packet loss even when the device PTS keeps rising.
pub struct ClockInput<'a> {
    pub take_origin: Timestamp,
    pub observed: &'a ClockObservation,
    pub clock_id: u64,
    pub discontinuity: bool,
    pub audio: Option<&'a AudioBuffer>,
    /// Flush the last fractional PCM frame at a known stream endpoint.
    /// Continuing that stream requires a reset or new clock.
    pub end_of_stream: bool,
    pub max_resample_ppm: u32,
}

/// CC-66.05. The previous endpoint is exclusive for PCM and the most
/// recent anchor for point events. The new epoch owns the resumed PTS.
pub struct ClockGap {
    pub previous_clock_id: u64,
    pub previous_device: Timestamp,
    pub previous_end: Timestamp,
    pub resumed: Timestamp,
}

/// CC-66.02–06. Times are project-relative nanoseconds, except the two
/// original stamps and the resampled PCM's sample-domain PTS. The fit uses
/// host nanoseconds relative to take_origin and device nanoseconds. Residuals
/// are measured on the uncompressed clock, before removing pauses.
pub struct AlignedCapture {
    pub stream: u32,
    pub clock_id: u64,
    pub epoch: u64,
    pub device: Timestamp,
    pub host: Timestamp,
    pub sequence: Timestamp,
    pub paused: bool,
    pub gap: Option<ClockGap>,
    pub rate: f64,
    pub offset_ns: f64,
    pub residual_ns: f64,
    pub rms_residual_ns: f64,
    pub applied_rate: f64,
    pub audio: Option<AudioBuffer>,
    pub skipped_paused_frames: usize,
}

/// CC-66 · Synchronize device clocks through pauses and reconnects
///
/// Estimate offset and drift from each device to a common monotonic clock, retaining original timestamps.
///
/// Recorded sound, webcam, cursor events and screen remain aligned across pause, resume and source loss.
///
/// # Implementation checklist
/// - [ ] `CC-66.01` Collect paired source and host time samples per clock.
/// - [ ] `CC-66.02` Fit offset and rate and track residuals over time.
/// - [ ] `CC-66.03` Correct slow audio drift with bounded resampling.
/// - [ ] `CC-66.04` Subtract the union of completed pause intervals once for every stream.
/// - [ ] `CC-66.05` Preserve raw PTS and mark gaps on resets.
/// - [ ] `CC-66.06` Recalibrate after reconnects without silently moving earlier media.
///
/// # Required behavior and failure handling
/// Inject different sample clock drifts, invalid timestamps, overlapping pause events and a device reset. Confirm stable earlier markers, no doubled pause deduction and an explicit discontinuity.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// CC-66.01–06. Feed each stream in host order. Pass newly completed
/// half-open pauses on the host clock before releasing affected samples.
/// The capture owner can repeat known pauses. A late interval that would
/// retime published media is rejected. Paused point events retain their
/// raw stamps but must not be presented. PCM excludes the paused spans.
pub fn align_capture_clocks(
    ctx: &TaskContext,
    state: &mut CaptureClocks,
    sample: ClockInput<'_>,
    pauses: &[TimeSpan],
) -> Result<AlignedCapture, Failure> {
    use std::sync::atomic::Ordering;

    const BAD: Failure = Failure::Invalid("CC-66");
    const FULL: Failure = Failure::Unavailable("CC-66");
    const CANCEL: Failure = Failure::Cancelled("CC-66");
    const NS: i64 = 1_000_000_000;
    const ONE: i64 = 1_000_000_000_000;
    const WINDOW: usize = 64;

    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(CANCEL)
        } else {
            Ok(())
        }
    };
    check()?;
    let ClockInput {
        take_origin,
        observed,
        clock_id,
        discontinuity,
        audio,
        end_of_stream,
        max_resample_ppm,
    } = sample;
    let ClockObservation {
        stream,
        device,
        host,
    } = *observed;
    // CC-26 / CC-66.01. Keep rational PTS in the result. Round only at the
    // project clock boundary. Subtract large origins before using f64.
    let round = |a: i128, b: i128| {
        let q = a.div_euclid(b);
        let r = a.rem_euclid(b) * 2;
        q + i128::from(r > b || r == b && q & 1 != 0)
    };
    let ns = |stamp: Timestamp| {
        if stamp.ticks == i64::MIN {
            return Err(BAD);
        }
        Ok(round(
            i128::from(stamp.ticks) * i128::from(stamp.rate.denominator.get()) * i128::from(NS),
            i128::from(stamp.rate.numerator.get()),
        ))
    };
    let narrow = |n: i128| i64::try_from(n).map_err(|_| BAD);
    let stamp = |ticks| Timestamp {
        ticks,
        rate: Rate {
            numerator: NonZeroU32::new(NS as u32).unwrap(),
            denominator: NonZeroU32::MIN,
        },
    };
    if take_origin.ticks < 0 || state.origin.is_some_and(|start| start != take_origin) {
        return Err(BAD);
    }
    let origin = ns(take_origin)?;
    let relative = |at: Timestamp| {
        let d = ns(at)? - origin;
        if d < 0 {
            return Err(BAD);
        }
        narrow(d)
    };
    let host_ns = relative(host)?;
    let device_ns = ns(device)?;
    let previous = state.streams.get(&stream);
    if previous.is_some_and(|last| last.host_ns >= host_ns) {
        return Err(BAD);
    }

    // CC-66.04. Store disjoint intervals with prefix sums. The common path
    // takes a binary search regardless of the duration of the take.
    let compress = |list: &[Pause], at: i64| {
        let i = list.partition_point(|p| p.start <= at);
        if i == 0 {
            return (at, false);
        }
        let p = list[i - 1];
        (
            at - p.removed_before - (at.min(p.end) - p.start),
            at < p.end,
        )
    };
    let mut revised = None;
    if !pauses.is_empty() {
        let mut merged = Vec::new();
        merged
            .try_reserve_exact(state.pauses.len().checked_add(pauses.len()).ok_or(FULL)?)
            .map_err(|_| FULL)?;
        merged.extend_from_slice(&state.pauses);
        for span in pauses {
            check()?;
            let start = relative(span.start)?;
            let end = relative(span.end_exclusive)?;
            if start >= end {
                return Err(BAD);
            }
            merged.push(Pause {
                start,
                end,
                removed_before: 0,
            });
        }
        merged.sort_unstable_by_key(|p| p.start);
        let mut len = 0;
        for i in 0..merged.len() {
            let mut next = merged[i];
            if len > 0 {
                let prev = &mut merged[len - 1];
                if next.start <= prev.end {
                    prev.end = prev.end.max(next.end);
                    continue;
                }
                next.removed_before = prev.removed_before + (prev.end - prev.start);
            }
            merged[len] = next;
            len += 1;
        }
        merged.truncate(len);
        if compress(&state.pauses, state.published).0 != compress(&merged, state.published).0 {
            return Err(BAD);
        }
        revised = Some(merged);
    }
    let cuts = revised.as_deref().unwrap_or(&state.pauses);

    // CC-66.05–06. Never extrapolate across reconnect, changed units, a
    // device counter reset, or a missing block. A stale host event was
    // rejected above and cannot reset a live fit.
    let mut reset = discontinuity;
    let mut resumed = false;
    let (host_position, paused) = compress(cuts, host_ns);
    if let Some(last) = previous {
        reset |= clock_id != last.clock_id
            || device.rate != last.device.rate
            || device.ticks <= last.device.ticks;
        if !reset
            && (last.audio.is_some() != audio.is_some()
                || last.audio.as_ref().is_some_and(|a| a.sealed))
        {
            return Err(BAD);
        }
        // Some devices suspend their counters while the application is
        // paused. A known pause can explain the clock step without loss.
        let (last_position, last_paused) = compress(cuts, last.host_ns);
        let elapsed = i128::from(host_ns - last.host_ns);
        let active = i128::from(host_position - last_position);
        let dx = device_ns - ns(last.device)?;
        let crossed = !paused && !last_paused && elapsed > active;
        resumed = crossed && (dx - active).abs() < (dx - elapsed).abs();
        if let (Some(track), Some(pcm)) = (&last.audio, audio) {
            // Whole native ticks must match even for a one-frame hole.
            // Quantized, coarser clocks can differ by up to one tick.
            let unit = (i128::from(NS) * i128::from(device.rate.denominator.get())
                + i128::from(device.rate.numerator.get())
                - 1)
                / i128::from(device.rate.numerator.get());
            let missing = device_ns - track.device_end;
            if crossed && (missing - (elapsed - active)).abs() <= unit {
                resumed = true;
            } else if track
                .expected_tick
                .map_or(missing.abs() > unit, |t| t != device.ticks)
            {
                reset = true;
            }
            reset |= track.sample_rate != pcm.sample_rate
                || track.previous_frame.len() != usize::from(pcm.channels);
        }
    }
    let prior = previous.filter(|_| !reset && !resumed);
    let epoch = match previous {
        Some(last) if reset => last.epoch.checked_add(1).ok_or(BAD)?,
        Some(last) => last.epoch,
        None => 0,
    };
    // CC-66.02. Fit host = offset + rate * device. Centre both axes at
    // the newest pair to preserve sub-frame resolution on long-running
    // clocks. Refit only this stream over a bounded recent window.
    let mut pairs = std::collections::VecDeque::new();
    pairs.try_reserve_exact(WINDOW).map_err(|_| FULL)?;
    if let Some(last) = prior {
        let dx = narrow(device_ns - ns(last.device)?)?;
        if dx <= 0 {
            return Err(BAD);
        }
        for &(x, y) in last
            .pairs
            .iter()
            .skip(usize::from(last.pairs.len() == WINDOW))
        {
            pairs.push_back((x.checked_sub(dx).ok_or(BAD)?, y));
        }
    }
    pairs.push_back((0, host_ns));
    let n = pairs.len() as f64;
    let (sx, sy) = pairs.iter().fold((0., 0.), |(a, b), &(x, y)| {
        (a + x as f64, b + (y - host_ns) as f64)
    });
    let (mx, my) = (sx / n, sy / n);
    let (xx, xy) = pairs.iter().fold((0., 0.), |(a, b), &(x, y)| {
        let u = x as f64 - mx;
        (a + u * u, b + u * ((y - host_ns) as f64 - my))
    });
    let rate = if pairs.len() == 1 { 1.0 } else { xy / xx };
    if !rate.is_finite() || rate <= 0.0 {
        return Err(BAD);
    }
    let residual_ns = rate * mx - my;
    let rms_residual_ns = (pairs
        .iter()
        .map(|&(x, y)| {
            let r = (y - host_ns) as f64 - rate * x as f64 + residual_ns;
            r * r
        })
        .sum::<f64>()
        / n)
        .sqrt();
    let offset_ns = host_ns as f64 - residual_ns - rate * device_ns as f64;
    // At an exact boundary the observed host decides inclusion. Noise
    // in the fit must not unpause a hidden frame or swallow a resume.
    let next_cut = cuts.partition_point(|cut| cut.end <= host_ns);
    let lower = if next_cut == 0 {
        0
    } else {
        cuts[next_cut - 1].end
    };
    let upper = cuts.get(next_cut).map_or(i64::MAX, |cut| cut.start);
    let fitted = if paused {
        host_ns
    } else {
        narrow(i128::from(host_ns) - residual_ns.round_ties_even() as i128)?.clamp(lower, upper - 1)
    };
    let mut project_ns = compress(cuts, fitted).0;
    if let Some(last) = previous {
        project_ns = project_ns.max(last.project_ns);
    }
    let sequence = stamp(project_ns);
    let gap = previous.filter(|_| reset).map(|last| ClockGap {
        previous_clock_id: last.clock_id,
        previous_device: last.device,
        previous_end: stamp(last.project_ns),
        resumed: sequence,
    });
    let mut applied_rate = rate;
    let mut skipped_paused_frames = 0;
    let mut published = state
        .published
        .max(fitted.max(host_ns).checked_add(1).ok_or(BAD)?);
    let mut audio_state = None;
    let corrected = if let Some(pcm) = audio {
        let channels = usize::from(pcm.channels);
        if !(1..1_000_000).contains(&max_resample_ppm)
            || pcm.pts != device
            || channels == 0
            || pcm.samples.is_empty()
            || pcm.samples.len() % channels != 0
        {
            return Err(BAD);
        }
        let frames = pcm.samples.len() / channels;
        let sr = i128::from(pcm.sample_rate.get());
        let grid = |t: i64| narrow(round(i128::from(t) * sr, i128::from(NS)));
        let mut phase = if let Some(track) = prior.and_then(|s| s.audio.as_ref()) {
            track.clone()
        } else {
            SamplePhase {
                sample_rate: pcm.sample_rate,
                previous_frame: pcm.samples[..channels].to_vec(),
                device_end: 0,
                expected_tick: None,
                sealed: false,
                anchor_ns: fitted,
                emitted: 0,
                next: grid(project_ns)?,
                fraction: 0,
                step: ONE,
            }
        };
        // CC-66.03. A bounded phase correction over one second removes
        // accumulated rounding and tracking error. Retain a fractional
        // sample across blocks, even for nonintegral device rates.
        let error = (i128::from(fitted - phase.anchor_ns) * sr
            - i128::from(phase.emitted) * i128::from(NS)) as f64
            / NS as f64
            - phase.fraction as f64 / ONE as f64;
        let bound = f64::from(max_resample_ppm) / 1e6;
        let target = (rate + error / sr as f64).clamp(1. - bound, 1. + bound);
        let step = (target * ONE as f64).round_ties_even() as i64;
        applied_rate = step as f64 / ONE as f64;
        let finish = i128::from(phase.fraction) + frames as i128 * i128::from(step);
        // The final known interval has no right neighbour. Hold its last
        // sample only to the nearest whole-frame endpoint, without
        // rounding the durations of individual packets.
        let count = if end_of_stream {
            (round(
                i128::from(phase.emitted) * i128::from(ONE) + finish,
                i128::from(ONE),
            ) - i128::from(phase.emitted))
            .max(0)
        } else {
            (finish - i128::from(step)).div_euclid(i128::from(ONE)) + 1
        };
        let start = phase.emitted;
        let limit = start.checked_add(narrow(count)?).ok_or(BAD)?;
        let count = usize::try_from(count).map_err(|_| BAD)?;
        let mut samples = Vec::new();
        samples
            .try_reserve_exact(count.checked_mul(channels).ok_or(FULL)?)
            .map_err(|_| FULL)?;
        let first = phase.next;
        let ordinal = |ns: i64| {
            ((i128::from(ns - phase.anchor_ns) * sr) + i128::from(NS) - 1)
                .div_euclid(i128::from(NS))
        };
        let mut cut = cuts.partition_point(|p| ordinal(p.end) <= i128::from(start));
        let interval = |index: usize| cuts.get(index).map(|p| (ordinal(p.start), ordinal(p.end)));
        let mut blocked = interval(cut);
        // A fractional resampling tap can straddle a pause even when
        // the output sample is outside it. Retain the exact sub-sample
        // boundaries in the same units as the phase accumulator.
        let fence = |index: usize| {
            let edge = |at: i64| i128::from(at - phase.anchor_ns) * sr * i128::from(ONE / NS);
            let low = if index == 0 {
                i128::MIN
            } else {
                edge(cuts[index - 1].end)
            };
            let high = cuts.get(index).map_or(i128::MAX, |p| edge(p.start));
            (low, high)
        };
        let mut silent = phase.previous_frame.iter().all(|x| *x == 0.);
        for batch in pcm.samples.chunks(4096) {
            check()?;
            if batch.iter().any(|x| !x.is_finite()) {
                return Err(BAD);
            }
            silent &= batch.iter().all(|x| *x == 0.);
        }
        // CC-66.03–04. A whole nominal block outside pause boundaries
        // needs one copy. Silence has the same duration and sample count
        // semantics as audible input, even at a nonintegral correction.
        let clear = blocked.is_none_or(|(from, _)| from >= i128::from(limit));
        if clear && step == ONE && phase.fraction == 0 {
            samples.extend_from_slice(&pcm.samples);
        } else if clear && silent {
            samples.resize(count * channels, 0.);
        } else if blocked.is_some_and(|(a, b)| a <= i128::from(start) && b >= i128::from(limit)) {
            skipped_paused_frames = count;
        } else {
            // Carry the previous frame and the fractional position across
            // packets. The same interpolation weight serves every channel.
            let mut bounds = fence(cut);
            let mut left = phase.previous_frame.as_slice();
            let mut emitted = start;
            let mut fraction = phase.fraction;
            let mut previous_step = phase.step;
            let last = &pcm.samples[pcm.samples.len() - channels..];
            for (i, right) in pcm
                .samples
                .chunks_exact(channels)
                .chain(std::iter::once(last))
                .enumerate()
            {
                if emitted >= limit {
                    break;
                }
                if i % 1024 == 0 {
                    check()?;
                }
                while fraction >= 0 && emitted < limit {
                    let position = i128::from(emitted);
                    while blocked.is_some_and(|(_, end)| position >= end) {
                        cut += 1;
                        blocked = interval(cut);
                        bounds = fence(cut);
                    }
                    if blocked.is_some_and(|(from, _)| position >= from) {
                        skipped_paused_frames += 1;
                    } else if fraction == 0 {
                        samples.extend_from_slice(right);
                    } else {
                        let at = position * i128::from(ONE) + i128::from(fraction);
                        let left_active = at - i128::from(previous_step) >= bounds.0;
                        let right_active = i < frames && at < bounds.1;
                        match (left_active, right_active) {
                            (true, true) => {
                                let weight = fraction as f64 / previous_step as f64;
                                for (&a, &b) in left.iter().zip(right) {
                                    samples.push(
                                        (f64::from(a) * weight + f64::from(b) * (1. - weight))
                                            as f32,
                                    );
                                }
                            }
                            (true, false) => samples.extend_from_slice(left),
                            (false, true) => samples.extend_from_slice(right),
                            (false, false) => samples.resize(samples.len() + channels, 0.),
                        }
                    }
                    emitted += 1;
                    fraction -= ONE;
                }
                fraction += step;
                previous_step = step;
                left = right;
            }
        }
        phase.emitted = limit;
        phase.fraction = narrow(finish - count as i128 * i128::from(ONE))?;
        phase.step = step;
        phase.sealed = end_of_stream;
        let ticks = frames as i128 * i128::from(device.rate.numerator.get());
        let divisor = sr * i128::from(device.rate.denominator.get());
        phase.expected_tick = if ticks % divisor == 0 {
            Some(narrow(i128::from(device.ticks) + ticks / divisor)?)
        } else {
            None
        };
        phase
            .previous_frame
            .copy_from_slice(&pcm.samples[pcm.samples.len() - channels..]);
        let written = samples.len() / channels;
        if written + skipped_paused_frames != count {
            return Err(BAD);
        }
        phase.next = first
            .checked_add(i64::try_from(written).map_err(|_| BAD)?)
            .ok_or(BAD)?;
        phase.device_end = device_ns + round(frames as i128 * i128::from(NS), sr);
        if phase.emitted > 0 {
            let latest = narrow(
                i128::from(phase.anchor_ns)
                    + round(i128::from(phase.emitted - 1) * i128::from(NS), sr),
            )?;
            published = published.max(latest.checked_add(1).ok_or(BAD)?);
        }
        project_ns = project_ns.max(narrow(round(i128::from(phase.next) * i128::from(NS), sr))?);
        audio_state = Some(phase);
        (written > 0).then_some(AudioBuffer {
            pts: Timestamp {
                ticks: first,
                rate: Rate {
                    numerator: pcm.sample_rate,
                    denominator: NonZeroU32::MIN,
                },
            },
            sample_rate: pcm.sample_rate,
            channels: pcm.channels,
            samples,
        })
    } else {
        None
    };
    // CC-66.05–06. Commit only after every input and output was checked.
    // A rejected or cancelled packet leaves the last calibration intact.
    check()?;
    if previous.is_none() {
        state.streams.try_reserve(1).map_err(|_| FULL)?;
    }
    if let Some(merged) = revised {
        state.pauses = merged;
    }
    state.origin = Some(take_origin);
    state.published = published;
    state.streams.insert(
        stream,
        DeviceFit {
            clock_id,
            epoch,
            device,
            host_ns,
            project_ns,
            pairs,
            audio: audio_state,
        },
    );
    Ok(AlignedCapture {
        stream,
        clock_id,
        epoch,
        device,
        host,
        sequence,
        paused,
        gap,
        rate,
        offset_ns,
        residual_ns,
        rms_residual_ns,
        applied_rate,
        audio: corrected,
        skipped_paused_frames,
    })
}
