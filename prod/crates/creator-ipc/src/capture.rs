//! CC-63 · Native device callbacks must echo the exact operation token that
//! initiated them. No stream or permission request is acquired by this model.

/// CC-63 · Distinguish permission and interruption failures from usable takes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Selecting,
    Checking,
    Countdown,
    Recording,
    Paused,
    Finalizing,
    Ready,
    Denied,
    Interrupted,
    Recoverable,
}

/// CC-63 · Acknowledgements come from the adapter after each operation succeeds.
#[derive(Debug, Clone, Copy)]
pub enum Event {
    Select,
    Selected,
    Checked,
    Started,
    Paused,
    Resumed,
    Stop,
    Finalized,
    Cancel,
    Denied,
    Interrupt,
    Failed,
    Reset,
}

/// CC-63 · Return reasons separately so stale callbacks cannot reset a newer take.
#[derive(Debug, Clone, Copy)]
pub enum TransitionError {
    Stale,
    InvalidState,
    Exhausted,
}

/// CC-63 · Persist through the lifetime of one recorder controller. Validate
/// worker generation in the request envelope before dispatching callbacks.
#[derive(Default, Debug)]
pub struct Recorder {
    phase: Phase,
    token: u64,
}

impl Recorder {
    /// CC-63 · Issue this token with a command and retain it through its callback.
    pub fn snapshot(&self) -> (Phase, u64) {
        (self.phase, self.token)
    }

    /// CC-63 · An invalid or late event leaves state and generation untouched.
    /// A successful transition produces the next operation token.
    pub fn advance(&mut self, token: u64, event: Event) -> Result<(Phase, u64), TransitionError> {
        use Phase::*;
        if self.token != token {
            return Err(TransitionError::Stale);
        }
        let next = match (self.phase, event) {
            (Idle, Event::Select) => Selecting,
            (Selecting, Event::Selected) => Checking,
            (Checking, Event::Checked) => Countdown,
            (Countdown, Event::Started) => Recording,
            (Recording, Event::Paused) => Paused,
            (Paused, Event::Resumed) => Recording,
            (Recording | Paused, Event::Stop) => Finalizing,
            (Finalizing, Event::Finalized) => Ready,
            (Selecting | Checking | Countdown, Event::Cancel) => Idle,
            (Selecting | Checking, Event::Denied) => Denied,
            (
                Selecting | Checking | Countdown | Recording | Paused | Finalizing,
                Event::Interrupt,
            ) => Interrupted,
            (Selecting | Checking | Countdown | Recording | Paused | Finalizing, Event::Failed) => {
                Recoverable
            }
            (Ready | Denied | Interrupted | Recoverable, Event::Reset) => Idle,
            _ => return Err(TransitionError::InvalidState),
        };
        self.token = self
            .token
            .checked_add(1)
            .ok_or(TransitionError::Exhausted)?;
        self.phase = next;
        Ok(self.snapshot())
    }
}

/// CC-63 · Each platform adapter must own its handles, release them on drop,
/// and distinguish a cancelled picker from denied authorization. Start, pause,
/// resume and stop must only emit their acknowledgements after successful I/O.
pub trait CaptureAdapter {
    type Source;
    type Selection;
    type Take;
    type Error;

    /// CC-63 · Enumerate eligible sources within the user's grant.
    fn enumerate(&mut self) -> Result<Vec<Self::Source>, Self::Error>;
    /// CC-63 · Ask the OS for explicit access. None means cancelled.
    fn request(&mut self, source: Self::Source) -> Result<Option<Self::Selection>, Self::Error>;
    /// CC-63 · Confirm selected devices and destination before counting down.
    fn preflight(&mut self, selection: &Self::Selection) -> Result<(), Self::Error>;
    /// CC-63 · Bind granted sources to a common clock.
    fn start(&mut self, selection: Self::Selection) -> Result<(), Self::Error>;
    /// CC-63 · Suspend all sources at the same timeline boundary.
    fn pause(&mut self) -> Result<(), Self::Error>;
    /// CC-63 · Resume without adding wall-clock pause time to the take.
    fn resume(&mut self) -> Result<(), Self::Error>;
    /// CC-63 · Release sources and finalize durable take metadata.
    fn stop(&mut self) -> Result<Self::Take, Self::Error>;
}
