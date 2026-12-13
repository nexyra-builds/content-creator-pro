//! CC-59 · Measure native frame pacing and editing latency
//! Assignment: planning/tickets/CC-59.md
//! Prerequisites: CC-44, CC-52, CC-54, CC-58

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-59 · Measure native frame pacing and editing latency
///
/// A responsive interface requires traceable measurements on real hosts during media activity.
///
/// The team can diagnose slow input, stale scrubbing, stalls and audio starvation by host and backend.
///
/// # Implementation checklist
/// - [ ] `CC-59.01` Trace input, update, queue, submit, actual present and first correct decoded frame separately.
/// - [ ] `CC-59.02` Validate presentation with platform traces or high-speed capture.
/// - [ ] `CC-59.03` Collect cold and warm release runs, three sessions per machine and at least 1,000 interactions for each p99 report.
/// - [ ] `CC-59.04` Check proposed SSD startup ≤2 s cold and ≤1 s warm, input p95 ≤50 ms, update p95 ≤2 ms and common edit feedback ≤50 ms.
/// - [ ] `CC-59.05` Check 60 Hz p95 ≤16.7 ms and p99 ≤33.3 ms plus optional 120 Hz target 8.3 ms.
/// - [ ] `CC-59.06` Measure correct cached and uncached scrub targets of 100 and 300 ms and stalls over 100 ms.
/// - [ ] `CC-59.07` Publish raw traces, dropped frames and audio underruns per CPU and accelerated host.
///
/// # Required behavior and failure handling
/// Drag, scrub and animate during simultaneous export and speech work. Repeat with software drawing and projects exceeding the 1,000-object benchmark. Leave failed budgets visibly open.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
///
/// CC-59.01, .03–05. Submit one host, backend, action and thermal/startup
/// group at a time on a reporting worker. Only presentation observations
/// count as interactions. Processing time cannot substitute for presentation.
/// Misses here count the same population. Keep dropped and unpresented
/// frames in the raw trace for CC-59.07.
///
/// ```rust
/// use creator_contracts::{Failure, TaskContext, domain::FrameTiming};
/// use creator_ui::cc_059::summarize_ui_latency;
/// use std::{time::Duration, sync::atomic::Ordering};
/// let ctx = TaskContext::default();
/// let ms = Duration::from_millis;
/// let mut frames: Vec<_> = (1..=1000).rev().map(|i| FrameTiming {
///     processing: ms(1), input_to_present: Some(ms(i)), missed_deadline: i > 950,
/// }).collect();
/// frames.insert(0, FrameTiming { processing: ms(9999), input_to_present: None,
///     missed_deadline: true });
/// assert!(matches!(summarize_ui_latency(&ctx, &frames[..1000]), Err(Failure::Unavailable("CC-59"))));
/// let s = summarize_ui_latency(&ctx, &frames).unwrap();
/// assert_eq!((s.samples,s.missed,s.p50,s.p95,s.p99),(1000,50,ms(500),ms(950),ms(990)));
/// frames.push(FrameTiming {processing: ms(1), input_to_present: Some(ms(1000)),
///     missed_deadline: true});
/// let s = summarize_ui_latency(&ctx, &frames).unwrap();
/// assert_eq!((s.samples,s.missed,s.p50,s.p95,s.p99),(1001,51,ms(501),ms(951),ms(991)));
/// ctx.cancelled.store(true, Ordering::Release);
/// assert!(matches!(summarize_ui_latency(&ctx, &frames), Err(Failure::Cancelled("CC-59"))));
/// ```
pub fn summarize_ui_latency(
    ctx: &TaskContext,
    frames: &[FrameTiming],
) -> Result<LatencySummary, Failure> {
    use std::sync::atomic::Ordering;
    const UNAVAILABLE: Failure = Failure::Unavailable("CC-59");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-59"))
        } else {
            Ok(())
        }
    };
    check()?;
    // The return type always includes p99. Refuse undersized cohorts.
    if frames.len() < 1_000 {
        return Err(UNAVAILABLE);
    }
    let mut presented = Vec::new();
    let mut missed = 0u64;
    for frame in frames {
        check()?;
        if let Some(elapsed) = frame.input_to_present {
            presented.try_reserve(1).map_err(|_| UNAVAILABLE)?;
            presented.push(elapsed);
            missed += u64::from(frame.missed_deadline);
        }
    }
    let n = presented.len();
    if n < 1_000 {
        return Err(UNAVAILABLE);
    }
    // Nearest rank in integer time. Partition just the remaining upper
    // tail for each successive percentile and leave the input untouched.
    let rank = |p: u128| (n as u128 * p).div_ceil(100) as usize - 1;
    let (a, b, c) = (rank(50), rank(95), rank(99));
    let (_, p50, upper) = presented.select_nth_unstable(a);
    check()?;
    let (_, p95, tail) = upper.select_nth_unstable(b - a - 1);
    check()?;
    let (_, p99, _) = tail.select_nth_unstable(c - b - 1);
    check()?;
    Ok(LatencySummary {
        samples: n as u64,
        missed,
        p50: *p50,
        p95: *p95,
        p99: *p99,
    })
}
