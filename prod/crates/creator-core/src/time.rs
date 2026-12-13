//! CC-26. Exact media clocks. A position is a signed tick count in a
//! positive rational time base. Negative PTS and preroll remain representable.
//! No floating-point value, nominal frame rate or rounded sample index is
//! fed back into edit decisions. Source-to-sequence mapping belongs to CC-28.

use std::{fmt, marker::PhantomData, num::NonZeroU32, ops::Range};

/// CC-26 / CC-27. Failures carry no media names or other project details.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeError {
    ZeroDenominator,
    ZeroRate,
    Overflow,
    InexactTick,
    MixedBases,
    EmptyOrReversedRange,
    NotInterior,
    UnorderedPts,
}

impl fmt::Display for TimeError {
    /// CC-26. Distinguish invalid inputs from loss of precision.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ZeroDenominator => "the clock denominator is zero",
            Self::ZeroRate => "the clock rate must be positive",
            Self::Overflow => "media position exceeds its integer representation",
            Self::InexactTick => "the target clock has no exact tick at this position",
            Self::MixedBases => "convert both positions to a common time base first",
            Self::EmptyOrReversedRange => "the end must be later than the start",
            Self::NotInterior => "a split must be strictly inside the range",
            Self::UnorderedPts => "expected presentation order, not decode order",
        })
    }
}
impl std::error::Error for TimeError {}

/// CC-26. Ticks per second, always positive and in lowest terms.
/// For example, 30000/1001 is a rate, not a rounded decimal frame count.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rate {
    numerator: NonZeroU32,
    denominator: NonZeroU32,
}

impl Rate {
    /// CC-26. Validate first to keep zero out of division and GCD operations.
    pub fn new(numerator: u32, denominator: u32) -> Result<Self, TimeError> {
        if denominator == 0 {
            return Err(TimeError::ZeroDenominator);
        }
        if numerator == 0 {
            return Err(TimeError::ZeroRate);
        }
        let (mut a, mut b) = (numerator, denominator);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        Ok(Self {
            numerator: NonZeroU32::new(numerator / a).ok_or(TimeError::ZeroRate)?,
            denominator: NonZeroU32::new(denominator / a).ok_or(TimeError::ZeroDenominator)?,
        })
    }

    /// CC-26. Return the reduced rate without conversion to floating point.
    pub const fn parts(self) -> (u32, u32) {
        (self.numerator.get(), self.denominator.get())
    }

    /// CC-26. A tick's duration in seconds is the reciprocal of its rate.
    pub const fn time_base(self) -> TimeBase {
        TimeBase {
            numerator: self.denominator,
            denominator: self.numerator,
        }
    }
}

/// CC-26. Seconds per tick, separate from the nominal video frame rate.
/// Use a stream's declared time base when importing its PTS.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TimeBase {
    numerator: NonZeroU32,
    denominator: NonZeroU32,
}

impl TimeBase {
    /// CC-26. Keep the stream's tick duration, normalizing equivalent fractions.
    pub fn new(numerator: u32, denominator: u32) -> Result<Self, TimeError> {
        let reduced = Rate::new(numerator, denominator)?;
        Ok(Self {
            numerator: reduced.numerator,
            denominator: reduced.denominator,
        })
    }

    /// CC-26. Return seconds per tick as a pair for project serialization.
    pub const fn parts(self) -> (u32, u32) {
        (self.numerator.get(), self.denominator.get())
    }

    /// CC-26. Return the clock rate corresponding to this unit.
    pub const fn rate(self) -> Rate {
        Rate {
            numerator: self.denominator,
            denominator: self.numerator,
        }
    }
}

/// CC-26. Original media presentation time, scoped by the caller to a stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Source;
/// CC-26. Editable program time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Sequence;
/// CC-26. Rendered audio position.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Sample;
/// CC-26. Display or delivery frame number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Frame;

/// CC-26. Domain typing prevents accidentally mixing source and sequence ticks.
/// Equality includes the time base. Rebase explicitly before comparing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Timestamp<D> {
    ticks: i64,
    base: TimeBase,
    domain: PhantomData<D>,
}

impl<D: Copy> Timestamp<D> {
    /// CC-26. Every signed tick is valid given an already checked base.
    pub const fn new(ticks: i64, base: TimeBase) -> Self {
        Self {
            ticks,
            base,
            domain: PhantomData,
        }
    }

    /// CC-26. Raw signed ticks, including negative PTS.
    pub const fn ticks(self) -> i64 {
        self.ticks
    }

    /// CC-26. The exact unit of this timestamp.
    pub const fn time_base(self) -> TimeBase {
        self.base
    }

    /// CC-26. Apply an offset in this clock without wrapping.
    pub fn checked_add_ticks(self, offset: i64) -> Result<Self, TimeError> {
        Ok(Self::new(
            self.ticks.checked_add(offset).ok_or(TimeError::Overflow)?,
            self.base,
        ))
    }

    /// CC-26. Signed distance in a single tick unit.
    pub fn checked_delta(self, from: Self) -> Result<i64, TimeError> {
        if self.base != from.base {
            return Err(TimeError::MixedBases);
        }
        self.ticks
            .checked_sub(from.ticks)
            .ok_or(TimeError::Overflow)
    }

    /// CC-26. Compute ticks × source time base ÷ target time base, exactly.
    /// i64 times two u32 factors fits in i128 even at the signed minimum.
    fn fraction_in(self, target: TimeBase) -> Result<(i128, i128), TimeError> {
        let (sn, sd) = self.base.parts();
        let (tn, td) = target.parts();
        let numerator = i128::from(self.ticks)
            .checked_mul(i128::from(sn))
            .and_then(|v| v.checked_mul(i128::from(td)))
            .ok_or(TimeError::Overflow)?;
        let denominator = i128::from(sd)
            .checked_mul(i128::from(tn))
            .ok_or(TimeError::Overflow)?;
        Ok((numerator, denominator))
    }

    /// CC-26. Refuse to quantize an edit. Keep the original position if a
    /// different time base cannot represent it exactly.
    pub fn rebase(self, target: TimeBase) -> Result<Self, TimeError> {
        let (n, d) = self.fraction_in(target)?;
        if n % d != 0 {
            return Err(TimeError::InexactTick);
        }
        let ticks = i64::try_from(n / d).map_err(|_| TimeError::Overflow)?;
        Ok(Self::new(ticks, target))
    }
}

impl Timestamp<Sequence> {
    /// CC-26. Quantize once, only at an output boundary. Use nearest integer
    /// with ties to even, as required by the shared NearestEven policy.
    fn boundary<T: Copy>(self, rate: Rate) -> Result<Timestamp<T>, TimeError> {
        let target = rate.time_base();
        let (n, d) = self.fraction_in(target)?;
        let remainder = (n % d).abs();
        let whole = n / d;
        // CC-26.03. Truncation moves toward zero on both sides of the origin.
        // At an exact half only an odd whole part moves to the next even tick.
        let move_out = remainder > d - remainder || (remainder == d - remainder && whole % 2 != 0);
        let q = whole
            .checked_add(if move_out { n.signum() } else { 0 })
            .ok_or(TimeError::Overflow)?;
        Ok(Timestamp::new(
            i64::try_from(q).map_err(|_| TimeError::Overflow)?,
            target,
        ))
    }

    /// CC-26. Resolve a display or output frame using the exact output rate.
    pub fn nearest_frame(self, fps: Rate) -> Result<Timestamp<Frame>, TimeError> {
        self.boundary(fps)
    }

    /// CC-26. Resolve a sample from the original edit position, never via a frame.
    pub fn nearest_sample(self, hz: Rate) -> Result<Timestamp<Sample>, TimeError> {
        self.boundary(hz)
    }
}

/// CC-26 / CC-27. A half-open interval in a single time base.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span<D> {
    start: Timestamp<D>,
    end: Timestamp<D>,
}

impl<D: Copy> Span<D> {
    /// CC-26. Reject empty spans, backwards spans and mixed tick units.
    pub fn new(start: Timestamp<D>, end: Timestamp<D>) -> Result<Self, TimeError> {
        if start.base != end.base {
            return Err(TimeError::MixedBases);
        }
        if start.ticks >= end.ticks {
            return Err(TimeError::EmptyOrReversedRange);
        }
        Ok(Self { start, end })
    }

    /// CC-26. The included first tick.
    pub const fn start(self) -> Timestamp<D> {
        self.start
    }

    /// CC-26. The excluded end tick.
    pub const fn end(self) -> Timestamp<D> {
        self.end
    }

    /// CC-26. A span across the entire i64 range can require u64 ticks.
    pub fn duration_ticks(self) -> u64 {
        self.end.ticks.abs_diff(self.start.ticks)
    }

    /// CC-27. At a cut, only the right span owns the boundary event.
    pub fn contains(self, position: Timestamp<D>) -> Result<bool, TimeError> {
        if position.base != self.start.base {
            return Err(TimeError::MixedBases);
        }
        Ok((self.start.ticks..self.end.ticks).contains(&position.ticks))
    }

    /// CC-26 / CC-27. Give the exact same timestamp to both halves. No rounding.
    pub fn split_at(self, at: Timestamp<D>) -> Result<(Self, Self), TimeError> {
        if !self.contains(at)? || at.ticks == self.start.ticks {
            return Err(TimeError::NotInterior);
        }
        Ok((Self::new(self.start, at)?, Self::new(at, self.end)?))
    }
}

/// CC-26. One stream's presentation order. Equal timestamps retain their
/// distinct ordinal positions. Reorder by PTS before constructing if needed.
#[derive(Clone, Debug)]
pub struct PresentationIndex {
    base: TimeBase,
    pts: Vec<i64>,
}

impl PresentationIndex {
    /// CC-26. Never reconstruct presentation time from a frame count or FPS.
    pub fn new(base: TimeBase, pts: Vec<i64>) -> Result<Self, TimeError> {
        if pts.windows(2).any(|w| w[0] > w[1]) {
            return Err(TimeError::UnorderedPts);
        }
        Ok(Self { base, pts })
    }

    /// CC-26. Recover the original time for any retained picture ordinal.
    pub fn timestamp(&self, ordinal: usize) -> Option<Timestamp<Source>> {
        self.pts
            .get(ordinal)
            .map(|&ticks| Timestamp::new(ticks, self.base))
    }

    /// CC-26. Use the last picture at or before a query, preferring the last
    /// ordinal among ties. The caller applies any source out-point first.
    pub fn at_or_before(&self, at: Timestamp<Source>) -> Result<Option<usize>, TimeError> {
        if at.base != self.base {
            return Err(TimeError::MixedBases);
        }
        Ok(self.pts.partition_point(|&p| p <= at.ticks).checked_sub(1))
    }

    /// CC-26 / CC-27. Include every duplicate at the in-point and none at
    /// the out-point. Returned indices address the original presentation order.
    pub fn ordinals(&self, span: Span<Source>) -> Result<Range<usize>, TimeError> {
        if span.start.base != self.base {
            return Err(TimeError::MixedBases);
        }
        Ok(self.pts.partition_point(|&p| p < span.start.ticks)
            ..self.pts.partition_point(|&p| p < span.end.ticks))
    }
}
