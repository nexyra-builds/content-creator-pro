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

/// CC-63/64. One worker per take. IDs come from the current session's
/// inventory. Opening setup never starts a device or grants a selection.
pub const HEALTH: &str = "CCP-CAPTURE/1 sources preview record pause resume stop";
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Sources {
    pub screens: Vec<(String, String)>,
    pub microphones: Vec<(String, String)>,
    pub outputs: Vec<(String, String)>,
    pub cameras: Vec<(String, String)>,
    pub speakers: Vec<(String, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Check {
    Narration,
    Mic,
    Replay,
    Speaker,
    Camera,
}

pub const MIC_SECONDS: usize = 10;
pub const MIC_SAMPLES: usize = MIC_SECONDS * 48_000 * 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Backdrop {
    #[default]
    Original,
    Blur,
    Aurora,
    Dusk,
    Slate,
    Image,
    Scene(Scene),
}

/// Stable names in recording-v1.json and timing.jsonl, independent of UI order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Scene {
    Atrium,
    Crystal,
    Earthrise,
    Lounge,
    Library,
    Garden,
    Executive,
    Loft,
    Study,
    Skyline,
}

/// CC-64/118/193. All corrections have a neutral zero setting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Tuning {
    pub gain_db: i16,
    pub low_cut: bool,
    #[serde(default)]
    pub level_voice: bool,
    pub noise_reduction: u8,
    pub limit: bool,
    pub mirror: bool,
    pub grid: bool,
    pub brightness: i16,
    pub contrast: i16,
    pub backdrop: Backdrop,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub check: Option<Check>,
    pub tuning: Tuning,
    pub background: Option<std::path::PathBuf>,
    pub speaker: Option<String>,
    pub volume: u8,
    pub generation: u64,
    pub screen: String,
    /// CC-74. Separate opt-in per session, never implied by screen access.
    #[serde(default)]
    pub pointer_metadata: bool,
    pub microphone: Option<String>,
    pub output: Option<String>,
    pub camera: Option<String>,
    pub corner: Corner,
    pub fps: u32,
    pub countdown: u32,
    pub folder: std::path::PathBuf,
    pub editor_pid: u32,
    /// CC-79. X11 window identity for this session only.
    #[serde(default)]
    pub controller_xid: Option<u32>,
    pub cpu_percent: u8,
    pub ram_percent: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub enum Control {
    Schedule { start: std::time::SystemTime, stop: std::time::SystemTime, offset: i32 },
    Tune(Tuning),
    Start,
    Pause,
    Resume,
    Stop,
    Cancel,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum Update {
    /// Followed by MIC_SAMPLES native f32 samples on the local binary pipe.
    MicSample {
        #[serde(skip)]
        samples: Vec<f32>,
    },
    Checking {
        message: String,
        clipped: bool,
        levels: Vec<f32>,
    },
    Waiting(String),
    Preview {
        #[serde(default)]
        controller_excluded: bool,
        width: u32,
        height: u32,
        free_mb: u64,
    },
    Countdown(u32),
    Live {
        millis: u64,
        paused: bool,
        camera_gap: bool,
        #[serde(default)]
        controller_excluded: bool,
        #[serde(default)]
        overloaded: bool,
        #[serde(default)]
        missed_frames: u64,
        #[serde(default)]
        free_mb: u64,
    },
    Finalizing,
    Saved,
    Cancelled,
    Error(String),
}

/// CC-64/78. A small RGBA preview follows the JSON header when size is set.
/// The full-resolution source stays in the worker.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Report {
    pub generation: u64,
    pub update: Update,
    pub size: Option<[u32; 2]>,
    pub peaks: [f32; 2],
}
