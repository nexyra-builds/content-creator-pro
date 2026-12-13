//! CC-63 · Create the native recorder state machine
//! Assignment: planning/tickets/CC-63.md
//! Prerequisites: CC-04, CC-26

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-63 · Create the native recorder state machine
///
/// Define a shared creator-capture service that coordinates asynchronous device ownership and permission prompts.
///
/// Each platform exposes predictable recording, cancellation, interruption and recovery behavior.
///
/// # Implementation checklist
/// - [ ] `CC-63.01` Give adapters typed enumerate, request, preflight, start, pause, resume and stop methods.
/// - [ ] `CC-63.02` Transition through Idle, Selecting, Checking, Countdown, Recording, Paused, Finalizing and Ready.
/// - [ ] `CC-63.03` Represent denied, interrupted and recoverable failure states.
/// - [ ] `CC-63.04` Guard transitions against duplicate requests and stale asynchronous callbacks.
/// - [ ] `CC-63.05` Release devices and picker resources on every exit.
/// - [ ] `CC-63.06` Retain existing command and error regression tests.
///
/// # Required behavior and failure handling
/// Cancel at selection, deny permission, issue Stop twice and trigger an interruption during finalization. Verify no leaked streams or false Ready outcome.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// CC-63.01–06. Call on the capture worker that owns the adapter, never
/// the window thread. Retain the recorder across takes. Each queued action
/// must carry its original operation token, including picker callbacks.
/// Supply a fresh adapter for Select and a source only for Selected.
/// Native picker and stream handles stay inside the adapter until drop.
/// Stop seals the take on this worker. Only the subsequent matching
/// Finalized acknowledgement can publish it.
///
/// ```rust
/// use creator_capture_api::cc_063::transition_recorder;
/// use creator_contracts::{Failure, TaskContext};
/// use creator_ipc::capture::{Event::*, Phase, Recorder};
/// let mut recorder = Recorder::default();
/// let ctx = TaskContext::default();
/// let (mut adapter, mut grant, mut sealed) = (None, None, None);
/// let mut send = |r: &mut Recorder, token, event| transition_recorder(
///     &ctx, r, token, event, &mut adapter, None, &mut grant, &mut sealed);
/// let (_, token) = recorder.advance(0, Select).unwrap();
/// assert!(matches!(send(&mut recorder, token, Cancel), Ok((Phase::Idle, 2, _, None))));
/// let (_, token) = recorder.advance(2, Select).unwrap();
/// assert!(matches!(send(&mut recorder, token, Denied), Ok((Phase::Denied, 4, _, None))));
/// assert!(matches!(send(&mut recorder, token, Selected), Err(Failure::Cancelled("CC-63"))));
/// assert_eq!(recorder.snapshot(), (Phase::Denied, 4));
/// for event in [Reset, Select, Selected, Checked, Started, Stop] {
///     recorder.advance(recorder.snapshot().1, event).unwrap();
/// }
/// let (_, token) = recorder.snapshot();
/// assert!(matches!(send(&mut recorder, token, Stop), Err(Failure::Invalid("CC-63"))));
/// assert!(matches!(send(&mut recorder, token, Interrupt), Ok((Phase::Interrupted, _, _, None))));
/// assert!(matches!(send(&mut recorder, token, Finalized), Err(Failure::Cancelled("CC-63"))));
/// assert_eq!(recorder.snapshot().0, Phase::Interrupted);
/// ```
pub fn transition_recorder(
    ctx: &TaskContext,
    recorder: &mut creator_ipc::capture::Recorder,
    token: u64,
    event: creator_ipc::capture::Event,
    adapter: &mut Option<
        Box<
            dyn creator_ipc::capture::CaptureAdapter<
                    Source = DeviceChoice,
                    Selection = CaptureGrant,
                    Take = TakeManifest,
                    Error = std::io::Error,
                >,
        >,
    >,
    source: Option<DeviceChoice>,
    grant: &mut Option<CaptureGrant>,
    sealed: &mut Option<(u64, TakeManifest)>,
) -> Result<
    (
        creator_ipc::capture::Phase,
        u64,
        Vec<DeviceChoice>,
        Option<TakeManifest>,
    ),
    Failure,
> {
    use creator_ipc::capture::{Event, Phase, TransitionError};
    use std::{io::ErrorKind, sync::atomic::Ordering};

    const INVALID: Failure = Failure::Invalid("CC-63");
    const CANCELLED: Failure = Failure::Cancelled("CC-63");
    let (phase, current) = recorder.snapshot();
    // CC-63.04. An old callback, even a cancelled one, cannot release
    // resources from a new operation. Check before accessing the adapter.
    if token != current {
        return Err(CANCELLED);
    }
    // Exhaustion cannot safely issue another adapter operation. Stop and
    // Select reserve an initial token before their failure can be reported.
    let reserve = matches!(
        (phase, event),
        (Phase::Idle, Event::Select) | (Phase::Recording | Phase::Paused, Event::Stop)
    );
    if token.checked_add(1 + u64::from(reserve)).is_none() {
        *adapter = None;
        *grant = None;
        *sealed = None;
        return Err(Failure::Unavailable("CC-63"));
    }
    let advance = |r: &mut creator_ipc::capture::Recorder, action| {
        r.advance(r.snapshot().1, action)
            .map_err(|error| match error {
                TransitionError::Stale => CANCELLED,
                TransitionError::InvalidState => INVALID,
                TransitionError::Exhausted => Failure::Unavailable("CC-63"),
            })
    };
    let cancelled = || ctx.cancelled.load(Ordering::Acquire);
    let mut choices = Vec::new();
    let ack = if cancelled() {
        None
    } else {
        if source.is_some() != matches!(event, Event::Selected) {
            return Err(INVALID);
        }
        // CC-63.02. Reserve selection and finalization before initiating
        // I/O. Other acknowledgements follow successful device operations.
        if reserve {
            advance(recorder, event)?;
        }
        let authorized = |g: &CaptureGrant| {
            !g.scope_id.trim().is_empty() && g.expiry.is_none_or(|end| end > SystemTime::now())
        };
        let action = (|| -> std::io::Result<Option<Event>> {
            let device = adapter.as_deref_mut().ok_or(ErrorKind::NotConnected);
            match (phase, event) {
                (Phase::Idle, Event::Select) => {
                    *grant = None;
                    *sealed = None;
                    choices = device?.enumerate()?;
                    return Ok(None);
                }
                (Phase::Selecting, Event::Selected) => {
                    let source = source.ok_or(ErrorKind::InvalidInput)?;
                    let Some(chosen) = device?.request(source.clone())? else {
                        return Ok(Some(Event::Cancel));
                    };
                    if chosen.source != source || !authorized(&chosen) {
                        return Ok(Some(Event::Denied));
                    }
                    *grant = Some(chosen);
                }
                (Phase::Checking, Event::Checked) => {
                    let selection = grant
                        .as_ref()
                        .filter(|g| authorized(g))
                        .ok_or(ErrorKind::PermissionDenied)?;
                    device?.preflight(selection)?;
                    if !authorized(selection) {
                        return Ok(Some(Event::Denied));
                    }
                }
                (Phase::Countdown, Event::Started) => {
                    let selection = grant
                        .take()
                        .filter(authorized)
                        .ok_or(ErrorKind::PermissionDenied)?;
                    device?.start(selection)?;
                }
                (Phase::Recording, Event::Paused) => device?.pause()?,
                (Phase::Paused, Event::Resumed) => device?.resume()?,
                (Phase::Recording | Phase::Paused, Event::Stop) => {
                    let take = device?.stop()?;
                    if take.take_id.trim().is_empty()
                        || take.streams.is_empty()
                        || take.fragments.is_empty()
                        || take.fragments.iter().any(|f| f.bytes == 0)
                    {
                        return Err(ErrorKind::InvalidData.into());
                    }
                    *sealed = Some((recorder.snapshot().1, take));
                    return Ok(None);
                }
                (Phase::Finalizing, Event::Finalized)
                    if sealed.as_ref().is_none_or(|(owner, _)| *owner != token) =>
                {
                    return Err(ErrorKind::InvalidData.into());
                }
                // The shared transition table handles explicit cancellation,
                // interruptions, resets and all invalid pairs without I/O.
                _ => {}
            }
            Ok(Some(event))
        })();
        // CC-63.03. Picker dismissal, denial and device loss have different
        // recovery paths. A lost permission during capture interrupts it.
        match action {
            Ok(ack) => ack,
            Err(error) => Some(match error.kind() {
                ErrorKind::PermissionDenied
                    if matches!(recorder.snapshot().0, Phase::Selecting | Phase::Checking) =>
                {
                    Event::Denied
                }
                ErrorKind::PermissionDenied
                | ErrorKind::Interrupted
                | ErrorKind::NotConnected
                | ErrorKind::BrokenPipe
                | ErrorKind::ConnectionAborted
                | ErrorKind::ConnectionReset => Event::Interrupt,
                _ => Event::Failed,
            }),
        }
    };

    // CC-63.04–05. Cancellation during a blocking OS request supersedes
    // its successful result. Retire handles before returning any outcome.
    if cancelled() {
        *adapter = None;
        *grant = None;
        *sealed = None;
        match recorder.snapshot().0 {
            Phase::Selecting | Phase::Checking | Phase::Countdown => {
                advance(recorder, Event::Cancel)?;
            }
            Phase::Recording | Phase::Paused | Phase::Finalizing => {
                advance(recorder, Event::Interrupt)?;
            }
            _ => {}
        }
        return Err(CANCELLED);
    }
    if let Some(ack) = ack {
        advance(recorder, ack)?;
    }
    let (phase, token) = recorder.snapshot();
    if !matches!(
        phase,
        Phase::Selecting | Phase::Checking | Phase::Countdown | Phase::Recording | Phase::Paused
    ) {
        *adapter = None;
        *grant = None;
    }
    // Keep sealed data private while an interruption can still win.
    let take = match phase {
        Phase::Ready => sealed.take().map(|(_, take)| take),
        Phase::Finalizing => None,
        _ => {
            *sealed = None;
            None
        }
    };
    Ok((phase, token, choices, take))
}
