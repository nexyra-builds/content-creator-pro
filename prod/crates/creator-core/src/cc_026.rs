//! CC-26 · Represent source, sequence and sample clocks exactly
//! Assignment: planning/tickets/CC-26.md
//! Prerequisites: CC-01

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-26 · Represent source, sequence and sample clocks exactly
///
/// Replace floating edit positions in creator-core with typed rates and timestamps so long and mixed-rate projects cannot accumulate rounding drift.
///
/// All workers resolve the same source frame and sample from one edit timestamp.
///
/// # Implementation checklist
/// - [ ] `CC-26.01` Create crates/creator-core/src/time.rs with checked integer ticks and reduced rational rates.
/// - [ ] `CC-26.02` Preserve each source time base and irregular presentation timestamps including duplicate pictures.
/// - [ ] `CC-26.03` Use checked wide multiplication and explicit rounding rules at display or sample conversion only.
/// - [ ] `CC-26.04` Reject zero denominators and overflow with a typed error.
///
/// # Required behavior and failure handling
/// Round-trip 30000/1001, 60 fps, variable-rate footage and 48 kHz positions through repeated splits. Verify exact boundaries and a clean overflow error.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// CC-26.01–04 · Frame and sample conversions share the same signed tie rule.
/// ```rust
/// use creator_contracts::{TaskContext, Failure, domain::{Rate, Rounding, Timestamp}};
/// use creator_core::{cc_026::rescale_media_ticks, time as t};
/// let ctx = TaskContext::default();
/// let hz = |n: u32, d: u32| Rate { numerator: n.try_into().unwrap(), denominator: d.try_into().unwrap() };
/// let exact = |ts, clock| rescale_media_ticks(&ctx, ts, clock, Rounding::ExactOnly).unwrap();
/// let base = t::TimeBase::new(1, 240_000).unwrap();
/// let point = |ticks| t::Timestamp::<t::Sequence>::new(ticks, base);
/// let mut tail = t::Span::new(point(0), point(240_000 * 3600)).unwrap();
/// for (n,d) in [(30000,1001),(60,1),(48000,1)] {
///     for i in 1..=1000 {
///         let original = Timestamp { ticks: i, rate: hz(n,d) };
///         let tick = exact(original, hz(240_000,1));
///         assert_eq!(exact(tick, original.rate).ticks,i);
///     }
/// }
/// for i in 1..=1000 {
///     let edge = point(i * 8008);
///     let (left,right) = tail.split_at(edge).unwrap();
///     assert!(!left.contains(edge).unwrap() && right.contains(edge).unwrap());
///     assert_eq!(left.end(),right.start());
///     tail=right;
/// }
/// for (x,expected) in [(-5,-2),(-3,-2),(-1,0),(1,0),(3,2),(5,2)] {
///     let at = Timestamp {ticks:x,rate:hz(120,1)};
///     let sink = rescale_media_ticks(&ctx,at,hz(60,1),Rounding::NearestEven).unwrap();
///     assert_eq!(sink.ticks,expected);
///     assert_eq!(point(x*2000).nearest_frame(t::Rate::new(60,1).unwrap()).unwrap().ticks(),expected);
///     let half = t::Timestamp::<t::Sequence>::new(x,t::TimeBase::new(1,96000).unwrap());
///     assert_eq!(half.nearest_sample(t::Rate::new(48000,1).unwrap()).unwrap().ticks(),expected);
/// }
/// let preroll=Timestamp{ticks:-1,rate:hz(120,1)};
/// assert_eq!(rescale_media_ticks(&ctx,preroll,hz(60,1),Rounding::Floor).unwrap().ticks,-1);
/// assert_eq!(rescale_media_ticks(&ctx,preroll,hz(60,1),Rounding::Ceiling).unwrap().ticks,0);
/// assert!(matches!(rescale_media_ticks(&ctx,preroll,hz(60,1),Rounding::ExactOnly),
///     Err(Failure::Invalid("CC-26"))));
/// let vfr = t::PresentationIndex::new(base,vec![-20,0,1701,1701,6400]).unwrap();
/// let pts = |x| t::Timestamp::<t::Source>::new(x,base);
/// assert_eq!(vfr.at_or_before(pts(1701)).unwrap(),Some(3));
/// assert_eq!(vfr.ordinals(t::Span::new(pts(1701),pts(6400)).unwrap()).unwrap(),2..4);
/// assert_eq!(t::Rate::new(60,0),Err(t::TimeError::ZeroDenominator));
/// assert!(matches!(rescale_media_ticks(&ctx,Timestamp{ticks:i64::MAX,rate:hz(1,1)},
///     hz(48000,1),Rounding::ExactOnly),Err(Failure::Invalid("CC-26"))));
/// assert_eq!(point(900000).nearest_sample(t::Rate::new(48000,1).unwrap()).unwrap().ticks(),180000);
/// assert_eq!(point(900000).nearest_frame(t::Rate::new(60,1).unwrap()).unwrap().ticks(),225);
/// ```
pub fn rescale_media_ticks(
    ctx: &TaskContext,
    timestamp: Timestamp,
    target: Rate,
    rounding: Rounding,
) -> Result<Timestamp, Failure> {
    const INVALID: Failure = Failure::Invalid("CC-26");
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-26"));
    }

    // CC-26.01–02. The input is one actual PTS. Never derive it from a
    // picture ordinal or pass through an intermediate frame or sample clock.
    let source = crate::time::Rate::new(
        timestamp.rate.numerator.get(),
        timestamp.rate.denominator.get(),
    )
    .map_err(|_| INVALID)?;
    let destination = crate::time::Rate::new(target.numerator.get(), target.denominator.get())
        .map_err(|_| INVALID)?;
    // CC-26.01, .03. Delegate exact edits and nearest output ticks to the
    // same typed clock paths used by the frame and sample boundaries.
    let stamp =
        crate::time::Timestamp::<crate::time::Sequence>::new(timestamp.ticks, source.time_base());
    let (sn, sd) = source.parts();
    let (tn, td) = destination.parts();

    let ticks = match rounding {
        Rounding::ExactOnly => stamp
            .rebase(destination.time_base())
            .map_err(|_| INVALID)?
            .ticks(),
        Rounding::NearestEven => stamp
            .nearest_frame(destination)
            .map_err(|_| INVALID)?
            .ticks(),
        Rounding::Floor | Rounding::Ceiling => {
            // CC-26.03–04. Directed rounding never goes through a rounded
            // display timestamp. Euclidean division handles negative preroll.
            let numerator = i128::from(timestamp.ticks)
                .checked_mul(i128::from(sd))
                .and_then(|x| x.checked_mul(i128::from(tn)))
                .ok_or(INVALID)?;
            let denominator = i128::from(sn).checked_mul(i128::from(td)).ok_or(INVALID)?;
            let lower = numerator.div_euclid(denominator);
            let up =
                matches!(rounding, Rounding::Ceiling) && numerator.rem_euclid(denominator) != 0;
            i64::try_from(lower.checked_add(i128::from(up)).ok_or(INVALID)?).map_err(|_| INVALID)?
        }
    };
    Ok(Timestamp {
        ticks,
        rate: Rate {
            numerator: NonZeroU32::new(tn).ok_or(INVALID)?,
            denominator: NonZeroU32::new(td).ok_or(INVALID)?,
        },
    })
}
