//! CC-40 · Synchronize transport, bounded playback and scrubbing
//! Assignment: planning/tickets/CC-40.md
//! Prerequisites: CC-39

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-40 · Synchronize transport, bounded playback and scrubbing
///
/// Drive the native viewer from the shared media clock and reject stale seeks during rapid navigation.
///
/// Playback begins and ends at the selected range, showing the correct frame and matching sound on every qualified input format.
///
/// # Implementation checklist
/// - [ ] `CC-40.01` Use the measured audio-device clock for playback and an explicit timeline clock for silent footage.
/// - [ ] `CC-40.02` Implement play, pause, mute, previous/next, scrubbing, fullscreen and current/total time.
/// - [ ] `CC-40.03` Separate viewer magnification and pan from video transforms.
/// - [ ] `CC-40.04` Flush superseded audio and frames on generation changes.
/// - [ ] `CC-40.05` Stop at the exclusive range end and update playhead immediately.
/// - [ ] `CC-40.06` Report buffering, missing or unsupported media without backward jumps.
///
/// # Required behavior and failure handling
/// Scrub backward through a queued seek, switch to a silent clip and play a short selection. Verify no stale sound, out-of-order frame, leaked next-range content or dependence on UI animation timing.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// CC-40.01–02, .04–06. On the transport owner, supply the generation
/// captured with each observation or command. The clock is an absolute
/// sequence timestamp. For audio its rate is the device sample rate and
/// the second value is measured output latency in sample frames. For
/// silent footage use the explicit timeline clock and None. QueueFull
/// reports buffering. The returned fault preserves the reason for the UI.
///
/// Supply only this transport's pending preview requests and ready pairs.
/// Keep delivery requests separate. Changing the selection or source is
/// a seek, including at the same position. Limit CC-38 requests to the
/// selection and use the returned generation for both picture and sound.
/// The exclusive end is a stopped cursor position, never a frame to play.
/// The position rate defines the grid. Use a common exact grid for the
/// selection and seek targets. One step is one grid tick.
///
/// ```rust
/// use creator_contracts::{Failure, TaskContext, domain::{Rate, Timestamp, Transport, TransportAction::*}};
/// use creator_ipc::{Fault, render::*};
/// use creator_media::cc_040::advance_transport;
/// let advance = |ctx: &TaskContext, state: &Transport, t, action| {
///     advance_transport(ctx, state, Ok((t, None)), action, state.generation, None,
///         &mut Default::default(), &mut Default::default()).map(|(s, _)| s)
/// };
/// let ctx = TaskContext::default();
/// let nz = |n: u32| std::num::NonZeroU32::new(n).unwrap();
/// let at = |ticks, n, d| Timestamp { ticks, rate: Rate { numerator: nz(n), denominator: nz(d) } };
/// let audio = |ticks| at(ticks, 48000, 1);
/// let idle = Transport { generation: 7, playing: false, position: at(0, 60, 1) };
/// let playing = advance(&ctx, &idle, audio(48000), Play).unwrap();
/// assert!(playing.playing && playing.position == idle.position);
/// let moving = advance(&ctx, &playing, audio(2399), Play).unwrap();
/// assert_eq!((moving.position.ticks, moving.generation), (2, 7));
/// let late = advance(&ctx, &moving, at(1, 30000, 1001), Play).unwrap();
/// assert_eq!(late.position.ticks, 2);
/// let seek = advance(&ctx, &late, audio(2400), Seek(audio(800))).unwrap();
/// assert_eq!((seek.position.ticks, seek.generation, seek.playing), (1, 8, true));
/// let mut request = RenderRequest { project_digest: [1; 32], sequence_id: 1,
///     ticks_per_second: nz(60), start_tick: 1, end_tick: 2, layout_id: 1,
///     source_policy: SourcePolicy::Original, quality: Quality::Preview,
///     output_profile: 1, seek_generation: seek.generation };
/// let mut frame = VideoResult { seek_generation: seek.generation, pts: 1,
///     duration_ticks: nz(1), width: nz(1), height: nz(1), stride_bytes: 4,
///     pixel_format: PixelFormat::Rgba8, alpha: AlphaMode::Opaque, pixels: Box::new([0; 4]),
///     color: ColorTags { primaries: 1, transfer: 1, matrix: 1, full_range: false } };
/// let mut sound = AudioResult { seek_generation: seek.generation, first_sample: 1599,
///     sample_rate: nz(48000), channel_layout: Box::new([1,2]), role_id: 1,
///     samples: Box::new([0.25,0.25]) };
/// assert!(frame.validate(&request).is_ok() && sound.validate(&request).is_ok());
/// // A second seek to the same interval still supersedes the queued pair.
/// let again = advance(&ctx, &seek, audio(2800), Seek(seek.position)).unwrap();
/// request.seek_generation = again.generation;
/// assert_eq!(frame.validate(&request), Err(Fault::StaleRequest));
/// assert_eq!(sound.validate(&request), Err(Fault::StaleRequest));
/// frame.seek_generation = again.generation;
/// sound.seek_generation = again.generation;
/// frame.pts = request.end_tick;
/// sound.first_sample = 1600;
/// assert_eq!(frame.validate(&request), Err(Fault::InvalidInput));
/// assert_eq!(sound.validate(&request), Err(Fault::InvalidInput));
/// // Switch to an explicit 90 kHz silent timeline. Its controller pauses
/// // at the exclusive end of the short selection.
/// let silent = advance(&ctx, &again, at(2999, 90000, 1), Play).unwrap();
/// assert_eq!(silent.position.ticks, 1);
/// let stopped = advance(&ctx, &silent, at(3000, 90000, 1), Pause).unwrap();
/// assert!(!stopped.playing && stopped.position.ticks == request.end_tick);
/// let held = advance(&ctx, &stopped, audio(48000), Pause).unwrap();
/// assert_eq!((held.position.ticks, held.generation), (2, stopped.generation));
/// let back = advance(&ctx, &stopped, audio(48000), Step(-1)).unwrap();
/// assert_eq!((back.position.ticks, back.generation), (1, stopped.generation + 1));
/// let next = advance(&ctx, &back, audio(0), Step(1)).unwrap();
/// assert!(!next.playing && next.position == stopped.position);
/// let preroll = advance(&ctx, &next, audio(0), Seek(audio(-800))).unwrap();
/// assert_eq!((preroll.position.ticks, preroll.playing), (-1, false));
/// let invalid = Some(Failure::Invalid("CC-40"));
/// assert_eq!(advance(&ctx, &next, audio(0), Seek(audio(1))).err(), invalid);
/// let end = Transport { generation: 1, playing: false, position: at(i64::MAX, 60, 1) };
/// assert_eq!(advance(&ctx, &end, audio(0), Step(1)).err(), invalid);
/// let last = Transport { generation: u64::MAX, ..idle };
/// assert_eq!(advance(&ctx, &last, audio(0), Seek(audio(0))).err(), invalid);
/// ctx.cancelled.store(true, std::sync::atomic::Ordering::Release);
/// assert_eq!(advance(&ctx, &next, audio(0), Play).err(), Some(Failure::Cancelled("CC-40")));
/// ```
///
/// CC-40.01, .04–06. Scrub while a decode is in flight, hold on pressure,
/// reject a late device clock and switch from device to silent playback.
/// ```rust
/// use creator_contracts::{TaskContext, Failure, domain::{Rate, TimeSpan, Timestamp, Transport, TransportAction::*}};
/// use creator_ipc::{Envelope, Fault, PROTOCOL_VERSION, Request, WorkerKind, queue, render::*};
/// use creator_media::cc_040::advance_transport as advance;
/// use std::{collections::VecDeque, sync::Arc, time::{Duration, Instant}};
/// let ctx = TaskContext::default();
/// let at = |ticks, n: u32| Timestamp { ticks,
///     rate: Rate { numerator:n.try_into().unwrap(), denominator:1.try_into().unwrap() } };
/// let device = |n| Ok((at(n, 48000), Some(240)));
/// let silent = |n| Ok((at(n, 90000), None));
/// let span = Some(TimeSpan {start:at(800,48000), end_exclusive:at(6000,90000)});
/// let initial = Transport { generation: 6, playing: false, position: at(0,60) };
/// let mut jobs = VecDeque::new();
/// let mut frames = VecDeque::new();
/// let (s, _) = advance(&ctx,&initial,device(9000),Play,6,span,&mut jobs,&mut frames).unwrap();
/// assert_eq!((s.playing,s.position.ticks,s.generation),(true,1,7));
/// let (s, _) = advance(&ctx,&s,device(2639),Play,7,span,&mut jobs,&mut frames).unwrap();
/// assert_eq!(s.position.ticks,2);
/// let (s, _) = advance(&ctx,&s,device(2640),Play,7,span,&mut jobs,&mut frames).unwrap();
/// assert_eq!(s.position.ticks,3);
/// let env = Envelope { protocol: PROTOCOL_VERSION, worker:WorkerKind::Render,
///     project_id:1, revision:1, job_id:1, lease_id:1, worker_generation:1 };
/// let (tx, rx) = queue::bounded(env.worker, 2.try_into().unwrap());
/// let packet = RenderRequest {project_digest:[1;32],sequence_id:1,ticks_per_second:60.try_into().unwrap(),
///     start_tick:3,end_tick:4,layout_id:1,source_policy:SourcePolicy::Original,quality:Quality::Preview,
///     output_profile:1,seek_generation:7};
/// let submit = || tx.submit(Request {envelope:env,payload:packet.clone()},
///     Instant::now()+Duration::from_secs(10)).unwrap();
/// let pair = Arc::new((None,Some(AudioResult { seek_generation:7,first_sample:2400,
///     sample_rate:48000.try_into().unwrap(),channel_layout:Box::new([1,2]),role_id:1,
///     samples:Box::new([0.25,0.25]) })));
/// jobs.push_back(submit());
/// rx.try_recv().unwrap().finish(env,Ok(pair.clone())).unwrap();
/// jobs.push_back(submit());
/// let working = rx.try_recv().unwrap();
/// frames.push_back(pair.clone());
/// let (s, issue) = advance(&ctx,&s,Err(Fault::QueueFull),Play,7,span,&mut jobs,&mut frames).unwrap();
/// assert_eq!((s.position.ticks,s.playing,issue,jobs.len()),(3,true,Some(Fault::QueueFull),2));
/// let empty = Some(TimeSpan { start:s.position, end_exclusive:s.position });
/// assert!(matches!(advance(&ctx,&s,silent(0),Play,7,empty,&mut jobs,&mut frames),
///     Err(Failure::Invalid("CC-40"))));
/// assert_eq!((jobs.len(),frames.len()),(2,1));
/// let (s, _) = advance(&ctx,&s,device(5000),Seek(at(1,60)),7,span,&mut jobs,&mut frames).unwrap();
/// assert_eq!((s.generation,s.position.ticks),(8,1));
/// assert!(jobs.is_empty() && frames.is_empty() && Arc::strong_count(&pair)==1);
/// assert!(matches!(working.begin(env),Err(Fault::Cancelled)));
/// let (s, late) = advance(&ctx,&s,device(5000),Play,7,span,&mut jobs,&mut frames).unwrap();
/// assert_eq!((s.position.ticks,s.playing,late),(1,true,Some(Fault::StaleRequest)));
/// let (s, late) = advance(&ctx,&s,Err(Fault::StaleRequest),Play,8,span,&mut jobs,&mut frames).unwrap();
/// assert_eq!((s.position.ticks,s.playing,s.generation,late),(1,true,8,Some(Fault::StaleRequest)));
/// let (s, _) = advance(&ctx,&s,silent(5999),Play,8,span,&mut jobs,&mut frames).unwrap();
/// assert_eq!(s.position.ticks,3);
/// let (s, _) = advance(&ctx,&s,silent(6000),Play,8,span,&mut jobs,&mut frames).unwrap();
/// assert_eq!((s.position.ticks,s.generation,s.playing),(4,9,false));
/// let (s, _) = advance(&ctx,&s,silent(9999),Play,8,span,&mut jobs,&mut frames).unwrap();
/// assert!(!s.playing && s.position.ticks==4);
/// let (s, _) = advance(&ctx,&s,silent(0),Step(-99),9,span,&mut jobs,&mut frames).unwrap();
/// assert_eq!(s.position.ticks,1);
/// for fault in [Fault::MissingGrant,Fault::Unsupported] {
///     let (held, reason) = advance(&ctx,&s,Err(fault),Play,10,span,&mut jobs,&mut frames).unwrap();
///     assert!(!held.playing && held.position == s.position && reason == Some(fault));
/// }
/// // Replay 1,000 scrubs on a 30000/1001 grid whose endpoints use a
/// // different exact base. Late device ticks cannot reposition a fresh seek.
/// let grid = Rate { numerator:30000.try_into().unwrap(), denominator:1001.try_into().unwrap() };
/// let fps = |ticks| Timestamp{ticks,rate:grid};
/// let span = Some(TimeSpan{start:at(3003,90000),end_exclusive:at(12012,90000)});
/// let mut state = Transport{generation:1,playing:true,position:fps(1)};
/// for n in 0..1000 {
///     let old = state.generation;
///     let wanted = fps(3-n%3);
///     (state,_) = advance(&ctx,&state,device(0),Seek(wanted),old,span,&mut jobs,&mut frames).unwrap();
///     let (next,why) = advance(&ctx,&state,device(i64::MAX),Play,old,span,&mut jobs,&mut frames).unwrap();
///     assert!(next.playing && next.position==wanted && why==Some(Fault::StaleRequest));
/// }
/// let (stop,_) = advance(&ctx,&state,Ok((at(i64::MAX,1),None)),Play,
///     state.generation,span,&mut jobs,&mut frames).unwrap();
/// assert!(!stop.playing && stop.position==fps(4));
/// ```
pub fn advance_transport(
    ctx: &TaskContext,
    transport: &Transport,
    clock: Result<(Timestamp, Option<u32>), creator_ipc::Fault>,
    request: TransportAction,
    generation: u64,
    selection: Option<TimeSpan>,
    pending: &mut std::collections::VecDeque<
        creator_ipc::queue::Pending<
            std::sync::Arc<(
                Option<creator_ipc::render::VideoResult>,
                Option<creator_ipc::render::AudioResult>,
            )>,
        >,
    >,
    ready: &mut std::collections::VecDeque<
        std::sync::Arc<(
            Option<creator_ipc::render::VideoResult>,
            Option<creator_ipc::render::AudioResult>,
        )>,
    >,
) -> Result<(Transport, Option<creator_ipc::Fault>), Failure> {
    use creator_core::cc_026::rescale_media_ticks;
    use creator_ipc::Fault;
    use std::sync::atomic::Ordering;

    const INVALID: Failure = Failure::Invalid("CC-40");
    const CANCELLED: Failure = Failure::Cancelled("CC-40");
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(CANCELLED);
    }

    // CC-40.04. A late Play tick must not restart a stopped selection,
    // and a late media failure must not flush a newer seek.
    if generation != transport.generation
        || (matches!(request, TransportAction::Play) && matches!(clock, Err(Fault::StaleRequest)))
    {
        return Ok((
            Transport {
                position: transport.position,
                playing: transport.playing,
                generation: transport.generation,
            },
            Some(Fault::StaleRequest),
        ));
    }
    let mut position = transport.position;
    let rate = position.rate;
    let ticks = |stamp, rounding| {
        rescale_media_ticks(ctx, stamp, rate, rounding)
            .map(|value| value.ticks)
            .map_err(|error| match error {
                Failure::Cancelled(_) => CANCELLED,
                _ => INVALID,
            })
    };
    let bounds = if let Some(range) = selection {
        let start = ticks(range.start, Rounding::ExactOnly)?;
        let end = ticks(range.end_exclusive, Rounding::ExactOnly)?;
        if end <= start {
            return Err(INVALID);
        }
        Some((start, end))
    } else {
        None
    };
    // CC-40.01. Both cross products fit in i128 (i64 × u32 × u32).
    // Compare before conversion so a tardy clock past the out point stops
    // exactly there even if the unbounded conversion would overflow.
    let compare = |stamp: Timestamp, anchor: i64| {
        let sample = i128::from(stamp.ticks)
            * i128::from(stamp.rate.denominator.get())
            * i128::from(rate.numerator.get());
        let anchor = i128::from(anchor)
            * i128::from(rate.denominator.get())
            * i128::from(stamp.rate.numerator.get());
        sample.cmp(&anchor)
    };
    let mut issue = None;
    let (mut playing, mut invalidate) = match request {
        TransportAction::Play | TransportAction::Pause => {
            let mut play = matches!(request, TransportAction::Play);
            let mut flush = transport.playing && !play;
            match clock {
                Err(fault) => {
                    issue = Some(fault);
                    // CC-40.06. Keep the last visible anchor and queued
                    // work while buffering. Missing or unsupported media
                    // cannot feed the device again without a fresh request.
                    if fault != Fault::QueueFull {
                        play = false;
                        flush = true;
                    }
                }
                Ok((mut sample, latency)) if transport.playing => {
                    if let Some(delay) = latency {
                        sample.ticks = sample.ticks.checked_sub(i64::from(delay)).ok_or(INVALID)?;
                    }
                    if let Some((_, end)) = bounds
                        && !compare(sample, end).is_lt()
                    {
                        position.ticks = end;
                    } else if compare(sample, position.ticks).is_gt() {
                        position.ticks = ticks(sample, Rounding::Floor)?;
                    }
                }
                Ok(_) => {}
            }
            (play, flush)
        }
        TransportAction::Seek(target) => {
            // CC-40.02, .05. Unavailable old media cannot block navigation.
            position.ticks = match bounds {
                Some((start, _)) if compare(target, start).is_le() => start,
                Some((_, end)) if compare(target, end).is_ge() => end,
                _ => ticks(target, Rounding::ExactOnly)?,
            };
            (transport.playing, true)
        }
        TransportAction::Step(delta) => {
            // CC-40.02. Step from the displayed position and hold it,
            // independent of any in-flight audio sample.
            let target = i128::from(position.ticks) + i128::from(delta);
            position.ticks = match bounds {
                Some((start, end)) => target.clamp(i128::from(start), i128::from(end)) as i64,
                None => i64::try_from(target).map_err(|_| INVALID)?,
            };
            (false, true)
        }
    };

    if let Some((start, end)) = bounds {
        if position.ticks >= end {
            invalidate |= playing || transport.playing || position.ticks > end;
            playing = false;
            position.ticks = end;
        } else if position.ticks < start {
            invalidate = true;
            position.ticks = start;
        }
    }
    // CC-40.04. Validate the full transition before releasing any fences.
    // Pending::drop signals cancellation even for work already dequeued.
    // This runs on the owner, never the device callback. Clearing retains
    // both queues' capacities for the next generation.
    let generation = if invalidate {
        transport.generation.checked_add(1).ok_or(INVALID)?
    } else {
        transport.generation
    };
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(CANCELLED);
    }
    if invalidate {
        pending.clear();
        ready.clear();
    }
    Ok((
        Transport {
            generation,
            playing,
            position,
        },
        issue,
    ))
}
