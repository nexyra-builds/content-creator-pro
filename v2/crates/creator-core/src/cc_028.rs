//! CC-28 · Map source events through constant and variable retiming
//! Assignment: planning/tickets/CC-28.md
//! Prerequisites: CC-27

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-28.01–06. Picture requests use sequence time, all anchors use source time.
#[derive(Clone, Copy)]
pub enum MapQuery {
    Picture(Timestamp),
    /// A marker bound to a specific picture PTS. In reverse it fires on
    /// entry to that picture, not when travel reaches its low edge.
    PictureMarker(Timestamp),
    /// A source-time event. Like speech and effects it follows continuous
    /// source time even if its timestamp happens to equal a picture PTS.
    Marker(Timestamp),
    Speech(Timestamp),
    Effect(Timestamp, EffectDuration),
}

/// CC-28.06. Output is the default timing policy. Source opts in to retiming.
#[derive(Clone, Copy)]
pub enum EffectDuration {
    Output(Timestamp),
    Source(Timestamp),
}

/// CC-28.03–05. A held picture is silent. Reversed speech requires review
/// and must never be presented as an automatically aligned transcript.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Playback {
    Forward,
    SilentHold,
    Reverse,
    ReverseSpeechReview,
}

/// CC-28.01–06. Segment is the index in the returned chronological map.
/// Picture ordinals refer to the supplied presentation-order index.
pub struct Placement {
    pub query: usize,
    pub segment: usize,
    pub sequence: Timestamp,
    pub source: Timestamp,
    pub ordinal: Option<usize>,
    pub playback: Playback,
    pub duration: Option<Timestamp>,
}

/// CC-28.01–06. Compile and evaluate a batch in one pass. Supply original
/// picture PTS in source ticks, including ties. Only Picture and PictureMarker
/// need that index. Continuous events keep their own time base. Each inverse
/// query is resolved directly at the requested sink rate (e.g. 60 or 48000).
/// Results replace the destination only on success, in query then replay order.
pub struct Projections<'a> {
    pub pts: &'a [i64],
    pub sink: Rate,
    pub queries: &'a [MapQuery],
    pub results: &'a mut Vec<Placement>,
}

/// CC-28.01. Accept the existing borrowed segment list or that same list
/// paired with a projection batch. Project snapshots need no event buffers.
pub trait MapInput: Sized {
    const PARTS: fn(&mut Self) -> (&[TimeSegment], Option<Projections<'_>>);
}
impl<T: ?Sized + AsRef<[TimeSegment]>> MapInput for &T {
    const PARTS: fn(&mut Self) -> (&[TimeSegment], Option<Projections<'_>>) =
        |segments| ((*segments).as_ref(), None);
}
impl<T: ?Sized + AsRef<[TimeSegment]>> MapInput for (&T, Projections<'_>) {
    const PARTS: fn(&mut Self) -> (&[TimeSegment], Option<Projections<'_>>) =
        |(segments, batch)| {
            (
                (*segments).as_ref(),
                Some(Projections {
                    pts: batch.pts,
                    sink: batch.sink,
                    queries: batch.queries,
                    results: &mut *batch.results,
                }),
            )
        };
}

/// CC-28 · Map source events through constant and variable retiming
///
/// Compile source and sequence ranges into bidirectional time maps shared by picture, speech and effects.
///
/// Cuts, speed changes, replay, freeze and reverse place all retained events at predictable positions.
///
/// # Implementation checklist
/// - [ ] `CC-28.01` Translate both directions with exact segment offsets and rates.
/// - [ ] `CC-28.02` Integrate speed ramps and resolve inverse positions per occurrence.
/// - [ ] `CC-28.03` Sample one held frame without division by zero.
/// - [ ] `CC-28.04` Traverse reverse PTS with correct endpoint exclusion.
/// - [ ] `CC-28.05` Define marker and speech handling during holds, reverse and replay.
/// - [ ] `CC-28.06` Preserve output-relative effect durations unless source-relative timing was chosen.
///
/// # Required behavior and failure handling
/// Run the nine-second edit. Source 6.5 s must land at 3.75 s, frame 225 and sample 180000. Check a 36-frame pulse and a removed anchor, then replay, reverse and freeze without duplicates.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// CC-28.02. Empty knots mean affine timing. Ramp knots are ordered
/// (absolute sequence time, source duration travelled per sequence second)
/// pairs, including both edges. Speed magnitude varies linearly between
/// keys, direction comes from the source edges. Its integral must agree
/// exactly with the source span. A flat zero interval needs a separate hold.
pub fn compile_time_map(
    ctx: &TaskContext,
    clip: &Occurrence,
    mut input: impl MapInput,
) -> Result<TimeMap, Failure> {
    use std::sync::atomic::Ordering;
    const INVALID: Failure = Failure::Invalid("CC-28");
    const UNAVAILABLE: Failure = Failure::Unavailable("CC-28");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-28"))
        } else {
            Ok(())
        }
    };
    check()?;
    let (segments, batch) = (<_ as MapInput>::PARTS)(&mut input);
    let exact = |value: Timestamp, rate: Rate| {
        if value.rate == rate && rate.denominator.get() == 1 {
            return Ok(value);
        }
        crate::cc_026::rescale_media_ticks(ctx, value, rate, Rounding::ExactOnly).map_err(
            |failure| match failure {
                Failure::Cancelled(_) => Failure::Cancelled("CC-28"),
                _ => INVALID,
            },
        )
    };
    let source_clock = clip.original.start.rate;
    let source_in = clip.original.start.ticks;
    let source_out = exact(clip.original.end_exclusive, source_clock)?.ticks;
    let sequence_in = clip.sequence.start;
    let sequence_out = exact(clip.sequence.end_exclusive, sequence_in.rate)?;
    if source_in >= source_out || sequence_in.ticks >= sequence_out.ticks || segments.is_empty() {
        return Err(INVALID);
    }

    // CC-28.01. A piece can have a finer clock than the clip bounds.
    // Each cross product is bounded by 2^63 * (2^32 - 1)^2 < 2^127.
    let compare = |a: Timestamp, b: Timestamp| {
        if a.rate == b.rate {
            return a.ticks.cmp(&b.ticks);
        }
        let left = i128::from(a.ticks)
            * i128::from(a.rate.denominator.get())
            * i128::from(b.rate.numerator.get());
        let right = i128::from(b.ticks)
            * i128::from(b.rate.denominator.get())
            * i128::from(a.rate.numerator.get());
        left.cmp(&right)
    };

    // CC-28.01–02. Reduced fractions retain sub-tick distances at speed
    // keys. Cross-cancel before multiplying, including for NTSC clocks.
    type Fraction = (i128, i128);
    let gcd = |mut a: i128, mut b: i128| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    let reduced = |n: i128, d: i128| -> Result<Fraction, Failure> {
        if d <= 0 || n == i128::MIN {
            return Err(INVALID);
        }
        if d == 1 || n == 0 {
            return Ok((n, 1));
        }
        let g = gcd(n.abs(), d);
        Ok((n / g, d / g))
    };
    let mul = |(a, b): Fraction, (c, d): Fraction| {
        let (a, d) = reduced(a, d)?;
        let (c, b) = reduced(c, b)?;
        reduced(
            a.checked_mul(c).ok_or(INVALID)?,
            b.checked_mul(d).ok_or(INVALID)?,
        )
    };
    let add = |(a, b): Fraction, (c, d): Fraction| {
        if b == d {
            return reduced(a.checked_add(c).ok_or(INVALID)?, b);
        }
        let g = gcd(b, d);
        let n = a
            .checked_mul(d / g)
            .and_then(|v| v.checked_add(c.checked_mul(b / g)?))
            .ok_or(INVALID)?;
        reduced(n, b.checked_mul(d / g).ok_or(INVALID)?)
    };
    let scale = |value: Fraction, from: Rate, to: Rate| {
        if from == to {
            return Ok(value);
        }
        mul(
            value,
            (
                i128::from(from.denominator.get()) * i128::from(to.numerator.get()),
                i128::from(from.numerator.get()) * i128::from(to.denominator.get()),
            ),
        )
    };
    let ticks = |at: Timestamp, to: Rate| scale((i128::from(at.ticks), 1), at.rate, to);
    let delta = |a: i64, b: i64| i128::from(a) - i128::from(b);
    let mut compiled = Vec::new();
    compiled
        .try_reserve_exact(segments.len())
        .map_err(|_| UNAVAILABLE)?;
    for segment in segments {
        check()?;
        let start = exact(segment.sequence.start, segment.sequence.start.rate)?;
        let end_exclusive = exact(segment.sequence.end_exclusive, start.rate)?;
        if compare(start, sequence_in).is_lt()
            || start.ticks >= end_exclusive.ticks
            || compare(end_exclusive, sequence_out).is_gt()
        {
            return Err(INVALID);
        }
        let from = exact(segment.from, source_clock)?;
        let to = exact(segment.to, source_clock)?;
        let low = from.ticks.min(to.ticks);
        let high = from.ticks.max(to.ticks);
        if low < source_in || high > source_out || low == source_out {
            return Err(INVALID);
        }

        let mut knots: Vec<(Timestamp, Timestamp)> = Vec::new();
        knots
            .try_reserve_exact(segment.knots.len())
            .map_err(|_| UNAVAILABLE)?;
        for &(at, speed) in &segment.knots {
            check()?;
            let at = exact(at, start.rate)?;
            if low == high || at.ticks > end_exclusive.ticks || speed.ticks < 0 {
                return Err(INVALID);
            }
            if let Some(&(last, previous)) = knots.last() {
                if at.ticks <= last.ticks || (previous.ticks == 0 && speed.ticks == 0) {
                    return Err(INVALID);
                }
            } else if at.ticks != start.ticks {
                return Err(INVALID);
            }
            knots.push((at, speed));
        }
        if knots.last().is_some_and(|(at, _)| *at != end_exclusive) {
            return Err(INVALID);
        }
        compiled.push(TimeSegment {
            sequence: TimeSpan {
                start,
                end_exclusive,
            },
            from,
            to,
            knots,
        });
    }
    compiled.sort_unstable_by(|a, b| compare(a.sequence.start, b.sequence.start));
    if compiled
        .windows(2)
        .any(|pair| compare(pair[0].sequence.end_exclusive, pair[1].sequence.start).is_gt())
    {
        return Err(INVALID);
    }

    // CC-28.02. Prefix integral and instantaneous speed in source ticks
    // per sequence tick. Index only curved segments, even on long timelines.
    let mut curves = std::collections::BTreeMap::new();
    for (index, s) in compiled
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.knots.is_empty())
    {
        let rate = s.sequence.start.rate;
        let mut keys: Vec<(i64, Fraction, Fraction)> = Vec::new();
        keys.try_reserve_exact(s.knots.len())
            .map_err(|_| UNAVAILABLE)?;
        let mut area = (0, 1);
        for &(at, speed) in &s.knots {
            check()?;
            let velocity = mul(
                ticks(speed, source_clock)?,
                (
                    i128::from(rate.denominator.get()),
                    i128::from(rate.numerator.get()),
                ),
            )?;
            if let Some(&(previous, v, _)) = keys.last() {
                area = add(
                    area,
                    mul(add(v, velocity)?, (delta(at.ticks, previous), 2))?,
                )?;
            }
            keys.push((at.ticks, velocity, area));
        }
        if area != (delta(s.to.ticks, s.from.ticks).abs(), 1) {
            return Err(INVALID);
        }
        if batch.is_some() {
            curves.insert(index, keys);
        }
    }

    if let Some(Projections {
        pts,
        sink,
        queries,
        results,
    }) = batch
    {
        // CC-28.01–04. Evaluate the integral at a rational sequence
        // coordinate, never by stepping frame-to-frame or rounding keys.
        let travelled = |index: usize, pos: Fraction| -> Result<Fraction, Failure> {
            let s = &compiled[index];
            let span = s.sequence;
            let distance = delta(s.to.ticks, s.from.ticks).abs();
            let elapsed = add(pos, (-i128::from(span.start.ticks), 1))?;
            let length = delta(span.end_exclusive.ticks, span.start.ticks);
            if elapsed.0 <= 0 {
                return Ok((0, 1));
            }
            if elapsed.0 / elapsed.1 >= length {
                return Ok((distance, 1));
            }
            let Some(keys) = curves.get(&index) else {
                if elapsed.1 == 1
                    && let Some(n) = elapsed.0.checked_mul(distance)
                {
                    return Ok((n, length));
                }
                return mul(elapsed, (distance, length));
            };
            let floor = pos.0.div_euclid(pos.1);
            let k = keys.partition_point(|&(t, _, _)| i128::from(t) <= floor);
            let (left, v, area) = keys[k - 1];
            let (right, w, _) = keys[k];
            let x = add(pos, (-i128::from(left), 1))?;
            let slope = mul(add(w, (-v.0, v.1))?, (1, delta(right, left)))?;
            let average = add(v, mul(mul(slope, x)?, (1, 2))?)?;
            add(area, mul(average, x)?)
        };
        // CC-28.01–02. A ramp inverse need not be rational. Compare its
        // integral against the anchor on the actual sink grid, including
        // half-ticks, so nearest-even is applied exactly once.
        let inverse = |index: usize, target: Fraction| -> Result<i64, Failure> {
            let s = &compiled[index];
            let span = s.sequence;
            let rate = span.start.rate;
            let distance = delta(s.to.ticks, s.from.ticks).abs();
            let round = |(n, d): Fraction| {
                let floor = n.div_euclid(d);
                let rest = n.rem_euclid(d);
                let up = rest > d - rest || (rest == d - rest && floor % 2 != 0);
                i64::try_from(floor + i128::from(up)).map_err(|_| INVALID)
            };
            if s.knots.is_empty() {
                let offset = mul(
                    target,
                    (delta(span.end_exclusive.ticks, span.start.ticks), distance),
                )?;
                return round(scale(
                    add((i128::from(span.start.ticks), 1), offset)?,
                    rate,
                    sink,
                )?);
            }
            let first = ticks(span.start, sink)?;
            let last = ticks(span.end_exclusive, sink)?;
            if target.0 == 0 {
                return round(first);
            }
            if target == (distance, 1) {
                return round(last);
            }
            let mut lo =
                i128::from(i64::try_from(first.0.div_euclid(first.1)).map_err(|_| INVALID)?);
            let mut hi =
                i128::from(i64::try_from(-(-last.0).div_euclid(last.1)).map_err(|_| INVALID)?);
            let probe = |p| {
                let (n, d) = travelled(index, scale(p, sink, rate)?)?;
                if target.1 == 1 {
                    return Ok::<_, Failure>(n.cmp(&target.0.checked_mul(d).ok_or(INVALID)?));
                }
                Ok(add((n, d), (-target.0, target.1))?.0.cmp(&0))
            };
            while hi - lo > 1 {
                let mid = lo + (hi - lo) / 2;
                if probe((mid, 1))?.is_lt() {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let side = probe((lo + hi, 2))?;
            i64::try_from(if side.is_lt() || (side.is_eq() && lo % 2 != 0) {
                hi
            } else {
                lo
            })
            .map_err(|_| INVALID)
        };
        // CC-28.03–04. A single VFR picture can span several adjoining
        // speed pieces. Index each uninterrupted pass once, breaking at
        // cuts, gaps, holds, direction changes and replay boundaries.
        let mut runs = Vec::new();
        runs.try_reserve_exact(compiled.len())
            .map_err(|_| UNAVAILABLE)?;
        let mut first = 0;
        for (last, s) in compiled.iter().enumerate() {
            check()?;
            let direction = s.to.ticks.cmp(&s.from.ticks);
            if !direction.is_eq()
                && compiled.get(last + 1).is_some_and(|next| {
                    s.to == next.from
                        && next.to.ticks.cmp(&next.from.ticks) == direction
                        && compare(s.sequence.end_exclusive, next.sequence.start).is_eq()
                })
            {
                continue;
            }
            runs.resize(last + 1, (first, last));
            first = last + 1;
        }
        let mut staged = Vec::new();
        let mut anchors = Vec::new();
        staged
            .try_reserve_exact(queries.len())
            .map_err(|_| UNAVAILABLE)?;
        for (i, pair) in pts.windows(2).enumerate() {
            if i % 4096 == 0 {
                check()?;
            }
            if pair[0] > pair[1] {
                return Err(INVALID);
            }
        }
        for (query, &request) in queries.iter().enumerate() {
            check()?;
            let at = match request {
                MapQuery::Picture(at) => at,
                MapQuery::PictureMarker(at)
                | MapQuery::Marker(at)
                | MapQuery::Speech(at)
                | MapQuery::Effect(at, _) => {
                    if let MapQuery::Effect(
                        _,
                        EffectDuration::Output(d) | EffectDuration::Source(d),
                    ) = request
                        && d.ticks <= 0
                    {
                        return Err(INVALID);
                    }
                    anchors.try_reserve(1).map_err(|_| UNAVAILABLE)?;
                    anchors.push((at, query));
                    continue;
                }
            };
            let Some(index) = compiled
                .partition_point(|s| !compare(s.sequence.start, at).is_gt())
                .checked_sub(1)
            else {
                continue;
            };
            let s = &compiled[index];
            if !compare(at, s.sequence.end_exclusive).is_lt() {
                continue;
            }
            let (n, d) = travelled(index, ticks(at, s.sequence.start.rate)?)?;
            // A reversed frame owns its high edge and excludes its low
            // edge in travel order. At an exact edge take the preceding
            // distinct PTS. Tied pictures resolve to the last ordinal.
            let reverse = s.from.ticks > s.to.ticks;
            let held = s.from.ticks == s.to.ticks;
            let limit = if reverse {
                i128::from(s.from.ticks) - 1 - n / d
            } else {
                i128::from(s.from.ticks) + n / d
            };
            let ordinal = pts
                .partition_point(|&p| i128::from(p) <= limit)
                .checked_sub(1)
                .ok_or(INVALID)?;
            let source = Timestamp {
                ticks: pts[ordinal],
                rate: s.from.rate,
            };
            let (first, last) = runs[index];
            let retained_low = if reverse {
                compiled[last].to.ticks
            } else {
                compiled[first].from.ticks
            };
            if source.ticks < source_in || (!held && source.ticks < retained_low) {
                return Err(INVALID);
            }
            staged.push(Placement {
                query,
                segment: index,
                sequence: at,
                source,
                ordinal: Some(ordinal),
                playback: if held {
                    Playback::SilentHold
                } else if reverse {
                    Playback::Reverse
                } else {
                    Playback::Forward
                },
                duration: None,
            });
        }
        // CC-28.05. A hold samples only, never re-firing a marker,
        // pulse or word. Cuts discard anchors; replay maps each retained
        // anchor once per pass. Index only queried anchors, not every tick.
        anchors.sort_unstable_by(|a, b| compare(a.0, b.0).then(a.1.cmp(&b.1)));
        for (index, s) in compiled.iter().enumerate() {
            check()?;
            if anchors.is_empty() {
                break;
            }
            let reverse = s.from.ticks > s.to.ticks;
            let (low, high) = if reverse {
                (s.to, s.from)
            } else {
                (s.from, s.to)
            };
            let begin = anchors.partition_point(|&(p, _)| compare(p, low).is_lt());
            let end = anchors.partition_point(|&(p, _)| compare(p, high).is_lt());
            for &(source, query) in &anchors[begin..end] {
                check()?;
                let request = queries[query];
                // A word, pointer or effect need not land on a picture
                // tick. Retain its own clock until conversion at the sink.
                let point = ticks(source, source_clock)?;
                let (first, last) = runs[index];
                let ordinal = if matches!(request, MapQuery::PictureMarker(_)) {
                    let p = exact(source, source_clock)?.ticks;
                    Some(
                        pts.partition_point(|&v| v <= p)
                            .checked_sub(1)
                            .filter(|&k| pts[k] == p)
                            .ok_or(INVALID)?,
                    )
                } else {
                    None
                };
                let (owner, offset) = if reverse {
                    if let Some(k) = ordinal {
                        // The picture can start in an earlier speed piece.
                        // Its upper edge is the next distinct PTS or the
                        // high end of this continuous reverse pass.
                        let high = compiled[first].from.ticks;
                        let upper = pts.get(k + 1).copied().unwrap_or(high).min(high);
                        let owner = first
                            + compiled[first..=index]
                                .partition_point(|piece| piece.to.ticks >= upper);
                        (owner, (delta(compiled[owner].from.ticks, upper), 1))
                    } else if point == (i128::from(low.ticks), 1) && index < last {
                        // A continuous event exactly on an internal change
                        // of speed belongs to the right sequence piece.
                        (index + 1, (0, 1))
                    } else {
                        (
                            index,
                            add((i128::from(high.ticks), 1), (-point.0, point.1))?,
                        )
                    }
                } else {
                    (index, add(point, (-i128::from(low.ticks), 1))?)
                };
                let mut position = inverse(owner, offset)?;
                if reverse {
                    // The low source edge is included but the sequence end
                    // is excluded. Keep a rounded event inside this pass.
                    let (n, d) = ticks(compiled[last].sequence.end_exclusive, sink)?;
                    let final_tick = -(-n).div_euclid(d) - 1;
                    position =
                        i64::try_from(i128::from(position).min(final_tick)).map_err(|_| INVALID)?;
                }
                let sequence = Timestamp {
                    ticks: position,
                    rate: sink,
                };
                let duration = match request {
                    MapQuery::Effect(_, EffectDuration::Output(d)) => Some(d),
                    MapQuery::Effect(_, EffectDuration::Source(d)) => {
                        // CC-28.06. Follow adjoining speed changes, never
                        // carry an effect across a cut or into a replay.
                        let mut remaining = add(offset, ticks(d, source_clock)?)?;
                        let mut at = owner;
                        let stop = loop {
                            check()?;
                            let current = &compiled[at];
                            let len = delta(current.to.ticks, current.from.ticks).abs();
                            if remaining.0 / remaining.1 < len || remaining == (len, 1) {
                                break inverse(at, remaining)?;
                            }
                            if at == last {
                                break inverse(at, (len, 1))?;
                            }
                            remaining = add(remaining, (-len, 1))?;
                            at += 1;
                        };
                        Some(Timestamp {
                            ticks: stop.checked_sub(sequence.ticks).ok_or(INVALID)?,
                            rate: sink,
                        })
                    }
                    _ => None,
                };
                staged.try_reserve(1).map_err(|_| UNAVAILABLE)?;
                staged.push(Placement {
                    query,
                    segment: owner,
                    sequence,
                    source,
                    ordinal,
                    playback: if !reverse {
                        Playback::Forward
                    } else if matches!(request, MapQuery::Speech(_)) {
                        Playback::ReverseSpeechReview
                    } else {
                        Playback::Reverse
                    },
                    duration,
                });
            }
        }
        if !anchors.is_empty() {
            staged.sort_unstable_by_key(|hit| (hit.query, hit.segment));
        }
        check()?;
        *results = staged;
    } else {
        check()?;
    }
    Ok(TimeMap {
        clip: clip.id,
        segments: compiled,
    })
}
