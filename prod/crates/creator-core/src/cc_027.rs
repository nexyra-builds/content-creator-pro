//! CC-27 · Identify media separately from timeline occurrences
//! Assignment: planning/tickets/CC-27.md
//! Prerequisites: CC-26

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-27 · Identify media separately from timeline occurrences
///
/// Define immutable source identity, stream identity and separate IDs for each edit instance with sorted half-open spans.
///
/// A source can appear repeatedly without duplicating a cut-boundary event or losing its distinct edits.
///
/// # Implementation checklist
/// - [ ] `CC-27.01` Assign persistent asset and clip-instance IDs.
/// - [ ] `CC-27.02` Index each occurrence by source and sequence.
/// - [ ] `CC-27.03` Enforce valid sorted start-inclusive and end-exclusive intervals per lane.
/// - [ ] `CC-27.04` Resolve events at a shared boundary to the right span exactly once.
/// - [ ] `CC-27.05` Preserve source handles through split and reorder.
///
/// # Required behavior and failure handling
/// Use the same source three times, split on a click and reorder the occurrences. Verify each occurrence retains its own pointer association and reject invalid spans.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// CC-27.01–05. Clip IDs are independent of the source digest. On a
/// split, an event exactly at the cut is owned only by the right piece.
/// The source / stream / sequence index is built over the complete frozen
/// collection by CC-39.01 and queried for each CC-38 request.
///
/// ```rust
/// use creator_contracts::{TaskContext,Failure,domain::*};
/// use creator_core::cc_027::register_media_occurrence as register;
/// use creator_core::time::{Span,Source,Timestamp as Tick,TimeBase};
/// let ctx = TaskContext::default();
/// let rate = Rate { numerator: 48000.try_into().unwrap(), denominator: NonZeroU32::MIN };
/// let s = MediaSource { display_name: None, id:SourceId([3;32]), original:FileRecord {
///     path:"clip.mov".into(), bytes:128, sha256:[3;32] }, sampled_sha256:None, metadata:None,
///     streams:vec![StreamDescriptor{ index:7, codec:"h264".into(), device:None,
///         geometry:None, time_base:rate }] };
/// let at = |ticks| Timestamp { ticks,rate };
/// let span = |a,b| TimeSpan { start:at(a), end_exclusive:at(b) };
/// let mut copies: Vec<_> = (0..3).map(|i|register(&ctx,&s,span(400,1200),at(i*800)).unwrap()).collect();
/// let ids: std::collections::BTreeSet<_> = copies.iter().map(|c| c.id.0).collect();
/// assert_eq!(ids.len(),3);
/// assert!(ids.iter().all(|id| ((id >> 76) & 15) == 8 && ((id >> 62) & 3) == 2));
/// assert!(copies.iter().all(|c| c.source == s.id && c.stream == 7));
/// let base = TimeBase::new(1,48000).unwrap();
/// let tick = |i| Tick::<Source>::new(i,base);
/// let (a,b) = Span::new(tick(400),tick(1200)).unwrap().split_at(tick(800)).unwrap();
/// assert!(!a.contains(tick(800)).unwrap() && b.contains(tick(800)).unwrap());
/// let anchor = copies[1].id;
/// copies[1].original = span(a.start().ticks(),a.end().ticks());
/// copies[1].sequence = span(800,1200);
/// let right = register(&ctx,&s,span(b.start().ticks(),b.end().ticks()),at(1200)).unwrap();
/// let pointer = Attachment {policy: Default::default(),child:ClipId(1),parent:Some(right.id),offset:at(0)};
/// copies.push(right);
/// copies.reverse();
/// assert!(pointer.parent==Some(copies[0].id) && copies[0].original==span(800,1200));
/// assert!(copies[2].id==anchor && copies[2].original==span(400,800));
/// assert!(matches!(register(&ctx,&s,span(1,1),at(0)),Err(Failure::Invalid("CC-27"))));
/// assert!(matches!(register(&ctx,&s,span(2,1),at(0)),Err(Failure::Invalid("CC-27"))));
/// ```
pub fn register_media_occurrence(
    ctx: &TaskContext,
    source: &MediaSource,
    source_span: TimeSpan,
    at: Timestamp,
) -> Result<Occurrence, Failure> {
    use crate::time;
    use std::{
        hash::{BuildHasher, RandomState},
        sync::atomic::Ordering,
    };

    const INVALID: Failure = Failure::Invalid("CC-27");
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-27"));
    }
    let clock = |rate: Rate| {
        time::Rate::new(rate.numerator.get(), rate.denominator.get()).map_err(|_| INVALID)
    };
    // CC-27.03–05. Preserve the original handles and their half-open
    // boundary. Equivalent unreduced rates name the same source clock.
    let start = source_span.start;
    let end = source_span.end_exclusive;
    let source_rate = clock(start.rate)?;
    let original = time::Span::<time::Source>::new(
        time::Timestamp::new(start.ticks, source_rate.time_base()),
        time::Timestamp::new(end.ticks, clock(end.rate)?.time_base()),
    )
    .map_err(|_| INVALID)?;

    // CC-27.01–02. The span must identify exactly one stream. A track's
    // native index can differ from its position in the descriptor list.
    let mut matching = None;
    let mut indices = std::collections::BTreeSet::new();
    for descriptor in &source.streams {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-27"));
        }
        if !indices.insert(descriptor.index) {
            return Err(INVALID);
        }
        if clock(descriptor.time_base)? == source_rate {
            if matching.is_some() {
                return Err(Failure::Unavailable("CC-27"));
            }
            matching = Some(descriptor.index);
        }
    }
    let stream = matching.ok_or(INVALID)?;

    // CC-26 / CC-27. Initial placement is at original speed. Reduce the
    // duration in sequence ticks before adding it. If fractional, subdivide
    // each sequence tick just enough to represent both edges exactly.
    let (sn, sd) = source_rate.parts();
    let (qn, qd) = clock(at.rate)?.parts();
    let duration = u128::from(original.duration_ticks())
        .checked_mul(u128::from(sd))
        .and_then(|v| v.checked_mul(u128::from(qn)))
        .ok_or(INVALID)?;
    let divisor = u128::from(sn).checked_mul(u128::from(qd)).ok_or(INVALID)?;
    let gcd = |mut a: u128, mut b: u128| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    let common = gcd(duration, divisor);
    let scale = divisor / common;
    let cancel = gcd(scale, u128::from(qd));
    let numerator = u128::from(qn).checked_mul(scale / cancel).ok_or(INVALID)?;
    let denominator = u128::from(qd) / cancel;
    let rate = Rate {
        numerator: NonZeroU32::try_from(u32::try_from(numerator).map_err(|_| INVALID)?)
            .map_err(|_| INVALID)?,
        denominator: NonZeroU32::try_from(u32::try_from(denominator).map_err(|_| INVALID)?)
            .map_err(|_| INVALID)?,
    };
    let first = i128::from(at.ticks)
        .checked_mul(i128::try_from(scale).map_err(|_| INVALID)?)
        .ok_or(INVALID)?;
    let last = first
        .checked_add(i128::try_from(duration / common).map_err(|_| INVALID)?)
        .ok_or(INVALID)?;
    let sequence = TimeSpan {
        start: Timestamp {
            ticks: i64::try_from(first).map_err(|_| INVALID)?,
            rate,
        },
        end_exclusive: Timestamp {
            ticks: i64::try_from(last).map_err(|_| INVALID)?,
            rate,
        },
    };

    // CC-27.01. Generate the identity only at registration. Replaying the
    // same stream at the same position gets a separate ID. Moves retain
    // the stored ID, independent of timestamps and the original file path.
    let seed = RandomState::new();
    let high = seed.hash_one((source.id.0, stream, 0_u8));
    let low = seed.hash_one((source.id.0, stream, 1_u8));
    // CC-27.01. Encode the two keyed stream hashes as a custom UUIDv8.
    // Keep the existing u128 wire representation and do not reissue
    // stored IDs on load. The full source digest authenticates the media.
    let hash = (u128::from(high) << 64) | u128::from(low);
    let guid = (hash & !(0xf_u128 << 76 | 3_u128 << 62)) | (8_u128 << 76) | (2_u128 << 62);
    Ok(Occurrence {
        id: ClipId(guid),
        source: source.id,
        stream,
        original: source_span,
        sequence,
    })
}
