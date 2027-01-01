//! CC-04, CC-08, CC-47, CC-50, CC-53, CC-54, CC-55, CC-58.
//! Only one user-initiated file operation may own a staged replacement.
//! Launch graphics never enter the asset list.
#![cfg_attr(not(target_os = "windows"), forbid(unsafe_code))]
#![cfg_attr(target_os = "windows", deny(unsafe_code))]
#[macro_use]
mod diagnostics;
mod accessibility;
mod document_activation;
mod export;
mod icons;
mod launch;
mod modal;
mod performance;
mod recording;
mod preview;
mod session;
mod ui;
mod versions;
use iced::{Element, Size, Subscription, Task, Theme, keyboard, widget::responsive, window};
use session::{Change, Job, Session};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
const ACOUSTIC_TRACING: &str = "Acoustic Signal Tracing";
const PRODUCT: &str = "Content Creator Pro by Nexyra";
// CC-48.05. Every UI renderer and the timeline share the same embedded face.
const UI_FONT: iced::Font = iced::Font {
    weight: iced::font::Weight::Medium,
    ..iced::Font::with_name("Montserrat")
};

// CC-47 / CC-48. The branded face is a verified optional local asset. A
// missing source-only font must not make the entire Rust workspace unbuildable.
// The system fallback remains visible and usable on all supported platforms.

#[derive(Clone, Debug, PartialEq)]
enum Intent {
    New,
    Sample,
    Open,
    OpenPath(PathBuf),
    DeleteLayer(u64, String),
    DeleteSignal(usize,usize,u64),
    DeleteMedia(usize, String, u64),
    UnplaceMedia(usize, u64),
    CaptionShare(u32, Option<usize>, u64),
    DeleteTime {
        project: Option<(u128, u64)>,
        from: i64,
        to: i64,
        mask: u8,
        track: u32,
        splice: Option<u64>,
    },
    Quit,
}
#[derive(Clone, Debug, Copy, PartialEq)]
enum Panel {
    Tools,
    Export,
    Chooser,
    More,
    Record,
    Action(&'static str, &'static str),
    Hidden,
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum MonitorMenu {
    Backdrop,
    Quality,
    Speed(u32, u64),
}
// CC-81. Carry exactly the previewed IDs through a deferred Save. A lift
// stays distinct even when its destination is the original row.
#[derive(Debug, Clone)]
enum PieceDrop {
    Together(std::collections::BTreeSet<u64>),
    Lift(u8, u64),
}
#[derive(Debug, Clone)]
enum Message {
    Scene(SceneAction),
    // CC-58. Window capture and bounded background filtering carry an owner.
    ModalTick(Instant),
    ModalCaptured(u64, Option<window::Screenshot>),
    ModalBlurred(u64, Option<iced::widget::image::Handle>),
    Appearance(accessibility::Action),
    WindowSize(Size),
    Performance(performance::Msg),
    Export(export::Msg),
    History(versions::Msg),
    Tick(Instant),
    Density(f32),
    Window(window::Id, window::Event),
    // CC-47. The shared bar shows local time in both window modes.
    TitlebarClock(String),
    EditorHome,
    EditorFullscreen,
    TitlebarMinimize,
    TitlebarRestore,
    TitlebarQuit,
    TitlebarMode(window::Mode),
    File,
    // CC-51.01 / CC-55.01. All menu surfaces dispatch existing typed
    // editor messages rather than creating a second command implementation.
    Menu(&'static str),
    MenuDismiss,
    MenuHover(&'static str),
    MenuCommand(Box<Message>),
    // CC-55 / user-directed Help reporting. These messages only edit an
    // unsaved local draft; the restricted service alone may create GitHub issues.
    Diagnostics(diagnostics::Action),
    ReportOpen(bool),
    ReportClose,
    ReportKind(&'static str),
    ReportTitle(String),
    ReportDetails(iced::widget::text_editor::Action),
    // CC-55: search and multiselect the actual labels from GitHub Issues.
    ReportLabelsLoaded(u64, Result<Vec<GithubLabel>, String>),
    ReportLabelsRetry,
    ReportLabelsToggleDropdown,
    ReportLabelSearch(String),
    ReportLabelToggle(String),
    ReportSubmit,
    ReportFinished(Result<String, String>),
    ReportAutoClose(u64),
    // CC-55.03–04. Rebindings are validated and atomically written away
    // from the window event loop. Invalid edits leave the active set intact.
    CommandQuery(String),
    ShortcutOpen,
    Guide,
    HideGuide,
    GuideReady(Instant, Option<ui::GuideFrame>),
    GuideBackdrop(Instant, iced::widget::image::Handle),
    RevealShortcut(&'static str, String),
    ShortcutEdit(&'static str, String),
    ShortcutDefaults,
    ShortcutApply,
    ShortcutLoaded(Result<std::collections::BTreeMap<String, String>, String>),
    ShortcutSaved(Result<std::collections::BTreeMap<String, String>, String>),
    // CC-55.01–04. Iced's keypress subscription forwards raw input; the
    // editor resolves shortcuts using its current menu and saved key map.
    KeyPressed(keyboard::Key, keyboard::Modifiers),
    SpacePressed(window::Id),
    SpaceReleased,
    Intent(Intent),
    // CC-08 / CC-50. Native document requests wait for startup and the
    // existing Save/Discard/Cancel guard; they never become media imports.
    DocumentOpen(PathBuf),
    Save,
    SaveAs,
    Upload(&'static str),
    Documentation,
    OpenAiUsage,
    OpenAiBilling,
    DocumentationOpened(Result<(), String>),
    AutoSaveToggle,
    FirstEditHelp,
    DismissFirstEdit,
    PreviewSelection,
    AutoSaveLoaded(Result<(bool, bool), String>),
    AutoSaveStored(bool, bool, Result<Option<String>, String>),
    AutoSaveDue(Instant),
    AutoSaveFinished(u64, session::Reply),
    StillImageReady(std::sync::Arc<creator_contracts::TaskContext>, PathBuf, [u8; 32],
        Result<iced::widget::image::Handle, String>),
    Undo,
    Redo,
    ConfirmSave,
    Discard,
    Cancel,
    Import(Option<PathBuf>),
    DropReady(Instant),
    DeleteMedia(usize, u64),
    MediaPopupOpen(Option<MediaPopup>),
    MediaChoose(usize),
    MediaBackground,
    MediaProperties,
    MediaGroup(Option<usize>, bool),
    MediaCheckout(usize, u64),
    MediaBackdrop(u64, u64, Option<iced::widget::image::Handle>),
    MediaThumbnail(usize, u64),
    MediaThumbnailReady(
        std::sync::Arc<creator_contracts::TaskContext>,
        [u8; 32],
        Option<MediaPictures>,
    ),
    MediaPlacement(usize,u64,bool),
    CaptionTrack(u32),
    CaptionTarget(usize),
    CaptionRequest(u32,bool),
    CaptionStop,
    CaptionResult(u128,Result<(session::CaptionLines,String),String>),
    CaptionEdit(usize,String),
    CaptionPage(usize),
    CaptionApply(bool),
    CaptionReset,
    // CC-35 / CC-36. All mutations follow a detached preview or a new-file action.
    Locate,
    RelinkFolder,
    RelinkChoice(usize, usize),
    ApplyRelink,
    Portable,
    PortableSource([u8; 32], bool),
    PortableAll(bool),
    CreatePortable,
    ResolvePortable,
    Done(session::Reply),
    RefreshRecent,
    RecentLoaded(u64, Result<Vec<PathBuf>, String>),
    Rail(usize),
    MediaScroll(usize),
    AssetStatus(u64, Vec<(usize,&'static str)>),
    MediaResizeStart,
    MediaResizeMove(f32),
    MediaResizeEnd,
    DividerStart,
    DividerMove(f32),
    DividerEnd,
    ToggleMedia,
    Library(bool),
    // CC-51.04 / CC-182. Project and local library remain distinct. Results
    // are revision- and request-fenced so a stale background scan cannot
    // replace a newer selection after Save/Open.
    LibraryRefresh(bool),
    LibraryReady(u64, Option<(u128, u64)>, Result<Vec<LibraryCard>, String>),
    Select(usize),
    Search(String),
    Show(Panel),
    Back,
    Close,
    Record(recording::Action),
    Mode(bool),
    // CC-40 / CC-52. Gesture messages carry no project mutation.
    PlayPause,
    NarrationPlayback(Instant),
    Step(i32),
    ListenScope { track:u32, whole:bool, play:bool, proxy:Option<(u64,u16)> },
    SignalMenu(usize),
    SignalTarget(String),
    TrackerScroll(f32),
    ListenToggle,
    ListenVoices,
    ListenLevels,
    ListenZoom(f32,iced::Point),
    ListenPan(f32),
    ListenSeek(i64,bool),
    ListenSource(usize,bool),
    ListenMark(Option<(usize, i64, i64)>),
    ListenSnip,
    ListenUndoSnip,
    ListenCutoff(u8),
    ListenTuning(usize,u8),
    ListenSpike(Option<i64>),
    TrackerGrip(iced::Point, Size),
    TrackerMove(iced::Point),
    TrackerRelease,
    ListenSolo(usize,bool),
    ListenGain(usize,u8),
    ListenCompare,
    ListenReset,
    ListenApply,
    ListenEnded(std::sync::Arc<AcousticMonitor>,Result<(),String>),
    Scrub(i64),
    ShotSensitivity(u8),
    ShotTime(u64,i64),
    ShotDecision([u8;32],u64,bool,u64),
    PointerScrub(i64),
    ReleaseScrub,
    SetIn,
    SetOut,
    ClearRange,
    MonitorHover(bool),
    StudioRate(u32),
    MonitorOptions(MonitorMenu),
    PreviewQuality(Option<u32>),
    PreviewBackdrop(Option<u8>),
    // CC-41. Track role and low-cut cleanup are one undoable edit.
    AudioBus(u32,String,bool),
    ExportStems,
    CancelStems,
    StemsDone(std::sync::Arc<creator_contracts::TaskContext>, session::Reply),
    SpeedInput(String),
    ApplySpeed(u32, u32, u64, Option<(i64, i64, bool)>),
    FindWaits(u32, u64, Option<(i64, i64)>),
    WaitsReady(std::sync::Arc<creator_contracts::TaskContext>, u32, u64, Result<Vec<(i64, i64)>, String>),
    SkipWait,
    CancelWaitScan,
    AnimationToVideo(u64, u64),
    ChooseTransition(creator_contracts::domain::TransitionStyle),
    ReviewTransition(creator_contracts::domain::Transition, u64),
    SaveTransition(creator_contracts::domain::Transition, u64, bool),
    VolumePanel,
    Volume(u8),
    StopViewer,
    CloseViewer,
    Pulse,
    SetSelection(i64, i64, u8, u32),
    RangeField(usize, String),
    TimeDilation(String),
    EndDilation(bool),
    ApplyRange,
    ToggleSnap,
    Precision(creator_contracts::domain::TrimKind, Option<(i64, u64, u64)>),
    CutSide(bool),
    PickLayer(u64, String, Option<iced::Rectangle>),
    LayerText(String),
    EndRename(bool),
    EditLayer(u64, String),
    ScrollTracks(f32, bool),
    AddTrack(&'static str),
    ConnectClip(u64,Option<u64>),
    PlaceVideo(&'static str,bool),
    Layer(u8, u32, i64),
    ToggleLayer(u64,bool),
    Combine,
    ClipLevel(u64, u16),
    ClipPan(i16),
    ClipMute,
    ClipSolo,
    ClipTiming(usize, String),
    ApplyLevel,
    DismissLevel,
    PickPiece(u64, i64, Option<Instant>, bool),
    TimelineClick(Option<u64>),
    SelectTool(bool),
    DropPiece(Instant, u64, i64, u64, PieceDrop),
    EndPieceDrag,
    MovePiece(u64, i64, u64, Option<PieceDrop>),
    CopyRange,
    PasteRange,
    DeleteRange,
    ConfirmedDelete(Intent),
    Sequence,
    PrepareReview,
    ViewerFullscreen,
    ViewerMode(window::Id, window::Mode),
    Zoom(f32),
    SaveDestination(bool),
    Layout([u32;2],Option<usize>,bool,Option<[u8;2]>),
    FrameRecipe(Option<creator_contracts::domain::FrameRecipe>),
    ChapterTitle(String),
    Chapter(&'static str,usize),
    Card(Option<u64>,creator_contracts::domain::GraphicCard,bool),
    PhaseDrag(u64,usize,i64),
    SoundLink(u64,Option<u64>),
    CanvasEdit(u64,&'static str,i32),
    CanvasCancel,
    CanvasMove(u64, u64, [f32;4], bool),
    CameraTab(creator_contracts::domain::CameraMode),
    CameraCurve(creator_contracts::domain::CameraCurve),
    CameraShape(creator_contracts::domain::CameraShape),
    CameraPoint(usize,[u16;2]),
    CameraResize([u16;2]),
    CameraSpeed(String),
    CameraPause(String),
    Depth(usize,usize,u16),
    OrderDepth(u32,u32),
    AddDepth(u32),
    TogglePiece(u64),
    LanguageMenu,
    CameraEdit(&'static str,u16),
    CameraSaved(u64,usize,bool),
    Hand(bool),
    Pointer(iced::Point),
    Present(
        std::sync::Arc<creator_contracts::TaskContext>,
        Presentation,
        Option<(bool, Option<i64>)>,
    ),
}
/// CC-40 / CC-52. A single coalesced presentation slot per seek. The
/// worker fills a new frame before swapping it into this slot.
type Presentation = std::sync::Arc<
    std::sync::Mutex<
        Option<(
            i64,
            Option<(i64, iced::widget::image::Handle)>,
            Option<&'static str>,
        )>,
    >,
>;
/// CC-50.06 / CC-52. These fields never enter save, undo or delivery.
#[derive(Default)]
struct Viewer {
    position: i64,
    start: i64,
    end: i64,
    generation: u64,
    playing: bool,
    volume_open: bool,
    hovering: bool,
    studio_rate: Option<u32>,
    controls_alpha: f32,
    controls_fade: Option<(Instant, creator_contracts::domain::MotionCurve)>,
    options: Option<MonitorMenu>,
    speed_input: String,
    waits: Option<(u32, u64, Vec<(i64, i64)>)>,
    closed: bool,
    sequence: bool,
    // CC-81. One selection on the current generation. The mask and row
    // identify its scope, including the all-row attachment policy (7).
    range: Option<(i64,i64,u8)>,
    selection_revision: Option<u64>,
    range_fields: [Option<String>; 5],
    range_track: u32,
    chapter:String,
    group_anchor:Option<(u64,u64)>,
    piece: Option<u64>,
    level: Option<(u64, u16)>,
    level_revision: u64,
    level_mix: creator_contracts::domain::ClipMix,
    level_fields: [String; 3],
    fades_changed: bool,
    inputs: std::sync::Arc<std::sync::Mutex<Option<export::TimelineInputs>>>,
    fullscreen: bool,
    restore: Option<(window::Id, window::Mode)>,
    picture: Option<iced::widget::image::Handle>,
    picture_tick: i64,
    // CC-52.01/.05. One in-flight scrub, with position holding the
    // latest requested tick. Motion never queues a task per pointer event.
    scrub: Option<i64>,
    // An insertion point in blank ruler space never seeks an unbacked frame.
    edit_cursor: Option<i64>,
    // CC-40 / CC-52. Only a playing transport interrupted by a pointer seek resumes.
    resume_after_scrub: bool,
    // CC-89. A cold WebM can take longer to preroll than to index.
    // Keep only the current audition until its first frame arrives.
    reviewing: bool,
    // CC-89. A card is a temporary review, scoped to the selected revision.
    // An unedited single import has no stored splice until its first edit.
    audition: Option<(creator_contracts::domain::Transition, u64, Option<creator_contracts::domain::Splice>)>,
    warming_review: Option<(creator_contracts::domain::Transition, u64, [u8; 32], u64)>,
    duration: Option<i64>,
    status: Option<&'static str>,
    zoom: f32,
    pan: iced::Vector,
    drag: Option<iced::Point>,
    phase_drag:Option<(u64,u64,usize,i64)>,
    canvas_move: Option<(u64,[f32;4])>,
    camera: creator_contracts::domain::CameraMove,
    aiming: bool,
    scan_input: Option<String>,
    pause_input: Option<(String, bool)>,
    pause_default: Option<i64>,
    pause_ms: bool,
    pause_max: i64,
    scan_key: Option<(creator_contracts::domain::CameraMove,[u32;2])>,
    scan_plan: Option<std::sync::Arc<creator_graphics::cc_093::PanPlan>>,
    depth_slot: usize,
    owner: Option<std::sync::Arc<creator_contracts::TaskContext>>,
    grant: std::sync::Arc<std::sync::Mutex<Option<creator_ui::cc_052::ViewerGrant>>>,
}
// CC-47 / CC-49 / CC-58. Only window-control ownership changes by mode.
// The File/Help bar remains visible and has no animation or hide timer.
const TITLEBAR_TIME: &str = "%b %-d   %-I:%M %p";
struct FullscreenTitlebar {
    active: bool,
    initial_restore: bool,
    clock: String,
}
#[derive(Clone, Debug, serde::Deserialize)]
struct GithubLabel {
    name: String,
    color: String,
    #[serde(default)]
    description: Option<String>,
}

#[derive(Clone, Debug)]
struct LibraryCard {
    path: PathBuf,
    summary: Option<(String, u64, u32)>,
    source_id: [u8; 32],
    title: String,
    state: &'static str,
    favorite: bool,
}
// CC-118 / NEA-04,06. Histories contain only measured summaries. PCM
// stays between the bounded separation worker and the device callback.
#[derive(Clone,Copy,Debug,Default)]
struct Ridge { saved_off:bool, onset:Option<i64>, strength:u8, hz:f32, low:f32, high:f32, db:f32, similarity:Option<f32> }
// Sparse, immutable evidence in absolute 48 kHz timeline ticks.
// Slots 8 and 9 are independent of the four optional speaker slots.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
struct AcousticFrame {
    speaker:[u8;2], score:[u8;2],
    other:[u8;16], share:[u8;16],
    // CC-118. Five stereo estimates in increasing frequency order.
    residual:[u8;10],
    onset:i64, event:u8, strength:u8, continuity:u8, mask:[u8;16],
}
#[derive(Clone,Debug)]
struct Spike {
    at:i64, slot:usize, blocks:Vec<(i64,i64,AcousticFrame)>,
    // Residual plus speech contribution before the live protection setting.
    sound:Vec<[f32;4]>,
}
#[derive(Debug,Default)]
struct AcousticMonitor {
    context:creator_contracts::TaskContext,
    playing:std::sync::atomic::AtomicBool,
    ready:std::sync::atomic::AtomicBool,
    failed:std::sync::atomic::AtomicBool,
    underruns:std::sync::atomic::AtomicUsize,
    // Four residual/pooled controls and at most four local speaker slots.
    mix:std::sync::atomic::AtomicU64,
    // Event gains, isolation, sensitivity, protection, saved mix, residual gain.
    controls:std::sync::atomic::AtomicU64,
    masks:std::sync::OnceLock<Vec<(i64,i64,AcousticFrame)>>,
    spikes:std::sync::Mutex<std::collections::VecDeque<Spike>>,
    detected:std::sync::atomic::AtomicU16,
    cue:std::sync::OnceLock<std::sync::Arc<Vec<[f32;2]>>>,
    cutoff:std::sync::atomic::AtomicU8,
    voices:std::sync::atomic::AtomicUsize,
    // CC-118. Per-scope estimates before audition gains and cutoff.
    // Count disjoint appearances, union duration in ticks and cosine to the lead.
    voice_stats:std::sync::OnceLock<[(u32,i64,f32);4]>,
    dominant:std::sync::atomic::AtomicUsize,
    // RAM only. Normalized 125 Hz envelope from the matched lead intervals.
    envelope:std::sync::OnceLock<(usize,[f32;64])>,
    profile_progress:std::sync::atomic::AtomicUsize,
    analyzed:std::sync::atomic::AtomicU64,
    finish_mix:std::sync::atomic::AtomicBool,
    // UI requests are relative 48 kHz ticks + 1. Only the producer requests a
    // queue flush, in device frames + 1, while it has stopped feeding the ring.
    seek_to:std::sync::atomic::AtomicU64,
    flush:std::sync::atomic::AtomicU64,
    buffering:std::sync::atomic::AtomicBool,
    ended:std::sync::atomic::AtomicBool,
    // Swap out the old map so it is reclaimed off the audio callback.
    next_snips: std::sync::Mutex<(bool,std::sync::Arc<[(i64, u16)]>)>,
    // Publish completed relative intervals, route and similarity together.
    // Replaying this exact scope needs no embeddings or second inference.
    turns:std::sync::OnceLock<std::sync::Arc<[(i64,i64,[usize;2],[Option<f32>;2])]>>,
    position:std::sync::atomic::AtomicU64,
    history:std::sync::Mutex<std::collections::VecDeque<(i64,[Ridge;11])>>,
}
struct AcousticPanel {
    // Volatile anchors for expanding a highlighted voice to the full clip.
    // Kept out of project state, diagnostics and messages.
    profiles:std::sync::Arc<std::sync::Mutex<Vec<Vec<f32>>>>,

    monitor:std::sync::Arc<AcousticMonitor>,
    revision:u64,
    track:u32,
    whole:bool,
    start:i64,
    end:i64,
    gains:[u8;11],
    muted:[bool;11],
    tuning:[u8;3],
    spike:Option<Spike>,
    tracking:bool,
    levels_open:bool,
    mixed_regions:bool,
    clips:Vec<(u64,String)>,
    proxy:Option<(u64,u16)>,
    scrub:Option<(i64,bool)>,
    marked: Option<(usize, i64, i64)>,
    snips: Vec<(usize, i64, i64)>,
    snip_map: std::sync::Arc<[(i64, u16)]>,
    zoom:f32,
    zoom_target:f32,
    zoom_origin:iced::Point,
    zoom_focus:iced::Point,
    zoom_tick:Instant,
    compare:bool,
    done:bool,
    error:Option<String>,
}
// CC-147 / CC-157 / CC-158. Chat previews save an inspected revision.
// Only a matching generation from this chat is eligible for a follow-up.
#[derive(Default)]
struct SceneEditor {
    studio: bool,
    render_after_save: bool,
    manual: bool,
    // CC-147 / CC-157. Keep the disabled tab and its interactive tip adjacent.
    chat_tab_hovered: bool,
    chat_tip_hovered: bool,
    manual_tools: bool,
    community: bool,
    edited_script: bool,
    shelf: bool,
    library: Vec<(i64,String,String)>,
    library_job: Option<Instant>,
    library_status: String,
    rail_title: String,
    graphic_align: i8,
    graphic_stroke: Option<u8>,
    card:Option<(Option<u64>,creator_contracts::domain::GraphicCard)>,
    script_title: String,
    use_case: String,
    progress: Option<std::sync::Arc<std::sync::Mutex<creator_contracts::domain::SceneProgress>>>,
    phase: &'static str,
    logged_quarter: u64,
    started: Option<Instant>,
    deploy: Option<Option<bool>>,
    placement_failed: bool,
    segment_cache: creator_contracts::domain::SceneCache,
    live: Option<(usize,session::Asset)>,
    resume_live: Option<i64>,
    preview_after_inspect: bool,
    chat_source: Option<(String, String)>,
    scale: Option<u16>,
    render_notice:Option<(&'static str,bool)>,
    notice_hovered:bool,
    follow_recording:bool,
    soundtrack:Option<[u8;32]>,
    target: Option<u32>,
    anchor: i64,
    conversation: Vec<(String,String)>,
    operation: Option<SceneJob>,
    movie: Option<std::sync::Arc<SceneMovie>>,
    clip: Option<u64>,
    position: [i16;2],
    parked: Option<Box<Viewer>>,
    fit: Option<&'static str>,
    conform: Option<creator_contracts::domain::Rate>,
    settings: bool,
    cloud: bool,
    manim_prompt: Option<Vec<iced::widget::markdown::Item>>,
    prompt_copied: bool,
    model: String,
    models: Option<iced::widget::combo_box::State<String>>,
    // CC-157. UI-only session counters. Never store credentials, usage or
    // budget estimates in the project or send them with a generation.
    usage: AiUsage,
    probe_vision: bool,
    vision: bool,
    shared_frame: Option<iced::widget::image::Handle>,
    verified_model: Option<String>,
    // A saved account is distinct from consent and live access verification.
    saved_account: Option<&'static str>,
    connection_error: bool,
    key: secrecy::SecretString,
    share_source: bool,
    share_range: bool,
    prompt: iced::widget::text_editor::Content,
    editor: iced::widget::text_editor::Content,
    expanded: bool,
    resources: std::collections::BTreeMap<String, String>,
    files: std::collections::BTreeMap<String, String>,
    file: String,
    history: Vec<(String, String, bool)>,
    classes: Vec<String>,
    entry: Option<String>,
    diagnostic: Option<String>,
    candidate: Option<String>,
    // The working file's inspection stays intact during proposed revisions.
    prior_inspection: Option<(Vec<String>, Option<String>, Option<String>)>,
    note: String,
    owner: Option<(
        std::sync::Arc<creator_contracts::TaskContext>,
        iced::task::Handle,
    )>,
}
#[derive(Default)]
struct AiUsage {
    tokens: u64,
    drafts: u64,
    missing: u64,
    budget: String,
    blended_rate: String,
    saving: bool,
    pending: bool,
    edited: bool,
    save_failed: bool,
    quit_after_save: bool,
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum SceneJob {
    Render,
    Discover,
    Test,
    Write,
    Folder,
    Import,
    Export,
    Inspect,
    Cues,
}
#[derive(Debug, Clone)]
enum SceneAction {
    DismissRender,
    HoverRender(bool),
    HoverChatTab(bool),
    HoverChatTip(bool),
    FollowRecording(bool),
    Soundtrack(Option<[u8;32]>),
    OpenStudio,
    RenderPulse,
    Shelf,
    LibraryTitle(String),
    UseCase(String),
    LibrarySave(bool),
    LibraryOpen(i64),
    LibraryDone(Instant,Result<(Vec<(i64,String,String)>,Option<(String,String,Option<(String,bool)>)>),String>),
    Final(Option<bool>),
    Manual(bool),
    Community(bool),
    NewAnimation,
    RailText(String),
    AlignGraphic(i8),
    Outline(u8),
    RailGraphic(&'static str),
    UseAnimation,
    SavePreview,
    CloseStudio,
    Target(Option<u32>),
    Transform([i16;2],u16),
    Place(bool),
    Clip(u64),
    Position(usize,i16),
    ApplyPosition,
    ReopenSource,
    ReplaceClip,
    Fit(&'static str),
    Conform(bool),
    OpenSettings,
    LoadedModel(String, String, String),
    EstimateSaved(bool),
    Settings,
    Cloud(bool),
    ProbeVision(bool),
    ShareFrame(bool),
    ToggleManimPrompt,
    CopyManimPrompt,
    Model(String),
    SessionBudget(String),
    BlendedRate(String),
    Key(secrecy::SecretString),
    ShareSource(bool),
    ShareRange(bool),
    Expand,
    Prompt(iced::widget::text_editor::Action),
    Edit(iced::widget::text_editor::Action),
    Template,
    HarmonicDemo,
    Blank,
    SaveRevision,
    SelectClass(String),
    Repair,
    Switch(String),
    Accept,
    Discard,
    Restore,
    Stop,
    Start(SceneJob),
    Done(u128, Result<SceneResult, String>),
}
#[derive(Debug, Clone)]
enum SceneResult {
    Movie(std::sync::Arc<SceneMovie>),
    Models(Vec<String>, String),
    Cues(String),
    Note(String),
    Files(Vec<(String, String)>, std::collections::BTreeMap<String,String>),
    Inspected(Vec<String>, Option<String>),
    Connected(String,bool),
    Draft(String, String, Vec<String>, Option<String>, Option<u64>),
}
#[derive(Debug)]
struct SceneMovie {
    asset: session::Asset,
    draft_for: Option<(u32,u32,creator_contracts::domain::Rate)>,
    community: bool,
    staging: tempfile::TempDir,
    range: Option<(i64,i64,u8)>,
    project: u128,
    binding: creator_contracts::domain::SceneBinding,
    preview: Vec<iced::widget::image::Handle>,
    step: u64,
    // CC-147. Session-only seek points for this verified movie, in output
    // frames. Never carry a previous render's section times into an edit.
    sections: Vec<u64>,
    harmonic_demo: bool,
}
// CC-51. Only view state lives here. Usage and source permissions come from Session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum MediaPopup {
    Add,
    Options,
    Locate,
    Card(usize),
    Preview(usize),
}

type MediaPictures = (iced::widget::image::Handle, iced::widget::image::Handle);

#[derive(Default)]
struct MediaBrowser {
    resize: Option<u16>,
    collapsed: [[bool; 4]; 2],
    selected: Option<(bool, usize, u64)>,
    popup: Option<(MediaPopup, u64)>,
    backdrop: Option<iced::widget::image::Handle>,
    background: u8,
    properties: bool,
    capture: u64,
    pending: Option<usize>,
    loading: Option<std::sync::Arc<creator_contracts::TaskContext>>,
    thumbs: std::collections::VecDeque<([u8; 32], Option<MediaPictures>)>,
    generation: u64,
}
struct Editor {
    scene_reload: bool,
    scene: SceneEditor,
    acoustic:Option<AcousticPanel>,
    tracker_opened:Option<Instant>,
    tracker_size:Option<Size>,
    tracker_scroll:f32,
    tracker_drag:Option<(iced::Point,Size)>,
    modal: modal::State,
    viewer: Viewer,
    volume: std::sync::Arc<std::sync::atomic::AtomicU8>,
    guide: bool,
    spotlight: Option<ui::Spotlight>,
    pulse: Option<(usize,Instant,f32)>,
    clipboard: Vec<creator_contracts::domain::Splice>,
    clipboard_all: bool,
    clipboard_roles: Vec<(&'static str,Option<u32>)>,
    multi: std::sync::Arc<std::collections::BTreeSet<u64>>,
    language_menu: bool,
    sequence_cursor: i64,
    // CC-53 / CC-81. A view preference in 48 kHz ticks, independent of
    // playback, export and the lifetimes of individual viewer revisions.
    time_dilation: i64,
    dilation_input: Option<String>,
    // CC-49. The viewport belongs to the editor, independent of decoder resets.
    track_scroll: f32,
    divider_drag: Option<u16>,
    snap: bool,
    select_range: bool,
    transition_style: Option<creator_contracts::domain::TransitionStyle>,
    // Only the latest click can survive a save. Bind it to the exact highlight.
    queued_transition: Option<(creator_contracts::domain::TransitionStyle, u64, (i64,i64,u8), u32)>,
    // CC-81. Keep the proposed geometry visible until the edit owner returns.
    queued_move: Option<(u64,i64,u64,PieceDrop)>,
    pending_cuts: Option<std::sync::Arc<Vec<creator_contracts::domain::Splice>>>,
    media_row: usize,
    browser: MediaBrowser,
    caption_track: Option<u32>,
    caption_target: usize,
    caption_draft: Option<(session::CaptionLines,String,u64)>,
    caption_page: usize,
    caption_owner: Option<std::sync::Arc<creator_contracts::TaskContext>>,
    caption_note: String,
    checking_assets: bool,
    track_goal: f32,
    track_motion: Option<(Instant, creator_contracts::domain::MotionCurve)>,
    piece_press: Option<Instant>,
    lifting_piece: bool,
    audio_target: u32,
    visual_target: [u32; 2],
    narration_track: u32,
    pending_media: Vec<PathBuf>,
    drop_deadline: Option<Instant>,
    selected_layer: Option<(u64, String)>,
    rename_layer: Option<(String, iced::Rectangle)>,
    layers: std::collections::BTreeSet<u64>,
    fullscreen_titlebar: FullscreenTitlebar,
    preview_gate: std::sync::Arc<tokio::sync::Mutex<()>>,
    appearance: accessibility::State,
    window_size: Size,
    media_drawer: bool,
    tools_drawer: bool,
    perf: performance::State,
    export: export::State,
    history: versions::State,
    start: Option<Instant>,
    elapsed: Duration,
    splash: Option<launch::Splash>,
    home_after_startup: bool,
    // CC-08 / CC-54. Native startup waits for terminal preparation results;
    // the existing offscreen artwork exporter has no asynchronous bootstrap.
    startup_loading: bool,
    shortcuts_ready: bool,
    space_down: bool,
    density: f32,
    session: Session,
    pending_documents: std::collections::VecDeque<PathBuf>,
    media_revision: u64,
    file: bool,
    recent_epoch: u64,
    recent_warmup: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    opening_project: Option<String>,
    recent_projects: Option<Result<Vec<PathBuf>, String>>,
    // CC-32 / CC-50 / CC-54. Optional periodic saves share the file-operation
    // owner. This preference never disables the durable edit journal.
    first_edit_help: bool,
    first_undo_shown: bool,
    first_undo_hint: bool,
    auto_save: bool,
    auto_save_pending: bool,
    auto_save_failed: bool,
    auto_save_in_flight: bool,
    auto_save_result: Option<(u64, session::Reply)>,
    after_auto_save: Option<Box<Message>>,
    auto_save_error: String,
    auto_save_deadline: Option<Instant>,
    auto_save_due: bool,
    file_operation: Option<&'static str>,
    closing: bool,
    // CC-51 / CC-55. Transient desktop menu state is never project data.
    menu: Option<&'static str>,
    command_index: usize,
    shortcuts: std::sync::Arc<std::collections::BTreeMap<String, String>>,
    command_query: String,
    tools_query: String,
    shortcut_draft: std::collections::BTreeMap<String, String>,
    // CC-55. Help reporting is independent of project/session state.
    // Explicit human-UAT launch option; never saved in user preferences.
    diagnostics: diagnostics::State,
    report_unlimited: bool,
    report_open: bool,
    // CC-55. Some only while Logs borrows the Help form and submit worker.
    help_draft: Option<(&'static str, String, iced::widget::text_editor::Content)>,
    report_kind: &'static str,
    report_title: String,
    report_details: iced::widget::text_editor::Content,
    report_busy: bool,
    // CC-55. Success acknowledges the selected report type, then closes.
    report_submitted: bool,
    report_status: String,
    report_labels: Vec<GithubLabel>,
    report_labels_loaded: Option<Instant>,
    report_labels_loading: bool,
    report_labels_generation: u64,
    report_labels_error: String,
    report_labels_open: bool,
    report_label_search: String,
    report_selected_extra_labels: std::collections::BTreeSet<String>,
    confirm: Option<Intent>,
    after_save: Option<Intent>,
    busy: bool,
    /// CC-45 / CC-50 / CC-54. Packet work serializes edits, not media navigation.
    file_navigation: bool,
    /// CC-35 / CC-36. Cancellation belongs to this one file operation.
    import_progress: Option<std::sync::Arc<std::sync::Mutex<session::ImportProgress>>>,
    wait_context: Option<(u64, std::sync::Arc<creator_contracts::TaskContext>)>,
    stem_context: Option<std::sync::Arc<creator_contracts::TaskContext>>,
    file_context: Option<std::sync::Arc<creator_contracts::TaskContext>>,
    relink: Option<std::sync::Arc<session::RelinkPreview>>,
    portable: bool,
    portable_sources: std::collections::BTreeSet<[u8; 32]>,
    portable_review: Option<std::sync::Arc<session::PortableReview>>,
    dependency_issues: Option<std::sync::Arc<Vec<String>>>,
    info: String,
    rail: usize,
    library: bool,
    library_cards: std::sync::Arc<Vec<LibraryCard>>,
    library_note: String,
    library_epoch: u64,
    library_loaded: Option<((u128, u64), Instant)>,
    library_writing: bool,
    library_owner: Option<std::sync::Arc<creator_contracts::TaskContext>>,
    search: String,
    panel: Panel,
    parents: Vec<Panel>,
    recorder: recording::State,
    preview_height: Option<u32>,
    preview_backdrop: Option<u8>,
    pan: bool,
}
impl Default for Editor {
    // CC-50.06 / CC-52. Start without a media grant.
    fn default() -> Self {
        let primary = if cfg!(target_os = "macos") { "Cmd" } else { "Ctrl" };
        let shortcuts: std::collections::BTreeMap<String, String> = ui::SHORTCUTS.iter()
            .flat_map(|(_, rows)| rows.iter())
            .filter_map(|&(id, chord, ..)| chord.strip_prefix("Primary+")
                .map(|keys| (id.to_owned(), format!("{primary}+{keys}"))))
            .collect();
        Self {
            modal: modal::State::default(),
            viewer: Viewer::default(),
            volume: std::sync::Arc::new(std::sync::atomic::AtomicU8::new(100)),
            guide: false, spotlight: None,
            acoustic:None, tracker_opened:None, tracker_size:None, tracker_scroll:0., tracker_drag:None, pulse: None, clipboard: Vec::new(), clipboard_all: false, clipboard_roles: vec![], multi: Default::default(), language_menu:false, sequence_cursor: 0, time_dilation: 0, dilation_input: None, track_scroll: 0., divider_drag: None, snap: true, select_range: true, transition_style: None, queued_transition: None, pending_cuts: None, queued_move: None, media_row: 0, browser: MediaBrowser { collapsed: [[true,false,false,false];2], ..Default::default() }, caption_track:None, caption_target:0, caption_draft:None, caption_page:0, caption_owner:None, caption_note:String::new(), checking_assets: false, track_goal: 0., track_motion: None, piece_press: None, lifting_piece: false, audio_target: 0, visual_target: [0;2], narration_track: 2, pending_media: Default::default(), drop_deadline: None, selected_layer: None, rename_layer: None, layers: Default::default(),
            fullscreen_titlebar: FullscreenTitlebar {
                active: false,
                initial_restore: true,
                clock: chrono::Local::now().format(TITLEBAR_TIME).to_string(),
            },
            preview_gate: Default::default(),
            appearance: accessibility::State::default(),
            window_size: Size::new(1440., 900.),
            media_drawer: false,
            tools_drawer: false,
            perf: performance::State::default(),
            export: export::State::default(),
            history: versions::State::default(),
            start: None,
            elapsed: Duration::ZERO,
            splash: Some(Default::default()),
            home_after_startup: false,
            startup_loading: false,
            shortcuts_ready: false,
            space_down: false,
            density: 1.,
            scene_reload: false,
            scene: SceneEditor{file:"scene.py".into(),expanded:false,..Default::default()},
            session: Default::default(),
            pending_documents: Default::default(),
            media_revision: 0,
            file: false,
            recent_epoch: 0,
            recent_warmup: None,
            opening_project: None,
            recent_projects: None,
            first_edit_help: false,
            first_undo_shown: false,
            first_undo_hint: false,
            auto_save: true,
            auto_save_pending: true,
            auto_save_failed: false,
            auto_save_in_flight: false,
            auto_save_result: None,
            after_auto_save: None,
            auto_save_error: String::new(),
            auto_save_deadline: None,
            auto_save_due: false,
            file_operation: None,
            closing: false,
            menu: None,
            command_index: 0,
            shortcuts: std::sync::Arc::new(shortcuts.clone()),
            command_query: String::new(),
            tools_query: String::new(),
            shortcut_draft: shortcuts,
            diagnostics: Default::default(),
            report_unlimited: false,
            report_open: false,
            help_draft: None,
            report_kind: "Bug",
            report_title: String::new(),
            report_details: iced::widget::text_editor::Content::new(),
            report_busy: false,
            report_submitted: false,
            report_status: String::new(),
            report_labels: Vec::new(),
            report_labels_loaded: None,
            report_labels_loading: false,
            report_labels_generation: 0,
            report_labels_error: String::new(),
            report_labels_open: false,
            report_label_search: String::new(),
            report_selected_extra_labels: std::collections::BTreeSet::new(),
            confirm: None,
            after_save: None,
            busy: false,
            file_navigation: false,
            import_progress: None,
            wait_context: None,
            stem_context: None,
            file_context: None,
            relink: None,
            portable: false,
            portable_sources: std::collections::BTreeSet::new(),
            portable_review: None,
            dependency_issues: None,
            info: String::new(),
            rail: 0,
            library: false,
            library_cards: std::sync::Arc::new(Vec::new()),
            library_note: String::new(),
            library_epoch: 0,
            library_loaded: None,
            library_writing: false,
            library_owner: None,
            search: String::new(),
            panel: Panel::Tools,
            parents: vec![],
            recorder: Default::default(),
            preview_height: None,
            preview_backdrop: None,
            pan: false,
        }
    }
}
impl Editor {
    // The OS owns monitor density. Iced applies this one extra scale to
    // font metrics, native controls, SVGs, the canvas and event coordinates.
    // A very wide monitor must not make controls taller than the window.
    fn ui_scale(&self) -> f64 {
        if self.splash.is_some() {
            return 1.;
        }
        let x = self.window_size.width as f64 / 1440.;
        let y = self.window_size.height as f64 / 900.;
        let fit = x.min(y);
        let longer = x.max(y).min(1.5 * fit);
        let span = fit * 0.65 + longer * 0.35;
        let auto = if span < 1. {
            (1.17 + 0.42 * (span - 1.)).max(1.)
        } else {
            1.17 * span
        };
        auto * f64::from(self.appearance.active.font_percent) / 100.
    }

    fn theme(&self) -> Theme {
        let prefs = if self.perf.open && self.appearance.editing {
            self.appearance.draft
        } else {
            self.appearance.active
        };
        if prefs.red_light {
            static RED_LIGHT: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
                Theme::custom("Red light".into(), iced::theme::Palette {
                    background: iced::Color::BLACK,
                    text: ui::RED_INK,
                    primary: ui::RED,
                    success: ui::RED,
                    danger: iced::color!(0xe05854),
                })
            });
            return RED_LIGHT.clone();
        }
        if !prefs.ultra_dark {
            static STANDARD: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
                let Ok(tokens) = creator_ui::cc_048::resolve_nexyra_theme(
                    &creator_contracts::TaskContext::default(), 1., false) else { return Theme::Dark; };
                let rgba = |[r,g,b,a]: [u8;4]| iced::Color::from_rgba8(r,g,b,f32::from(a)/255.);
                Theme::custom("Nexyra".into(), iced::theme::Palette {
                    background:rgba(tokens.surface), text:rgba(tokens.text), primary:rgba(tokens.focus),
                    success:iced::color!(0x5be6ab), danger:iced::color!(0xff887c),
                })
            });
            return STANDARD.clone();
        }
        let ink = prefs.ink.color();
        Theme::custom(
            "Ultra dark".into(),
            iced::theme::Palette {
                background: iced::Color::BLACK,
                text: ink,
                primary: ink,
                success: ink,
                danger: ink,
            },
        )
    }

    /// CC-08 / CC-54 / CC-58. Keep the fixed fullscreen loading layer until
    /// preferences, hardware discovery and first-run calibration have settled.
    /// Failed preparation uses its existing error/default path, never a false success.
    fn advance(&mut self, t: Duration) {
        self.elapsed = t;
        // A returning user's optional Performance chart must never extend
        // the splash. First-run setup still waits for its measurement.
        if t >= launch::END && !self.perf.open
            && let Some((_, probe)) = self.perf.measuring.take()
        {
            probe.cancel();
        }
        let ready = !self.startup_loading
            || (self.perf.ready && self.perf.measuring.is_none()
                && self.appearance.ready && self.shortcuts_ready && !self.auto_save_pending);
        if t >= launch::END && ready {
            self.splash = None;
            self.startup_loading = false;
        }
    }
    /// CC-50. Replace view and content together only after the pending action succeeded.
    fn replace(&mut self, session: Session) -> Task<Message> {
        if let Some(ctx)=self.caption_owner.take(){ctx.cancelled.store(true,std::sync::atomic::Ordering::Release);}
        self.caption_draft=None;
        self.caption_page=0;
        self.caption_track=None;
        self.caption_note.clear();
        // CC-50.03–06. New Video supplies a fresh, unbound session. Name and
        // publish it before switching. Cancel or failure must leave even a
        // discarded-but-still-open project intact until its successor exists.
        if session.file.is_none() {
            return self.begin(Job::New);
        }
        // CC-32 / CC-50. Abandoned recovery data remains intact until its
        // validated replacement actually becomes the active editor session.
        self.first_undo_hint = false;
        if let Some(workspace) = &session.workspace { workspace.accept(); }
        if let Some(context) = self.stem_context.take() {
            context.cancelled.store(true, std::sync::atomic::Ordering::Release);
        }
        if let Some(old) = self.viewer.owner.take() {
            old.cancelled
                .store(true, std::sync::atomic::Ordering::Release);
        }
        let retired = std::mem::take(&mut self.viewer);
        self.perf.invalidate();
        let chunks = std::mem::take(&mut self.perf.chunks);
        for slot in chunks.values() {
            slot.cancelled.store(true, std::sync::atomic::Ordering::Release);
        }
        let cache = std::mem::take(&mut self.perf.client);
        // CC-147. Retire even a pending request for another copy of this same project.
        if self.scene.owner.is_some() {
            let _ = self.dispatch(Message::Scene(SceneAction::Stop));
        }
        self.scene = SceneEditor {
            file: "scene.py".into(),
            model: std::mem::take(&mut self.scene.model),
            saved_account: self.scene.saved_account,
            usage: std::mem::take(&mut self.scene.usage),
            expanded: false,
            ..Default::default()
        };
        let old = std::mem::replace(&mut self.session, session);
        self.clipboard.clear();
        self.clipboard_roles.clear();
        self.multi=Default::default();
        self.sequence_cursor = 0;
        self.time_dilation = 0;
        self.dilation_input = None;
        self.selected_layer = None;
        self.rename_layer = None;
        self.audio_target = 0;
        self.visual_target = [0; 2];
        self.pending_media.clear();
        self.drop_deadline = None;
        self.track_scroll = 0.;
        self.track_goal = 0.;
        self.track_motion = None;
        self.layers.clear();
        self.perf.last_analysis = None;
        self.perf.shots.clear();
        self.perf.shot_time=None;
        self.perf.bars = Default::default();
        self.perf.covers = Default::default();
        if let Some(job)=self.browser.loading.take(){job.cancelled.store(true,std::sync::atomic::Ordering::Release);}
        self.browser.thumbs.clear();
        self.browser.generation=self.browser.generation.wrapping_add(1);
        self.browser.popup=None;
        self.browser.selected=None;
        self.browser.backdrop=None;
        self.browser.pending=None;
        self.media_row = 0;
        self.auto_save_deadline = None;
        self.auto_save_due = false;
        if self.auto_save_failed { self.auto_save_error.clear(); }
        self.auto_save_failed = false;
        self.media_revision = self.media_revision.wrapping_add(1);
        self.info.clear();
        self.file = false;
        self.menu = None;
        self.search.clear();
        self.rail = 0;
        self.library = false;
        self.library_epoch = self.library_epoch.wrapping_add(1);
        if let Some(owner) = self.library_owner.take() {
            owner.cancelled.store(true, std::sync::atomic::Ordering::Release);
        }
        self.library_cards = std::sync::Arc::new(Vec::new());
        self.library_loaded = None;
        self.library_writing = false;
        self.library_note.clear();
        self.panel = Panel::Tools;
        self.media_drawer = false;
        self.tools_drawer = false;
        self.parents.clear();
        self.recorder.enabled = [false; 3];
        self.recorder.note.clear();
        self.pan = false;
        self.relink = None;
        self.portable = false;
        self.portable_sources.clear();
        self.portable_review = None;
        self.dependency_issues = None;
        // CC-51 / CC-54. Start the existing revision-bound catalog worker
        // while the rest of startup finishes. Never wait for it at handoff.
        let library = if self.session.project.is_some() {
            self.dispatch(Message::LibraryRefresh(false))
        } else { Task::none() };
        // CC-45. Unmapping many LRU entries can be slow on a window thread.
        let sequence = if self.session.splices.is_some() {
            self.dispatch(Message::Sequence)
        } else if self.session.items.len() == 1 && self.session.sequence_seconds.is_none()
            && self.session.items[0].inspected && self.session.items[0].unavailable.is_none()
        {
            self.dispatch(Message::Select(0))
        } else { Task::none() };
        Task::batch([sequence, library, Task::perform(
            async move {
                let _ = tokio::task::spawn_blocking(move || drop((cache, old, retired, chunks))).await;
            },
            |_| Message::Performance(performance::Msg::Poll),
        )])
    }
    /// CC-35 / CC-36. Give every async file command its own cancellation and
    /// expected revision. Opening a different project has no inherited owner.
    fn begin(&mut self, job: Job) -> Task<Message> {
        // CC-41. Export a frozen revision independently of editing and autosave.
        // Reuse the parented chooser without taking the project mutation lock.
        let stems = matches!(job, Job::Stems(_));
        let owner = if matches!(job, Job::Open | Job::OpenPath(_) | Job::OpenSnapshot(_) | Job::New | Job::Sample | Job::ResolvePortable(_) | Job::Restore(..)) {
            None
        } else {
            self.session.project
        };
        let context = std::sync::Arc::new(creator_contracts::TaskContext {
            project: owner.map(|(id, _)| id),
            revision: owner.map(|(_, revision)| revision),
            ..Default::default()
        });
        let mut pending = if stems {
            self.stem_context = Some(context.clone());
            Some((job, context, None))
        } else {
            self.file = false;
            self.busy = true;
            // CC-50 / CC-54. Display the selected filename only after any
            // unsaved-changes decision, for the lifetime of this file operation.
            self.opening_project = match &job {
                Job::OpenPath(path) => Some(path.file_name().unwrap_or_default().to_string_lossy().into_owned()),
                _ => None,
            };
            self.file_navigation = matches!(&job,
                Job::Save(_) | Job::SaveAs(_) | Job::AutoSave(_)
                    | Job::Snapshot(..) | Job::History(_));
            // The automatic history snapshot must not erase the result of Open Recent.
            if !matches!(&job, Job::Snapshot(..)) {
                self.info.clear();
            }
            self.file_operation = match &job {
                Job::Import(..) | Job::Take(..) | Job::Upload(..) => Some("media-import"),
                Job::SceneRevision(..) => Some("scene-revision"),
                Job::SceneClip(..) => Some("scene-clip"),
                Job::Retime(..) => Some("retime"),
                Job::Splices(s,cuts,..) if s.audio_rows > self.session.audio_rows && cuts.iter().any(|p|
                    p.lanes==1 && p.track==s.audio_rows.checked_add(1) && s.scene_placements.contains_key(&p.id)) => Some("animation-video"),
                Job::Splices(s,..) if s.acoustic != self.session.acoustic => Some("acoustic-edit"),
                Job::Splices(s,..) if s.transitions != self.session.transitions => Some("transition-edit"),
                Job::Layer(..) | Job::Layout { .. } | Job::Splices(..) | Job::DeleteMedia(..) => Some("timeline-edit"),
                Job::Undo(_) => Some("undo-edit"),
                Job::Redo(_) => Some("redo-edit"),
                Job::ApplyRelink(..) => Some("media-relink"),
                Job::New => Some("project-created"),
                Job::Sample => Some("sample-project"),
                Job::Restore(..) => Some("version-restoration"),
                _ => None,
            };
            let op = chrono::Utc::now().timestamp_micros();
            self.diagnostics.job = op;
            self.diagnostics.last_failure = None;
            let component = self.file_operation.map(|op|match op {
                "scene-revision"=>"ManimGL source",
                "scene-clip"=>"ManimGL placement",
                _=>op,
            }).unwrap_or(match &job {
                Job::AutoSave(_) => "Auto save",
                Job::Save(_) | Job::SaveAs(_) => "Project save",
                Job::Open | Job::OpenPath(_) | Job::OpenSnapshot(_) => "Project open",
                Job::History(_) | Job::Snapshot(..) => "Version history",
                _ => "Project worker",
            });
            self.diagnostics.operation = component;
            diagnostic!(
                self.diagnostics,
                7,
                1,
                component,
                "Editor::begin",
                "JOB_STARTED",
                op,
                format!(
                    "Staging {component} on the file worker. The editor retains the current project until the worker returns an accepted change. Media count {}.",
                    self.session.items.len()
                )
            );
            self.history.snapshot_in_flight = matches!(&job, Job::Snapshot(..));
            self.history.loading = matches!(&job, Job::History(_));
            self.history.restoring = matches!(&job, Job::Restore(..));
            self.file_context = Some(context.clone());
            // CC-51 / CC-84. An unowned portal dialog can appear behind the
            // maximized editor. Configure its native parent on the window thread,
            // then continue the existing asynchronous import/save transaction.
            self.import_progress = matches!(job, Job::Layer(..) | Job::Import(..) | Job::Take(..) | Job::Upload(..))
                .then(Default::default);
            // CC-50. An explicit document path needs no picker or window round trip.
            // Portable bundles still need the parented destination dialog.
            if let Job::OpenPath(path) = &job
                && path.extension().is_some_and(|e| e.eq_ignore_ascii_case("ccpro"))
            {
                return Task::perform(
                    session::handle(job, context, rfd::AsyncFileDialog::new(), None),
                    Message::Done,
                );
            }
            Some((job, context, self.import_progress.clone()))
        };
        window::get_oldest()
            .then(|id| match id {
                Some(id) => window::run_with_handles(id, |handles| {
                    rfd::AsyncFileDialog::new().set_parent(&handles)
                }).map(Ok),
                None => Task::done(Err("The application window is unavailable. Retry the file action.".to_owned())),
            })
            .then(move |dialog| {
                let Some((job, context, progress)) = pending.take() else { return Task::none(); };
                let owner = context.clone();
                let complete = move |result| if stems {
                    Message::StemsDone(owner.clone(), result)
                } else { Message::Done(result) };
                match dialog {
                    Ok(dialog) => Task::perform(session::handle(job, context, dialog, progress), complete),
                    Err(error) => Task::done(complete(Err(error))),
                }
            })
    }
    /// CC-50.06. Retire active preview only after quit has been resolved.
    fn proceed(&mut self, next: Intent) -> Task<Message> {
        match next {
            Intent::Quit => {
                self.closing = true;
                // CC-06. A capacity wait must not keep the runtime alive
                // after the user has confirmed Quit.
                let _ = self.export_action(export::Msg::Cancel);
                if let Some((owner, _)) = &self.export.preparing {
                    owner.cancelled.store(true, std::sync::atomic::Ordering::Release);
                }
                if let Some(context) = self.stem_context.take() {
                    context.cancelled.store(true, std::sync::atomic::Ordering::Release);
                }
                if self.scene.owner.is_some(){let _=self.dispatch(Message::Scene(SceneAction::Stop));}
                self.pending_documents.clear();
                if let Some(active) = self.viewer.owner.take() {
                    active
                        .cancelled
                        .store(true, std::sync::atomic::Ordering::Release);
                }
                iced::exit()
            }
            Intent::Open => self.begin(Job::Open),
            Intent::OpenPath(path) => self.begin(Job::OpenPath(path)),
            Intent::New => self.replace(Default::default()),
            Intent::Sample => self.begin(Job::Sample),
            confirmed @ Intent::DeleteTime { .. } => self.dispatch(Message::ConfirmedDelete(confirmed)),
            Intent::DeleteSignal(slot,index,revision) => {
                let Some(a)=&self.acoustic else {return Task::none()};
                if self.busy || self.export.busy || self.recorder.commands.is_some()
                    || a.revision!=revision || self.media_revision!=revision
                    || self.panel!=Panel::Action(ACOUSTIC_TRACING,"CC-118")
                    || slot>=11 || slot<8 && slot>=4+a.monitor.voices.load(std::sync::atomic::Ordering::Acquire) {
                    self.info="The sound changed. Reopen Acoustic Signal Tracing.".into();
                    return Task::none();
                }
                let Some(&(clip,_))=a.clips.get(index) else {return Task::none()};
                let removed=a.proxy.map_or(0,|(_,mask)|mask) | (1<<slot);
                self.dispatch(Message::ListenScope{track:a.track,whole:true,play:true,proxy:Some((clip,removed))})
            }
            Intent::CaptionShare(track,target,revision) => {
                use creator_broker::cc_157::{self,Request};
                use creator_contracts::{TaskContext,domain::*};
                use std::{sync::{Arc,atomic::Ordering},time::{SystemTime,Duration}};
                if revision!=self.media_revision || self.caption_owner.is_some() || self.busy
                    || !self.scene.cloud || self.scene.saved_account.is_none(){return Task::none();}
                let Some((project,rev))=self.session.project else{return Task::none()};
                let mut mix=self.session.clone();
                let draft=self.caption_draft.as_ref().filter(|v|v.2==revision)
                    .map_or_else(||mix.band.clone(),|v|v.0.clone());
                let settings=self.perf.config.as_ref().map(|p|p.settings).unwrap_or_default();
                let model=self.scene.model.trim().to_owned();
                let id=SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_nanos();
                let ctx=Arc::new(TaskContext{project:Some(project),revision:Some(rev),job:Some(id),..Default::default()});
                self.caption_owner=Some(ctx.clone());
                self.caption_note=if target.is_some(){"Translating captions…"}else{"Transcribing narration…"}.into();
                return Task::perform(async move {
                    tokio::task::spawn_blocking(move||->Result<_,String>{
                        let profile=ConnectionProfile{provider:"OpenAI".into(),endpoint:cc_157::OPENAI_URL.into(),
                            credential_ref:Some(cc_157::OPENAI_ACCOUNT.into()),model};
                        let request=|data|->Result<String,String>{
                            let consent=ToolScope{grant_id:id.to_string(),files:vec![],allowed_tools:vec![],
                                expiry:SystemTime::now()+Duration::from_secs(180)};
                            let empty=AnimationDraft{classes:vec![],diagnostic:None,selection:Selection::WholeVideo,source:None,prompt:None};
                            let error=|e|match e {
                                creator_contracts::Failure::Invalid(s)|creator_contracts::Failure::Unavailable(s)
                                |creator_contracts::Failure::Cancelled(s)=>s.to_string(),_=>"Caption request failed.".into()
                            };
                            let approval=cc_157::authorize_provider_context(&ctx,&profile,consent,&empty,data).map_err(error)?;
                            tokio::runtime::Handle::current().block_on(
                                creator_broker::cc_158::request_openai_scene_turn(&ctx,approval)).map(|v|v.message).map_err(error)
                        };
                        let mut lines=Vec::new();
                        if let Some(language)=target {
                            let code=*creator_ui::cc_057::LANGUAGES.get(language).ok_or("Choose a caption language.")?;
                            for batch in draft.chunks(32){
                                let kept:Vec<_>=batch.iter().filter(|v|!v.2.trim().is_empty()).collect();
                                if kept.is_empty(){continue;}
                                let reply=request(Request::Translate(kept.iter().map(|v|v.2.clone()).collect(),code.into()))?;
                                let translated:Vec<String>=serde_json::from_str(&reply).map_err(|_|"Invalid caption translation.")?;
                                if translated.len()!=kept.len(){return Err("Incomplete caption translation.".into());}
                                lines.extend(kept.into_iter().zip(translated).map(|(v,text)|(v.0,v.1,text)));
                            }
                            if lines.is_empty(){return Err("Enter caption text first.".into());}
                            return Ok((Arc::new(lines),code.to_owned()));
                        }
                        let pieces=Arc::make_mut(mix.splices.as_mut().ok_or("Add narration to the timeline first.")?);
                        pieces.retain(|p|p.lanes&2!=0 && p.track.unwrap_or_default()==track);
                        let mut spans=Vec::<(i64,i64)>::new();
                        pieces.sort_by_key(|p|p.start);
                        for p in pieces {
                            p.lanes=2;
                            if let Some(last)=spans.last_mut() && p.start<=last.1 {
                                last.1=last.1.max(p.start+p.len);
                            } else {spans.push((p.start,p.start+p.len));}
                        }
                        mix.speech_pcm=true;
                        mix.transitions.clear();
                        let budget=creator_resources::Hardware::detect().budget(&settings);
                        let mut inputs:export::TimelineInputs=(tempfile::tempdir().map_err(|_|"Cannot prepare audio.")?,Default::default());
                        for (mut start,end) in spans {
                            while start<end {
                                if ctx.cancelled.load(Ordering::Acquire){return Err("Stopped.".into());}
                                let stop=end.min(start+48000*60);
                                let (cmd,_)=export::render_splices(&ctx,&mix,None,budget.threads,None,
                                    Some((false,start,stop,48000,360,None)),&mut inputs)?;
                                let pcm=creator_delivery::cc_214::capture(&ctx,cmd,32000*61,Duration::from_secs(120),None)?;
                                // 20 ms energy bins. Split near pauses before sending each phrase,
                                // keeping the original absolute timeline clock, including gaps.
                                let energy:Vec<_>=pcm.chunks(640).map(|b|b.chunks_exact(2)
                                    .map(|v|i16::from_le_bytes([v[0],v[1]]).unsigned_abs() as u32).sum::<u32>()/320).collect();
                                let mut pos=0;
                                while let Some(first)=(pos..energy.len()).find(|&i|energy[i]>65){
                                    let a=first.saturating_sub(4).max(pos);
                                    let limit=(a+300).min(energy.len());
                                    let b=(first+1..limit.saturating_sub(15))
                                        .find(|&i|energy[i..i+15].iter().all(|v|*v<42)).map(|i|i+6)
                                        .unwrap_or_else(||if limit==energy.len(){limit}else{
                                            (a+165..limit).min_by_key(|&i|energy[i]).unwrap_or(limit)});
                                    let text=request(Request::Transcribe(pcm[a*640..(b*640).min(pcm.len())].to_vec()))?;
                                    let (from,to)=(start+a as i64*960,stop.min(start+b as i64*960));
                                    if !text.is_empty() && to>from {lines.push((from,to,text));}
                                    pos=b;
                                }
                                start=stop;
                            }
                        }
                        if lines.is_empty(){return Err("No speech detected.".into());}
                        Ok((Arc::new(lines),"und".into()))
                    }).await.unwrap_or_else(|_|Err("Caption processing interrupted.".into()))
                },move|result|Message::CaptionResult(id,result));
            }
            Intent::UnplaceMedia(index,revision) => {
                if revision != self.media_revision || self.busy || self.export.busy || self.recorder.commands.is_some() {
                    self.info = "Project changed or busy. Select the media again.".into();
                    return Task::none();
                }
                let Some(id) = self.session.items.get(index).and_then(|a|a.source_id.or_else(||a.identity.map(|v|v.0))) else {return Task::none()};
                let session=self.session.clone();
                let cuts=session.splices.as_deref().map(Vec::as_slice).unwrap_or_default();
                if cuts.iter().any(|p|p.source==id && session.poses.get(&p.id).is_some_and(|p|p.locked)){
                    self.info="Unlock this layer first.".into();
                    return Task::none();
                }
                let mut kept:Vec<_>=cuts.iter().filter(|p|p.source!=id).copied().collect();
                let ids=kept.iter().map(|p|p.id).collect::<std::collections::BTreeSet<_>>();
                for p in &mut kept {p.paired_audio=p.paired_audio.filter(|id|ids.contains(id));}
                self.begin(Job::Splices(session,kept,None,vec![]))
            }
            Intent::DeleteMedia(index, _, revision) => {
                if revision != self.media_revision || self.busy || self.export.busy || self.recorder.commands.is_some() {
                    self.info = "Project changed or busy. Select the media again.".into();
                    return Task::none();
                }
                self.begin(Job::DeleteMedia(self.session.clone(), index))
            }
            Intent::DeleteLayer(id, _) => self.dispatch(Message::EditLayer(id, String::new())),
        }
    }
    /// CC-34 / CC-50 / CC-54. A failed or cancelled save also cancels the dependent close.
    fn finish(&mut self, mut result: session::Reply) -> Task<Message> {
        // CC-45.06 / CC-50 / CC-54. Packet jobs retain a snapshot of the
        // session, but selection is read-only and can move while they run.
        // Merge that live selection before first-save ownership is rebound;
        // never replay the worker's older selection over a user's click.
        // CC-54.04. Compare the original grant before adopting a new head.
        // Open and restore deliberately have no inherited project owner.
        if self.file_context.as_ref().is_some_and(|owner|
            owner.project.zip(owner.revision).is_some_and(|grant| Some(grant) != self.session.project))
        {
            result = Err("The project revision changed. The previous result was not applied.".into());
        }
        // A temporary v1 copy or sample is still disposable until UI
        // handoff, even if cancellation arrived after the worker finished.
        if matches!(&result, Ok(Change::Reopened(next)) if next.document.is_none() && next.dirty)
            && self.file_context.as_ref().is_some_and(|owner|
                owner.cancelled.load(std::sync::atomic::Ordering::Acquire))
        {
            result = Ok(Change::Cancelled);
        }
        if self.file_navigation {
            if let Ok(Change::Saved(saved) | Change::History(saved)) = &mut result {
                // A first save can give this same untitled project an ID
                // while its capture worker still owns an in-flight take.
                if self.session.project.is_none() && saved.project.is_some() {
                    if self.recorder.commands.is_some() && self.recorder.project.is_none() {
                        self.recorder.project = saved.project;
                    }
                    if let Some((owner @ None, _, _)) = &mut self.recorder.pending_take {
                        *owner = saved.project;
                    }
                }
                saved.selected = self.session.selected.and_then(|index| self.session.items.get(index))
                    .and_then(|selected| saved.items.iter().position(|item|
                        (selected.source_id.is_some() && item.source_id == selected.source_id)
                            || (item.path == selected.path && item.identity == selected.identity)));
            }
        }
        let op = self.diagnostics.job;
        let component = self.diagnostics.operation;
        if result.is_err() {
            self.diagnostics.last_failure = Some(op);
            diagnostic!(
                self.diagnostics,
                7,
                3,
                component,
                "Editor::finish",
                "JOB_FAILED",
                op,
                format!(
                    "The {component} worker returned an error after {} ms. No replacement session was applied. The editor will display the local error without including personal paths in this log.",
                    (chrono::Utc::now().timestamp_micros() - op) / 1000
                )
            );
        }
        self.file_navigation = false;
        let operation = self.file_operation.take();
        // CC-147.03. Only publish an accepted suggestion after the project
        // writer succeeds. A conflict keeps both copies available for review.
        if operation==Some("scene-clip") {
            self.scene.deploy=None;
            self.scene.progress=None;
            self.scene.placement_failed=result.is_err();
            self.scene.note=match &result {
                Ok(Change::Edited(..))=>{
                    self.scene.studio=false;
                    self.sequence_cursor=self.scene.movie.as_ref().and_then(|m|m.range).map_or(self.scene.anchor,|r|r.0);
                    if let Some(parked) = self.scene.parked.take() {
                        if let Some(active) = self.viewer.owner.take() {
                            active.cancelled.store(true, std::sync::atomic::Ordering::Release);
                        }
                        self.viewer = *parked;
                    }
                    "Animation added to the timeline.".into()
                },
                Err(error)=>error.clone(),
                _=>"Placement cancelled.".into(),
            };
        }
        if operation == Some("scene-revision") {
            self.scene.render_after_save &= matches!(result,Ok(Change::Edited(..)));
            self.scene.note = match &result {
                Ok(Change::Edited(_, _)) => "Revision saved in project history. Use File → Save for a portable copy.".into(),
                Err(error) => error.clone(),
                _ => "Scene revision cancelled.".into(),
            };
        }
        if let Ok(Change::Edited(next, _) | Change::Restored(next) | Change::Reopened(next)) = &result
            && (matches!(&result, Ok(Change::Restored(_) | Change::Reopened(_)))
                || self.session.animation != next.animation)
        {
            // Applied after replace() resets all cross-project permissions.
            self.scene_reload = true;
        }
        let history_work = self.history.snapshot_in_flight || self.history.loading || self.history.restoring;
        let snapshot = self.history.snapshot_in_flight;
        self.history.snapshot_in_flight = false;
        self.history.loading = false;
        self.history.restoring = false;
        if snapshot { self.history.pending = false; }
        if history_work {
            self.history.status = match &result {
                Err(error) => error.clone(),
                Ok(Change::Cancelled) => "Version operation cancelled. Existing versions were kept.".into(),
                _ => String::new(),
            };
        }
        if matches!(&result, Ok(Change::Imported(..) | Change::Edited(..) | Change::Restored(_) | Change::Reopened(_))) {
            if let Some(operation) = operation { self.history.last_operation = operation; }
        }
        let transition_range=(self.viewer.range,self.viewer.range_track);
        // CC-50.06 / CC-52. Only an accepted replacement retires the
        // current presentation. A dismissed picker leaves it untouched.
        if match &result {
            Ok(Change::Imported(..)) => true,
            Ok(Change::Edited(s, _)) => {
                s.selected.and_then(|i| s.items.get(i))
                    != self
                        .session
                        .selected
                        .and_then(|i| self.session.items.get(i))
            }
            _ => false,
        } {
            if let Some(old) = self.viewer.owner.take() {
                old.cancelled
                    .store(true, std::sync::atomic::Ordering::Release);
            }
            // CC-45 / CC-52. Release the old source and decoded
            // pictures off the window thread when switching assets.
            let retired = std::mem::take(&mut self.viewer);
            if let Ok(runtime) = tokio::runtime::Handle::try_current() {
                runtime.spawn_blocking(move || drop(retired));
            }
        }
        // CC-54.05. Retain save failures independently of transient editor
        // notices. A cancelled retry must not resume automatic writes.
        if matches!(component, "Auto save" | "Project save") {
            match &result {
                Err(reason) => {
                    self.auto_save_failed = true;
                    self.auto_save_error = format!("Save failed · {reason}");
                }
                Ok(Change::Saved(saved)) if saved.maintenance_pending => {
                    self.auto_save_failed = true;
                    self.auto_save_error = "Recovery backup pending. Save again before closing.".into();
                }
                Ok(Change::Saved(_)) => {
                    if self.auto_save_failed { self.auto_save_error.clear(); }
                    self.auto_save_failed = false;
                }
                _ => (),
            }
        }
        let next = self.after_save.take();
        self.busy = false;
        self.pending_cuts = None;
        self.file_context = None;
        self.opening_project = None;
        self.import_progress = None;
        if let Ok(Change::Edited(session, _) | Change::Saved(session)) = &result
            && (self.session.file != session.file || self.session.project != session.project)
        {
            if let Some(owner) = self.library_owner.take() {
                owner.cancelled.store(true, std::sync::atomic::Ordering::Release);
            }
            self.library_epoch = self.library_epoch.wrapping_add(1);
            self.library_loaded = None;
            self.library_writing = false;
            self.library_cards = Default::default();
            self.library_note.clear();
            self.library = false;
        }
        match result {
            Err(reason) => self.info = reason,
            Ok(Change::Stems(path, credited)) => self.info=format!("Audio stems saved in {}{}", path.display(),
                            if credited { " · Includes asset-credits.txt" } else { "" }),
            Ok(Change::Cancelled) => (),
            Ok(Change::History(session)) => {
                // CC-32. Snapshot completion can give an untitled project its
                // first durable owner. It does not reset selection or the viewer.
                let bind = self.session.project != session.project || self.session.file != session.file;
                self.session = session;
                if snapshot && self.info.is_empty() {
                    self.info = "Project history is up to date.".into();
                }
                return if bind { self.schedule() } else { Task::none() };
            }
            Ok(Change::Restored(session)) => {
                let cleanup = self.replace(session);
                self.history.last_operation = "version-restoration";
                self.history.pending = false;
                self.info = "Version restored. Your previous working state remains in history.".into();
                return cleanup;
            }
            Ok(Change::RelinkPreview(preview)) => {
                // CC-35. A preview never replaces the current source references.
                if self.session.project == Some(preview.project) {
                    self.relink = Some(preview);
                } else {
                    self.info = "The project changed during the search. Search again.".into();
                }
            }
            Ok(Change::PortableCreated(path, maintenance_pending)) => {
                self.portable = false;
                self.portable_sources.clear();
                self.dependency_issues = None;
                self.info = if maintenance_pending {
                    format!(
                        "Portable project saved; directory durability needs attention: {}",
                        path.display()
                    )
                } else {
                    format!("Portable project saved: {}", path.display())
                };
            }
            Ok(Change::PortableNeeds(review)) => {
                self.info = if review.destination.is_none() {
                    "The current project stays open until the new copy is ready.".into()
                } else {
                    "Choose the required originals before reopening this snapshot.".into()
                };
                self.portable_review = Some(review);
            }
            Ok(Change::DependencyIssues(issues)) => {
                self.dependency_issues = Some(issues);
                self.info =
                    "Resolve these dependencies before creating the portable project.".into();
            }
            Ok(Change::Imported(asset, grants)) => {
                self.session.grants = grants;
                // CC-33. A repeated import of the same original must not
                // create duplicate content IDs in the first v2 snapshot.
                // CC-50.03. Legacy media lists can only append on Save.
                if (self.session.file.is_none() || self.session.project.is_some())
                    && asset.identity.is_some()
                    && let Some(i) = self.session.items.iter().position(|a| a.path == asset.path)
                {
                    self.session.selected = Some(i);
                    if self.session.items[i].identity != asset.identity {
                        // The original changed before the first Save. The
                        // user explicitly inspected this path again.
                        std::sync::Arc::make_mut(&mut self.session.items)[i] = asset;
                        self.media_revision = self.media_revision.wrapping_add(1);
                        self.session.dirty = true;
                    }
                    return self.schedule();
                }
                self.session.selected = Some(self.session.items.len());
                std::sync::Arc::make_mut(&mut self.session.items).push(asset);
                self.media_revision = self.media_revision.wrapping_add(1);
                self.session.dirty = true;
                self.search.clear();
                self.rail = 0;
                self.library = false;
                return self.schedule();
            }
            Ok(Change::Reopened(session)) => {
                if operation.is_none() {
                    self.history.last_operation = if session.dirty { "recovered-edit" } else { "project-opened" };
                }
                self.history.status.clear();
                let cleanup = self.replace(session);
                self.info = if self.session.maintenance_pending {
                    "Project opened. Reopen to retry its recovery backup.".into()
                } else if let Some(notice) = self.session.job_notice.take() {
                    notice.into()
                } else if self.session.items.is_empty() {
                    if let Some(name) = self.session.document.as_deref().and_then(|p| p.file_name()) {
                        format!("Opened {}. This project is empty. Check File > Open Recent for autosaves.", name.to_string_lossy())
                    } else {
                        "Empty project. Import media to begin.".into()
                    }
                } else if self.session.splices.is_some() {
                    "Timeline restored. Select range highlights time. Move clip repositions footage.".into()
                } else if self.session.selected.is_some() {
                    "Project opened.".into()
                } else if self.session.document.is_some() {
                    "Project opened. Select media to begin.".into()
                } else {
                    "Project opened. Import a source to inspect it again.".into()
                };
                return cleanup;
            }
            Ok(Change::Saved(session)) => {
                // CC-34. Once an untitled selection gains a durable owner,
                // fence off the old session result and bind its analysis to
                // the new revision, including a previously queued selection.
                let bind = (self.session.project != session.project || self.session.file != session.file)
                    && session.project.is_some()
                    && session.selected.is_some()
                    && !self.perf.failed;
                if self.session.file != session.file {
                    self.perf.invalidate();
                }
                self.session = session;
                let analysis =
                    if bind && (self.session.maintenance_pending || next != Some(Intent::Quit)) {
                        self.schedule()
                    } else {
                        Task::none()
                    };
                if self.session.maintenance_pending {
                    self.info = "Saved. Recovery backup pending. Save again before closing.".into();
                    return analysis;
                }
                if let Some(action) = next {
                    return Task::batch([analysis, self.proceed(action)]);
                }
                self.info.clear();
                return analysis;
            }
            Ok(Change::Edited(session, message)) => {
                // CC-61.03. A failed or cancelled operation never reaches
                // this branch. Keep the hint passive and out of the timeline.
                self.first_undo_hint = self.first_edit_help && !self.first_undo_shown
                    && session.project.is_some()
                    && matches!(operation, Some("timeline-edit" | "transition-edit" | "retime"
                        | "scene-clip" | "acoustic-edit" | "animation-video"));
                self.first_undo_shown |= self.first_undo_hint;
                if self.session.shots!=session.shots && self.session.items==session.items
                    && self.session.splices==session.splices {
                    self.session=session;
                    self.info="Shot review saved. The timeline is unchanged.".into();
                    return Task::none();
                }
                // Source revisions change no media, timing or viewer selection.
                // Retain the highlighted interval for follow-up generation.
                if self.session.animation != session.animation
                    && self.session.items == session.items && self.session.splices == session.splices
                {
                    self.session = session;
                    self.info = message.into();
                    return Task::none();
                }
                // CC-33 / CC-50. A failed write cannot reach this branch.
                // Leave unrelated analysis and the rest of the editor intact.
                let previous = self
                    .session
                    .selected
                    .and_then(|i| self.session.items.get(i));
                let selected = session.selected.and_then(|i| session.items.get(i));
                // CC-34.06. Undo or redo may advance the project revision
                // while leaving the same original selected. Its in-flight
                // result belongs to the old revision.
                if self.session.trade_show != session.trade_show {
                    if let Some(owner) = self.viewer.owner.take() {
                        owner.cancelled.store(true, std::sync::atomic::Ordering::Release);
                    }
                    self.viewer.playing = false;
                    self.viewer.generation = self.viewer.generation.wrapping_add(1);
                    self.viewer.status = None;
                }
                let transition_changed = self.session.transitions != session.transitions;
                let audition=if operation==Some("transition-edit") && self.viewer.audition.is_none() {
                    session.transitions.iter().find(|t|!t.bypass && !self.session.transitions.contains(t)).copied()
                } else {None};
                // A transition-only commit leaves the source grants, decoder
                // gate and sequence intact. Review cancels the previous owner.
                let reuse_sequence = audition.is_some() && self.viewer.sequence
                    && self.session.splices == session.splices && self.session.items == session.items;
                let mix_applied = operation == Some("acoustic-edit");
                let promoted=operation==Some("animation-video");
                let new_depth=session.audio_rows>self.session.audio_rows &&
                    session.layouts_v1.parallax.values().any(|rows|rows.contains(&(session.audio_rows+1)));
                let camera_changed=operation==Some("timeline-edit") && (self.session.layouts_v1.camera!=session.layouts_v1.camera
                    || self.session.focus!=session.focus) && matches!(self.panel,Panel::Action(_, "CC-92"));
                let reordered = !new_depth && self.session.layouts_v1.parallax.len()==session.layouts_v1.parallax.len()
                    && self.session.layouts_v1.parallax!=session.layouts_v1.parallax;
                let keep_range = if promoted {
                    // A graphics selection becomes a video selection. Preserve
                    // a ruler range spanning the cut on both sides of a gap.
                    let track=session.audio_rows+1;
                    session.splices.iter().flat_map(|s|s.iter()).find(|p|p.track==Some(track)).map(|p|{
                        let range=transition_range.0.unwrap_or((p.start,p.start+p.len,1));
                        if range.2==7 {transition_range} else {(Some((range.0,range.1,1)),track)}
                    })
                } else { (camera_changed || reordered || mix_applied || operation == Some("transition-edit")
                    || transition_changed && self.panel == Panel::Action("Transitions","CC-89"))
                    .then_some(transition_range) };
                if self.session.layouts_v1.size!=session.layouts_v1.size && session.layouts_v1.size[1]>0{
                    self.export.width=session.layouts_v1.size[0].to_string();
                    self.export.height=session.layouts_v1.size[1].to_string();
                    self.export.aspect="Custom";
                }
                let band_changed=self.session.band!=session.band || self.session.band_locale!=session.band_locale;
                if self.caption_owner.as_ref().is_some_and(|ctx|ctx.project.zip(ctx.revision)!=session.project)
                    && let Some(ctx)=self.caption_owner.take() {
                    ctx.cancelled.store(true, std::sync::atomic::Ordering::Release);
                    self.caption_note="Timeline changed. Transcribe the current revision again.".into();
                }
                if band_changed {self.caption_draft=None;self.caption_page=0;self.caption_note.clear();}
                let show_sequence = band_changed || self.session.layouts_v1!=session.layouts_v1 || self.session.frame_recipe!=session.frame_recipe || self.session.poses != session.poses || self.session.focus != session.focus || self.session.scene_placements != session.scene_placements || self.session.acoustic != session.acoustic || transition_changed || session.items.len() < self.session.items.len() || (session.splices.is_some() && !self.viewer.sequence) || self.session.splices != session.splices || self.session.audio_rows != session.audio_rows ||
                    (self.viewer.sequence && self.session.trade_show != session.trade_show);
                let refresh = previous != selected
                    || (self.perf.active.is_some()
                        && !self.perf.failed
                        && self.session.project != session.project);
                let added = (session.audio_rows > self.session.audio_rows).then(|| 3 + u64::from(session.audio_rows));
                if let Some(id) = added && let Some(index) = session.rows.iter().position(|r| r.0 == id) {
                    self.track_scroll = self.track_scroll.min(index as f32).max(index.saturating_sub(5) as f32);
                    self.track_goal = self.track_scroll;
                    self.track_motion = None;
                }
                let limit = session.rows.len().saturating_sub(6) as f32;
                self.track_scroll = self.track_scroll.min(limit);
                if self.track_goal > limit {
                    self.track_goal = limit;
                    self.track_scroll = limit;
                    self.track_motion = None;
                }
                // CC-55.05. Keep a moved clip targeted for repeated nudges.
                // A replacement, split or deleted clip must not inherit focus.
                if let Some((target,card))=&mut self.scene.card && target.is_none()
                    && let Some((&id,_))=session.poses.iter().find(|(id,v)|!self.session.poses.contains_key(id) && v.card.as_ref()==Some(card)) {
                    *target=Some(id);
                }
                let moved = self.viewer.piece.filter(|&id|
                    operation == Some("timeline-edit") && self.viewer.sequence
                    && self.session.splices.iter().flat_map(|s| s.iter()).find(|p| p.id == id)
                        .is_some_and(|prior| session.splices.iter().flat_map(|s| s.iter()).any(|p|
                            p.start != prior.start && *p == creator_contracts::domain::Splice {
                                start: p.start, ..*prior
                            })));
                if moved.is_none() { self.multi=Default::default(); }
                self.session = session;
                self.relink = None;
                self.media_revision = self.media_revision.wrapping_add(1);
                self.search.clear();
                self.rail = 0;
                self.library = false;
                let task = if refresh && !show_sequence {
                    self.schedule()
                } else {
                    Task::none()
                };
                self.info = if self.session.maintenance_pending {
                    "Edit saved. Recovery backup pending. Save to retry.".into()
                } else if operation==Some("scene-clip") {
                    "Animation added to the timeline. Undo to revert.".into()
                } else {
                    message.into()
                };
                if reuse_sequence && let Some(t) = audition {
                    self.viewer.selection_revision = Some(self.media_revision);
                    self.transition_style = None;
                    let analysis = if refresh { self.schedule() } else { Task::none() };
                    return Task::batch([analysis, self.dispatch(Message::ReviewTransition(t, self.media_revision))]);
                }
                if show_sequence {
                    let resume = operation == Some("retime") && self.viewer.playing;
                    let play_camera=camera_changed && self.viewer.range.is_some() &&
                        !self.session.layouts_v1.camera.is_empty();
                    let sequence = self.dispatch(if audition.is_some() || play_camera {
                        Message::PrepareReview
                    } else { Message::Sequence });
                    if self.viewer.sequence {
                        if new_depth && matches!(self.panel,Panel::Action(_, "CC-92")){
                            self.viewer.camera=creator_contracts::domain::CameraMove{
                                mode:creator_contracts::domain::CameraMode::Parallax,zoom:118,..Default::default()};
                            self.viewer.aiming=false;
                        }
                        self.viewer.piece = moved;
                        if let Some(id)=moved && let Some(p)=self.session.splices.iter()
                            .flat_map(|s|s.iter()).find(|p|p.id==id) {
                            self.viewer.range_track=p.track.unwrap_or_default();
                        }
                        self.viewer.selection_revision = moved.map(|_| self.media_revision);
                        if let Some((range,track))=keep_range {
                            self.viewer.range=range.filter(|(_,b,_)|*b<=self.viewer.duration.unwrap_or(0));
                            self.viewer.range_track=track;
                            self.viewer.selection_revision=Some(self.media_revision);
                            self.transition_style=None;
                            self.info=if reordered {"Depth order updated · Undo to revert".into()}
                                else if camera_changed {"Camera edit saved · Undo to revert".into()} else if promoted {"Animation moved to Video. Choose a transition or undo to revert.".into()}
                                else if mix_applied {"Audio mix applied · Undo to revert".into()}
                                else if audition.is_some() {"Transition applied · Previewing selection · Undo to revert".into()}
                                else {"Transition updated. Undo to revert.".into()};
                        }
                    }
                    if new_depth && let Some((id,name,_))=self.session.rows.iter()
                        .find(|row|row.0==u64::from(self.visual_target[1])+2) {
                        let _=self.dispatch(Message::PickLayer(*id,name.clone(),None));
                    }
                    let play = if mix_applied && self.panel==Panel::Action(ACOUSTIC_TRACING,"CC-118")
                        && let Some(a)=self.acoustic.as_ref() {
                        self.dispatch(Message::ListenScope{track:a.track,whole:a.whole,play:false,proxy:None})
                    } else if let Some(t)=audition {
                        self.dispatch(Message::ReviewTransition(t,self.media_revision))
                    } else if play_camera && self.viewer.sequence && self.viewer.range.is_some(){
                        self.dispatch(Message::PreviewSelection)
                    } else if resume { self.dispatch(Message::PlayPause) } else { Task::none() };
                    return Task::batch([task, sequence, play]);
                }
                return task;
            }
        }
        Task::none()
    }
    /// CC-53. One nested panel stack. No chooser action modifies media.
    fn show(&mut self, target: Panel) {
        // CC-53.01–04 / .06. Validate the actual typed panel transition
        // before changing the visible inspector. An absent clip is never
        // reinterpreted as the entire project, and this read-only operation
        // neither saves nor mutates any timeline state.
        if !matches!(target, Panel::Record | Panel::Hidden) {
            use creator_contracts::domain::{Panel as InspectorPanel, PanelAction, Rate,
                Selection, TimeSpan, Timestamp};
            let rate = Rate {
                numerator: std::num::NonZeroU32::new(48_000).unwrap(),
                denominator: std::num::NonZeroU32::new(1).unwrap(),
            };
            let selection = if target == Panel::Action("Record narration", "CC-119") {
                Selection::Moment(Timestamp { ticks: self.recorder.narration_at.unwrap_or(0), rate })
            } else if let Some((from, to, mask)) = self.viewer.range {
                if mask == 7 && from == 0 && Some(to) == self.viewer.duration {
                    Selection::WholeVideo
                } else {
                    Selection::Range(TimeSpan {
                        start: Timestamp { ticks: from, rate }, end_exclusive: Timestamp { ticks: to, rate }
                    })
                }
            } else if let Some(id) = self.viewer.piece {
                Selection::Clips(vec![creator_contracts::domain::ClipId(id.into())])
            } else if self.session.selected.is_none() && !self.viewer.sequence
                && !matches!(target, Panel::Action(_, "CC-85" | "CC-99" | "CC-119" | "CC-101" | "CC-128" | "CC-147")) {
                Selection::Clips(Vec::new())
            } else if self.viewer.end > self.viewer.start {
                Selection::Range(TimeSpan {
                    start: Timestamp { ticks: self.viewer.start, rate },
                    end_exclusive: Timestamp { ticks: self.viewer.end, rate },
                })
            } else {
                Selection::Moment(Timestamp {
                    ticks: self.viewer.position.max(0), rate,
                })
            };
            let typed = |target| match target {
                Panel::Tools => InspectorPanel::Tools,
                Panel::Export => InspectorPanel::Export,
                Panel::Chooser => InspectorPanel::Chooser,
                Panel::More => InspectorPanel::More,
                Panel::Action(_, "CC-92" | "CC-94") => InspectorPanel::Focus,
                Panel::Action(_, "CC-127") => InspectorPanel::Impact,
                Panel::Action(_, "CC-128" | "CC-119") => InspectorPanel::Music,
                Panel::Action(_, "CC-112" | "CC-113") => InspectorPanel::Captions,
                Panel::Action(_, "CC-117" | "CC-118") => InspectorPanel::Cleanup,
                Panel::Action(_, "CC-103" | "CC-104") => InspectorPanel::Camera,
                Panel::Action(..) => InspectorPanel::Graphics,
                Panel::Record | Panel::Hidden => InspectorPanel::Tools,
            };
            let context = creator_contracts::TaskContext::default();
            if creator_ui::cc_053::navigate_timeline_inspector(
                &context, &selection, &self.parents.iter().copied().chain([self.panel]).map(typed).collect::<Vec<_>>(),
                PanelAction::Push(typed(target)),
            ).is_err() {
                self.info = "Choose a source or an explicit edit range before opening this tool.".into();
                return;
            }
        }
        self.file = false;
        self.menu = None;
        self.media_drawer = false;
        self.tools_drawer = target != Panel::Hidden;
        if target == self.panel {
            return;
        }
        if matches!(target, Panel::Action(..) | Panel::More) {
            if let Some(pos) = self.parents.iter().position(|p| *p == target) {
                self.parents.truncate(pos);
            } else if self.panel != Panel::Hidden {
                self.parents.push(self.panel);
            }
        } else {
            self.parents.clear();
        }
        if target == Panel::Action(ACOUSTIC_TRACING,"CC-118") {
            self.tracker_size = None;
            self.tracker_scroll=0.;
            self.tracker_opened = (!self.modal.reduced).then(Instant::now);
        }
        self.panel = target;
    }
    // CC-55.01–04. Resolve shortcuts against live editor state, not a
    // captured subscription closure (iced 0.13 requires a fn pointer).
    fn shortcut_action(&self, key: keyboard::Key, m: keyboard::Modifiers) -> Option<Message> {
        if matches!(key.as_ref(), keyboard::Key::Named(keyboard::key::Named::Escape)) {
            return Some(Message::Back);
        }
        if self.menu == Some("Shortcuts") || self.report_open { return None; }
        if m.is_empty() && !self.file && self.menu.is_none() && !self.modal.open
            && !self.modal.waiting && !self.perf.open && !self.closing
            && self.recorder.commands.is_none()
            && matches!(key.as_ref(), keyboard::Key::Named(keyboard::key::Named::Space)
                | keyboard::Key::Character(" "))
        {
            return Some(Message::PlayPause);
        }
        // CC-55.01–02. Native menu keys do not replace editable project chords
        // or intercept text entry in the report/shortcut editor.
        if m.is_empty() && matches!(key.as_ref(), keyboard::Key::Named(keyboard::key::Named::F1)) {
            return Some(Message::Documentation);
        }
        if !cfg!(target_os = "macos") && m.alt() && !m.control() && !m.logo() && !m.shift() {
            return match key.as_ref() {
                keyboard::Key::Character(s) if s.eq_ignore_ascii_case("f") => Some(Message::File),
                keyboard::Key::Character(s) if s.eq_ignore_ascii_case("h") => Some(Message::Menu("Help")),
                _ => None,
            };
        }
        let base = match key.as_ref() {
            keyboard::Key::Character(s) => s.to_ascii_lowercase(),
            _ => return None,
        };
        if !m.command() || (m.logo() && m.control()) { return None; }
        // Preserve a saved binding that already owns this chord. Save As uses
        // the conventional fallback only when the configurable map does not.
        let save_as = !m.alt() && m.shift() && base == "s";
        let primary = if cfg!(target_os = "macos") { "cmd" } else { "ctrl" };
        let mut parts = vec![primary.to_owned()];
        if m.alt() { parts.push("alt".into()); }
        if m.shift() { parts.push("shift".into()); }
        parts.push(if base == "," { "comma".into() } else { base });
        let current = parts.join("+");
        let command = self.shortcuts.iter()
            .find(|(_, chord)| {
                let mut modifiers = std::collections::BTreeSet::new();
                let mut base = None;
                for word in chord.split('+') {
                    let part = word.trim().to_ascii_lowercase();
                    let part = match part.as_str() {
                        "control" => "ctrl".into(),
                        "command" | "meta" => "cmd".into(),
                        "option" => "alt".into(),
                        "," => "comma".into(),
                        _ => part,
                    };
                    if matches!(part.as_str(), "ctrl" | "cmd" | "alt" | "shift") {
                        modifiers.insert(part);
                    } else { base = Some(part); }
                }
                let mut desired = vec![primary.to_owned()];
                for word in ["alt", "shift"] {
                    if modifiers.contains(word) { desired.push(word.into()); }
                }
                if let Some(base) = base { desired.push(base); }
                desired.join("+") == current
            })
            .map(|(name, _)| name.as_str());
        self.command_by_id(command.or(save_as.then_some("save-as"))?)
    }

    // CC-55.01. One command registry for editable chords and the native
    // keyboard chooser. Resolve again on activation after background changes.
    fn command_by_id(&self, id: &str) -> Option<Message> {
        let command = Some(id);
        match command {
            Some("new") => Some(Message::Intent(Intent::New)),
            Some("open") => Some(Message::Intent(Intent::Open)),
            Some("save") => Some(Message::Save),
            Some("import") => Some(Message::Import(None)),
            Some("undo") => Some(Message::Undo),
            Some("redo") => Some(Message::Redo),
            Some("settings") => Some(Message::Performance(performance::Msg::Open)),
            Some("quit") => Some(Message::Intent(Intent::Quit)),
            Some(_) if self.file || self.menu.is_some_and(|menu| menu != "Commands") || self.perf.open || self.modal.open
                || self.modal.waiting || self.confirm.is_some() || self.closing => None,
            Some("animation") => Some(Message::Scene(SceneAction::OpenStudio)),
            Some("record") => Some(Message::Show(Panel::Record)),
            Some("take" | "finish") if self.recorder.pending.is_none()
                && self.recorder.check.is_none() && self.recorder.commands.is_some() => {
                use creator_ipc::capture::{Control, Update};
                let action = match (command, &self.recorder.status) {
                    (Some("take"), Some(Update::Preview { .. })) => Control::Start,
                    (Some("take"), Some(Update::Live { paused: false, .. })) => Control::Pause,
                    (Some("take"), Some(Update::Live { paused: true, .. })) => Control::Resume,
                    (Some("finish"), Some(Update::Live { .. })) => Control::Stop,
                    _ => return None,
                };
                Some(Message::Record(recording::Action::Command(action)))
            }
            Some("export") => Some(Message::Show(Panel::Export)),
            Some("copy") => Some(Message::CopyRange),
            Some("paste") => Some(Message::PasteRange),
            Some("range-tool") => Some(Message::SelectTool(true)),
            Some("move-tool") => Some(Message::SelectTool(false)),
            Some("duplicate") => Some(Message::Precision(creator_contracts::domain::TrimKind::Duplicate, None)),
            Some("join") => Some(Message::Precision(creator_contracts::domain::TrimKind::Join, None)),
            Some("snap") => Some(Message::ToggleSnap),
            Some("link") => Some(Message::Precision(creator_contracts::domain::TrimKind::Link, None)),
            Some("before") => Some(Message::CutSide(true)),
            Some("after") => Some(Message::CutSide(false)),
            Some("split") => Some(Message::Show(Panel::Action("Split", "CC-82"))),
            Some("play") => Some(Message::PlayPause),
            Some("stop") => Some(Message::StopViewer),
            Some("in") => Some(Message::SetIn),
            Some("out") => Some(Message::SetOut),
            Some("save-as") => Some(Message::SaveAs),
            _ => None,
        }
    }
    fn command_enabled(&self, command: &Message) -> bool {
        use Message::*;
        match command {
            ReportOpen(_) => !matches!(self.after_save, Some(crate::Intent::Quit)),
            Documentation => option_env!("NEXYRA_DOCS_URL").is_some_and(|url|
                url.starts_with("https://") && url.len() <= 2048 && !url.chars().any(char::is_whitespace)),
            Performance(performance::Msg::Open) => !self.perf.saving,
            Record(recording::Action::Command(_)) => self.recorder.pending.is_none() && self.recorder.check.is_none(),
            FirstEditHelp => !self.auto_save_pending,
            Undo | Redo | Portable => !self.busy && self.session.project.is_some(),
            PasteRange => !self.busy && !self.clipboard.is_empty(),
            SetIn | SetOut | ClearRange | ViewerFullscreen | CopyRange | CutSide(_)
            | Precision(..) | Show(Panel::Action("Split", _)) | PlayPause | StopViewer =>
                !self.busy && self.session.selected.is_some(),
            _ => !self.busy,
        }
    }
    /// CC-54 / CC-58. Reconcile the shared modal after every action, including
    /// early-returning asynchronous routes. Decoration never delays the action.
    fn update(&mut self, message: Message) -> Task<Message> {
        if let Message::MediaScroll(row) = message
            && self.browser.popup.is_none() && self.browser.pending.is_none()
        {
            self.media_row = row;
            return Task::none();
        }
        // Complete background jobs even while another dialog owns input.
        if let Message::MediaThumbnailReady(owner, key, result) = message {
            if self
                .browser
                .loading
                .as_ref()
                .is_some_and(|job| std::sync::Arc::ptr_eq(&owner, job))
            {
                self.browser.loading = None;
                if !owner.cancelled.load(std::sync::atomic::Ordering::Acquire) {
                    self.browser.thumbs.push_front((key, result));
                    self.browser.thumbs.truncate(48);
                    self.browser.generation = self.browser.generation.wrapping_add(1);
                }
            }
            return Task::none();
        }
        if let Message::MediaThumbnail(i, rev) = message {
            if self.browser.loading.is_some() || self.media_revision != rev {
                return Task::none();
            }
            let Some(asset) = self.session.items.get(i).cloned() else {
                return Task::none();
            };
            let Some((key, bytes)) = asset.identity.filter(|identity| {
                asset.inspected
                    && asset.unavailable.is_none()
                    && asset.width > 0 && asset.height > 0
                    && (self.session.project.is_none() || self.session.approved.get(&asset.path) == Some(identity))
            }) else {
                return Task::none();
            };
            if self.browser.thumbs.iter().any(|v| v.0 == key) {
                return Task::none();
            }
            let owner = std::sync::Arc::new(creator_contracts::TaskContext::default());
            self.browser.loading = Some(owner.clone());
            let workspace = self.session.workspace.clone();
            let gate = self.preview_gate.clone();
            return Task::perform(
                async move {
                    let still = creator_probe::is_still(&asset.format);
                    let lock = if still { Some(gate.lock_owned().await) } else { None };
                    let active = owner.clone();
                    let result = tokio::task::spawn_blocking(move || {
                        let (_workspace, _lock) = (workspace, lock);
                        let scale = (720. / asset.width as f64).min(480. / asset.height as f64).min(1.);
                        let (w, h) = (
                            ((asset.width as f64 * scale).round() as u32).max(1),
                            ((asset.height as f64 * scale).round() as u32).max(1),
                        );
                        let rgba = Self::verified_picture(&asset, &active, key, bytes,
                            (!still).then_some((w, h))).ok()?;
                        let rgba = if still && scale < 1. {
                            let src = image::RgbaImage::from_raw(asset.width, asset.height, rgba)?;
                            image::imageops::thumbnail(&src, w, h).into_raw()
                        } else {
                            rgba
                        };
                        use iced::widget::image::Handle;
                        let src = image::RgbaImage::from_raw(w, h, rgba)?;
                        let factor = (320. / w as f64).min(200. / h as f64);
                        let small = (factor < 1.).then(|| {
                            let tw = ((factor * w as f64).round() as u32).max(1);
                            let th = ((factor * h as f64).round() as u32).max(1);
                            Handle::from_rgba(tw, th, image::imageops::thumbnail(&src, tw, th).into_raw())
                        });
                        let large = Handle::from_rgba(w, h, src.into_raw());
                        Some((small.unwrap_or_else(|| large.clone()), large))
                    })
                    .await
                    .ok()
                    .flatten();
                    (owner, key, result)
                },
                |(owner, key, result)| Message::MediaThumbnailReady(owner, key, result),
            );
        }
        if let Message::MediaBackdrop(token, rev, handle) = message {
            if token == self.browser.capture && rev == self.media_revision {
                if let Some(index) = self.browser.pending.take() {
                    self.browser.popup = Some((MediaPopup::Preview(index), rev));
                }
                if handle.is_some() && matches!(self.browser.popup, Some((MediaPopup::Preview(_), _))) {
                    self.browser.backdrop = handle;
                    self.browser.generation = self.browser.generation.wrapping_add(1);
                }
            }
            return Task::none();
        }
        if matches!(
            message,
            Message::Search(_)
                | Message::Rail(_)
                | Message::Library(_)
                | Message::LibraryReady(..)
                | Message::ToggleMedia
        ) {
            self.browser.selected = None;
            self.browser.pending = None;
            self.browser.popup = None;
            self.browser.backdrop = None;
        }
        if self.browser.popup.is_some() || self.browser.pending.is_some() {
            match &message {
                Message::KeyPressed(keyboard::Key::Named(keyboard::key::Named::Escape), _) => {
                    self.browser.popup = None;
                    self.browser.pending = None;
                    self.browser.backdrop = None;
                    return Task::none();
                }
                Message::MediaGroup(..)
                | Message::Select(_)
                | Message::MediaPlacement(..)
                | Message::MediaCheckout(..)
                | Message::Import(_)
                | Message::Upload(_)
                | Message::Locate
                | Message::RelinkFolder
                | Message::Show(_)
                | Message::DeleteMedia(..)
                | Message::LibraryRefresh(_)
                | Message::MediaChoose(..)
                | Message::MediaScroll(_) => {
                    self.browser.popup = None;
                    self.browser.pending = None;
                    self.browser.backdrop = None;
                }
                _ => (),
            }
        }
        // CC-62. Never route the mirror's geometry, focus or close through
        // the main editor. Late events from retired windows are harmless.
        if let Message::SpacePressed(id)=message {
            if self.appearance.primary.is_some_and(|main| main!=id) {return Task::none();}
            return self.update(Message::KeyPressed(keyboard::Key::Named(keyboard::key::Named::Space),keyboard::Modifiers::empty()));
        }
        if let Message::Window(id,event)=&message && self.appearance.primary.is_some_and(|main|main!=*id) {
            if self.appearance.viewer.is_some_and(|(viewer,_)|viewer==*id)
                && matches!(event, window::Event::CloseRequested | window::Event::Closed) {
                return self.appearance_action(accessibility::Action::CloseViewer);
            }
            return Task::none();
        }
        if let Message::Appearance(action @ (accessibility::Action::ProbeDisplays
            | accessibility::Action::Displays(..)))=message {
            return self.appearance_action(action);
        }
        if (self.recorder.commands.is_some() || self.export.busy)
            && let Some((_, proxy)) = self.perf.proxy.take()
        {
            proxy.owner.cancelled.store(true, std::sync::atomic::Ordering::Release);
        }
        if self.recorder.commands.is_some() || self.export.busy {
            use std::sync::atomic::Ordering;
            for slot in self.perf.chunks.values() {
                if !slot.complete.load(Ordering::Acquire) {
                    slot.cancelled.store(true, Ordering::Release);
                }
            }
        }
        let refresh_motion = matches!(&message, Message::Window(_, window::Event::Focused)
            | Message::Appearance(accessibility::Action::Loaded(_)));
        let original_range = self.viewer.range;
        let before = self.session.project;
        let source_before = self.session.selected;
        let surfaces = (self.media_drawer,self.tools_drawer,self.panel,self.file,self.menu,self.perf.open);

        let studio_tab = |s: &SceneEditor| if s.shelf { 2 } else { u8::from(s.manual) };
        let old_tab = studio_tab(&self.scene);
        let was_studio = self.scene.studio;
        let modal_waiting = self.modal.waiting;
        let changed = matches!(
            &message,
            Message::ReportTitle(_)
                | Message::ReportDetails(_)
                | Message::ReportKind(_)
                | Message::ReportLabelsLoaded(..)
                | Message::ReportLabelToggle(_)
                | Message::ReportFinished(Ok(_))
        );
        let camera_open = matches!(self.panel, Panel::Action(_, "CC-92"));
        let was_targeting = camera_open && self.viewer.aiming
            && self.viewer.camera.mode!=creator_contracts::domain::CameraMode::Parallax;
        let selected = (self.viewer.range, self.viewer.range_track, self.viewer.piece);
        let camera_gesture = matches!(message, Message::SetSelection(..) | Message::PickPiece(..)
            | Message::PickLayer(..) | Message::ApplyRange | Message::Show(Panel::Action(_, "CC-92")));
        let applying_camera = matches!(message, Message::CameraEdit("apply", _));
        let revision = self.media_revision;
        let mut task = match message {
            // CC-32 / CC-54. Independent completions must reach the
            // save scheduler even under a modal, recording or a live edit.
            Message::AutoSaveDue(deadline) => {
                if self.auto_save_deadline == Some(deadline) {
                    self.auto_save_deadline = None;
                    self.auto_save_due = true;
                }
                Task::none()
            }
            Message::AutoSaveFinished(generation, reply) => {
                self.auto_save_result = Some((generation, reply));
                Task::none()
            }
            #[cfg(target_os="linux")]
            Message::Record(action @ recording::Action::Controller(_)) => self.record_action(action),
            Message::Diagnostics(action) => self.diagnostics_action(action),
            Message::TitlebarClock(clock) => {
                self.fullscreen_titlebar.clock = clock;
                return Task::none();
            }
            Message::Appearance(action @ accessibility::Action::HostMotion(_)) =>
                self.appearance_action(action),
            Message::ModalTick(now) => { self.modal.tick(now); Task::none() }
            Message::ModalCaptured(owner, shot) => {
                let dark = self.theme().palette().background == iced::Color::BLACK;
                self.modal.captured(owner, shot, dark)
            }
            Message::ModalBlurred(owner, image) => { self.modal.blurred(owner, image); Task::none() }
            message => {
                if matches!(&message, Message::TitlebarMinimize | Message::TitlebarRestore | Message::TitlebarQuit | Message::EditorFullscreen) {
                    self.file = false;
                    if matches!(self.menu, Some("Help" | "Versions" | "Recent")) { self.menu = None; }
                }
                self.dispatch(message)
            }
        };
        // Arm once per selection or panel entry. Esc stays disengaged during
        // subsequent redraws, pointer movement and asynchronous frame arrival.
        if matches!(self.panel, Panel::Action(_, "CC-92")) {
            let v = &mut self.viewer;
            let selection = (v.range, v.range_track, v.piece);
            let changed = !camera_open || selected != selection || revision != self.media_revision;
            if !applying_camera && (changed || camera_gesture) && (!v.playing || camera_gesture || !camera_open)
                && (v.range.is_some_and(|(a,b,mask)| b>a && mask&5!=0)
                || v.range.is_none() && v.piece.is_some_and(|id|
                    self.session.occurrence_index.get(&id).and_then(|&index|
                        self.session.splices.as_ref()?.get(index)).is_some_and(|p|p.lanes&5!=0))) {
                v.aiming = true;
                self.pan = false;
            }
            let pause = v.aiming && v.playing && (camera_gesture || !camera_open);
            // Compile the guide only when its inputs change. A hover, frame
            // delivery or draft keystroke must never rebuild the spline.
            if v.camera.mode == creator_contracts::domain::CameraMode::KenBurns {
                let size = self.session.layouts_v1.size;
                let compile = v.scan_key.as_ref().is_none_or(|(m,s)| m!=&v.camera || *s!=size);
                if compile {
                    let aspect = if size[1]==0 {16./9.} else {f64::from(size[0])/f64::from(size[1])};
                    v.scan_plan = creator_graphics::cc_093::plan_live_pan(
                        &Default::default(), &v.camera, aspect).ok()
                        .map(std::sync::Arc::new);
                    v.scan_key = Some((v.camera.clone(),size));
                }
            } else {
                v.scan_plan = None;
                v.scan_key = None;
            }
            if pause { task = Task::batch([task, self.dispatch(Message::PlayPause)]); }
        } else if camera_open {
            self.viewer.aiming = false;
        }
        let targeting = matches!(self.panel, Panel::Action(_, "CC-92")) && self.viewer.aiming
            && self.viewer.camera.mode!=creator_contracts::domain::CameraMode::Parallax;
        // The playhead may still be on an earlier image. Aim on the selected
        // picture, once per user selection or panel entry, never during review.
        let v=&self.viewer;
        if v.sequence && !v.playing && !self.busy && !self.closing {
            let seek=(v.aiming && matches!(self.panel,Panel::Action(_, "CC-92"))
                && (camera_gesture || !camera_open || selected!=(v.range,v.range_track,v.piece) && !applying_camera && revision==self.media_revision))
                .then(||v.range.or_else(||{
                    let p=self.session.splices.as_ref()?.get(*self.session.occurrence_index.get(&v.piece?)?)?;
                    Some((p.start,p.start+p.len,p.lanes))
                })).flatten().filter(|&(a,b,mask)| mask&5!=0 && b>a && !(a..b).contains(&v.position)
                    && v.duration.is_some_and(|n|a<n)).map(|r|r.0);
            if let Some(position)=seek.or_else(||(targeting!=was_targeting && v.owner.is_none()
                && !self.session.layouts_v1.camera.is_empty()).then_some(v.position)) {
                task=Task::batch([task,self.dispatch(Message::Scrub(position))]);
            }
        }
        // CC-58.06. Keep host, launch and saved preferences independent.
        // A host update can interrupt a press or hover while a dialog is open.
        if refresh_motion {
            task = Task::batch([task, self.appearance_action(accessibility::Action::RefreshMotion)]);
        }
        let reduced = self.appearance.force_reduced || self.appearance.host_reduced
            || self.appearance.active.reduce_motion;
        if reduced && !self.modal.reduced {
            self.pulse = None;
            self.tracker_opened = None;
            self.track_scroll = self.track_goal;
            self.track_motion = None;
            self.viewer.controls_fade = None;
            self.viewer.controls_alpha = if self.viewer.hovering { 1. } else { 0. };
            self.modal.reduced = true;
            self.modal.tick(Instant::now());
        }
        self.modal.reduced = reduced;
        // CC-147. A stale grant cannot cross a project or selection change.
        if !self.perf.open {
            self.scene.settings = false;
        }
        if !self.scene.settings {
            self.scene.manim_prompt = None;
            // CC-157. Drop untested credentials and their associated model
            // options together, including on a tab change after discovery.
            use secrecy::ExposeSecret;
            if !self.scene.key.expose_secret().is_empty() {
                self.scene.key = Default::default();
                self.scene.models = None;
            }
        }
        let editing_scene = self.scene.studio && !self.perf.open;
        if before != self.session.project
            || original_range != self.viewer.range
            || !(editing_scene || self.scene.settings)
        {
            // Local renders own immutable inputs. Only a different project
            // retires them. Cloud requests still lose their one-use grants.
            if self.scene.owner.is_some() && (self.scene.operation!=Some(SceneJob::Render)
                || before.map(|p|p.0)!=self.session.project.map(|p|p.0)) {
                let _ = self.dispatch(Message::Scene(SceneAction::Stop));
            }
            self.scene.shared_frame=None;
            self.scene.share_range = false;
            self.scene.share_source = false;
            // Keep the session switch independent of one-use context grants.
        }
        if std::mem::take(&mut self.scene_reload) {
            let scene = &mut self.scene;
            if scene.candidate.is_some() && self.session.animation.is_some() {
                scene.history.push((scene.file.clone(), scene.editor.text(), scene.community));
            }
            if !scene.render_after_save {
                scene.chat_source = None;
            }
            scene.candidate = None;
            scene.prior_inspection = None;
            scene.share_source = false;
            scene.diagnostic = None;
            scene.classes.clear();
            scene.files.clear();
            scene.resources.clear();
            scene.entry = None;
            scene.file = "scene.py".into();
            scene.editor = Default::default();
            if let Some(tree) = &self.session.animation {
                scene.files.clone_from(&tree.files);
                        scene.resources.clone_from(&tree.resources);
                scene.file.clone_from(&tree.active);
                scene.entry.clone_from(&tree.scene);
                scene.classes.extend(tree.scene.iter().cloned());
                scene.editor = iced::widget::text_editor::Content::with_text(&tree.files[&tree.active]);
            }
        }
        if !self.busy && std::mem::take(&mut self.scene.render_after_save)
            && self.scene.studio && !self.perf.open {
            task=Task::batch([task,self.dispatch(Message::Scene(SceneAction::Start(SceneJob::Render)))]);
        }
        if changed && self.help_draft.is_some() {
            self.save_draft();
        }
        if self.splash.is_none() && std::mem::take(&mut self.home_after_startup) {
            task = Task::batch([task, self.dispatch(Message::EditorHome)]);
        }
        // CC-56.02. Focus the first editable field only when the modal
        // becomes interactive. Later backdrop updates must not steal focus.
        if modal_waiting && !self.modal.waiting && self.modal.open {
            let field = if self.recorder.challenge.is_some() { Some("record-pin") }
                else if self.menu == Some("Shortcuts") { Some("shortcut-new") }
                else if self.report_open && !self.report_busy && !self.diagnostics.preview { Some("report-title") }
                else { None };
            if let Some(id) = field {
                task = Task::batch([task, iced::widget::text_input::focus(id)]);
            }
        }
        // CC-32 / CC-50. Let any foreground edit publish its own result
        // first. Merge only the packet receipt into the live document.
        // Never reinstall the worker's old timeline, selection or viewer.
        if !self.busy && let Some((generation, reply)) = self.auto_save_result.take() {
            self.auto_save_in_flight = false;
            let failure = match reply {
                Ok(Change::Saved(saved)) => {
                    let unchanged = generation == self.media_revision;
                    let same_store = self.session.file == saved.file && self.session.project.is_some()
                        && self.session.project.map(|p| p.0) == saved.project.map(|p| p.0);
                    if same_store {
                        self.session.document = saved.document;
                        self.session.packet_identity = saved.packet_identity;
                        self.session.history_access = None;
                        if unchanged && self.session.project == saved.project {
                            self.session.dirty = false;
                            self.session.maintenance_pending = saved.maintenance_pending;
                        }
                    } else if unchanged {
                        // First Save of an unowned draft binds the verified
                        // working store and preserves the current selection.
                        self.file_navigation = true;
                        self.diagnostics.operation = "Auto save";
                        task = Task::batch([task, self.finish(Ok(Change::Saved(saved)))]);
                    }
                    self.session.maintenance_pending.then(|| "Recovery backup pending. Save to retry.".to_owned())
                }
                Ok(Change::Cancelled) => None,
                Err(reason) => Some(reason),
                _ => Some("Check project dependencies and use Save to retry.".into()),
            };
            if let Some(reason) = failure {
                self.auto_save_failed = true;
                self.auto_save_error = format!("Auto Save paused · {reason}");
                diagnostic!(self.diagnostics, 7, 3, "Auto save", "Editor::update", "JOB_FAILED",
                    chrono::Utc::now().timestamp_micros(),
                    "The background packet write failed. The editor retained the live revision and paused automatic retries.".to_owned());
            }
            if let Some(command) = self.after_auto_save.take() {
                task = Task::batch([task, self.dispatch(*command)]);
            }
        }
        if !self.busy && !self.closing && let Some((owner, path, narration)) = self.recorder.pending_take.take() {
            if owner == self.session.project {
                let job = if let Some(at) = narration {
                    self.sequence_cursor = at;
                    self.audio_target = self.narration_track;
                    Job::Layer(self.session.clone(), 2, self.narration_track, at, None, Some(path))
                } else {
                    Job::Take(path, self.session.clone())
                };
                task = Task::batch([task, self.begin(job)]);
            } else {
                self.recorder.note = format!("Project changed. Recording kept at {}", path.display());
            }
        }
        if !self.busy && !self.closing && self.confirm.is_none()
            && self.drop_deadline.is_none() && !self.pending_media.is_empty()
        {
            let files = std::mem::take(&mut self.pending_media);
            let mut session = self.session.clone();
            session.inventory_only = true;
            task = Task::batch([task, self.begin(Job::Import(Some(files), session))]);
        }
        // CC-81. A background Save may already own the writer on release.
        // Only replay the same occurrence against an unchanged timeline.
        if !self.busy && let Some((id,start,rev,target)) = self.queued_move.take()
            && !self.closing && self.confirm.is_none() && rev == self.media_revision && self.viewer.piece == Some(id) {
            task = Task::batch([task,self.dispatch(Message::MovePiece(id,start,rev,Some(target)))]);
        }
        if !self.busy && let Some((style,revision,range,track))=self.queued_transition.take()
            && !self.closing && self.confirm.is_none() && !self.perf.open
            && self.panel==Panel::Action("Transitions","CC-89")
            && revision==self.media_revision && self.viewer.range==Some(range)
            && self.viewer.range_track==track && self.transition_style==Some(style) {
            task=Task::batch([task,self.dispatch(Message::ChooseTransition(style))]);
        }
        // Use the existing index progress wakeups. Never restart an
        // audition once the viewer has presented anything or changed scope.
        if let Some((t, revision, digest, needed)) = self.viewer.warming_review {
            use std::sync::atomic::Ordering::Acquire;
            let slot = self.perf.chunks.get(&digest);
            if revision != self.media_revision || self.closing || self.export.busy
                || !self.viewer.playing || self.viewer.position != t.start || self.perf.open
                || self.viewer.status != Some("Buffering…") || self.viewer.picture.is_some()
                || self.viewer.range.is_some_and(|(a,b,_)| (a,b) != (t.start,t.end))
                || slot.is_some_and(|s| s.cancelled.load(Acquire)
                    || s.complete.load(Acquire) && s.ready.load(Acquire) < needed)
                || slot.is_none() && self.viewer.owner.is_none()
            {
                self.viewer.warming_review = None;
                if self.viewer.owner.is_none() && self.viewer.playing {
                    self.viewer.playing = false;
                    self.viewer.status = Some("Playback stalled · Retry");
                }
            } else if slot.is_some_and(|s| s.ready.load(Acquire) >= needed) {
                self.viewer.warming_review = None;
                task = Task::batch([task, self.dispatch(Message::ReviewTransition(t, revision))]);
            }
        }
        task = Task::batch([task, self.background_saves()]);
        // CC-08 / CC-50 / CC-54. Use the otherwise idle splash interval for
        // the first explicit document. Bundles need a destination picker.
        // Later opens retain the normal dirty-project and modal guards.
        if self.startup_loading && self.start.is_some() && !self.busy
            && self.session.file.is_none() && !self.session.dirty
            && self.confirm.is_none() && self.portable_review.is_none()
            && self.dependency_issues.is_none() && !self.closing
            && self.pending_documents.front().is_some_and(|path|
                path.extension().is_some_and(|ext| !ext.eq_ignore_ascii_case("ccpbundle")))
            && let Some(path) = self.pending_documents.pop_front()
        {
            task = Task::batch([task, self.begin(Job::OpenPath(path))]);
        } else if self.splash.is_none() && !self.busy && !self.auto_save_in_flight && self.recorder.commands.is_none() && self.recorder.challenge.is_none() && self.confirm.is_none()
            && self.after_save.is_none() && !self.perf.open && !self.report_open
            && self.relink.is_none() && !self.portable && self.portable_review.is_none()
            && self.dependency_issues.is_none() && self.menu != Some("Shortcuts")
            && let Some(path) = self.pending_documents.pop_front()
        {
            self.file = false;
            self.menu = None;
            task = Task::batch([task, self.dispatch(Message::Intent(Intent::OpenPath(path)))]);
        }
        let source_changed=self.session.splices.is_none() && source_before!=self.session.selected;
        if let Some((owner, _)) = &self.export.preparing
            && (self.panel != Panel::Export
                || self.closing
                || self.viewer.playing
                || self.perf.open
                || self.recorder.commands.is_some()
                || self.session.project.is_some() && self.session.project != owner.project.zip(owner.revision)
                || source_changed
                || self.session.project.is_none() && before.is_some())
        {
            owner.cancelled.store(true, std::sync::atomic::Ordering::Release);
            let pending = self.export.preparing.take();
            tokio::task::spawn_blocking(move || drop(pending));
            self.export.preview_file=None;
            self.export.preparation.clear();
        }
        if (before != self.session.project || source_changed)
            && self.panel == Panel::Export
            && !self.export.busy
            && !self.closing
            && (self.session.splices.is_some() || self.session.selected.is_some())
        {
            task = Task::batch([task, self.export_action(export::Msg::Open)]);
        }
        // CC-50 / CC-51. Warm all five document prefixes once, newest
        // first. The OS can evict these pages. No open workspace, extracted
        // media, validation result or project grant survives this read.
        if self.busy || self.closing || self.recorder.commands.is_some()
            || self.export.busy || self.viewer.playing || !self.pending_documents.is_empty()
        {
            if let Some(stop) = &self.recent_warmup {
                stop.store(true, std::sync::atomic::Ordering::Release);
            }
        } else if self.recent_warmup.is_none()
            && let Some(Ok(paths)) = &self.recent_projects
            && let Some(config) = &self.perf.config
        {
            let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            self.recent_warmup = Some(stop.clone());
            let budget = config.hw.budget(&config.settings);
            let per_file = (budget.cache_bytes / 40).min(16 << 20);
            if !paths.is_empty() && per_file >= 65536 && budget.threads > 1 {
                let paths = paths.clone();
                task = Task::batch([task, Task::future(async move {
                    let _ = tokio::task::spawn_blocking(move || {
                        use std::io::Read;
                        use std::sync::atomic::Ordering;
                        let mut buffer = [0u8; 65536];
                        for path in paths {
                            if stop.load(Ordering::Acquire) { break; }
                            if !path.is_absolute() || !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("ccpro"))
                                || path.components().any(|c| matches!(c, std::path::Component::ParentDir))
                            { continue; }
                            #[cfg(windows)]
                            if !matches!(path.components().next(), Some(std::path::Component::Prefix(p))
                                if matches!(p.kind(), std::path::Prefix::Disk(_) | std::path::Prefix::VerbatimDisk(_)))
                            { continue; }
                            // Resolve only an existing recent grant, without showing
                            // a picker or retaining access after this bounded read.
                            let mut access = creator_resources::file_access::Grants::default();
                            if access.authorize(&path, creator_resources::file_access::Kind::Document, false).is_err() {
                                continue;
                            }
                            // Skip absent files, links, device nodes and special paths.
                            if !path.ancestors().all(|p| p.symlink_metadata().is_ok_and(|m| {
                                #[cfg(windows)]
                                {
                                    use std::os::windows::fs::MetadataExt;
                                    if m.file_attributes() & 0x400 != 0 { return false; }
                                }
                                if p == path { m.is_file() } else { m.is_dir() }
                            })) { continue; }
                            let mut options = std::fs::File::options();
                            options.read(true);
                            #[cfg(unix)]
                            {
                                use std::os::unix::fs::OpenOptionsExt;
                                options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
                            }
                            #[cfg(windows)]
                            {
                                use std::os::windows::fs::OpenOptionsExt;
                                options.custom_flags(0x0020_0000);
                            }
                            let Ok(file) = options.open(&path) else { continue; };
                            if !file.metadata().is_ok_and(|m| m.is_file()) { continue; }
                            let mut input = file.take(per_file);
                            while !stop.load(Ordering::Acquire) {
                                if !matches!(input.read(&mut buffer), Ok(n) if n > 0) { break; }
                            }
                        }
                    }).await;
                }).discard()]);
            }
        }
        if self.wait_context.as_ref().is_some_and(|(rev,_)| *rev != self.media_revision
            || self.recorder.commands.is_some() || self.export.busy || self.closing)
            && let Some((_,ctx)) = self.wait_context.take() {
            ctx.cancelled.store(true, std::sync::atomic::Ordering::Release);
        }
        if self.panel!=Panel::Action(ACOUSTIC_TRACING,"CC-118") {
            self.tracker_drag=None;
            self.tracker_opened=None;
        }
        if self.acoustic.as_ref().is_some_and(|a|a.revision!=self.media_revision
            || self.panel!=Panel::Action(ACOUSTIC_TRACING,"CC-118") || self.perf.open
            || self.closing || self.viewer.playing || self.recorder.commands.is_some())
            && let Some(a)=self.acoustic.take() {
            a.monitor.context.cancelled.store(true,std::sync::atomic::Ordering::Release);
        }
        if !self.perf.open { self.recorder.mic_test = None; }
        let open = self.scene.studio && !self.perf.open || self.recorder.challenge.is_some() || self.report_open || self.confirm.is_some() || self.relink.is_some()
            || self.portable || self.portable_review.is_some() || self.dependency_issues.is_some()
            || self.menu == Some("Shortcuts");
        // CC-147. Preserve velocity when switching back mid-transition.
        // CC-147 / CC-157. Losing the saved key or switching OpenAI off
        // must leave the local editor and any proposed source available.
        if self.scene.studio && !self.scene.manual
            && (!self.scene.cloud || self.scene.saved_account.is_none())
        {
            self.scene.manual = true;
            self.scene.manual_tools = self.scene.expanded || self.scene.candidate.is_some();
            self.scene.expanded = true;
            self.scene.chat_source = None;
            self.scene.share_source = false;
            self.scene.shared_frame = None;
            self.scene.share_range = false;
        }
        if !self.scene.studio || self.perf.open || self.scene.cloud && self.scene.saved_account.is_some() {
            self.scene.chat_tab_hovered = false;
            self.scene.chat_tip_hovered = false;
        }
        let tab = studio_tab(&self.scene);
        if !self.scene.studio || !was_studio || reduced {
            self.modal.studio_motion = None;
            self.modal.studio_highlight = f32::from(tab);
        } else if old_tab != tab {
            use creator_contracts::domain::{MotionCurve, MotionSample, Point};
            let now = Instant::now();
            let sample = |x| MotionSample { offset: Point { x, y: 0. }, scale: 1., opacity: 1. };
            let initial = self.modal.studio_highlight;
            let (start, curve) = self.modal.studio_motion.get_or_insert_with(|| (now,
                MotionCurve { keys: vec![(Duration::ZERO, sample(initial))] }));
            if curve.keys.len() >= 24 {
                *start = now;
                curve.keys = vec![(Duration::ZERO, sample(initial))];
            }
            curve.keys.push((now.saturating_duration_since(*start), sample(f32::from(tab))));
        }
        // CC-58. Redirect the same spring on rapid panel changes. Only
        // decoration survives dismissal. Never retain text or stale inputs.
        let next = (self.media_drawer,self.tools_drawer,self.panel,self.file,self.menu,self.perf.open);
        if surfaces != next || self.modal.open != open {
            use creator_contracts::domain::{MotionCurve,MotionSample,Point};
            let active = next.0 || next.1 || next.3 || next.4.is_some() || next.5;
            let closing = self.modal.open && !open || surfaces.0 && !next.0 || surfaces.1 && !next.1
                || surfaces.3 && !next.3 || surfaces.4.is_some() && next.4.is_none() || surfaces.5 && !next.5;
            let now=Instant::now();
            let key=|x,y| MotionSample{offset:Point{x,y},opacity:1.,scale:1.};
            let from=self.modal.drawer;
            let (start,curve)=self.modal.decoration.get_or_insert_with(||(now,MotionCurve{
                keys:vec![(Duration::ZERO,key(if active {0.} else {from},0.))]
            }));
            let at=now.saturating_duration_since(*start);
            if curve.keys.len()>60 || at>Duration::from_secs(5) {
                *start=now;
                curve.keys=vec![(Duration::ZERO,key(from,self.modal.dismissal))];
            }
            let at=now.saturating_duration_since(*start);
            curve.keys.retain(|(t,_)|*t<=at);
            curve.keys.push((at,key(if active {1.} else {0.},if closing {1.} else {0.})));
            if closing {curve.keys.push((at+Duration::from_millis(52),key(if active {1.} else {0.},0.)));}
            self.modal.tick(now);
        }
        let immediate = matches!(self.confirm, Some(Intent::DeleteLayer(..) | Intent::DeleteMedia(..)
            | Intent::DeleteTime { .. } | Intent::DeleteSignal(..) | Intent::UnplaceMedia(..)));
        Task::batch([task, self.modal.sync(open, immediate)])
    }

    /// CC-08 / CC-35 / CC-36 / CC-50 / CC-55. All keyboard and pointer actions share this dispatcher.
    fn dispatch(&mut self, message: Message) -> Task<Message> {
        if !self.modal.reduced {
            let pressed = match &message {
                Message::PlayPause => Some(1), Message::StopViewer => Some(5),
                Message::CloseViewer => Some(6), _=>None,
            };
            if let Some(i) = pressed { self.pulse = Some((i, Instant::now(), 1.)); }
        }
        use Message::*;
        use std::sync::atomic::Ordering;
        if let CaptionResult(id,result)=message {
            if self.caption_owner.as_ref().is_some_and(|ctx|ctx.job==Some(id)) {
                let ctx=self.caption_owner.take().unwrap();
                if ctx.project.zip(ctx.revision)!=self.session.project {
                    self.caption_note="Timeline changed. Transcribe the current revision again.".into();
                }else{match result {
                    Ok((lines,language))=>{
                        self.caption_draft=Some((lines,language,self.media_revision));
                        self.caption_page=0;
                        self.caption_note="Review the text before adding it to the video.".into();
                    }
                    Err(reason)=>self.caption_note=reason,
                }}
            }
            return Task::none();
        }
        if self.scene.studio && !self.perf.open && self.confirm.is_none()
            && matches!(message, Back | Cancel | KeyPressed(keyboard::Key::Named(keyboard::key::Named::Escape),_)) {
            return self.dispatch(Scene(SceneAction::CloseStudio));
        }
        if self.spotlight.as_ref().is_some_and(|spot|
            spot.frame.as_ref().map_or(spot.start, |frame| frame.shown).elapsed() >= ui::GUIDE_TIME)
            || matches!(message, Performance(performance::Msg::Open) | Back | MenuDismiss
                | Window(_, window::Event::Resized(_) | window::Event::Unfocused)
                | MenuCommand(_) | Show(_) | KeyPressed(..) | HideGuide) {
            self.spotlight = None;
        }
        if matches!(message, Guide | Appearance(accessibility::Action::Tab(_))
            | Record(recording::Action::Devices | recording::Action::Security)
            | Diagnostics(diagnostics::Action::Open)) {
            self.scene.settings=false;
        }
        if !self.perf.open || matches!(message, Appearance(accessibility::Action::Tab(_))
            | Record(recording::Action::Devices | recording::Action::Security)) {
            self.guide = false;
        }
        if matches!(message, Window(_, window::Event::Unfocused | window::Event::Resized(_))
            | Back | Cancel | Show(_) | Performance(performance::Msg::Open)) {
            self.divider_drag = None;
            self.tracker_drag = None;
        }
        if matches!(message, Intent(crate::Intent::Quit) | TitlebarQuit | Window(_, window::Event::CloseRequested))
            && self.scene.usage.saving && self.recorder.commands.is_none() {
            self.scene.usage.quit_after_save = true;
            return Task::none();
        }
        // CC-55.02. A held Space produces exactly one transport command.
        if matches!(message, SpaceReleased | Window(_, window::Event::Unfocused)) {
            self.space_down = false;
            if matches!(message,Window(_,window::Event::Unfocused))
                && let Some(a)=&mut self.acoustic && let Some((_,resume))=a.scrub.take() {
                a.monitor.playing.store(resume,Ordering::Release);
            }
        }
        if matches!(message, Window(_, window::Event::Unfocused) | PlayPause | PreviewSelection | StopViewer
            | CloseViewer | Sequence | PrepareReview | Select(_) | Step(_) | Undo | Redo | Cancel | Back
            | PickPiece(..) | SetSelection(..) | SetIn | SetOut | ClearRange | Intent(_))
        {
            self.viewer.resume_after_scrub = false;
        }
        if matches!(message, Scrub(_) | PlayPause | Step(_) | StopViewer | PreviewSelection
            | ReviewTransition(..) | NarrationPlayback(_) | SetIn | SetOut | ClearRange | Select(_)) {
            self.viewer.edit_cursor = None;
        }
        if matches!(message, EndPieceDrag | MovePiece(..) | Precision(_, Some(_)) | Window(_, window::Event::Unfocused)
            | Sequence | PrepareReview | Select(_) | Undo | Redo | Back | Cancel) {
            self.piece_press = None;
        }
        if matches!(message, PickLayer(..) | SetSelection(..) | PickPiece(..) | Layer(..) | ClipLevel(..) | Scrub(_)) {
            self.track_goal = self.track_scroll;
            self.track_motion = None;
        }
        if matches!(message, Select(_) | SetSelection(..) | PickPiece(..) | ClipLevel(..) | MovePiece(..)
            | Undo | Redo | AddTrack(_) | AddDepth(_) | Layer(..) | PasteRange | CloseViewer | Scrub(_)
            | Show(_) | Sequence | PrepareReview | Search(_) | File | Menu(_)) {
            self.selected_layer = None;
            self.rename_layer = None;
        }
        match message {
            // CC-147 / CC-157 / CC-158. One cancellable request per editor.
            Scene(action) => {
                use SceneAction as A;
                use SceneJob as J;
                use creator_animation_api::cc_147::open_animation_authoring;
                use creator_broker::cc_157::{self, Request};
                use creator_contracts::{
                    Failure, TaskContext,
                    domain::{ConnectionProfile, Rate, Selection, TimeSpan, Timestamp, ToolScope},
                };
                use secrecy::ExposeSecret;
                use std::{num::NonZeroU32, sync::Arc};
                let state = &mut self.scene;
                if state.deploy.is_some() && matches!(action,A::Transform(..)) {
                    return Task::none();
                }
                if let A::Target(target)=&action && state.owner.is_some() && state.movie.is_none() {
                    state.target=*target;
                    return Task::none();
                }
                let navigating=matches!(action,A::CloseStudio|A::OpenStudio) && state.operation==Some(J::Render);
                if !navigating && !matches!(action,A::DismissRender|A::HoverRender(_)|A::HoverChatTab(_)|A::HoverChatTip(_)|A::ToggleManimPrompt | A::CopyManimPrompt | A::Shelf | A::LibraryDone(..) | A::RenderPulse | A::Stop | A::Done(..) | A::Transform(..) | A::LoadedModel(..) | A::EstimateSaved(_) | A::SessionBudget(_) | A::BlendedRate(_))
                    && (matches!(self.file_operation,Some("scene-revision"|"scene-clip")) || state.owner.is_some()) {
                    return Task::none();
                }
                let mut live_position=None;
                if (matches!(action,A::Stop) || matches!(&action,A::Done(id,_) if
                    state.owner.as_ref().and_then(|(ctx,_)|ctx.job)==Some(*id)))
                    && let Some((index,asset))=state.live.take() && let Some(parked)=state.parked.take() {
                    if let Some(progress)=&state.progress && let Ok(p)=progress.lock()
                        && p.segments.get(index).and_then(|s|s.media.as_ref()).is_some_and(|m|m.path==asset.path) {
                        let before=p.segments.iter().take(index).map(|s|s.frames).sum::<u64>();
                        live_position=Some((before*48000/u64::from(p.live_size.2.max(1))) as i64+self.viewer.position);
                    }
                    if let Some(owner)=self.viewer.owner.take() {owner.cancelled.store(true,Ordering::Release);}
                    self.viewer=*parked;
                }
                // CC-147 / CC-52. Release the transient graphics source before
                // returning the transport to the editor or changing destinations.
                if matches!(action,A::CloseStudio) {state.live=None;}
                if matches!(action, A::CloseStudio | A::Target(_))
                    && let Some(parked) = state.parked.take() {
                    if let Some(active) = self.viewer.owner.take() {
                        active.cancelled.store(true, Ordering::Release);
                    }
                    let generation=self.viewer.generation.wrapping_add(1);
                    self.viewer = *parked;
                    self.viewer.generation=generation;
                }
                // CC-147.04: retain a verified preview for a retry of the same
                // source only. Retire its transport before another script can
                // borrow the viewer, including an in-flight seek or overlay.
                let clear_preview = |state: &mut SceneEditor, viewer: &mut Viewer| {
                    state.placement_failed=false;
                    state.edited_script=true;
                    if state.movie.take().is_none() {return;}
                    if let Some(parked)=state.parked.take() {
                        if let Some(owner)=viewer.owner.take() {
                            owner.cancelled.store(true,Ordering::Release);
                        }
                        *viewer=*parked;
                    } else if state.studio && state.target.is_some() && viewer.sequence {
                        if let Some(owner)=viewer.owner.take() {
                            owner.cancelled.store(true,Ordering::Release);
                        }
                        viewer.playing=false;
                        viewer.scrub=None;
                        viewer.resume_after_scrub=false;
                    }
                };
                match action {
                    A::LibraryTitle(title) => state.script_title=title.chars().take(100).collect(),
                    A::UseCase(text) => state.use_case=text.chars().take(500).collect(),
                    A::LibraryDone(id,result) => {
                        if state.library_job!=Some(id) {return Task::none();}
                        state.library_job=None;
                        match result {
                            Err(reason)=>state.library_status=reason,
                            Ok((items,opened))=>{
                                state.library=items;
                                state.library_status=if state.library_status=="Saving…" {
                                    "Saved in Script library".into()
                                }else{String::new()};
                                if let Some((title,desc,opened_source))=opened {
                                    state.script_title=title;
                                    state.use_case=desc;
                                    let Some((source,community))=opened_source else {return Task::none()};
                                    clear_preview(state,&mut self.viewer);
                                    let current=state.editor.text();
                                    if !current.is_empty() && current!=source {
                                        state.history.push((state.file.clone(), current, state.community));
                                    }
                                    state.editor=iced::widget::text_editor::Content::with_text(&source);
                                    state.community=community;
                                    state.shelf=false;
                                    state.manual=true;
                                    state.manual_tools=false;
                                    state.expanded=true;
                                    state.share_range=false;
                                    state.entry=None;
                                    state.classes.clear();
                                    state.diagnostic=None;
                                    state.chat_source=None;
                                    state.share_source=false;
                                    state.note="Script opened locally. Render preview when ready.".into();
                                    return iced::widget::scrollable::snap_to(
                                        iced::widget::scrollable::Id::new("animation-authoring"),
                                        iced::widget::scrollable::RelativeOffset::START,
                                    );
                                }
                            }
                        }
                    }
                    A::Shelf | A::LibrarySave(_) | A::LibraryOpen(_) => {
                        if state.library_job.is_some() || (state.candidate.is_some() && !matches!(action,A::Shelf)) {return Task::none();}
                        if matches!(action,A::Shelf) {
                            state.shelf=!state.shelf;
                            if !state.shelf {return Task::none();}
                        }
                        let open=if let A::LibraryOpen(id)=action {Some(id)}else{None};
                        let save=if let A::LibrarySave(auto)=action {
                            let text=state.editor.text();
                            if text.trim().is_empty() || text.len()>8*1024*1024 || text.contains('\0') {
                                state.library_status="Choose a nonempty script up to 8 MiB.".into();
                                return Task::none();
                            }
                            let mut title=state.script_title.trim().to_owned();
                            if auto || title.is_empty() {
                                title=text.lines().find_map(|l|l.trim().strip_prefix("class ")?.split(['(',':']).next())
                                    .unwrap_or("Untitled animation").chars().take(100).collect();
                            }
                            if auto {state.script_title=title.clone();state.use_case.clear();}
                            Some((text,title,state.use_case.trim().to_owned(),state.community,auto))
                        }else{None};
                        let stamp=Instant::now();
                        state.library_job=Some(stamp);
                        state.library_status=if save.is_some() {"Saving…"}else{"Loading…"}.into();
                        let request=Task::perform(async move {
                            tokio::task::spawn_blocking(move || {
                                use rusqlite::{Connection,OpenFlags,params};
                                use sha2::{Sha256,Digest};
                                let path=creator_resources::Settings::path()?.with_file_name("animation-library-v1.sqlite3");
                                let error=|_:rusqlite::Error|"Cannot access My scripts. Check local storage and permissions.".to_string();
                                std::fs::create_dir_all(path.parent().unwrap()).map_err(|_|"Cannot create the script library.")?;
                                let db=Connection::open_with_flags(path,OpenFlags::SQLITE_OPEN_READ_WRITE |
                                    OpenFlags::SQLITE_OPEN_CREATE | OpenFlags::SQLITE_OPEN_NOFOLLOW).map_err(error)?;
                                db.execute_batch("PRAGMA trusted_schema=OFF;
                                    CREATE TABLE IF NOT EXISTS scripts(id INTEGER PRIMARY KEY, digest BLOB UNIQUE NOT NULL,
                                    title TEXT NOT NULL, description TEXT NOT NULL, source TEXT NOT NULL, community INTEGER NOT NULL,
                                    updated INTEGER NOT NULL);").map_err(error)?;
                                let mut existing=None;
                                if let Some((text,title,desc,community,auto))=save {
                                    let digest=Sha256::digest(text.as_bytes());
                                    db.execute("INSERT INTO scripts(digest,title,description,source,community,updated)
                                        VALUES(?1,?2,?3,?4,?5,unixepoch()) ON CONFLICT(digest) DO UPDATE SET
                                        title=excluded.title,description=excluded.description,community=excluded.community,
                                        updated=excluded.updated WHERE ?6=0",
                                        params![&digest[..],title,desc,text,community,auto]).map_err(error)?;
                                    if auto {
                                        existing=Some(db.query_row("SELECT substr(title,1,100),substr(description,1,500) FROM scripts WHERE digest=?",
                                            [&digest[..]],|r|Ok((r.get(0)?,r.get(1)?,None))).map_err(error)?);
                                    }
                                }
                                let opened=if let Some(id)=open {
                                    Some(db.query_row("SELECT substr(title,1,100),substr(description,1,500),source,community FROM scripts
                                        WHERE id=? AND length(CAST(source AS BLOB))<=8388608",[id],
                                        |r|Ok((r.get(0)?,r.get(1)?,Some((r.get(2)?,r.get(3)?))))).map_err(error)?)
                                }else{existing};
                                let mut stmt=db.prepare("SELECT id,substr(title,1,100),substr(description,1,500) FROM scripts
                                    ORDER BY updated DESC,id DESC LIMIT 1024").map_err(error)?;
                                let items=stmt.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(error)?
                                    .collect::<Result<Vec<_>,_>>().map_err(error)?;
                                Ok((items,opened))
                            }).await.unwrap_or_else(|_|Err("Script library worker stopped.".into()))
                        },move|result|Scene(A::LibraryDone(stamp,result)));
                        return if matches!(action,A::Shelf) {
                            Task::batch([request,iced::widget::scrollable::snap_to(
                                iced::widget::scrollable::Id::new("animation-authoring"),
                                iced::widget::scrollable::RelativeOffset::START,
                            )])
                        } else {request};
                    }
                    A::RenderPulse => {
                        // CC-147. Borrow the existing decoder only for a contiguous
                        // verified draft prefix. No partial clip has placement authority.
                        if state.studio && state.movie.is_none() && state.deploy.is_none()
                            && state.operation==Some(J::Render) && state.target.is_none()
                            && !self.viewer.playing && self.viewer.owner.is_none()
                            && let Some(progress)=&state.progress
                        {
                            let next=state.live.as_ref().map_or(0,|(i,_)|i+1);
                            let ready=progress.try_lock().ok().and_then(|p|{
                                let slot=p.segments.get(next)?;
                                Some((slot.media.clone()?,slot.frames,p.live_size))
                            });
                            if let Some((media,count,(width,height,fps)))=ready && fps>0 {
                                let previous=std::mem::take(&mut self.viewer);
                                self.viewer.range=previous.range;
                                self.viewer.range_track=previous.range_track;
                                self.viewer.piece=previous.piece;
                                self.viewer.generation=previous.generation;
                                if state.parked.is_none() {state.parked=Some(Box::new(previous));}
                                let duration=(count*48000).div_ceil(u64::from(fps));
                                self.viewer.duration=Some(duration as i64);
                                state.live=Some((next,session::Asset{
                                    path:media.path,display_name:None,format:"MOV".into(),
                                    duration_ms:duration.div_ceil(48),width,height,streams:Vec::new(),
                                    inspected:true,identity:Some((media.sha256,media.bytes)),
                                    source_id:Some(media.sha256),sampled_sha256:None,unavailable:None,
                                }));
                                return self.dispatch(PlayPause);
                            }
                        }
                        if let Some(progress)=&state.progress && let Ok(p)=progress.try_lock()
                        {
                            let quarter=if !p.segments.is_empty() {
                                p.segments.iter().filter(|s|s.media.is_some()).count() as u64
                            } else if p.phase=="Rendering frames" && p.expected>0 {
                                (4*p.frames/p.expected).min(3)
                            } else {0};
                            if state.phase!=p.phase || quarter>state.logged_quarter {
                                state.phase=p.phase;
                                state.logged_quarter=quarter;
                                let elapsed=state.started.map_or(0,|t|t.elapsed().as_secs());
                                diagnostic!(self.diagnostics,6,1,"Animation Studio","Editor::dispatch","SCENE_PHASE",
                                    state.owner.as_ref().and_then(|(c,_)|c.job).unwrap_or(0) as i64,
                                    format!("{} · {} frames reported · {elapsed} s elapsed · {} · {} workers · {} of {} parts ready · {} reused",p.phase,p.frames,p.renderer,p.workers,p.segments.iter().filter(|s|s.media.is_some()).count(),p.segments.len(),p.reused));
                            }
                        }
                    }
                    A::HoverRender(on)=>state.notice_hovered=on,
                    A::HoverChatTab(on) => state.chat_tab_hovered = on,
                    A::HoverChatTip(on) => state.chat_tip_hovered = on,
                    A::DismissRender=>{state.render_notice=None;state.notice_hovered=false;}
                    A::FollowRecording(on)=>state.follow_recording=on,
                    A::Soundtrack(key)=>state.soundtrack=key,
                    A::OpenStudio => {
                        if self.modal.open || self.perf.open || self.closing || self.recorder.commands.is_some() || self.splash.is_some() {return Task::none();}
                        state.studio=true;
                        state.notice_hovered=false;
                        state.render_notice=None;
                        if state.movie.is_some() {state.shelf=false;}
                        state.expanded=state.manual;
                        if state.operation==Some(J::Render){
                            return if self.viewer.playing{self.dispatch(PlayPause)}else{Task::none()};
                        }
                        state.anchor=if self.viewer.sequence {self.viewer.position.max(0)} else {self.sequence_cursor.max(0)};
                        if let Some((a,_,_))=self.viewer.range.filter(|(a,b,_)|*a>=0 && b>a)
                            && self.viewer.selection_revision==Some(self.media_revision) {
                            state.anchor=a;
                        }
                        let target=state.target;
                        let pause=if self.viewer.playing {self.dispatch(PlayPause)} else {Task::none()};
                        return Task::batch([pause,self.dispatch(Scene(A::Target(target)))]);
                    }
                    A::UseAnimation if !state.expanded => {
                        let text=state.candidate.clone().unwrap_or_else(||state.editor.text());
                        if !text.trim().is_empty() {
                            state.chat_source=Some((state.file.clone(),text));
                            state.note="Describe how you want to change the current animation.".into();
                        }
                    }
                    A::UseAnimation => (),
                    // CC-53. Settings apply to the next draft, never a committed clip.
                    A::AlignGraphic(x) => state.graphic_align=x.clamp(-1,1),
                    A::Outline(width) => state.graphic_stroke=Some(width.clamp(1,24)),
                    A::RailText(value) => state.rail_title=value,
                    A::NewAnimation | A::RailGraphic(_) => {
                        // CC-51. An authored title or focus marker gets its own
                        // file and the normal inspection, revision and overlay workflow.
                        if matches!(action,A::RailGraphic(_)) && (self.busy || self.recorder.commands.is_some()
                            || self.modal.open || self.perf.open || self.closing || state.library_job.is_some()) {
                            self.info="Finish the active operation before creating a graphic.".into();
                            return Task::none();
                        }
                        // Keep the working tree intact. Allocate a separate logical
                        // name without sharing or overwriting any open scene.
                        if state.candidate.is_some() {
                            state.note="Save or discard the pending draft in Advanced first.".into();
                            self.info=state.note.clone();
                            return Task::none();
                        }
                        let Some(name)=(1..=1024).map(|n|format!("animation_{n}.py")).find(|name|
                            !name.eq_ignore_ascii_case(&state.file)
                            && !state.files.keys().any(|file|name.eq_ignore_ascii_case(file))) else {
                            state.note="This project has reached its animation file limit.".into();
                            self.info=state.note.clone();
                            return Task::none();
                        };
                        state.files.insert(state.file.clone(),state.editor.text());
                        state.file=name;
                        state.editor=Default::default();
                        state.script_title.clear();
                        state.use_case.clear();
                        state.library_status.clear();
                        state.community=false;
                        state.entry=None;
                        state.classes.clear();
                        state.chat_source=None;
                        state.diagnostic=None;
                        state.share_range=false;
                        state.share_source=false;
                        state.conversation.clear();
                        state.clip=None;
                        state.position=[0,0];
                        state.scale=None;
                        clear_preview(state,&mut self.viewer);
                        state.note.clear();
                        if let A::RailGraphic(kind)=action {
                            let content=match kind {
                                "Title" => {
                                    // JSON string escaping keeps pasted text out of Python syntax.
                                    let literal=serde_json::Value::String(state.rail_title.trim().to_owned());
                                    format!("item = Text({literal}, font_size=64)\n        if item.get_width() > 12: item.set_width(12)")
                                }
                                "Pointer" => "item = Arrow(LEFT+UP, RIGHT+DOWN, color=YELLOW)".to_owned(),
                                "Impact" => "item = Circle(radius=0.65, color=YELLOW)".to_owned(),
                                "Cover" => "item = Rectangle(width=4, height=1, fill_color=BLACK, fill_opacity=1, stroke_color=BLACK)".to_owned(),
                                _ => "item = RoundedRectangle(width=5, height=2.8, corner_radius=0.16, stroke_color=YELLOW)".to_owned(),
                            };
                            let stroke=if kind=="Title" { String::new() } else {
                                format!("\n        item.set_stroke(width={})",state.graphic_stroke.unwrap_or(6))
                            };
                            let align=match state.graphic_align {
                                -1 => "\n        item.to_edge(LEFT)", 1 => "\n        item.to_edge(RIGHT)", _ => "",
                            };
                            let motion=match kind {
                                "Impact"=>"self.play(item.animate.scale(2.5).set_opacity(0), run_time=0.6)",
                                "PanMarker"=>"item.to_edge(LEFT)\n        self.play(item.animate.to_edge(RIGHT), run_time=3)",
                                _=>"self.play(FadeIn(item), run_time=0.25)\n        self.wait(2.5)\n        self.play(FadeOut(item), run_time=0.25)",
                            };
                            let source=format!("from manimlib import *\n\nclass {kind}(Scene):\n    def construct(self):\n        {content}{stroke}{align}\n        self.add(item)\n        {motion}\n");
                            state.editor=iced::widget::text_editor::Content::with_text(&source);
                            state.script_title=if kind=="Title" {state.rail_title.chars().take(100).collect()} else {kind.into()};
                            state.manual=true;
                            state.shelf=false;
                            state.fit=None;
                            state.prior_inspection=None;
                            let at=if self.viewer.sequence {self.viewer.position} else {self.sequence_cursor};
                            state.target=self.session.splices.iter().flat_map(|p|p.iter())
                                .find(|p|p.lanes&1!=0 && p.start<=at && at<p.start+p.len)
                                .map(|p|p.track.unwrap_or_default());
                            let open=self.dispatch(Scene(A::OpenStudio));
                            return open.chain(Task::done(Scene(A::Start(J::Inspect))));
                        }
                        if state.target.is_some() && self.viewer.playing {
                            return self.dispatch(PlayPause);
                        }
                    }
                    A::CloseStudio => {
                        state.shelf=false;
                        state.studio=false;
                        state.resume_live=None;
                        if state.target.is_some() && self.viewer.sequence && state.movie.is_some() && state.operation!=Some(J::Render) {
                            self.viewer.scrub=None;
                            self.viewer.resume_after_scrub=false;
                            let anchor=state.anchor;
                            return self.dispatch(Scrub(anchor));
                        }
                    }
                    A::Transform(pos,scale) => {
                        state.position=pos.map(|v|v.clamp(-100,100));
                        state.scale=Some(scale.clamp(10,200));
                    }
                    A::Target(target) => {
                        state.placement_failed=false;
                        let previous=state.target;
                        state.target=target;
                        self.viewer.resume_after_scrub=false;
                        self.viewer.scrub=None;
                        let anchor=state.anchor;
                        if state.movie.is_some() {
                            if let Some(track)=target {
                                if !self.viewer.sequence {let _=self.dispatch(Sequence);}
                                let Some(movie)=&self.scene.movie else{return Task::none()};
                                let at=movie.range.map_or(anchor,|r|r.0);
                                let b=&movie.binding;
                                let end=at.saturating_add((b.frames*48000*u64::from(b.fps_denominator)).div_ceil(u64::from(b.fps)) as i64);
                                if !self.session.splices.iter().flat_map(|p|p.iter()).any(|p|
                                    p.lanes&1!=0 && p.track.unwrap_or_default()==track && p.start<end && p.start+p.len>at) {
                                    self.scene.note="The previous layer is unavailable here. Playing the animation by itself.".into();
                                    return self.dispatch(Scene(A::Target(None)));
                                }
                                self.viewer.position=at;
                                self.viewer.picture=None;
                                self.viewer.playing=false;
                                return self.dispatch(PlayPause);
                            }
                            // Borrow the same transport, seek coalescer and decoder
                            // even with an empty timeline. Retain the project range.
                            let b = &state.movie.as_ref().unwrap().binding;
                            let duration = (b.frames*48000*u64::from(b.fps_denominator)).div_ceil(u64::from(b.fps)) as i64;
                            let mut parked = std::mem::take(&mut self.viewer);
                            if let Some(active) = parked.owner.take() {
                                active.cancelled.store(true, Ordering::Release);
                            }
                            parked.playing = false;
                            parked.status = None;
                            self.viewer.duration = Some(duration);
                            self.viewer.position=state.resume_live.take().filter(|&at|at<duration).unwrap_or(0);
                            self.viewer.range = parked.range;
                            self.viewer.range_track = parked.range_track;
                            self.viewer.piece = parked.piece;
                            self.viewer.generation = parked.generation;
                            state.parked = Some(Box::new(parked));
                            return self.dispatch(PlayPause);
                        }
                        if previous.is_some() && self.viewer.sequence {return self.dispatch(Scrub(anchor));}
                    }
                    A::Fit(value) => state.fit=Some(value),
                    A::Conform(on) => {
                        state.conform=if on {self.export.configuration().ok().and_then(|(p,_)|p.video).map(|v|v.fps)} else {None};
                    }
                    A::Clip(id) => {
                        if let Some((_,x,y,scale,target))=self.session.scene_placements.get(&id) {
                            state.clip=Some(id);
                            state.position=[*x,*y];
                            state.scale=Some(*scale);
                            let target=*target;
                            return self.dispatch(Scene(A::Target(target)));
                        }
                    }
                    A::Position(axis,value) => {
                        if let Some(v)=state.position.get_mut(axis) {*v=value.clamp(-100,100);}
                    }
                    A::ApplyPosition => {
                        if self.busy || self.closing || self.export.busy || self.recorder.commands.is_some() {return Task::none();}
                        let mut session=self.session.clone();
                        let Some(id)=state.clip else {return Task::none()};
                        let Some((_,x,y,scale,target))=Arc::make_mut(&mut session.scene_placements).get_mut(&id) else {return Task::none()};
                        let Some(cuts)=session.splices.as_deref().cloned() else {return Task::none()};
                        if !cuts.iter().any(|p|p.id==id && p.lanes==4) {return Task::none();}
                        *x=state.position[0];
                        *y=state.position[1];
                        *scale=state.scale.unwrap_or(100);
                        *target=state.target;
                        std::sync::Arc::make_mut(&mut session.poses).remove(&id);
                        return self.begin(Job::Splices(session,cuts,None,Vec::new()));
                    }
                    A::ReopenSource => {
                        if state.candidate.is_some() || self.session.animation.as_ref().is_none_or(|tree|
                            state.file!=tree.active || state.files!=tree.files || state.resources!=tree.resources || state.entry!=tree.scene ||
                            state.editor.text().trim_end_matches('\n')!=tree.files[&tree.active].trim_end_matches('\n')) {
                            state.note="Save or review the current scene first.".into();
                            return Task::none();
                        }
                        let Some((key,..))=state.clip.and_then(|id|self.session.scene_placements.get(&id)) else {return Task::none()};
                        let Some(binding)=self.session.scene_media.get(key) else{return Task::none()};
                        let tree=&binding.sources;
                        clear_preview(state,&mut self.viewer);
                        state.files.clone_from(&tree.files);
                        state.resources.clone_from(&tree.resources);
                        state.chat_source=None;
                        state.file.clone_from(&tree.active);
                        state.editor=iced::widget::text_editor::Content::with_text(&tree.files[&tree.active]);
                        state.entry.clone_from(&tree.scene);
                        state.classes=tree.scene.iter().cloned().collect();
                        state.diagnostic=None;
                        state.share_source=false;
                        state.expanded=true;
                        state.note="Source reopened. Save revisions before rendering.".into();
                    }
                    A::Place(_) | A::ReplaceClip => {
                        let overlay=matches!(action,A::Place(true));
                        let replace=if matches!(action,A::ReplaceClip) {
                            let Some(id)=state.clip.filter(|id|self.session.scene_placements.contains_key(id)) else {return Task::none()};
                            Some(id)
                        } else {None};
                        let Some(movie) = state.movie.clone() else {return Task::none()};
                        // Any rejected placement leaves its reason alongside the last good preview.
                        state.placement_failed=true;
                        if self.busy || self.closing || self.recorder.commands.is_some() || self.export.busy {
                            state.note="Finish the current project operation first.".into();
                            return Task::none();
                        }
                        let tree=&movie.binding.sources;
                        let b=&movie.binding;
                        if self.export.configuration().ok().and_then(|(p,_)|p.video).is_none_or(|v|
                            movie.draft_for.as_ref().map_or_else(||
                                v.width!=b.width || v.height!=b.height || v.fps.numerator.get()!=b.fps || v.fps.denominator.get()!=b.fps_denominator,
                                |(w,h,fps)| v.width!=*w || v.height!=*h || v.fps!=*fps))
                            || (b.fps_denominator!=1 && state.conform.is_none())
                            || (self.viewer.range.is_some() && b.timing!=state.fit.unwrap_or("Authored duration")) {
                            state.note="Output or timing changed. Preview the current settings first.".into();
                            return Task::none();
                        }
                        if self.session.project.is_none_or(|p|p.0!=movie.project || (replace.is_some() && p.1!=movie.binding.source_revision))
                            || self.session.animation.as_deref()!=Some(tree)
                            || state.community!=movie.community || state.candidate.is_some() || state.entry!=tree.scene || state.file!=tree.active
                            || state.files!=tree.files || state.resources!=tree.resources || state.editor.text().trim_end_matches('\n')!=tree.files[&tree.active].trim_end_matches('\n') {
                            state.note="The scene or project changed. Save and preview again.".into();
                            return Task::none();
                        }
                        let at=if let Some(span)=movie.range {
                            if self.viewer.range!=Some(span) {
                                state.note="Range changed. Preview the new range first.".into();
                                return Task::none();
                            }
                            span.0
                        } else {state.anchor};
                        if overlay && let Some(track)=state.target {
                            let end=at.saturating_add((b.frames*48000*u64::from(b.fps_denominator)).div_ceil(u64::from(b.fps)) as i64);
                            if !self.session.splices.iter().flat_map(|p|p.iter()).any(|p|
                                p.lanes&1!=0 && p.track.unwrap_or_default()==track && p.start<end && p.start+p.len>at) {
                                state.note="Choose a layer with video at the animation time.".into();
                                return Task::none();
                            }
                        }
                        // CC-156. Pause the shared transport, retaining its cursor and
                        // verified picture for Stop or a failed final render.
                        self.viewer.resume_after_scrub=false;
                        let pause=if self.viewer.playing {self.dispatch(PlayPause)} else {Task::none()};
                        let intent=replace.is_none().then_some(overlay);
                        if movie.draft_for.is_some() {
                            return Task::batch([pause,self.dispatch(Scene(A::Final(intent)))]);
                        }
                        let state=&mut self.scene;
                        state.placement_failed=false;
                        state.deploy=Some(intent);
                        state.note="Saving the verified animation to this project…".into();
                        let now=Instant::now();
                        state.started=Some(now);
                        let progress=Arc::new(std::sync::Mutex::new(creator_contracts::domain::SceneProgress {
                            segments:Vec::new(),workers:0,reused:0,renderer:"",live_size:(0,0,0),
                            phase:"Saving animation media",frames:b.frames,expected:b.frames,
                            started:now,line:None,copied:None,
                        }));
                        state.progress=Some(progress.clone());
                        let transform=(state.position,state.scale.unwrap_or(100),state.target);
                        let mut session=self.session.clone();
                        if replace.is_none(){session.scene_options=(overlay && state.follow_recording,state.soundtrack);}
                        let place=self.begin(Job::SceneClip(session,movie,overlay,at,replace,transform,progress));
                        return Task::batch([pause,place]);
                    }
                    A::OpenSettings => {
                        if self.viewer.playing {let _=self.dispatch(PlayPause);}
                        let open = self.dispatch(Performance(performance::Msg::Open));
                        let select = self.dispatch(Scene(A::Settings));
                        return Task::batch([open, select]);
                    }
                    A::LoadedModel(value, budget, rate) => {
                        if !state.usage.edited {
                            state.usage.budget = budget;
                            state.usage.blended_rate = rate;
                        }
                        if !value.is_empty() {
                            state.saved_account=Some(cc_157::OPENAI_ACCOUNT);
                            if state.model.is_empty() { state.model = value; }
                        }
                    }
                    A::Settings => {
                        if !self.perf.open || self.recorder.commands.is_some() {
                            return Task::none();
                        }
                        self.recorder.mic_test = None;
                        self.recorder.devices = false;
                        self.recorder.security = false;
                        self.appearance.editing = false;
                        self.guide = false;
                        state.settings = true;
                        state.connection_error = false;
                        state.note.clear();
                        return iced::widget::scrollable::snap_to(
                            iced::widget::scrollable::Id::new("settings-content"),
                            iced::widget::scrollable::RelativeOffset::START,
                        );
                    }
                    A::ToggleManimPrompt => {
                        if !state.settings { return Task::none(); }
                        state.prompt_copied = false;
                        let expanded = state.manim_prompt.take().is_none();
                        if expanded {
                            state.manim_prompt = Some(iced::widget::markdown::parse(
                                creator_broker::cc_158::MANIM_SYSTEM_PROMPT
                            ).collect());
                        }
                        return iced::widget::scrollable::snap_to(
                            iced::widget::scrollable::Id::new("settings-content"),
                            if expanded {iced::widget::scrollable::RelativeOffset::END}
                            else {iced::widget::scrollable::RelativeOffset::START},
                        );
                    }
                    A::CopyManimPrompt => {
                        if state.settings && state.manim_prompt.is_some() {
                            state.prompt_copied = true;
                            return iced::clipboard::write(creator_broker::cc_158::MANIM_SYSTEM_PROMPT.to_owned());
                        }
                    }
                    A::ShareFrame(on) => {
                        state.shared_frame=if on && state.vision && state.cloud && state.expanded &&
                            state.verified_model.as_deref()==Some(state.model.trim()) {
                            state.parked.as_deref().unwrap_or(&self.viewer).picture.clone()
                        } else {None};
                    }
                    A::ProbeVision(value)=>state.probe_vision=value,
                    A::Cloud(on) => {
                        state.chat_source=None;
                        state.vision=false;
                        state.cloud = on;
                        if !on && let Some(ctx)=self.caption_owner.take(){
                            ctx.cancelled.store(true,Ordering::Release);
                            self.caption_note="Stopped.".into();
                        }
                        state.models = None;
                        state.connection_error = false;
                        state.verified_model = None;
                        state.shared_frame=None;
                        state.share_range = false;
                        state.share_source = false;
                        state.key = Default::default();
                        state.note.clear();
                    }
                    A::SessionBudget(value) | A::BlendedRate(value)
                        if value.len() > 14 || value.matches('.').count() > 1
                            || !value.bytes().all(|b| b.is_ascii_digit() || b == b'.') => {}
                    A::SessionBudget(_) | A::BlendedRate(_) | A::EstimateSaved(_) => {
                        // CC-157. One background writer and one coalesced pending snapshot.
                        // A local estimate can be saved without a key, model or network.
                        let u = &mut state.usage;
                        match action {
                            A::EstimateSaved(ok) => {
                                u.saving = false;
                                u.save_failed = !ok;
                                if !u.pending {
                                    if std::mem::take(&mut u.quit_after_save) {
                                        return self.update(Intent(crate::Intent::Quit));
                                    }
                                    return Task::none();
                                }
                            }
                            A::SessionBudget(value) => u.budget = value,
                            A::BlendedRate(value) => u.blended_rate = value,
                            _ => unreachable!(),
                        }
                        u.edited = true;
                        if u.saving {
                            u.pending = true;
                            return Task::none();
                        }
                        u.pending = false;
                        u.saving = true;
                        let amounts = [u.budget.clone(), u.blended_rate.clone()];
                        return Task::perform(async move {
                            tokio::task::spawn_blocking(move || -> Option<()> {
                                use rusqlite::{Connection, OpenFlags};
                                let path = creator_resources::Settings::path().ok()?.with_file_name(cc_157::PROFILE_DB);
                                std::fs::create_dir_all(path.parent()?).ok()?;
                                let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE
                                    | OpenFlags::SQLITE_OPEN_CREATE | OpenFlags::SQLITE_OPEN_NOFOLLOW).ok()?;
                                db.execute_batch(cc_157::PROFILE_SCHEMA).ok()?;
                                db.execute("INSERT INTO ai_estimates_v1(provider,budget,blended_rate)
                                    VALUES('OpenAI',?1,?2) ON CONFLICT(provider) DO UPDATE SET
                                    budget=excluded.budget, blended_rate=excluded.blended_rate", amounts).ok()?;
                                Some(())
                            }).await.ok().flatten().is_some()
                        }, |ok| Scene(A::EstimateSaved(ok)));
                    }
                    A::Model(value) => {
                        state.vision=false;
                        state.shared_frame=None;
                        state.verified_model=None;
                        state.connection_error = false;
                        state.model = value;
                        state.note.clear();
                    }
                    A::Key(value) => {
                        state.vision=false;
                        state.shared_frame=None;
                        state.key = value;
                        state.models = None;
                        state.verified_model = None;
                        state.connection_error = false;
                        state.note.clear();
                    }
                    A::ShareSource(value) => {
                        state.share_source = value;
                        state.expanded |= value;
                    }
                    A::ShareRange(value) => state.share_range = value,
                    A::Community(community) => {
                        if state.community!=community {clear_preview(state,&mut self.viewer);}
                        state.community = community;
                        state.note.clear();
                    }
                    A::Manual(false) if !state.cloud || state.saved_account.is_none() => return Task::none(),
                    A::Manual(manual) => {
                        if state.shelf && state.library_job.is_some() {return Task::none();}
                        if std::mem::take(&mut state.shelf) && manual==state.manual {
                            return iced::widget::scrollable::snap_to(
                                iced::widget::scrollable::Id::new("animation-authoring"),
                                iced::widget::scrollable::RelativeOffset::START,
                            );
                        }
                        if manual != state.manual {
                            state.manual = manual;
                            state.manual_tools = manual && state.candidate.is_some();
                            state.expanded = manual;
                            state.share_source = false;
                            state.shared_frame=None;
                            state.share_range = false;
                            state.chat_source = None;
                            state.note.clear();
                            return iced::widget::scrollable::snap_to(
                                iced::widget::scrollable::Id::new("animation-authoring"),
                                iced::widget::scrollable::RelativeOffset::START,
                            );
                        }
                    }
                    A::Expand if state.manual => state.manual_tools = !state.manual_tools,
                    A::Expand => {
                        state.expanded = !state.expanded;
                        state.share_source = false;
                        state.shared_frame=None;
                        state.share_range = false;
                        if !state.expanded && state.candidate.is_some() {
                            state.chat_source=None;
                        }
                    }
                    A::Prompt(action) => state.prompt.perform(action),
                    A::Edit(action) => {
                        if state.candidate.is_some() && action.is_edit() {
                            state.note = "Use or discard the suggestion before editing the working copy.".into();
                            return Task::none();
                        }
                        if action.is_edit() {
                            state.chat_source=None;
                            state.classes.clear();
                            state.entry = None;
                            state.diagnostic = None;
                            state.note.clear();
                            state.share_source = false;
                        }
                        use iced::widget::text_editor::{Action,Edit};
                        let pasted=matches!(&action,Action::Edit(Edit::Paste(_)));
                        let changed = action.is_edit();
                        state.editor.perform(action);
                        if changed {
                            clear_preview(state,&mut self.viewer);
                            state.library_status.clear();
                            // CC-153.05. Preserve the explicit engine when editing or pasting.
                            if pasted {return self.dispatch(Scene(A::LibrarySave(true)));}
                        }
                    }
                    A::Stop => {
                        if let Some((ctx, handle)) = state.owner.take() {
                            ctx.cancelled.store(true, Ordering::Release);
                            handle.abort();
                            diagnostic!(self.diagnostics,6,1,"Animation Studio","Editor::dispatch","SCENE_STOPPED",ctx.job.unwrap_or_default() as i64,
                                "Cancelled the active animation job and retired its response before publication.");
                            state.preview_after_inspect=false;
                            state.operation=None;
                            state.deploy=None;
                            state.progress=None;
                            state.note = "Stopped. Your working copy is unchanged.".into();
                        }
                    }
                    A::SelectClass(name) => {
                        if state.classes.contains(&name) {
                            if state.entry.as_ref()!=Some(&name) {clear_preview(state,&mut self.viewer);}
                            state.entry = Some(name);
                        }
                    }
                    A::Repair => {
                        if let Some(issue) = &state.diagnostic {
                            let mut text = state.prompt.text();
                            let instruction = format!("Repair this ManimGL scene issue while preserving the supplied content. {issue}");
                            if !text.contains(&instruction) {
                                text.push_str(&instruction);
                            }
                            state.prompt = iced::widget::text_editor::Content::with_text(&text);
                            state.share_source = false;
                            state.expanded = true;
                            state.note = "Review Describe and select the code to share before sending.".into();
                        }
                    }
                    A::SavePreview | A::SaveRevision | A::Accept => {
                        let preview=matches!(action,A::SavePreview);
                        if preview && state.candidate.is_none()
                            && state.entry.is_none() && state.classes.is_empty() && state.diagnostic.is_none() {
                            state.preview_after_inspect = true;
                            return self.dispatch(Scene(A::Start(J::Inspect)));
                        }
                        if preview && (state.entry.is_none() || state.diagnostic.is_some()) {
                            state.note=state.diagnostic.clone().unwrap_or_else(||"Check syntax and choose a scene before previewing.".into());
                            return Task::none();
                        }
                        if self.busy || self.closing || self.recorder.commands.is_some() || self.export.busy {
                            state.note = "Wait for the current project operation to finish.".into();
                            return Task::none();
                        }
                        if !preview && matches!(action, A::Accept) != state.candidate.is_some() {
                            state.note = "Review the proposed code first.".into();
                            return Task::none();
                        }
                        let mut files = state.files.clone();
                        files.insert(state.file.clone(), state.candidate.clone().unwrap_or_else(|| state.editor.text()));
                        let tree = creator_contracts::domain::SceneSources {
                            files, resources: state.resources.clone(), active: state.file.clone(), scene: state.entry.clone(),
                        };
                        if state.movie.as_ref().is_some_and(|m|m.binding.sources!=tree) {
                            clear_preview(state,&mut self.viewer);
                        }
                        if state.candidate.is_some() {state.community=false;}
                        if self.session.animation.as_deref() == Some(&tree) {
                            if preview {
                                state.candidate = None;
                                state.prior_inspection = None;
                                return self.dispatch(Scene(A::Start(J::Render)));
                            }
                            state.note = "This revision is already saved.".into();
                            return Task::none();
                        }
                        state.render_after_save=preview;
                        state.note = "Saving scene revision…".into();
                        return self.begin(Job::SceneRevision(self.session.clone(), Arc::new(tree)));
                    }
                    A::Discard => {
                        state.chat_source=None;
                        if let Some((classes, entry, issue)) = state.prior_inspection.take() {
                            state.classes = classes;
                            state.entry = entry;
                            state.diagnostic = issue;
                        }
                        state.share_source = false;
                        state.shared_frame=None;
                        state.share_range = false;
                        state.candidate = None;
                        state.note.clear();
                    }
                    A::Template | A::HarmonicDemo | A::Blank | A::Restore | A::Switch(_) => {
                        if state.candidate.is_some() {
                            state.note =
                                "Use or discard the proposed code before changing scenes.".into();
                            return Task::none();
                        }
                        let current = state.editor.text();
                        let previous_engine = state.community;
                        let replace = matches!(action, A::Blank | A::Template | A::HarmonicDemo);
                        let (name, code) = match action {
                            A::Restore => match state.history.pop() {
                                Some((name, code, community)) => {
                                    state.community = community;
                                    (name, code)
                                }
                                None => return Task::none(),
                            },
                            A::Switch(name) => {
                                if name == state.file {
                                    return Task::none();
                                }
                                let Some(code) = state.files.get(&name) else {
                                    return Task::none();
                                };
                                (name, code.clone())
                            }
                            A::HarmonicDemo => {
                                // Use the normal template history and local inspection path.
                                state.manual = true;
                                state.manual_tools = false;
                                state.community = false;
                                state.shelf = false;
                                state.shared_frame = None;
                                state.share_range = false;
                                (state.file.clone(), include_str!("../../../assets/animation/harmonic_motion.py").to_owned())
                            }
                            A::Blank => (
                                state.file.clone(),
                                "from manimlib import *\n\nclass Main(Scene):\n    def construct(self):\n        pass\n".into(),
                            ),
                            _ => (
                                state.file.clone(),
                                String::from(
                                    "from manimlib import *\n\nclass Title(Scene):\n    def construct(self):\n        title = Text(\"Hello\")\n        self.play(Write(title))\n        self.wait(1)\n",
                                ),
                            ),
                        };
                        clear_preview(state,&mut self.viewer);
                        state.script_title.clear();
                        state.use_case.clear();
                        state.library_status.clear();
                        if replace && (current != code || previous_engine != state.community) {
                            state.history.push((state.file.clone(), current.clone(), previous_engine));
                        }
                        state.files.insert(state.file.clone(), current);
                        state.classes.clear();
                        state.entry = None;
                        state.diagnostic = None;
                        state.chat_source=None;
                        state.file = name;
                        state.editor = iced::widget::text_editor::Content::with_text(&code);
                        state.expanded = true;
                        state.share_source = false;
                        return self.dispatch(Scene(A::Start(J::Inspect)));
                    }
                    A::Done(id, result) => {
                        if state.owner.as_ref().and_then(|(ctx, _)| ctx.job) != Some(id) {
                            return Task::none();
                        }
                        state.owner = None;
                        let deploy = state.deploy.take();
                        state.placement_failed=deploy.is_some();
                        let progress=state.progress.take();
                        let result=result.map_err(|reason|{
                            if let Some(p)=progress.as_ref().and_then(|p|p.lock().ok()) {
                                let line=p.line.map(|n|format!(" · line {n}")).unwrap_or_default();
                                let elapsed=state.started.map_or(0,|t|t.elapsed().as_secs());
                                format!("{}{} · {elapsed} s · {reason}",p.phase,line)
                            }else{reason}
                        });
                        let operation=state.operation.take().unwrap_or(J::Inspect);
                        let auto_preview = std::mem::take(&mut state.preview_after_inspect);
                        let failed=result.is_err() || matches!(&result,Ok(SceneResult::Inspected(_,Some(_))));
                        if failed {self.diagnostics.last_failure=Some(id as i64);}
                        // Write errors are fixed local categories, never raw provider bodies.
                        let outcome = match &result {
                            Ok(SceneResult::Inspected(_,Some(issue))) => issue.as_str(),
                            Err(reason) if matches!(operation,J::Write|J::Render|J::Inspect) => reason.as_str(),
                            Err(_) => "Failed. The timeline is unchanged.",
                            Ok(_) => "Worker result accepted.",
                        };
                        diagnostic!(self.diagnostics,6,if failed{3}else{1},"Animation Studio","Editor::dispatch",
                            if failed{"SCENE_FAILED"}else{"SCENE_FINISHED"},id as i64,
                            format!("{operation:?} · {outcome}"));
                        state.connection_error = result.is_err() && state.settings;
                        match result {
                            Err(reason) => {
                                if reason == cc_157::MISSING_KEY {
                                    state.saved_account=None;
                                    state.verified_model=None;
                                }
                                if operation==J::Render && !state.studio {state.render_notice=Some(("Animation render failed. Open Studio for details.",false));}
                                if operation==J::Render && !state.manual {state.diagnostic=Some(reason.clone());}
                                state.note = reason;
                            }
                            Ok(SceneResult::Movie(movie)) => {
                                if self.session.project.is_some_and(|p|p.0==movie.project) {
                                    let current=self.session.project==Some((movie.project,movie.binding.source_revision));
                                    let same_source=self.session.animation.as_deref()==Some(&movie.binding.sources);
                                    let b=&movie.binding;
                                    state.note=format!("Verified · {} frames · {} native fps · {:.3} fps delivered · {:.2} s",b.frames,b.native_fps,b.fps as f64/b.fps_denominator as f64,b.frames as f64*b.fps_denominator as f64/b.fps as f64);
                                    if let Some(iced::widget::image::Handle::Rgba{width,height,..})=movie.preview.first(){
                                        diagnostic!(self.diagnostics,0,1,if movie.community {"Manim Community"} else {"ManimGL"},"Editor::dispatch","SCENE_PREVIEW_READY",id as i64,
                                            format!("Verified {} output frames. Cached {} samples at {width}×{height} with stride {} using the Performance memory allowance. Local scene rendering used isolated {} on {} {}.",b.frames,movie.preview.len(),movie.step,if movie.community {"Cairo"}else{progress.as_ref().and_then(|p|p.lock().ok().map(|p|p.renderer)).unwrap_or("OpenGL")},std::env::consts::OS,std::env::consts::ARCH));
                                    }
                                    if state.manual {
                                        state.note = "Preview ready. Choose a destination, then drag or resize the animation.".into();
                                    } else if !state.expanded {
                                        state.note="Preview ready. Describe a change or add it to the timeline.".into();
                                    }
                                    state.diagnostic=None;
                                    state.edited_script=!same_source;
                                    if !current {
                                        state.note=if same_source {"Timeline changed. Review the preview and confirm its placement."}
                                            else {"Earlier revision. Render the current script before placing it."}.into();
                                        state.target=None;
                                    }
                                    state.community=movie.community;
                                    state.movie=Some(movie);
                                    // A hidden render must never seize the timeline
                                    // transport or submit a placement at a new cursor.
                                    if !state.studio || self.perf.open || self.report_open {
                                        state.placement_failed=false;
                                        state.resume_live=None;
                                        state.render_notice=Some((if deploy.is_some(){"Your full-quality animation is ready."}else{"Your animation preview is ready."},true));
                                        return Task::none()
                                    }
                                    if current && let Some(intent)=deploy {
                                        let action=intent.map(A::Place).unwrap_or(A::ReplaceClip);
                                        let started=state.started;
                                        let task=self.dispatch(Scene(action));
                                        if self.file_operation==Some("scene-clip") {
                                            self.scene.started=started;
                                        }
                                        return task;
                                    }
                                    let target=state.target;
                                    state.resume_live=live_position;
                                    return self.dispatch(Scene(A::Target(target)));
                                } else {
                                    state.note="Project changed. Render the current revision again.".into();
                                }
                            }
                            Ok(SceneResult::Models(models, note)) => {
                                state.models = (!models.is_empty()).then(|| iced::widget::combo_box::State::new(models));
                                state.note = note;
                            }
                            Ok(SceneResult::Cues(cues)) => {
                                let mut prompt = state.prompt.text();
                                prompt.push_str(&cues);
                                state.prompt =
                                    iced::widget::text_editor::Content::with_text(&prompt);
                                state.note =
                                    "Review or edit the words in Describe before sending.".into();
                            }
                            Ok(SceneResult::Note(note)) => state.note = note,
                            Ok(SceneResult::Inspected(classes, issue)) => {
                                state.note = issue.clone().unwrap_or_else(|| "Syntax checked locally. No Python executed.".into());
                                if !state.entry.as_ref().is_some_and(|e| classes.contains(e)) {
                                    state.entry = (classes.len() == 1).then(|| classes[0].clone());
                                }
                                state.classes = classes;
                                state.diagnostic = issue;
                                if auto_preview && state.diagnostic.is_none() {
                                    if state.entry.is_some() {
                                        return self.dispatch(Scene(A::SavePreview));
                                    }
                                    state.note = "Choose a scene, then select Render preview.".into();
                                }
                            }
                            Ok(SceneResult::Connected(note,vision)) => {
                                state.vision=vision;
                                state.saved_account=Some(cc_157::OPENAI_ACCOUNT);
                                state.verified_model = Some(state.model.trim().to_owned());
                                state.note = note;
                            }
                            Ok(SceneResult::Draft(code, note, classes, issue, tokens)) => {
                                if state.conversation.len()>=8 {state.conversation.remove(0);}
                                state.conversation.push((state.prompt.text(),note.clone()));
                                state.prompt=Default::default();
                                state.usage.drafts += 1;
                                if let Some(n) = tokens {
                                    state.usage.tokens = state.usage.tokens.saturating_add(n);
                                } else {
                                    state.usage.missing += 1;
                                }
                                if state.expanded {
                                    state.chat_source=None;
                                }
                                if state.candidate.is_none() {
                                    state.prior_inspection = Some((
                                        std::mem::take(&mut state.classes),
                                        state.entry.take(),
                                        state.diagnostic.take(),
                                    ));
                                }
                                // The simplified chat action explicitly requests a local preview.
                                // Manual proposals remain staged for review in Advanced.
                                if !state.expanded {
                                    state.chat_source=Some((state.file.clone(),code.clone()));
                                }
                                state.candidate = Some(code);
                                state.entry = (classes.len() == 1).then(|| classes[0].clone())
                                    .or_else(||state.prior_inspection.as_ref()?.1.clone().filter(|name|classes.contains(name)));
                                state.classes = classes;
                                state.note = format!("{note} {}", issue.as_deref().unwrap_or("Static inspection only. Review the proposed code."));
                                state.diagnostic = issue;
                                if !state.expanded {
                                    if state.diagnostic.is_none() && state.entry.is_some() {
                                        return self.dispatch(Scene(A::SavePreview));
                                    }
                                    state.note="The draft needs a correction. Ask for one complete animation or open Advanced.".into();
                                }
                            }
                            Ok(SceneResult::Files(files, resources)) => {
                                let empty = state.files.is_empty() && state.editor.text().trim().is_empty();
                                let mut names = state.files.keys().chain(state.resources.keys()).map(|n| n.to_lowercase()).collect::<std::collections::BTreeSet<_>>();
                                let mut bytes = state.files.iter().filter(|(name, _)| **name != state.file)
                                    .map(|(_, text)| text.len()).sum::<usize>();
                                if !empty {
                                    names.insert(state.file.to_lowercase());
                                    bytes += state.editor.text().len();
                                }
                                bytes += state.resources.values().map(String::len).sum::<usize>();
                                for (name, text) in files.iter().map(|(n,v)|(n,v)).chain(resources.iter()) {
                                    if !names.insert(name.to_lowercase()) {
                                        state.note = format!("{name} is already open. Rename the imported copy first.");
                                        return Task::none();
                                    }
                                    bytes += text.len();
                                }
                                if names.len() > 1024 || bytes > 8 * 1024 * 1024
                                    || names.iter().any(|p|p.match_indices('/').any(|(i,_)|names.contains(&p[..i]))) {
                                    state.note = "Use distinct paths and up to 1,024 files totaling 8 MiB including encoded images.".into();
                                    return Task::none();
                                }
                                if let Some((name, code)) = files.first() {
                                    clear_preview(state,&mut self.viewer);
                                    state.script_title.clear();
                                    state.use_case.clear();
                                    state.library_status.clear();
                                    if !empty {
                                        state.files.insert(state.file.clone(), state.editor.text());
                                    }
                                    state.chat_source=None;
                                    state.file.clone_from(name);
                                    state.editor = iced::widget::text_editor::Content::with_text(code);
                                    state.files.extend(files);
                                    state.resources.extend(resources);
                                    state.classes.clear();
                                    state.entry = None;
                                    state.diagnostic = None;
                                    state.expanded = true;
                                    state.share_source = false;
                                    return self.dispatch(Scene(A::Start(J::Inspect)));
                                }
                                state.note = "This folder has no Python source files.".into();
                            }
                        }
                    }
                    A::Start(_) | A::Final(_) => {
                        let (job,deploy)=match action {
                            A::Final(intent)=>(J::Render,Some(intent)),
                            A::Start(job)=>(job,None),
                            _=>unreachable!(),
                        };
                        if state.manual && matches!(job, J::Write | J::Cues)
                            || job == J::Write && state.saved_account.is_none() {
                            return Task::none();
                        }
                        if !state.studio
                            && !(matches!(job, J::Test | J::Discover) && state.settings)
                        {
                            return Task::none();
                        }
                        if matches!(job, J::Test | J::Discover | J::Write) && !state.cloud {
                            return Task::none();
                        }
                        if matches!(job, J::Folder | J::Import | J::Inspect) && state.candidate.is_some() {
                            state.note = "Review the proposed code first.".into();
                            return Task::none();
                        }
                        if job == J::Write && state.prompt.text().trim().is_empty() {
                            state.note="Describe the animation or the change you want first.".into();
                            return Task::none();
                        }
                        if job == J::Write && state.model.trim().is_empty() {
                            state.note="Select a model in AI settings first.".into();
                            return Task::none();
                        }
                        let follow_up = job == J::Write && !state.expanded && state.chat_source.as_ref().is_some_and(|(file,code)| {
                            file == &state.file && match &state.candidate {
                                Some(proposal) => proposal == code,
                                None => state.editor.text().trim_end_matches('\n') == code.trim_end_matches('\n'),
                            }
                        });
                        if job == J::Write && !state.expanded && !follow_up
                            && (state.candidate.is_some() || !state.editor.text().trim().is_empty()) {
                            state.note="Choose the current animation or start a new one first.".into();
                            return Task::none();
                        }
                        if job == J::Write
                            && (!state.key.expose_secret().is_empty()
                                || state.candidate.is_some() && !follow_up && (!state.share_source || !state.expanded))
                        {
                            state.note =
                                "Test a new key first. For revisions, explicitly include the proposed code.".into();
                            return Task::none();
                        }
                        let range = self.viewer.range;
                        let words = self.session.transcript.clone();
                        let sequence = self.session.splices.clone();
                        let track = self.viewer.range_track;
                        let fit=if range.is_some(){state.fit.unwrap_or("Authored duration")}else{"Authored duration"};
                        let conform=state.conform;
                        let saved=self.session.animation.clone();
                        let community = state.community;
                        let resources=self.perf.config.as_ref().map(|c|c.settings);
                        let segment_cache=state.segment_cache.clone();
                        let interactive_load=self.recorder.commands.is_some() || self.export.busy;
                        if job==J::Render && (state.candidate.is_some() || state.entry.is_none()
                            || saved.as_ref().is_none_or(|tree|state.file!=tree.active || state.entry!=tree.scene || state.files!=tree.files || state.resources!=tree.resources ||
                                state.editor.text().trim_end_matches('\n')!=tree.files[&tree.active].trim_end_matches('\n'))) {
                            state.note="Check syntax, choose a scene and save the revision before previewing.".into();
                            return Task::none();
                        }
                        let target = if job==J::Render {
                            self.export.configuration().ok().and_then(|(p,_)|p.video)
                        } else if job == J::Write && state.expanded && state.share_range {
                            let Some(video) = self
                                .export
                                .configuration()
                                .ok()
                                .and_then(|(p, _)| p.video)
                                .filter(|_| range.is_some() && self.session.project.is_some())
                            else {
                                state.note =
                                    "Select a range and check the video output settings.".into();
                                return Task::none();
                            };
                            Some(video)
                        } else {
                            None
                        };
                        let mut bytes = [0u8; 16];
                        if getrandom::fill(&mut bytes).is_err() {
                            state.note = "Cannot start an animation request.".into();
                            return Task::none();
                        }
                        let seed = u128::from_le_bytes(bytes);
                        let ctx = Arc::new(TaskContext {
                            project: self.session.project.map(|p| p.0),
                            revision: self.session.project.map(|p| p.1),
                            job: Some(seed),
                            ..Default::default()
                        });
                        let owner = Arc::clone(&ctx);
                        let code = match job {
                            J::Inspect | J::Export => Some(state.editor.text()),
                            J::Write if follow_up || state.share_source && state.expanded =>
                                Some(state.candidate.clone().unwrap_or_else(|| state.editor.text())),
                            _ => None,
                        };
                        let prompt = if job == J::Write {
                            let mut prompt = state.prompt.text();
                            if follow_up && !prompt.trim().is_empty() && let Some(issue)=&state.diagnostic {
                                prompt.push_str("\nRepair this local animation error as well: ");
                                prompt.push_str(issue);
                            }
                            if !prompt.trim().is_empty() && code.is_some() && let Some(name) = &state.entry {
                                prompt.push_str("\nSelected scene class in the included file: ");
                                prompt.push_str(name);
                            }
                            prompt
                        } else {
                            String::new()
                        };
                        let model = state.model.trim().to_owned();
                        state.connection_error = false;
                        if job == J::Test { state.verified_model = None; state.vision=false; state.shared_frame=None; }
                        let tested_model = (job == J::Test).then(|| model.clone());
                        let probe_vision=state.probe_vision && job==J::Test;
                        let frame=if job==J::Write && state.expanded && state.vision &&
                            state.verified_model.as_deref()==Some(model.as_str()) {state.shared_frame.take()} else {None};
                        let account = state.saved_account.unwrap_or(cc_157::OPENAI_ACCOUNT);
                        let key = if job == J::Discover && !state.key.expose_secret().is_empty() {
                            Some(state.key.clone())
                        } else {
                            (job == J::Test && !state.key.expose_secret().is_empty())
                                .then(|| std::mem::take(&mut state.key))
                        };
                        state.share_source = false;
                        state.shared_frame=None;
                        state.share_range = false;
                        state.note = match job {
                            J::Render if community => "Rendering with Manim Community · Cairo…",
                            J::Render => "Rendering with ManimGL…",
                            J::Write => "Creating your animation…",
                            J::Test => "Testing connection…",
                            J::Discover => "Fetching available models…",
                            J::Inspect => "Checking syntax…",
                            J::Folder => "Choose a Python source folder…",
                            J::Import => "Choose Python files…",
                            J::Export => "Choose a new file…",
                            J::Cues => "Collecting selected words…",
                        }
                        .into();
                        let progress=Arc::new(std::sync::Mutex::new(creator_contracts::domain::SceneProgress{
                            segments:Vec::new(),workers:0,reused:0,renderer:"",live_size:(0,0,0),
                            phase:"Verifying the local runtime",copied:None,frames:0,expected:0,started:Instant::now(),line:None,
                        }));
                        if job==J::Render {
                            state.render_notice=None;
                            state.phase="";
                            state.logged_quarter=0;
                            state.started=Some(Instant::now());
                            state.progress=Some(progress.clone());
                            state.deploy=deploy;
                            state.placement_failed=false;
                            state.note=if deploy.is_some() {"Rendering at project quality before placement."}else{"Preparing a local draft."}.into();
                        }
                        let task = Task::perform(
                            async move {
                                let fail = |error: Failure| match error {
                                    Failure::Unavailable(v)
                                    | Failure::Invalid(v)
                                    | Failure::Cancelled(v) => v.to_owned(),
                                    _ => "Animation request failed.".to_owned(),
                                };
                                let cancelled = "Cancelled. Your working copy is unchanged.";
                                if job == J::Render {
                                    return tokio::task::spawn_blocking(move || -> Result<SceneResult,String> {
                                        use creator_contracts::domain::*;
                                        use sha2::{Digest as _,Sha256};
                                        use std::io::Read;
                                        let tree=saved.ok_or("Save a scene first.")?;
                                        let (pack, engine, version) = if community {
                                            ("manim-0.22.1", SceneEngine::ManimCommunity, "0.22.1")
                                        } else {
                                            ("manimgl-1.7.2", SceneEngine::ManimGl, "1.7.2")
                                        };
                                        let project=owner.project.ok_or("Save a project first.")?;
                                        let revision=owner.revision.ok_or("Save a project first.")?;
                                        let mut video=target.ok_or("Choose a video export profile before rendering.")?;
                                        video.codec="qtrle".into();
                                        video.alpha_mode="straight".into();
                                        let conform=conform==Some(video.fps);
                                        let settings=resources.ok_or("Waiting for Performance settings. Try again.")?;
                                        let budget=creator_resources::Hardware::detect().budget(&settings);
                                        // CC-155/156. A draft receipt is never eligible for placement.
                                        // Keep the selected output profile for stale checks and render it on deployment.
                                        let draft_for=if deploy.is_none() && video.fps.denominator.get()==1 && video.width.min(video.height)>=16 {
                                            let original=(video.width,video.height,video.fps);
                                            let limit=if budget.threads<4 || budget.memory_bytes < (2<<30) {480} else {768};
                                            let extent=video.width.max(video.height);
                                            if extent>limit {
                                                let scale=|n:u32| ((n*limit+extent)/(2*extent)).max(1)*2;
                                                video.width=scale(video.width);
                                                video.height=scale(video.height);
                                            }
                                            video.fps.numerator=video.fps.numerator.min(NonZeroU32::new(15).unwrap());
                                            (original!=(video.width,video.height,video.fps)).then_some(original)
                                        }else{None};
                                        let fps=video.fps.numerator.get();
                                        let fps_denominator=video.fps.denominator.get();
                                        let native_fps=(fps as f64/fps_denominator as f64).round() as u32;
                                        let length=match fit {
                                            "Retime to range"=>LengthPolicy::Retime,
                                            "Trim end to range"=>LengthPolicy::TrimEnd,
                                            "Hold last frame"=>LengthPolicy::HoldLastFrame,
                                            _=>LengthPolicy::RequireExact,
                                        };
                                        let range=range.filter(|_|!matches!(length,LengthPolicy::RequireExact));
                                        let ram=budget.memory_bytes.saturating_sub(budget.cache_bytes).min(6<<30);
                                        if ram<512<<20 || budget.threads==0 {return Err("Insufficient render resources. Check Performance settings.".into());}
                                        let frames=if let Some((a,b,_))=range {
                                            let frames=(i128::from(b-a)*i128::from(fps))/(48000*i128::from(fps_denominator));
                                            if frames<1 || frames>i128::from((ram/64).min(16<<20)/64) {
                                                return Err("Choose a range of at least one frame within the verification memory budget.".into());
                                            }
                                            frames as u64
                                        }else{0};
                                        let gpu_allowed=!community && settings.mode!=creator_resources::Mode::Cpu;
                                        let policy=IsolationPolicy {
                                            cache:segment_cache,cache_bytes:budget.cache_bytes.min(512<<20),
                                            segment:None,device:None,abort_group:Default::default(),
                                            progress,
                                            inputs:tree.files.keys().chain(tree.resources.keys()).cloned().map(SceneFileId).collect(),
                                            budget:ResourceBudget{
                                                threads:if interactive_load {(budget.threads/2).max(1)}else{budget.threads},
                                                ram_bytes:ram,gpu_bytes:if gpu_allowed {ram/2}else{0},scratch_bytes:ram/2,
                                            },
                                            deadline:std::time::Duration::from_secs(if deploy.is_some() {1800} else {300}),
                                        };
                                        // CC-152. Resolve from the running application, never from the
                                        // current project, PATH or a model-supplied executable name.
                                        let exe=std::env::current_exe().map_err(|_|"Cannot locate the application.")?;
                                        let packs=exe.parent().filter(|p| cfg!(target_os="macos") && p.ends_with("Contents/MacOS"))
                                            .and_then(std::path::Path::parent)
                                            .map(|p|p.join("Resources/runtimes"))
                                            .unwrap_or_else(||exe.with_file_name("runtimes"));
                                        let development=exe.with_file_name(".cargo-lock").is_file()
                                            && exe.with_file_name("runtime-manifest.json").symlink_metadata()
                                                .is_err_and(|e| e.kind()==std::io::ErrorKind::NotFound);
                                        let native=packs.join(format!("{}-{}",std::env::consts::OS,std::env::consts::ARCH));
                                        let runtime=match packs.symlink_metadata() {
                                            Ok(meta) if meta.is_dir() && native.symlink_metadata().is_ok_and(|m|m.is_dir()) =>
                                                native.join(pack),
                                            Err(err) if development && err.kind()==std::io::ErrorKind::NotFound =>
                                                creator_resources::Settings::path()?.with_file_name(pack),
                                            _=>return Err("This app has no usable runtime pack for the current OS and processor.".into()),
                                        };
                                        let pin_name=format!("{pack}.sha256");
                                        let pin_path=if development {runtime.with_file_name(pin_name)}
                                            else { creator_probe::tool(&pin_name)? };
                                        if !pin_path.symlink_metadata().is_ok_and(|m|m.is_file() && m.len()<=128)
                                            || !runtime.symlink_metadata().is_ok_and(|m|m.is_dir())
                                            || !runtime.join("SHA256SUMS").symlink_metadata().is_ok_and(|m|m.is_file() && m.len()<=32<<20) {
                                            return Err(format!("The local {pack} runtime or its verification files are missing or invalid."));
                                        }
                                        let pin=std::fs::read_to_string(pin_path).map_err(|_|"The approved scene runtime pin is missing.")?;
                                        let manifest=std::fs::read(runtime.join("SHA256SUMS")).map_err(|_|"Cannot read the scene runtime manifest.")?;
                                        let digest=Sha256::digest(manifest);
                                        if format!("{digest:x}")!=pin.trim(){return Err("Scene runtime verification failed.".into());}
                                        let request=SceneRequest {
                                            broker_pass:None,
                                            source:AnimationRevision{project_id:project.to_string(),revision:Revision(revision)},
                                            pin:RuntimePin{pin_id:pack.into(),engine,version:version.into(),digest:digest.into()},
                                            scene_id:tree.scene.clone().ok_or("Choose a scene.")?,
                                            quality:if draft_for.is_some(){SceneQuality::Draft}else{SceneQuality::Final},target:video,frames,
                                            timing:TimingPolicy{allow_frame_resampling_preserving_duration:conform,length},
                                            budget_profile_id:"performance".into(),
                                        };
                                        let mut private=tempfile::Builder::new();
                                        private.prefix("nexyra-render-");
                                        #[cfg(unix)]
                                        {
                                            use std::os::unix::fs::PermissionsExt;
                                            private.permissions(std::fs::Permissions::from_mode(0o700));
                                        }
                                        let staging=private.tempdir().map_err(|_|"Cannot reserve a private render folder.")?;
                                        let raw=creator_animation_api::cc_152::render_pinned_manimgl(&owner,&request,&policy,&tree,&runtime,staging.path()).map_err(fail)?;
                                        let (verified,count,step,width,height)=creator_animation_api::cc_155::verify_scene_output(&owner,&request,&raw,&policy,staging.path()).map_err(fail)?;
                                        let _=std::fs::remove_file(&raw.media.path);
                                        let mut preview=Vec::new();
                                        let mut pixels=std::fs::File::open(staging.path().join("preview.rgba")).map_err(|_|"Cannot open animation preview.")?;
                                        let frame_bytes=width as usize*height as usize*4;
                                        preview.reserve(count.div_ceil(step) as usize);
                                        for _ in 0..count.div_ceil(step) {
                                            if owner.cancelled.load(Ordering::Acquire) {return Err(cancelled.into());}
                                            let mut frame=vec![0u8;frame_bytes];
                                            pixels.read_exact(&mut frame).map_err(|_|"Cannot read animation preview.")?;
                                            preview.push(iced::widget::image::Handle::from_rgba(width,height,frame));
                                        }
                                        drop(pixels);
                                        let _=std::fs::remove_file(staging.path().join("preview.rgba"));
                                        let binding=SceneBinding{sources:(*tree).clone(),runtime_digest:request.pin.digest,
                                            source_digest:verified.expected_source_digest,output_digest:verified.output_digest,
                                            output_id:verified.output_id,verification_id:verified.verification_id,frames:count,fps,fps_denominator,native_fps,timing:fit.to_owned(),
                                            width:request.target.width,height:request.target.height,source_revision:revision};
                                        let path=staging.path().join("scene.mov");
                                        let size=path.metadata().map_err(|_|"Verified animation unavailable.")?.len();
                                        let asset=session::Asset {
                                            path, display_name:None, format:"MOV".into(),
                                            duration_ms:(count*1000*u64::from(fps_denominator)).div_ceil(u64::from(fps)),
                                            width:binding.width, height:binding.height, streams:Vec::new(),
                                            inspected:true, identity:Some((binding.output_digest,size)),
                                            source_id:Some(binding.output_digest), sampled_sha256:None, unavailable:None,
                                        };
                                        // CC-147. Build the navigation index once on the render
                                        // worker. Section counts are native frames, so a fitted
                                        // or resampled movie must fall back to output samples.
                                        let mut sections = Vec::new();
                                        let harmonic_demo = !community && range.is_none() && fps_denominator == 1
                                            && count == 24 * u64::from(fps)
                                            && tree.files.get(&tree.active).is_some_and(|code| {
                                                code.trim_end() == include_str!("../../../assets/animation/harmonic_motion.py").trim_end()
                                            });
                                        if harmonic_demo {
                                            // The bundled template also has chapters on single-worker renders.
                                            sections.extend((0..4).map(|i| i * (count / 4)));
                                        } else if range.is_none() && fps_denominator == 1
                                            && let Ok(progress) = policy.progress.lock()
                                            && progress.segments.len() > 1
                                        {
                                            let mut start = 0u64;
                                            for part in &progress.segments {
                                                if part.media.is_none() || part.frames == 0 { break; }
                                                sections.push(start);
                                                start = start.saturating_add(part.frames);
                                            }
                                            if start != count || sections.len() != progress.segments.len() {
                                                sections.clear();
                                            }
                                        }
                                        Ok(SceneResult::Movie(Arc::new(SceneMovie {
                                            asset, draft_for, community, staging, project, binding,
                                            preview, step, range, sections, harmonic_demo,
                                        })))
                                    }).await.map_err(|_|"Scene render interrupted.")?;
                                }
                                if job == J::Cues {
                                    // CC-157. Include only fully contained words from the highlighted
                                    // audio row. Insert them into the visible prompt for review first.
                                    return tokio::task::spawn_blocking(move||{
                                    use std::fmt::Write;
                                    let (a,b,mask)=range.ok_or("Highlight a section with timed words.")?;
                                    let mut cues=Vec::new();
                                    for clip in sequence.iter().flat_map(|v|v.iter()).filter(|p|
                                        p.lanes & 2 != 0 && p.start<b && p.start+p.len>a
                                        && (mask==7 || (mask&2!=0 && p.track.unwrap_or_default()==track))) {
                                        let span=clip.source_len.unwrap_or(clip.len);
                                        if span<=0 {continue;}
                                        let map=|t:i64|clip.start+(i128::from(t-clip.offset)*i128::from(clip.len)/i128::from(span)) as i64;
                                        for (id,word,lo,hi) in words.iter() {
                                            if owner.cancelled.load(Ordering::Acquire){return Err(cancelled.into());}
                                            if *id!=clip.source || *lo<clip.offset || *hi>clip.offset+span {continue;}
                                            let (from,to)=(map(*lo),map(*hi));
                                            if from>=a && to<=b && from<to {
                                                cues.push((from-a,to-a,word));
                                            }
                                        }
                                    }
                                    if cues.is_empty(){return Err("No complete words in this audio range.".into());}
                                    cues.sort_unstable_by_key(|v|v.0);
                                    let mut text=String::from("Selected words in seconds from the start of the range\n");
                                    for (start,end,word) in cues {
                                        let _=writeln!(text,"{:.3}–{:.3} {}",start as f64/48000.,end as f64/48000.,word);
                                    }
                                    Ok(SceneResult::Cues(text))
                                }).await.map_err(|_|"Transcript inspection interrupted.")?;
                                }
                                if matches!(job, J::Folder | J::Import) {
                                    let picker = rfd::AsyncFileDialog::new();
                                    let (root, mut paths) = if job == J::Folder {
                                        let folder = picker.pick_folder().await.ok_or(cancelled)?.path().to_owned();
                                        (Some(folder.clone()), vec![folder])
                                    } else {
                                        let files = picker.add_filter("Python source", &["py"]).pick_files()
                                            .await.ok_or(cancelled)?;
                                        (None, files.into_iter().map(|f| f.path().to_owned()).collect())
                                    };
                                    return tokio::task::spawn_blocking(move || {
                                        use std::io::Read;
                                        let mut entries = std::collections::BTreeMap::new();
                                        let mut resources = std::collections::BTreeMap::new();
                                        let mut remaining = 8 * 1024 * 1024u64;
                                        let mut visited = paths.len();
                                        while let Some(path) = paths.pop() {
                                            if owner.cancelled.load(Ordering::Acquire) {
                                                return Err(cancelled.into());
                                            }
                                            let meta = path.symlink_metadata().map_err(|_| "Cannot inspect source.")?;
                                            if meta.is_symlink() {
                                                return Err("Import a source tree without symbolic links.".into());
                                            }
                                            #[cfg(windows)]
                                            {
                                                use std::os::windows::fs::MetadataExt;
                                                if meta.file_attributes() & 0x400 != 0 {
                                                    return Err("Import a source tree without reparse points.".into());
                                                }
                                            }
                                            if root.is_some() && meta.is_dir() {
                                                for child in path.read_dir().map_err(|_| "Cannot read source folder.")? {
                                                    if owner.cancelled.load(Ordering::Acquire) { return Err(cancelled.into()); }
                                                    visited += 1;
                                                    if visited > 16384 { return Err("Choose a smaller source folder.".into()); }
                                                    let child = child.map_err(|_| "Cannot read source folder.")?;
                                                    if !child.file_name().to_string_lossy().starts_with('.') {
                                                        paths.push(child.path());
                                                    }
                                                }
                                                continue;
                                            }
                                            let image = root.is_some() && path.extension().and_then(|e|e.to_str())
                                                .is_some_and(|e|matches!(e.to_ascii_lowercase().as_str(),"png"|"jpg"|"jpeg"|"webp"|"gif"|"svg"|"bmp"|"tif"|"tiff"));
                                            if !image && root.is_some() && path.extension().is_none_or(|e| e != "py") {
                                                continue;
                                            }
                                            if !meta.is_file() || entries.len()+resources.len() >= 1024 || meta.len() > remaining {
                                                return Err("Choose up to 1,024 Python and image files totaling at most 8 MiB.".into());
                                            }
                                            let relative = if let Some(root) = &root {
                                                path.strip_prefix(root).map_err(|_| "Invalid source folder.")?
                                            } else {
                                                std::path::Path::new(path.file_name().ok_or("Invalid file name.")?)
                                            };
                                            let name = relative.iter().map(|part| part.to_str().ok_or("Invalid file name."))
                                                .collect::<Result<Vec<_>, _>>()?.join("/");
                                            if (!image && !name.ends_with(".py")) || name.contains('\\') || name.chars().any(char::is_control) {
                                                return Err("Choose portable Python file names.".into());
                                            }
                                            if image {
                                                use base64::Engine;
                                                let mut data = Vec::new();
                                                std::fs::File::open(path).map_err(|_|"Cannot open image.")?
                                                    .take(remaining+1).read_to_end(&mut data).map_err(|_|"Cannot read image.")?;
                                                let encoded = base64::engine::general_purpose::STANDARD.encode(data);
                                                remaining=remaining.checked_sub(encoded.len() as u64).ok_or("Choose a smaller image folder.")?;
                                                if resources.insert(name,encoded).is_some() {return Err("Duplicate image name.".into());}
                                                continue;
                                            }
                                            let mut text = String::new();
                                            std::fs::File::open(path)
                                                .map_err(|_| "Could not open source.")?
                                                .take(remaining + 1)
                                                .read_to_string(&mut text)
                                                .map_err(|_| "Source must be UTF-8.")?;
                                            remaining = remaining
                                                .checked_sub(text.len() as u64)
                                                .ok_or("Import smaller source files.")?;
                                            if text.contains('\0')
                                                || entries.insert(name, text).is_some()
                                            {
                                                return Err(
                                                    "Invalid source or duplicate name.".into()
                                                );
                                            }
                                        }
                                        Ok(SceneResult::Files(entries.into_iter().collect(),resources))
                                    })
                                    .await
                                    .map_err(|_| "Source import interrupted.")?;
                                }
                                if job == J::Export {
                                    let path = rfd::AsyncFileDialog::new()
                                        .set_file_name("scene.py")
                                        .add_filter("Python source", &["py"])
                                        .save_file()
                                        .await
                                        .ok_or(cancelled)?;
                                    return tokio::task::spawn_blocking(move || {
                                        use std::io::Write;
                                        if owner.cancelled.load(Ordering::Acquire) {
                                            return Err(cancelled.into());
                                        }
                                        let path = path.path();
                                        if path.extension().and_then(|s| s.to_str()) != Some("py") {
                                            return Err("Choose a .py filename.".into());
                                        }
                                        let mut output = tempfile::NamedTempFile::new_in(
                                            path.parent().ok_or("Choose a folder.")?,
                                        )
                                        .map_err(|_| "Cannot create file.")?;
                                        output
                                            .write_all(code.ok_or("Missing source.")?.as_bytes())
                                            .map_err(|_| "Cannot write source.")?;
                                        output
                                            .persist_noclobber(path)
                                            .map_err(|_| "Choose a new writable file name.")?;
                                        Ok(SceneResult::Note("Saved a Python source copy.".into()))
                                    })
                                    .await
                                    .map_err(|_| "Source export interrupted.")?;
                                }
                                let inspect = |text: String| {
                                    let owner = Arc::clone(&owner);
                                    tokio::task::spawn_blocking(move || {
                                        use creator_contracts::domain::SceneEngine;
                                        let selected = (job == J::Inspect).then_some(if community {
                                            SceneEngine::ManimCommunity
                                        } else {
                                            SceneEngine::ManimGl
                                        });
                                        open_animation_authoring(&owner, Selection::Clips(vec![]), None, None, Some(&text), selected.as_ref())
                                            .map(|draft| (text, draft.classes, draft.diagnostic))
                                            .map_err(fail)
                                    })
                                };
                                if job == J::Inspect {
                                    let (_, classes, diagnostic) = inspect(code.unwrap_or_default()).await
                                        .map_err(|_| "Inspection interrupted.")??;
                                    return Ok(SceneResult::Inspected(classes, diagnostic));
                                }
                                let context = Arc::clone(&owner);
                                let approval = tokio::task::spawn_blocking(move || {
                                    use base64::Engine as _;
                                    let mut challenge=None;
                                    if probe_vision {
                                        let colors=[("red",[255u8,0,0]),("green",[0,255,0]),("blue",[0,0,255]),
                                            ("yellow",[255,255,0]),("white",[255;3]),("black",[0;3])];
                                        let choices=seed.to_le_bytes();
                                        let mut pool=colors;
                                        for i in 0..3 {
                                            pool.swap(i,i+usize::from(choices[i])%(6-i));
                                        }
                                        let stripes=&pool[..3];
                                        let img=image::RgbImage::from_fn(384,128,|x,_|image::Rgb(stripes[x as usize/128].1));
                                        let mut file=std::io::Cursor::new(Vec::new());
                                        img.write_to(&mut file,image::ImageOutputFormat::Png)
                                            .map_err(|_|Failure::Unavailable("Image probe unavailable."))?;
                                        let data=base64::engine::general_purpose::STANDARD.encode(file.into_inner());
                                        challenge=Some((format!("data:image/png;base64,{data}"),stripes.iter().map(|v|v.0).collect::<Vec<_>>().join(" ")));
                                    }
                                    let rate = Rate {
                                        numerator: NonZeroU32::new(48000).unwrap(),
                                        denominator: NonZeroU32::MIN,
                                    };
                                    let selection = if let Some((a, b, _)) = range {
                                        Selection::Range(TimeSpan {
                                            start: Timestamp { ticks: a, rate },
                                            end_exclusive: Timestamp { ticks: b, rate },
                                        })
                                    } else {
                                        Selection::Clips(Vec::new())
                                    };
                                    let draft = open_animation_authoring(
                                        &context,
                                        selection,
                                        None,
                                        Some(&prompt),
                                        None,
                                        None,
                                    )?;
                                    let scope = ToolScope {
                                        grant_id: seed.to_string(),
                                        files: Vec::new(),
                                        allowed_tools: if target.is_some() {
                                            vec!["manim_read_selection".into()]
                                        } else {
                                            Vec::new()
                                        },
                                        expiry: std::time::SystemTime::now()
                                            + Duration::from_secs(250),
                                    };
                                    let profile = ConnectionProfile {
                                        provider: "OpenAI".into(),
                                        endpoint: cc_157::OPENAI_URL.into(),
                                        model:model.clone(),
                                        credential_ref: Some(account.into()),
                                    };
                                    let mut request=if job==J::Discover {Request::Discover(key)}
                                        else if job==J::Test {
                                            if let Some(check)=challenge {Request::Vision(key,check)} else {Request::Test(key)}
                                        }
                                        else {Request::Generate{target,code}};
                                    if let Some(frame)=frame {
                                        use iced::widget::image::Handle;
                                        let error=Failure::Invalid("Choose an available preview frame again.");
                                        let Handle::Rgba{width,height,pixels,..}=frame else {return Err(error)};
                                        let raw=image::RgbaImage::from_raw(width,height,pixels.to_vec()).ok_or(error.clone())?;
                                        let mut data=std::io::Cursor::new(Vec::new());
                                        image::DynamicImage::ImageRgba8(raw).thumbnail(1280,720)
                                            .write_to(&mut data,image::ImageOutputFormat::Jpeg(85)).map_err(|_|error)?;
                                        request=Request::WithFrame{model,jpeg:base64::engine::general_purpose::STANDARD.encode(data.into_inner()),
                                            request:Box::new(request)};
                                    }
                                    cc_157::authorize_provider_context(&context,&profile,scope,&draft,request)
                                })
                                .await
                                .map_err(|_| "Connection interrupted.")?
                                .map_err(fail)?;
                                let result = creator_broker::cc_158::request_openai_scene_turn(
                                    &owner, approval,
                                )
                                .await
                                .map_err(fail)?;
                                if job == J::Discover {
                                    return Ok(SceneResult::Models(
                                        result.available_models,
                                        result.message,
                                    ));
                                }
                                if let Some(id) = tested_model {
                                    // CC-157. Never pass the secret into SQLite. The broker has
                                    // verified this model and stored any replacement in the OS vault.
                                    let written = tokio::task::spawn_blocking(move || -> Option<()> {
                                        use rusqlite::{Connection, OpenFlags};
                                        let path = creator_resources::Settings::path().ok()?.with_file_name(cc_157::PROFILE_DB);
                                        std::fs::create_dir_all(path.parent()?).ok()?;
                                        let db=Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE
                                            | OpenFlags::SQLITE_OPEN_CREATE | OpenFlags::SQLITE_OPEN_NOFOLLOW).ok()?;
                                        db.execute_batch(cc_157::PROFILE_SCHEMA).ok()?;
                                        if owner.cancelled.load(Ordering::Acquire) {return None;}
                                        db.execute("INSERT INTO ai_profiles_v1(provider,credential_ref,model)
                                            VALUES('OpenAI',?1,?2) ON CONFLICT(provider) DO UPDATE SET
                                            credential_ref=excluded.credential_ref, model=excluded.model",
                                            [account,id.as_str()]).ok()?;
                                        Some(())
                                    }).await.ok().flatten().is_some();
                                    return Ok(SceneResult::Connected(if written {result.message} else {
                                        format!("{} Could not save the local connection profile.",result.message)
                                    },probe_vision));
                                }
                                let (source, classes, diagnostic) = inspect(result.message).await
                                    .map_err(|_| "Inspection interrupted.")??;
                                let usage = result.usage_tokens.map_or_else(
                                    || "Usage unknown".into(),
                                    |n| format!("{n} tokens"),
                                );
                                let tools = if result.requested.is_empty() {
                                    "Response complete"
                                } else {
                                    "Streamed range read confirmed"
                                };
                                Ok(SceneResult::Draft(
                                    source,
                                    format!("{tools} · {usage}."),
                                    classes, diagnostic, result.usage_tokens,
                                ))
                            },
                            move |result| Scene(A::Done(seed, result)),
                        );
                        let (task, handle) = task.abortable();
                        diagnostic!(self.diagnostics,6,1,"Animation Studio","Editor::dispatch","SCENE_STARTED",seed as i64,
                            format!("Starting {job:?} on the animation worker. Attached context requires explicit permission. Results must match this job before publication."));
                        state.operation=Some(job);
                        state.owner = Some((ctx, handle));
                        return task;
                    }
                }
            }
            // CC-51.01. Navigate without replacing the project, cancelling a
            // file job, or sending Escape to a live recording.
            EditorHome => {
                if self.splash.is_some() {
                    self.home_after_startup = true;
                    return Task::none();
                }
                if self.closing || self.perf.saving || self.appearance.saving || self.report_busy
                    || self.confirm.is_some() || self.relink.is_some() || self.portable
                    || self.portable_review.is_some() || self.dependency_issues.is_some()
                {
                    return Task::none();
                }
                let mut tasks = Vec::new();
                if self.report_open {
                    tasks.push(self.dispatch(ReportClose));
                }
                if self.recorder.challenge.is_some() {
                    tasks.push(self.record_action(recording::Action::Dismiss));
                }
                if self.recorder.check.is_some() {
                    tasks.push(self.record_action(recording::Action::End));
                }
                if self.perf.open {
                    self.recorder.devices = false;
                    self.recorder.security = false;
                    self.appearance.editing = false;
                    self.appearance.draft = self.appearance.active;
                    tasks.push(self.performance(performance::Msg::Close));
                }
                if self.viewer.fullscreen {
                    tasks.push(self.dispatch(ViewerFullscreen));
                }
                self.rail = 0;
                self.library = false;
                self.pan = false;
                self.viewer.drag = None;
                if self.recorder.commands.is_some() && self.recorder.check.is_none() {
                    // Keep Stop and Save reachable during a take.
                    self.show(Panel::Record);
                } else {
                    self.show(Panel::Tools);
                    self.tools_drawer = false;
                }
                tasks.push(iced::widget::scrollable::snap_to(
                    iced::widget::scrollable::Id::new("workspace-content"),
                    iced::widget::scrollable::RelativeOffset::END,
                ));
                return Task::batch(tasks);
            }
            Back | Cancel if self.recorder.challenge.is_some() => {
                return self.record_action(recording::Action::Dismiss);
            }
            KeyPressed(ref key, _) if self.recorder.challenge.is_some()
                && matches!(key.as_ref(), keyboard::Key::Named(keyboard::key::Named::Escape)) => {
                return self.record_action(recording::Action::Dismiss);
            }
            _ if self.recorder.challenge.is_some() && matches!(&message,
                KeyPressed(..) | MenuCommand(_) | Show(_) | File | Menu(_) | Import(_)
                | Performance(performance::Msg::Open) | Intent(crate::Intent::Open | crate::Intent::Sample | crate::Intent::New)) => (),
            Performance(performance::Msg::Open) if self.recorder.commands.is_some() => {
                self.perf.open = true;
                self.recorder.security = true;
                self.recorder.proposed = self.recorder.allowed;
                self.appearance.editing = false;
            }
            Performance(performance::Msg::Close) | Back | Cancel if (self.recorder.security || self.recorder.devices) && self.perf.open => {
                if self.recorder.check.is_some() {
                    return self.record_action(recording::Action::End);
                }
                self.recorder.devices=false;
                self.perf.open = false;
                self.recorder.security = false;
                if self.panel == Panel::Record && self.recorder.allowed[3] && self.recorder.commands.is_none() {
                    return self.record_action(recording::Action::Refresh);
                }
            }
            Export(message) => return self.export_action(message),
            command @ History(versions::Msg::Restore(_)) if self.auto_save_in_flight => {
                self.after_auto_save.get_or_insert(Box::new(command));
            }
            History(message) => return self.history_action(message),
            DocumentOpen(path) => {
                if !self.pending_documents.contains(&path) {
                    self.pending_documents.push_back(path);
                }
            }
            Record(action) => {
                if let recording::Action::Finished(_, Err(_)) = &action {
                    diagnostic!(
                        self.diagnostics,
                        0,
                        3,
                        "Recording",
                        "Editor::dispatch",
                        "CAPTURE_FAILED",
                        chrono::Utc::now().timestamp_micros(),
                        "Capture ended with an error. The worker did not supply a finalized recording for automatic import."
                    );
                }
                return self.record_action(action);
            }
            Show(panel @ (Panel::Record | Panel::Export))
                if self.recorder.commands.is_some() && self.recorder.check.is_none() && !self.perf.open => {
                self.show(panel);
                if panel == Panel::Export {
                    return Task::batch([ui::show_controls(), self.export_action(export::Msg::Open)]);
                }
                return ui::show_controls();
            }
            // CC-63/75. Keep one project owner and a reachable Stop control.
            // Quit during an active take first finishes the take and imports it.
            Intent(crate::Intent::Quit) | TitlebarQuit | Window(_, window::Event::CloseRequested)
                if self.recorder.commands.is_some() => {
                return self.record_action(recording::Action::End);
            }
            _ if self.recorder.commands.is_some() && !matches!(&message,
                Window(..) | WindowSize(_) | Density(_) | TitlebarMinimize | TitlebarRestore | EditorFullscreen
                | TitlebarMode(_) | KeyPressed(..) | MenuCommand(_) | AutoSaveDue(_)
                | History(versions::Msg::Due(_)) | LibraryReady(..) | Present(..) | NarrationPlayback(_) | ScrollTracks(..) | Pulse
                | Done(_) | StillImageReady(..) | AutoSaveLoaded(_) | AutoSaveStored(..)
                | Performance(performance::Msg::Configured(..) | performance::Msg::Checked(..)
                    | performance::Msg::Measured(..) | performance::Msg::Completed(..)
                    | performance::Msg::Poll)) => (),
            // The public update wrapper owns decoration completions.
            TitlebarClock(_) | ModalTick(_) | ModalCaptured(_, _) | ModalBlurred(_, _) => return Task::none(),
            // CC-55.01–04. Resolve before modal and performance guards so
            // Escape and Quit retain their original guarded dispatch paths.
            KeyPressed(..) if self.rename_layer.is_some() => (),
            KeyPressed(ref key,_) if (self.scene.studio || self.scene.settings)
                && !matches!(key.as_ref(),keyboard::Key::Named(keyboard::key::Named::Escape|keyboard::key::Named::Tab)) => (),
            KeyPressed(keyboard::Key::Named(key @ (keyboard::key::Named::Escape | keyboard::key::Named::Delete)), mods)
                if self.viewer.aiming
                && matches!(self.panel,Panel::Action(_, "CC-92")) && !self.scene.studio && !self.scene.settings
                && !self.modal.open && !self.modal.waiting && !self.perf.open && self.menu.is_none()
                && !self.file && self.confirm.is_none()
                && (key == keyboard::key::Named::Escape || (mods.is_empty() && !self.pan
                    && !self.viewer.playing && self.viewer.camera.mode != creator_contracts::domain::CameraMode::Focus)) => {
                // Even an empty path owns Delete until drawing ends.
                let action = if key == keyboard::key::Named::Escape { "finish" } else { "undo" };
                return self.dispatch(CameraEdit(action, 0));
            }
            KeyPressed(keyboard::Key::Named(keyboard::key::Named::Escape),_) if self.viewer.canvas_move.is_some()=>{
                self.viewer.canvas_move=None;
            }
            KeyPressed(keyboard::Key::Named(keyboard::key::Named::F8), mods)
                if mods.is_empty() && !self.modal.open && !self.modal.waiting && !self.perf.open
                    && self.menu.is_none() && !self.file && !self.closing && self.confirm.is_none() => {
                self.command_index = 0;
                self.menu = Some("Commands");
            }
            KeyPressed(key, mods) if self.menu == Some("Commands") => {
                use keyboard::key::Named;
                if !mods.is_empty() { return Task::none(); }
                let commands = ui::SHORTCUTS.iter().flat_map(|(_,rows)| rows.iter())
                    .filter(|row| self.shortcuts.contains_key(row.0) || row.0 == "save-as");
                let len = commands.clone().count().max(1);
                match key.as_ref() {
                    keyboard::Key::Named(Named::ArrowDown) => self.command_index = (self.command_index+1)%len,
                    keyboard::Key::Named(Named::ArrowUp) => self.command_index = (self.command_index+len-1)%len,
                    keyboard::Key::Named(Named::Escape | Named::F8) => self.menu = None,
                    keyboard::Key::Named(Named::Enter) => {
                        if let Some(action) = commands.clone().nth(self.command_index)
                            .and_then(|row| self.command_by_id(row.0)) {
                            return self.update(MenuCommand(Box::new(action)));
                        }
                    }
                    _ => {}
                }
            }
            KeyPressed(keyboard::Key::Named(keyboard::key::Named::Tab), mods)
                if !self.file && !self.modal.waiting && (mods.is_empty() || mods == keyboard::Modifiers::SHIFT) => {
                return if mods.shift() { iced::widget::focus_previous() } else { iced::widget::focus_next() };
            }
            SpacePressed(_) | SpaceReleased => (),
            // CC-56.02 / .05. Jump directly to a visible panel without
            // traversing offscreen controls or clearing the current query.
            KeyPressed(keyboard::Key::Named(keyboard::key::Named::F6), mods)
                if (mods.is_empty() || mods == keyboard::Modifiers::SHIFT) && !self.perf.open
                    && !self.modal.open && !self.file && self.menu.is_none() && !self.viewer.fullscreen
                    && self.recorder.commands.is_none() && !self.closing =>
            {
                if mods.shift() {
                    self.media_drawer = !ui::media_docked(self);
                    self.tools_drawer = false;
                    self.rail = 0;
                    return iced::widget::text_input::focus("media-search");
                }
                if self.viewer.duration.is_some_and(|n| n > 0) && !self.viewer.playing {
                    self.show(Panel::Chooser);
                    if self.panel == Panel::Chooser {
                        return iced::widget::text_input::focus("timeline-position")
                            .chain(iced::widget::text_input::select_all("timeline-position"));
                    }
                } else {
                    self.info = "Pause a clip to enter a timeline position.".into();
                }
            }
            KeyPressed(key, modifiers) => {
                if !self.busy && !self.perf.open && !self.file && self.menu.is_none() && !self.modal.waiting && self.confirm.is_none() {
                    use keyboard::key::Named;
                    match &key {
                        // CC-55.05 / CC-56.05. Traverse in the same order
                        // as the timeline, including simultaneous placements.
                        keyboard::Key::Named(direction @ (Named::ArrowUp | Named::ArrowDown))
                            if modifiers.is_empty() && self.viewer.sequence && !self.modal.open => {
                            let Some(pieces) = &self.session.splices else { return Task::none(); };
                            if pieces.is_empty() { return Task::none(); }
                            let current = pieces.iter().position(|p| self.viewer.piece == Some(p.id));
                            let index = if *direction == Named::ArrowDown {
                                current.map_or(0, |i| (i + 1).min(pieces.len() - 1))
                            } else {
                                current.map_or(pieces.len() - 1, |i| i.saturating_sub(1))
                            };
                            let p = pieces[index];
                            return self.dispatch(PickPiece(p.id, p.start, None, false));
                        }
                        // CC-55.05. Match the project frame grid and the
                        // same revision-checked gesture used for a drop.
                        keyboard::Key::Named(direction @ (Named::ArrowLeft | Named::ArrowRight))
                            if (modifiers.is_empty() || modifiers == keyboard::Modifiers::SHIFT
                                || modifiers == keyboard::Modifiers::ALT) && !self.modal.open => {
                            let sign = if *direction == Named::ArrowLeft { -1 } else { 1 };
                            if modifiers.alt() {
                                if self.viewer.sequence && let Some(piece) = self.session.splices.iter()
                                    .flat_map(|s| s.iter()).find(|p| Some(p.id) == self.viewer.piece)
                                {
                                    let to = (piece.start + i64::from(sign) * self.session.frame_ticks.max(1)).max(0);
                                    return self.dispatch(MovePiece(piece.id, to, self.media_revision, None));
                                }
                                self.info = "Select a timeline clip before nudging.".into();
                                return Task::none();
                            }
                            return self.dispatch(Step(sign * if modifiers.shift() { 10 } else { 1 }));
                        }
                        keyboard::Key::Named(Named::Escape) if self.viewer.options.is_some() => {
                            self.viewer.options = None;
                            return Task::none();
                        }
                        keyboard::Key::Named(Named::Delete | Named::Backspace) if self.selected_layer.is_some() && self.confirm.is_none() =>
                            return self.dispatch(DeleteRange),
                        keyboard::Key::Named(Named::Escape) if !self.parents.is_empty()
                            || matches!(self.panel, Panel::Chooser | Panel::More | Panel::Action(..)) =>
                            return self.dispatch(Back),
                        keyboard::Key::Named(Named::Escape) if self.selected_layer.is_some() && self.confirm.is_none() => {
                            self.selected_layer = None;
                            return Task::none();
                        }
                        keyboard::Key::Named(Named::Delete | Named::Backspace) if self.viewer.piece.is_some() || self.viewer.range.is_some() => return self.dispatch(DeleteRange),
                        keyboard::Key::Named(Named::Escape) if self.viewer.range.is_some() && !self.viewer.volume_open => {
                            self.viewer.range = None;
                            return Task::none();
                        }
                        keyboard::Key::Named(Named::Escape) if self.viewer.volume_open => return self.dispatch(VolumePanel),
                        _ => ()
                    }
                }
                let space = modifiers.is_empty() && matches!(key.as_ref(),
                    keyboard::Key::Named(keyboard::key::Named::Space) | keyboard::Key::Character(" "));
                if let Some(command) = self.shortcut_action(key, modifiers) {
                    if matches!(command, PlayPause) && space {
                        if self.space_down { return Task::none(); }
                        self.space_down = true;
                        if self.panel==Panel::Action(ACOUSTIC_TRACING,"CC-118") && self.acoustic.is_some()
                            && !self.viewer.fullscreen && !self.scene.studio && self.confirm.is_none() {
                            let scale=self.ui_scale() as f32;
                            let size=Size::new(self.window_size.width/scale,(self.window_size.height/scale-32.).max(1.));
                            if self.tools_drawer && !self.media_drawer || ui::layout(self,size).can_dock_tools {
                                return self.dispatch(ListenToggle);
                            }
                        }
                        return self.dispatch(PlayPause);
                    }
                    return if matches!(&command, Back | File | Menu(_)) {
                        self.update(command)
                    } else {
                        self.update(MenuCommand(Box::new(command)))
                    };
                }
            }
            RefreshRecent => {
                self.recent_epoch = self.recent_epoch.wrapping_add(1);
                let epoch = self.recent_epoch;
                return Task::perform(async {
                    tokio::task::spawn_blocking(|| -> Result<Vec<PathBuf>, String> {
                        let path = creator_resources::Settings::path()?.with_file_name("recent-projects-v1.sqlite3");
                        let error = "Could not read recent projects. Use Open project.";
                        if !path.try_exists().map_err(|_| error)? { return Ok(Vec::new()); }
                        let db = rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                            .map_err(|_| error)?;
                        let mut query = db.prepare("SELECT path FROM recent ORDER BY id DESC LIMIT 5")
                            .map_err(|_| error)?;
                        query.query_map([], |row| row.get::<_, String>(0).map(PathBuf::from))
                            .map_err(|_| error)?.collect::<Result<_, _>>().map_err(|_| error.to_owned())
                    }).await.map_err(|_| "Reading recent projects was interrupted.")?
                }, move |result| RecentLoaded(epoch, result));
            }
            RecentLoaded(epoch, result) => {
                if epoch == self.recent_epoch {
                    self.recent_projects = Some(result);
                }
            }
            MenuDismiss => {
                if self.file || matches!(self.menu, Some("Help" | "Versions" | "Recent")) {
                    self.file = false;
                    self.menu = None;
                }
            }
            // CC-32 / CC-50 / CC-54. Preference completions must survive
            // report/settings modals; at most one preference write is active.
            StillImageReady(owner, path, digest, result) => {
                // CC-34 / CC-52 / CC-84. A bounded background decode cannot
                // publish into another selection, document or generation.
                if owner.cancelled.load(Ordering::Acquire)
                    || !self.viewer.owner.as_ref().is_some_and(|active| std::sync::Arc::ptr_eq(active, &owner))
                    || self.session.project.map(|p| p.0) != owner.project
                    || self.session.project.map(|p| p.1) != owner.revision
                    || !self.session.selected.and_then(|i| self.session.items.get(i))
                        .is_some_and(|asset| asset.path == path && asset.identity.is_some_and(|id| id.0 == digest))
                { return Task::none(); }
                self.viewer.owner = None;
                match result {
                    Ok(picture) => { self.viewer.picture = Some(picture); self.viewer.status = None; }
                    Err(reason) => { self.viewer.picture = None; self.viewer.status = Some("Image unavailable"); self.info = reason; }
                }
            }
            AutoSaveLoaded(result) => {
                self.auto_save_pending = false;
                match result {
                    Ok((enabled, dismissed)) => {
                        self.auto_save = enabled;
                        self.first_edit_help = !dismissed;
                    }
                    Err(error) if self.auto_save_failed => self.info = error,
                    Err(error) => self.auto_save_error = error,
                }
            }
            AutoSaveStored(enabled, dismissed, result) => {
                self.auto_save_pending = false;
                match result {
                    Ok(warning) => {
                        self.auto_save = enabled;
                        self.first_edit_help = !dismissed;
                        if self.auto_save_failed {
                            if let Some(warning) = warning { self.info = warning; }
                        } else {
                            self.auto_save_error = warning.unwrap_or_default();
                        }
                    }
                    Err(error) if self.auto_save_failed => self.info = error,
                    Err(error) => self.auto_save_error = error,
                }
            }
            AutoSaveFinished(..) | AutoSaveDue(_) => unreachable!(),
            DocumentationOpened(result) => {
                if let Err(reason) = result {
                    if self.scene.settings {
                        self.scene.connection_error = true;
                        self.scene.note = "Open platform.openai.com/usage in your browser.".into();
                    } else { self.info = reason; }
                }
            }
            ReportOpen(logs)
                if self.splash.is_none()
                    && self.confirm.is_none()
                    && !self.report_open
                    && !matches!(self.after_save, Some(crate::Intent::Quit)) =>
            {
                // CC-55: Reporting has its own worker and remains available
                // during project file operations, unless a saved Quit is pending.
                self.file = false;
                self.menu = None;
                if self.report_submitted {
                    self.report_title.clear();
                    self.report_details = iced::widget::text_editor::Content::new();
                }
                self.report_submitted = false;
                self.report_open = true;
                self.report_status.clear();
                self.report_labels_error.clear();
                self.report_labels_open = false;
                self.report_label_search.clear();
                self.report_selected_extra_labels.clear();
                if !logs {
                    // Help keeps the compact original workflow and sends only
                    // the manually entered title, description and chosen labels.
                    if self.report_labels_loaded.is_some_and(|at| at.elapsed() < Duration::from_secs(300)) {
                        return Task::none();
                    }
                    return self.dispatch(ReportLabelsRetry);
                }
                let draft = &self.diagnostics.profile.draft;
                self.help_draft = Some((
                    self.report_kind,
                    std::mem::replace(&mut self.report_title, draft.title.clone()),
                    std::mem::replace(&mut self.report_details,
                        iced::widget::text_editor::Content::with_text(&draft.description)),
                ));
                self.report_kind = if draft.feature { "Feature request" } else { "Bug" };
                self.report_selected_extra_labels = draft.labels.clone();
                self.report_labels_loaded = None;
                self.report_labels.clear();
                if self.diagnostics.ready && self.diagnostics.sender.is_some() {
                    self.diagnostics.status.clear();
                }
                self.diagnostics.preview = false;
                self.diagnostics.attach = None;
                self.diagnostics.similar.clear();
                self.diagnostics.options = false;
                self.diagnostics.clear = false;
                if self.diagnostics.sender.is_some() {
                    self.diagnostics.send(diagnostics::Command::Refresh);
                }
            }
            ReportLabelsRetry
                if self.report_open
                    && !self.report_busy
                    && !self.report_submitted
                    && !self.report_labels_loading =>
            {
                self.report_labels_error.clear();
                self.report_labels_loading = true;
                self.report_labels_generation = self.report_labels_generation.wrapping_add(1);
                if self.help_draft.is_none() {
                    return github_load_labels_task(self.report_labels_generation, diagnostics::DEFAULT_REPO.into());
                }
                if !self.diagnostics.profile.prefs.valid() {
                    self.report_labels_loading = false;
                    self.report_labels_error = "Use owner/repository.".into();
                } else {
                    return github_load_labels_task(
                        self.report_labels_generation,
                        self.diagnostics.profile.prefs.repo.clone(),
                    );
                }
            }
            ReportLabelsLoaded(generation, result)
                if self.report_open && generation == self.report_labels_generation =>
            {
                self.report_labels_loading = false;
                match result {
                    Ok(labels) => {
                        self.report_labels_loaded = Some(Instant::now());
                        if self.help_draft.is_some() && self.report_selected_extra_labels.is_empty() {
                            let defaults = &self.diagnostics.profile.prefs.default_labels;
                            self.report_selected_extra_labels.extend(
                                labels
                                    .iter()
                                    .filter(|l| {
                                        l.name != "bug"
                                            && l.name != "enhancement"
                                            && defaults.split(',').any(|n| n.trim() == l.name)
                                    })
                                    .map(|l| l.name.clone()),
                            );
                        }
                        self.report_labels = labels;
                        self.report_labels_error.clear();
                        let available: std::collections::BTreeSet<String> = self
                            .report_labels
                            .iter()
                            .map(|label| label.name.clone())
                            .collect();
                        self.report_selected_extra_labels
                            .retain(|selected| available.contains(selected));
                    }
                    Err(reason) => {
                        self.report_labels_loaded = None;
                        self.report_labels_error = reason;
                        self.report_labels.clear();
                        // Keep draft label choices across a transient network failure.
                    }
                }
            }
            ReportLabelsToggleDropdown if self.report_open && !self.report_busy => {
                self.report_labels_open = !self.report_labels_open;
            }
            ReportLabelSearch(value) if self.report_open && !self.report_busy => {
                if value.chars().count() <= 100 {
                    self.report_label_search = value;
                }
            }
            ReportLabelToggle(name)
                if self.report_open && !self.report_busy && !self.report_submitted =>
            {
                // A report always has exactly one type label. Other labels may
                // be selected only from the fetched repository label list.
                if name != "bug"
                    && name != "enhancement"
                    && self.report_labels.iter().any(|label| label.name == name)
                {
                    if !self.report_selected_extra_labels.remove(&name) {
                        self.report_selected_extra_labels.insert(name);
                    }
                }
            }
            ReportKind(kind)
                if self.report_open
                    && !self.report_busy
                    && !self.report_submitted
                    && matches!(kind, "Bug" | "Feature request") =>
            {
                self.report_kind = kind;
                self.report_selected_extra_labels.remove("bug");
                self.report_selected_extra_labels.remove("enhancement");
                self.report_status.clear();
            }
            ReportTitle(value)
                if self.report_open && !self.report_busy && !self.report_submitted =>
            {
                if value.chars().count() <= 150 {
                    self.report_title = value;
                }
                self.report_status.clear();
                self.diagnostics.lookup += 1;
                self.diagnostics.attach = None;
                self.diagnostics.similar.clear();
            }
            ReportDetails(action)
                if self.report_open && !self.report_busy && !self.report_submitted =>
            {
                // Edits are bounded before publication, not silently truncated.
                self.report_details.perform(action);
                self.report_status.clear();
            }
            ReportSubmit if self.report_open && !self.report_busy && !self.report_submitted => {
                let logs = self.help_draft.is_some();
                let (repo, attach, title, description) = if logs {
                    if !self.diagnostics.preview || !self.diagnostics.profile.prefs.valid() {
                        return Task::none();
                    }
                    let attach = self.diagnostics.attach;
                    if attach.is_some_and(|number| {
                        !self.diagnostics.similar.iter().any(|(id, _)| *id == number)
                    }) {
                        self.report_status = "Review the destination issue again.".into();
                        return Task::none();
                    }
                    if attach.is_none() && (self.report_labels_loading
                        || self.report_selected_extra_labels.iter().any(|name|
                            !self.report_labels.iter().any(|label| &label.name == name)))
                    {
                        self.report_status = "Load the saved labels from GitHub before submitting.".into();
                        return Task::none();
                    }
                    let (title, description) = self.diagnostics.review.as_ref().clone();
                    (self.diagnostics.profile.prefs.repo.clone(), attach, title, description)
                } else {
                    (diagnostics::DEFAULT_REPO.to_owned(), None, self.report_title.trim().to_owned(),
                        self.report_details.text())
                };
                let description = description.trim();
                // Comments include the preview heading in their body.
                let heading = if attach.is_some() {
                    match github_report_issue_title(self.report_kind, &title) {
                        Ok(subject) => subject.chars().count() + "# \n\n".len(),
                        Err(reason) => {
                            self.report_status = reason;
                            return Task::none();
                        }
                    }
                } else { 0 };
                if title.is_empty() || self.report_details.text().trim().is_empty() {
                    self.report_status = "Enter a title and description before submitting.".into();
                } else if title.chars().count() > 150 {
                    self.report_status = "Title must be 150 characters or fewer.".into();
                } else if !logs && description.chars().count() > 4_000 {
                    self.report_status = "Description must be 4,000 characters or fewer.".into();
                } else if description.chars().count() + heading > 65_536 {
                    self.report_status =
                        "Report exceeds 65,536 characters. Select fewer logs or export locally."
                            .into();
                } else {
                    self.report_busy = true;
                    self.report_status = "Submitting to GitHub…".into();
                    let kind = self.report_kind.to_owned();
                    let description = description.to_owned();
                    let unlimited = self.report_unlimited;
                    // Copy only label names from the live repository response;
                    // the required type label is validated and added again in
                    // the submission routine, never supplied by arbitrary text.
                    let labels: Vec<String> = self
                        .report_selected_extra_labels
                        .iter()
                        .filter(|name| self.report_labels.iter().any(|label| &label.name == *name))
                        .cloned()
                        .collect();
                    return Task::perform(
                        async move {
                            tokio::task::spawn_blocking(move || {
                                send_report_direct_to_github(
                                    kind,
                                    title,
                                    description,
                                    labels,
                                    unlimited,
                                    &repo,
                                    attach,
                                )
                            })
                            .await
                            .unwrap_or_else(|_| Err("Reporting worker could not complete.".into()))
                        },
                        ReportFinished,
                    );
                }
            }
            ReportFinished(result) if self.report_open && self.report_busy => {
                self.report_busy = false;
                match result {
                    Ok(url) => {
                        if self.help_draft.is_some() {
                            self.diagnostics.profile.submitted = url;
                            self.diagnostics.profile.issue_state = "Submitted".into();
                            self.diagnostics.attach = None;
                            self.diagnostics.profile.draft = diagnostics::Draft::default();
                            self.report_details = iced::widget::text_editor::Content::new();
                            self.report_title.clear();
                            self.report_selected_extra_labels.clear();
                        }
                        self.report_status = if self.report_kind == "Bug" {
                            "Thank you for submitting your bug report."
                        } else {
                            "Thank you for submitting your feature request."
                        }
                        .into();
                        self.report_submitted = true;
                        self.report_labels_loading = false;
                        self.report_labels_generation =
                            self.report_labels_generation.wrapping_add(1);
                        // CC-55. Dismiss the confirmed acknowledgement after
                        // three seconds without polling or rebuilding the form.
                        // An old timer cannot dismiss a newer dialog.
                        let generation = self.report_labels_generation;
                        return Task::perform(
                            async move {
                                tokio::time::sleep(Duration::from_secs(3)).await;
                                generation
                            },
                            ReportAutoClose,
                        );
                    }
                    Err(reason) => self.report_status = reason,
                }
            }
            ReportAutoClose(generation)
                if self.report_open
                    && self.report_submitted
                    && generation == self.report_labels_generation =>
            {
                return self.update(ReportClose);
            }
            ReportClose | Back | Cancel if self.report_open => {
                if !self.report_busy {
                    if let Some((kind, title, details)) = self.help_draft.take() {
                        self.diagnostics.lookup += 1;
                        self.diagnostics.preview = false;
                        self.diagnostics.pending_problem = None;
                        self.diagnostics.attach = None;
                        self.diagnostics.similar.clear();
                        self.diagnostics.review = Default::default();
                        if self.report_submitted {
                            self.report_kind = if self.diagnostics.profile.prefs.default_feature {
                                "Feature request"
                            } else {
                                "Bug"
                            };
                            self.save_draft();
                        }
                        self.report_submitted = false;
                        self.report_kind = kind;
                        self.report_title = title;
                        self.report_details = details;
                        self.report_labels_loaded = None;
                        self.report_labels.clear();
                        self.report_selected_extra_labels.clear();
                    }
                    self.report_open = false;
                    self.report_labels_loading = false;
                    self.report_labels_generation = self.report_labels_generation.wrapping_add(1);
                }
            }
            // CC-55 / report modal: guarded arms above do not make this
            // match exhaustive. Ignore stale, invalid, or disabled report
            // actions instead of leaving a compile-time E0004 error.
            Diagnostics(_) | ReportOpen(_) | ReportClose | ReportKind(_) | ReportTitle(_)
            | ReportDetails(_) | ReportLabelsLoaded(..) | ReportLabelsRetry
            | ReportLabelsToggleDropdown | ReportLabelSearch(_) | ReportLabelToggle(_)
            | ReportSubmit | ReportFinished(_) | ReportAutoClose(_) => (),
            Intent(crate::Intent::Quit) if self.report_open => {
                if self.report_busy {
                    self.report_status = "Wait for the report submission to finish before quitting.".into();
                } else {
                    // Cancel in the subsequent save dialog may return to the
                    // editor. Restore Help's draft and retire all Logs callbacks.
                    let close = self.dispatch(ReportClose);
                    return Task::batch([close, self.update(Intent(crate::Intent::Quit))]);
                }
            }
            // A modal blocks editor input, not native window ownership or
            // background completions. The titlebar remains usable, and file,
            // playback and analysis workers can release their live state.
            _ if self.report_open && !matches!(&message,
                Window(..) | WindowSize(_) | Density(_) | Tick(_) | Present(..)
                | TitlebarMinimize | TitlebarRestore | TitlebarQuit | TitlebarMode(_)
                | ViewerMode(..) | Done(_) | LibraryReady(..) | LibraryRefresh(false)
                | ShortcutLoaded(_) | ShortcutSaved(_)
                | Appearance(accessibility::Action::Loaded(_) | accessibility::Action::LayoutSaved(_) | accessibility::Action::Saved(_))
                | Performance(performance::Msg::Configured(..) | performance::Msg::Checked(..)
                    | performance::Msg::Measured(..) | performance::Msg::Completed(..)
                    | performance::Msg::Poll)
            ) => (),
            TitlebarMode(mode) => {
                // CC-47. Native decorations own window controls outside
                // fullscreen; File/Help remain in the permanent black bar.
                self.fullscreen_titlebar.active = mode == window::Mode::Fullscreen;
            }
            TitlebarMinimize if self.fullscreen_titlebar.active => {
                return window::get_oldest().and_then(|id| window::minimize(id, true));
            }
            // CC-47 / CC-51. The application can fill the screen even with
            // an empty timeline. ViewerFullscreen is for media inspection.
            EditorFullscreen => {
                if self.fullscreen_titlebar.active {
                    return self.dispatch(TitlebarRestore);
                }
                return window::get_oldest().and_then(|id|
                    window::change_mode(id, window::Mode::Fullscreen)
                        .chain(window::get_mode(id).map(TitlebarMode)));
            }
            TitlebarRestore if self.fullscreen_titlebar.active => {
                // CC-08 / CC-47. The square restores ordinary resizable
                // decorations at 150% of Iced's former 1024x768 default,
                // bounded by the actual display's OS-logical dimensions.
                let size = Size::new(
                    1536_f32.min(self.window_size.width * 0.90),
                    1152_f32.min(self.window_size.height * 0.90),
                );
                self.viewer.fullscreen = false;
                self.viewer.restore = None;
                self.fullscreen_titlebar.active = false;
                // After the first restore the OS has real windowed bounds
                // to return to, including any size chosen by the user.
                let initial = std::mem::take(&mut self.fullscreen_titlebar.initial_restore);
                let screen = self.window_size;
                return window::get_oldest().and_then(move |id| {
                    if !initial {
                        return window::change_mode(id, window::Mode::Windowed);
                    }
                    // A window manager can place the oversized startup window
                    // above the display. Use the current monitor's origin if
                    // available. Wayland compositors own placement themselves.
                    window::get_position(id).then(move |origin| {
                        let task = window::change_mode(id, window::Mode::Windowed)
                            .chain(window::resize(id, size));
                        if let Some(origin) = origin {
                            task.chain(window::move_to(id, iced::Point::new(
                                origin.x + (screen.width - size.width) / 2.,
                                origin.y + (screen.height - size.height) / 2.,
                            )))
                        } else {
                            task
                        }
                    })
                });
            }
            TitlebarQuit if self.fullscreen_titlebar.active => {
                // CC-50 / CC-55. Reuse the guarded Quit flow: unsaved edits
                // still require confirmation and cannot be discarded silently.
                return self.update(Message::Intent(crate::Intent::Quit));
            }
            TitlebarMinimize | TitlebarRestore | TitlebarQuit => (),
            // CC-40.04 / CC-52.05. Consume only the newest frame. A
            // worker completion cannot resurrect an old project or seek.
            Present(owner, slot, done) => {
                let v = &mut self.viewer;
                if owner.cancelled.load(Ordering::Acquire)
                    || !v
                        .owner
                        .as_ref()
                        .is_some_and(|active| std::sync::Arc::ptr_eq(active, &owner))
                    || owner.job != Some(u128::from(v.generation))
                {
                    return Task::none();
                }
                let Ok(mut pending) = slot.try_lock() else {
                    return Task::done(Present(owner, slot.clone(), done));
                };
                let frame = pending.take();
                drop(pending);
                if let Some((pos, image, status)) = frame
                    && (v.scrub == Some(pos) || (v.scrub.is_none() && pos >= v.position))
                {
                    // A scrub sample updates the picture, never the cursor.
                    if v.scrub.is_none() {
                        v.position = pos;
                    }
                    v.status = if pos != v.position && status.is_none() {
                        Some("Scrubbing…")
                    } else {
                        status
                    };
                    if let Some((pts, picture)) = image
                        && pts <= pos
                        && (v.reviewing || self.scene.studio && self.scene.target.is_some() || (pts >= v.start && (v.end == 0 || pts < v.end)))
                    {
                        v.picture = Some(picture);
                        v.picture_tick = pts;
                    }
                }
                // Only a stalled first frame with a real index writer can
                // wait for shards. Surface missing files and other failures.
                if v.status == Some("Playback stalled · Retry")
                    && let Some((_, _, digest, _)) = v.warming_review
                    && self.perf.chunks.get(&digest).is_some_and(|s| !s.cancelled.load(Ordering::Acquire))
                {
                    v.status = Some("Buffering…");
                    v.owner = None;
                    return Task::none();
                }
                if let Some((success, duration)) = done {
                    if let Some(total) = duration.filter(|_| !v.sequence && self.scene.parked.is_none()) {
                        v.duration = Some(total);
                        v.position = v.position.min(total);
                        v.end = v.end.min(total);
                        if v.start >= total {
                            v.start = 0;
                            v.end = 0;
                        }
                    }
                    v.owner = None;
                    v.playing = false;
                    let requested = v.scrub.take();
                    // A stale decode error must not swallow the final
                    // pointer position, even on a different source.
                    if requested.is_some_and(|tick| tick != v.position) {
                        let latest = v.position;
                        return self.dispatch(Scrub(latest));
                    }
                    if requested.is_some() && success {
                        self.diagnostics.last_scrub =
                            self.perf.proxy.as_ref().and_then(|(_, slot)| {
                                slot.last_frame.try_lock().ok().and_then(|last| *last)
                            });
                    }
                    if success {
                        v.status = None;
                    } else {
                        diagnostic!(
                            self.diagnostics,
                            0,
                            3,
                            "Viewer",
                            "Editor::dispatch",
                            "FRAME_FAILED",
                            chrono::Utc::now().timestamp_micros(),
                            format!(
                                "The current viewer generation {} stopped before confirming presentation at tick {}. No newer seek is queued. Clearing the stale picture and offering retry.",
                                v.generation, v.position
                            )
                        );
                        v.picture = None;
                        if v.status.is_none()
                            || matches!(v.status, Some("Buffering…" | "Scrubbing…"))
                        {
                            v.status = Some("Playback interrupted · Retry");
                        }
                    }
                }
            }

            Tick(now) => {
                if self.splash.is_some() && let Some(start) = self.start {
                    self.advance(now.saturating_duration_since(start));
                }
            }
            Window(id, window::Event::Opened { size, .. }) => {
                self.start.get_or_insert_with(Instant::now);
                self.window_size = size;
                self.fullscreen_titlebar.active = true;
                // CC-08 / CC-47. The pinned window adapter requests fullscreen
                // during native creation, before this first visible frame.
                // Opened only records final dimensions; it must not grow a
                // visible normal window into fullscreen.
                let density=window::get_scale_factor(id).map(Density);
                #[cfg(target_os="linux")]
                let density=Task::batch([density,window::run_with_handle(id,|handle| {
                    use iced_runtime::window::raw_window_handle::RawWindowHandle;
                    let xid=match handle.as_raw() {
                        RawWindowHandle::Xcb(w)=>Some(w.window.get()),
                        RawWindowHandle::Xlib(w)=>u32::try_from(w.window).ok(),
                        _=>None,
                    };
                    Message::Record(recording::Action::Controller(xid))
                })]);
                return density;
            }
            Window(id, window::Event::Resized(_)) => {
                // CC-47 / CC-58. OS-level fullscreen changes resize the client
                // area. Query the window mode here, not on every focus or move.
                // The OS logical size avoids feeding accessibility zoom back
                // into the native window size.
                let mut size = window::get_size(id).map(WindowSize);
                if self.rename_layer.is_some() {size=Task::batch([size,self.dispatch(EndRename(true))]);}
                return if self.splash.is_some() {
                    Task::batch([size, window::get_scale_factor(id).map(Density),
                        window::get_mode(id).map(TitlebarMode)])
                } else {
                    Task::batch([size, window::get_mode(id).map(TitlebarMode)])
                };
            }
            AssetStatus(revision, changed) => {
                self.checking_assets = false;
                if revision == self.media_revision && !changed.is_empty() {
                    let items = std::sync::Arc::make_mut(&mut self.session.items);
                    for (index,state) in changed {
                        if let Some(a) = items.get_mut(index) {
                            a.unavailable = Some(state);
                        }
                    }
                    self.info = "An original is unavailable. Select its media card to relink it.".into();
                }
            }
            Window(id, window::Event::Focused) if !self.checking_assets && !self.busy
                && !self.session.items.is_empty() && self.splash.is_none() =>
            {
                // CC-51.06 / CC-35. A disconnect while switching applications
                // invalidates Ready without touching the document or undo.
                let revision = self.media_revision;
                let items = self.session.items.clone();
                self.checking_assets = true;
                let inspect = Task::perform(async move {
                    tokio::task::spawn_blocking(move || {
                        items.iter().enumerate().filter_map(|(i,a)| {
                            let (_,bytes) = a.identity?;
                            if a.unavailable.is_some() { return None; }
                            let state = match std::fs::symlink_metadata(&a.path) {
                                Ok(m) if m.is_file() && m.len() == bytes => return None,
                                Ok(_) => "Original changed",
                                Err(e) if e.kind() == std::io::ErrorKind::NotFound => "Missing original",
                                Err(_) => "Original inaccessible",
                            };
                            Some((i,state))
                        }).collect()
                    }).await.unwrap_or_default()
                }, move |result| AssetStatus(revision,result));
                return Task::batch([window::get_size(id).map(WindowSize),inspect]);
            }
            Window(id, window::Event::Moved(_) | window::Event::Focused) => {
                // CC-08. Keep ordinary window movement and focus as cheap as
                // the previously verified baseline. No extra mode probes.
                let size = window::get_size(id).map(WindowSize);
                return if self.splash.is_some() {
                    Task::batch([size, window::get_scale_factor(id).map(Density)])
                } else {
                    size
                };
            }
            WindowSize(size) if size.width > 0. && size.height > 0. => {
                // CC-62. Keep an open nested inspector reachable when moving
                // from a docked desktop to a narrow or high-DPI display.
                let docked = |editor:&Editor| {
                    let zoom=editor.ui_scale() as f32;
                    ui::layout(editor,Size::new(editor.window_size.width/zoom,
                        (editor.window_size.height/zoom-32.).max(1.))).can_dock_tools
                };
                let was_docked = matches!(self.panel,Panel::Action(..) | Panel::More) && docked(self);
                self.window_size = size;
                if was_docked && !docked(self) && !self.media_drawer {self.tools_drawer=true;}
                if self.media_drawer && ui::media_docked(self) {
                    self.media_drawer = false;
                }
            }
            WindowSize(_) => (),
            Density(d) => self.density = d,
            Window(_, window::Event::CloseRequested) => {
                return self.update(Intent(crate::Intent::Quit));
            }
            Window(_, window::Event::FileDropped(path)) => {
                let project = path.extension().and_then(|ext| ext.to_str()).is_some_and(|ext|
                    ["ccpro", "ccp", "ccplist", "ccpbundle"].iter().any(|kind| ext.eq_ignore_ascii_case(kind)));
                if project { return self.update(DocumentOpen(path)); }
                if self.closing || self.confirm.is_some() || self.recorder.challenge.is_some()
                    || (self.busy && self.file_operation != Some("media-import"))
                {
                    self.info = "Finish the current operation before dropping media.".into();
                    return Task::none();
                }
                // CC-84.05. Iced emits one event per path. Coalesce a burst
                // into one picker transaction, with only one timer in flight.
                self.pending_media.push(path);
                let deadline = Instant::now() + Duration::from_millis(65);
                if self.drop_deadline.replace(deadline).is_none() {
                    return Task::perform(async move { tokio::time::sleep_until(deadline.into()).await }, move |_| DropReady(deadline));
                }
            }
            DropReady(expired) => {
                if let Some(deadline) = self.drop_deadline {
                    if deadline > expired && deadline > Instant::now() {
                        return Task::perform(async move { tokio::time::sleep_until(deadline.into()).await }, move |_| DropReady(deadline));
                    }
                    self.drop_deadline = None;
                }
            }
            Window(_, window::Event::Unfocused) if self.recorder.scheduled.is_some() => {
                self.recorder.scheduled=None;
                self.recorder.blocked_start=Some("Scheduled start blocked. The editor lost focus before recording.");
                return self.record_action(recording::Action::Command(creator_ipc::capture::Control::Cancel));
            }
            Window(_, window::Event::Unfocused) if self.rename_layer.is_some() => {
                return self.dispatch(EndRename(true));
            }
            Window(_, window::Event::Unfocused) => {
                // CC-51 / CC-55. Transient flyouts never survive focus moving
                // to another application or a native chooser.
                if self.file || matches!(self.menu, Some("Help" | "Versions" | "Recent")) {
                    self.file = false;
                    self.menu = None;
                }
            }
            Window(..) => (),
            Done(r) => return self.finish(r),
            LanguageMenu => self.language_menu=!self.language_menu,
            Appearance(action) => {
                if matches!(action,accessibility::Action::Language(_) | accessibility::Action::Tab(_)) {
                    self.language_menu=false;
                }
                let task = self.appearance_action(action);
                if self.splash.is_some() { self.advance(self.elapsed); }
                return task;
            }
            Back | Cancel if (self.file || self.menu.is_some())
                && self.confirm.is_none() && self.relink.is_none() && !self.portable
                && self.portable_review.is_none() && self.dependency_issues.is_none() =>
            {
                self.file = false;
                self.menu = None;
            }
            Back | Cancel if self.perf.open && self.appearance.editing => {
                return self.appearance_action(accessibility::Action::Cancel);
            }
            // CC-55. Locators only reveal controls. Never execute the command,
            // enter capture, or alter the current selection on a guide click.
            Guide if self.perf.open && !self.appearance.saving && !self.perf.saving => {
                self.guide = true;
                self.recorder.mic_test = None;
                self.recorder.devices = false;
                self.recorder.security = false;
                self.appearance.editing = false;
                return iced::widget::scrollable::snap_to(
                    iced::widget::scrollable::Id::new("settings-content"),
                    iced::widget::scrollable::RelativeOffset::START);
            }
            RevealShortcut(id, keys) if self.guide && self.perf.open && !self.appearance.saving
                && !self.perf.saving && !self.modal.open && !self.report_open => {
                use iced::widget::scrollable::{Id, RelativeOffset, snap_to};
                let closing = self.performance(performance::Msg::Close);
                if self.perf.open { return closing; }
                self.guide = false;
                let exit = if self.viewer.fullscreen { self.dispatch(ViewerFullscreen) } else { Task::none() };
                self.media_drawer = false;
                self.tools_drawer = false;
                self.file = matches!(id, "new" | "open" | "save" | "save-as" | "import" | "quit" | "escape");
                self.menu = (id == "docs").then_some("Help");
                let mut target = id;
                let mut bottom = false;
                match id {
                    "escape" => target = "file",
                    "tab" | "backtab" | "search" => {
                        self.rail = 0;
                        self.media_drawer = !ui::media_docked(self);
                        target = "search";
                    }
                    "position" if self.viewer.duration.is_some_and(|n| n > 0) && !self.viewer.playing => {
                        self.show(Panel::Chooser);
                        if self.panel != Panel::Chooser { target = "actions"; bottom = true; }
                    }
                    "position" => { target = "actions"; bottom = true; }
                    "animation" | "range-tool" | "move-tool" | "snap" | "link" => bottom = true,
                    "duplicate" | "join" | "before" | "after" => { target = "actions"; bottom = true; }
                    "split" | "copy" | "paste" | "delete" => bottom = true,
                    "rename" | "nudge" | "select" => bottom = true,
                    "take" | "finish" => target = "record",
                    "space" => target = "play",
                    "ten" => target = "next",
                    _ => {}
                }
                self.spotlight = Some(ui::Spotlight {
                    target, id, keys, start: Instant::now(), capturing: false,
                    bounds: Default::default(), window: Default::default(), frame: None,
                });
                let offset = if bottom { RelativeOffset::END } else { RelativeOffset::START };
                let reveal = ui::TIMELINE_TARGETS.iter().position(|&key| key == target)
                    .map_or_else(Task::none, |index| iced::widget::scrollable::scroll_to(
                        Id::new("timeline-tools"), iced::widget::scrollable::AbsoluteOffset {
                            x: 0., y: index as f32 * ui::TIMELINE_STEP,
                        }));
                return Task::batch([closing, exit, reveal, snap_to(Id::new("workspace-content"), offset),
                    snap_to(Id::new("shortcut-menu"), if id == "quit" { RelativeOffset::END } else { RelativeOffset::START })]);
            }
            Guide | RevealShortcut(..) | HideGuide => (),
            GuideReady(owner, frame) => {
                if let Some(spot) = &mut self.spotlight && spot.start == owner {
                    if let Some(mut frame) = frame {
                        frame.shown = Instant::now();
                        spot.frame = Some(frame);
                        // One wakeup suffices for a static reduced-motion guide.
                        // Pulse checks the current guide's own deadline first.
                        return Task::perform(async { tokio::time::sleep(ui::GUIDE_TIME).await }, |_| Pulse);
                    } else if spot.frame.is_none() {
                        self.spotlight = None;
                        self.info = "The control is open, but the guide preview was unavailable.".into();
                    }
                }
            }
            GuideBackdrop(owner, background) => {
                if let Some(spot) = &mut self.spotlight && spot.start == owner
                    && let Some(frame) = &mut spot.frame {
                    frame.background = Some((Instant::now(), background));
                }
            }
            Performance(performance::Msg::Open) if !self.perf.open => {
                self.menu = None;
                self.file = false;
                if let Some(active) = self.viewer.owner.take() {
                    active.cancelled.store(true, Ordering::Release);
                    self.viewer.playing = false;
                    self.viewer.status = None;
                }
                self.recorder.security = false;
                self.recorder.devices = false;
                self.appearance.editing = false;
                self.appearance.draft = self.appearance.active;
                return self.performance(performance::Msg::Open);
            }
            Performance(m) => {
                // Applying a performance draft must not discard unsaved display changes.
                let resume_display = matches!(&m, performance::Msg::Configured(Ok(_), true))
                    && self.perf.open
                    && self.perf.config.is_some()
                    && self.appearance.draft != self.appearance.active;
                let current =
                    match &m {
                        performance::Msg::Measured(token, _) => {
                            (self.perf.open || self.startup_loading)
                                && self.perf.measuring.as_ref().is_some_and(|(_, active)| {
                                    std::sync::Arc::ptr_eq(active, token)
                                })
                                && !token.cancelled()
                        }
                        performance::Msg::Configured(..) => true,
                        _ => false,
                    };
                let config = current
                    && matches!(
                        m,
                        performance::Msg::Configured(Ok(_), _)
                            | performance::Msg::Measured(_, Ok(_))
                    );
                if current && !config {
                    diagnostic!(
                        self.diagnostics,
                        3,
                        3,
                        "Performance",
                        "Editor::dispatch",
                        "CONFIG_FAILED",
                        chrono::Utc::now().timestamp_micros(),
                        "The configuration worker failed to read settings or measure an acceleration profile. No new device performance result has been confirmed."
                    );
                }
                let task = self.performance(m);
                if config && let Some(cfg) = &self.perf.config {
                    let budget = cfg.hw.budget(&cfg.settings);
                    let backend = diagnostics::redact(&cfg.route.selected);
                    let changed = self.diagnostics.backend != backend;
                    self.diagnostics.backend = backend;
                    let parallel = budget.threads > 1;
                    let (code, reason) = if parallel {
                        ("HPC_ENABLED", "Parallel CPU scheduling available")
                    } else if cfg.hw.threads <= 1 {
                        ("HPC_SINGLE_THREAD", "Only one logical CPU is available")
                    } else {
                        ("HPC_BUDGET", "The Performance budget allows one worker")
                    };
                    self.diagnostics.hpc = format!(
                        "{} threads · HPC {} · {reason}",
                        budget.threads,
                        if parallel { "on" } else { "off" }
                    );
                    let detail = format!(
                        "{} of {} logical threads budgeted for CPU work. {reason}. Scene analysis selected {}. This does not establish the decoder used for a video frame.",
                        budget.threads, cfg.hw.threads, cfg.route.selected
                    );
                    if !parallel || changed {
                        diagnostic!(
                            self.diagnostics,
                            3,
                            if parallel { 1 } else { 2 },
                            "Scheduler",
                            "Editor::dispatch",
                            code,
                            chrono::Utc::now().timestamp_micros(),
                            detail
                        );
                    }
                }
                if self.splash.is_some() {
                    self.advance(self.elapsed);
                }
                if resume_display {
                    self.perf.open = true;
                    let switch = self.appearance_action(accessibility::Action::Tab(true));
                    return Task::batch([task, switch]);
                }
                return task;
            }
            Back | Cancel if self.perf.open => return self.performance(performance::Msg::Close),
            Intent(crate::Intent::Quit) if self.perf.open => {
                self.perf.open = false;
                return self.update(Intent(crate::Intent::Quit));
            }
            CommandQuery(query) => {
                if query.len() <= 512 {
                    if self.perf.open && self.guide {
                        self.command_query = query;
                    } else if !self.perf.open && self.panel == Panel::Tools {
                        self.tools_query = query;
                    }
                }
            }
            _ if self.perf.open && !matches!(&message,
                File | Menu(_) | MenuHover(_) | MenuCommand(_) | AutoSaveToggle | Documentation | OpenAiUsage | OpenAiBilling | ShortcutLoaded(_) | ShortcutSaved(_)
                | LibraryReady(..) | LibraryRefresh(false)
            ) => (),
            Intent(crate::Intent::Quit) if self.splash.is_some() => return iced::exit(),
            // CC-08 / CC-55. Startup preference completions must not be
            // discarded by the loading screen's input guard.
            _ if self.splash.is_some() && !matches!(&message,
                ShortcutLoaded(_) | LibraryReady(..) | LibraryRefresh(false) | Sequence | PrepareReview | Scrub(_)) => (),
            // Only file operations competing with publication wait for
            // the new destination identity. Editing remains independent.
            command @ (Save | SaveAs | ConfirmSave
                | Intent(crate::Intent::Quit | crate::Intent::Open | crate::Intent::OpenPath(_) | crate::Intent::Sample | crate::Intent::New))
                if self.auto_save_in_flight => {
                self.file = false;
                self.menu = None;
                if self.after_auto_save.is_none() || matches!(command, Intent(crate::Intent::Quit)) {
                    self.after_auto_save = Some(Box::new(command));
                }
            }
            Cancel | Back if self.busy => {
                if let Some(context) = &self.file_context {
                    context
                        .cancelled
                        .store(true, std::sync::atomic::Ordering::Release);
                    self.info = "Cancelling the file operation…".into();
                }
            }
            Intent(_) | Save | SaveAs | ConfirmSave | Import(_) | Upload(_) | Undo | Redo | Locate | RelinkFolder
            | ApplyRelink | Portable | CreatePortable | ResolvePortable | RelinkChoice(..)
            | PortableSource(..) | PortableAll(_)
                if self.busy =>
            {
                self.info = "Finish the open file operation first.".into()
            }
            Cancel | Back if self.confirm.is_some() => self.confirm = None,
            Save if self.confirm.is_some() => (),
            ConfirmSave if self.confirm.is_none() => (),
            ConfirmSave | Save => {
                self.after_save = self.confirm.take();
                return self.begin(Job::Save(self.session.clone()));
            }
            Discard => {
                if let Some(intent) = self.confirm.take() {
                    return self.proceed(intent);
                }
            }
            SignalTarget(value) => {
                if let Some(crate::Intent::DeleteSignal(_,index,_))=&mut self.confirm
                    && let Some(a)=&self.acoustic
                    && let Some(i)=a.clips.iter().position(|(_,s)|s==&value) {*index=i;}
            }
            // Do not lose the end of playback while a signal confirmation
            // is visible. Cancelling must leave Replay available.
            _ if self.confirm.is_some() && !matches!(message,ListenEnded(..)) => (),
            Cancel | Back
                if self.relink.is_some()
                    || self.portable
                    || self.portable_review.is_some()
                    || self.dependency_issues.is_some() =>
            {
                self.relink = None;
                self.portable = false;
                self.portable_sources.clear();
                self.portable_review = None;
                self.dependency_issues = None;
            }
            RelinkChoice(source, candidate) => {
                if let Some(preview) = &mut self.relink
                    && let Some(row) = std::sync::Arc::make_mut(preview).sources.get_mut(source)
                    && row
                        .candidates
                        .get(candidate)
                        .is_some_and(|choice| choice.verified)
                {
                    row.selected = if row.selected == Some(candidate) {
                        None
                    } else {
                        Some(candidate)
                    };
                }
            }
            ApplyRelink => {
                if let Some(preview) = self.relink.clone() {
                    if preview
                        .sources
                        .iter()
                        .all(|source| source.selected.is_none())
                    {
                        self.info = "Choose a verified candidate before applying.".into();
                    } else {
                        return self.begin(Job::ApplyRelink(self.session.clone(), preview));
                    }
                }
            }
            PortableSource(id, selected) if self.portable => {
                if self
                    .session
                    .items
                    .iter()
                    .any(|asset| asset.source_id == Some(id))
                {
                    if selected {
                        self.portable_sources.insert(id);
                    } else {
                        self.portable_sources.remove(&id);
                    }
                }
            }
            PortableAll(selected) if self.portable => {
                self.portable_sources = if selected {
                    self.session
                        .items
                        .iter()
                        .filter_map(|asset| asset.source_id)
                        .collect()
                } else {
                    std::collections::BTreeSet::new()
                };
            }
            CreatePortable if self.portable => {
                return self.begin(Job::Consolidate(
                    self.session.clone(),
                    self.portable_sources.iter().copied().collect(),
                ));
            }
            ResolvePortable => {
                if let Some(review) = self.portable_review.clone() {
                    return self.begin(Job::ResolvePortable(review));
                }
            }
            _ if self.relink.is_some()
                || self.portable
                || self.portable_review.is_some()
                || self.dependency_issues.is_some() =>
            {
                ()
            }
            File => {
                if !self.perf.saving {
                    self.menu = None;
                    self.file = !self.file;
                }
            }
            // CC-51.01 / CC-55.01. A top-level menu is a view of the
            // existing commands. Close it before running a command; the
            // same validation and undo paths handle keyboard and mouse.
            Menu(name) => {
                if !self.perf.saving {
                    self.file = false;
                    self.menu = if self.menu == Some(name) { None } else { Some(name) };
                    if self.menu == Some("Recent") {
                        // Keep the cached list visible while checking for changes.
                        return self.dispatch(RefreshRecent);
                    }
                    if self.menu == Some("Versions") {
                        return self.history_action(versions::Msg::Refresh);
                    }
                }
            }
            MenuHover(name) => {
                if self.spotlight.is_none() && !self.perf.saving && (self.file || matches!(self.menu, Some("Help" | "Versions" | "Recent"))) {
                    match name {
                        "File" => { self.file = true; self.menu = None; }
                        "Help" => { self.file = false; self.menu = Some("Help"); }
                        "Versions" if self.menu != Some("Versions") => {
                            self.file = false;
                            self.menu = Some("Versions");
                            return self.history_action(versions::Msg::Refresh);
                        }
                        _ => (),
                    }
                }
            }
            MenuCommand(command) => {
                if !self.command_enabled(&command) { return Task::none(); }
                self.menu = None;
                self.file = false;
                // CC-51 / CC-54 / CC-55. Keep reporting available over
                // settings; project actions leave through the existing Close
                // path so setup dismissal and cancellation remain consistent.
                if self.perf.open && !matches!(&*command,
                    ReportOpen(_) | Documentation | AutoSaveToggle | Performance(performance::Msg::Open))
                {
                    let closing = self.performance(performance::Msg::Close);
                    if self.perf.open { return closing; }
                    return closing.chain(Task::done(*command));
                }
                return self.update(*command);
            }
            ShortcutOpen => {
                self.file = false;
                self.menu = Some("Shortcuts");
                self.shortcut_draft = (*self.shortcuts).clone();
            }
            ShortcutEdit(name, chord) if self.menu == Some("Shortcuts") => {
                if chord.len() <= 80 { self.shortcut_draft.insert(name.to_owned(), chord); }
            }
            ShortcutDefaults if self.menu == Some("Shortcuts") => {
                self.shortcut_draft = Editor::default().shortcut_draft;
            }
            ShortcutApply if self.menu == Some("Shortcuts") => {
                use creator_contracts::domain::Shortcut;
                if self.shortcut_draft.keys().ne(self.shortcuts.keys()) {
                    self.info = "The shortcut set is incomplete.".into();
                    return Task::none();
                }
                let context = creator_contracts::TaskContext::default();
                let mut candidates = Vec::new();
                for (name, chord) in &self.shortcut_draft {
                    if chord.is_empty() && self.shortcuts.get(name).is_some_and(String::is_empty) {
                        continue;
                    }
                    let replacement = Shortcut {
                        command: name.clone(), scope: "application".into(), keys: vec![chord.clone()],
                    };
                    match creator_ui::cc_055::rebind_editor_command(&context, &candidates, &replacement) {
                        Ok(next) => candidates = next,
                        Err(_) => {
                            let valid = creator_ui::cc_055::rebind_editor_command(&context, &[], &replacement).is_ok();
                            let conflict = candidates.iter().find(|other| valid &&
                                creator_ui::cc_055::rebind_editor_command(&context, std::slice::from_ref(*other), &replacement).is_err());
                            self.info = if let Some(other) = conflict {
                                format!("{chord} conflicts with {} and {name}. Choose another shortcut.", other.command)
                            } else {
                                format!("Check {name}. Use an available Ctrl/Cmd chord.")
                            };
                            return Task::none();
                        }
                    }
                }
                let draft = self.shortcut_draft.clone();
                self.info = "Saving keyboard shortcuts…".into();
                return Task::perform(async move {
                    tokio::task::spawn_blocking(move || -> Result<_, String> {
                        let file = creator_resources::Settings::path()?.with_file_name("shortcuts.json");
                        let parent = file.parent().ok_or("No preferences directory.")?;
                        std::fs::create_dir_all(parent)
                            .map_err(|_| "Cannot create the shortcut settings directory.")?;
                        let mut temporary = tempfile::NamedTempFile::new_in(parent)
                            .map_err(|_| "Cannot stage shortcut preferences.")?;
                        serde_json::to_writer(&mut temporary, &draft)
                            .map_err(|_| "Cannot serialize keyboard shortcuts.")?;
                        temporary.as_file().sync_all()
                            .map_err(|_| "Cannot sync keyboard shortcuts.")?;
                        temporary.persist(file)
                            .map_err(|_| "Cannot commit keyboard shortcuts.")?;
                        Ok(draft)
                    }).await.map_err(|_| "Shortcut settings worker failed.".to_owned())?
                }, ShortcutSaved);
            }
            ShortcutSaved(result) => match result {
                Ok(saved) => {
                    self.shortcuts = std::sync::Arc::new(saved.clone());
                    self.shortcut_draft = saved;
                    self.menu = None;
                    self.info = "Keyboard shortcuts saved.".into();
                }
                Err(reason) => self.info = reason,
            },
            ShortcutLoaded(result) => {
                self.shortcuts_ready = true;
                if let Err(reason) = &result { self.info = reason.clone(); }
                if let Ok(mut saved) = result && self.menu != Some("Shortcuts") {
                    use creator_contracts::domain::Shortcut;
                    let original = ["new", "open", "save", "import", "undo", "redo", "settings", "quit"];
                    if saved.is_empty() { return Task::none(); }
                    if original.iter().any(|key| !saved.contains_key(*key))
                        || saved.keys().any(|key| !self.shortcuts.contains_key(key)) {
                        self.info = "Incomplete shortcut preferences. Using defaults.".into();
                        return Task::none();
                    }
                    // CC-55.03. Validate saved bindings first. Never take a
                    // user's existing chord for a newly introduced command.
                    let context = creator_contracts::TaskContext::default();
                    let mut candidates = Vec::new();
                    for existing in [true, false] {
                        for (name, default) in self.shortcuts.iter() {
                            if existing != saved.contains_key(name) { continue; }
                            let chord = saved.get(name).unwrap_or(default);
                            if chord.is_empty() && !original.contains(&name.as_str()) { continue; }
                            let replacement = Shortcut {
                                command: name.clone(), scope: "application".into(), keys: vec![chord.clone()],
                            };
                            match creator_ui::cc_055::rebind_editor_command(&context, &candidates, &replacement) {
                                Ok(next) => {
                                    candidates = next;
                                    if !existing { saved.insert(name.clone(), default.clone()); }
                                }
                                Err(_) if !existing => {
                                    saved.insert(name.clone(), String::new());
                                    self.info = "An existing shortcut was preserved. Assign blank commands in Keyboard shortcuts.".into();
                                }
                                Err(_) => {
                                    self.info = format!("Invalid saved shortcut for {name}. Using defaults.");
                                    return Task::none();
                                }
                            }
                        }
                    }
                    self.shortcuts = std::sync::Arc::new(saved.clone());
                    self.shortcut_draft = saved;
                }
            }
            ShortcutEdit(..) | ShortcutDefaults | ShortcutApply => (),
            Cancel | Back if self.file => self.file = false,
            Cancel | Back if self.menu.is_some() => self.menu = None,
            Intent(action) => {
                self.file = false;
                if self.session.dirty {
                    self.confirm = Some(action)
                } else {
                    return self.proceed(action);
                }
            }
            SaveAs => {
                return self.begin(Job::SaveAs(self.session.clone()));
            }
            Upload(kind) if matches!(kind, "video" | "audio" | "image") => {
                return self.begin(Job::Upload(kind, self.session.clone()));
            }
            Upload(_) => (),
            FirstEditHelp | DismissFirstEdit | AutoSaveToggle if !self.auto_save_pending => {
                // CC-61.10. Store dismissal alongside Auto Save with one
                // serialized, atomic preferences writer. Replay never imports.
                let enabled = self.auto_save ^ matches!(message, AutoSaveToggle);
                let dismissed = match message {
                    FirstEditHelp => {
                        self.media_drawer = !ui::media_docked(self);
                        self.library = false;
                        self.rail = 0;
                        self.first_undo_shown = false;
                        self.first_undo_hint = false;
                        false
                    }
                    DismissFirstEdit => true,
                    _ => !self.first_edit_help,
                };
                self.auto_save_pending = true;
                if !self.auto_save_failed { self.auto_save_error.clear(); }
                return Task::perform(async move {
                    let result = tokio::task::spawn_blocking(move || -> Result<Option<String>, String> {
                        let file = creator_resources::Settings::path()?.with_file_name("editor.json");
                        let parent = file.parent().ok_or("No preferences directory.")?;
                        std::fs::create_dir_all(parent).map_err(|_| "Cannot create preferences directory.")?;
                        let mut staged = tempfile::NamedTempFile::new_in(parent)
                            .map_err(|_| "Cannot stage editor preferences.")?;
                        serde_json::to_writer(&mut staged, &serde_json::json!({"schema":1,"auto_save":enabled,"first_edit_dismissed":dismissed}))
                            .map_err(|_| "Cannot serialize editor preferences.")?;
                        staged.as_file().sync_all().map_err(|_| "Cannot sync editor preferences.")?;
                        staged.persist(&file).map_err(|_| "Cannot save editor preferences.")?;
                        #[cfg(unix)]
                        let warning = std::fs::File::open(parent).and_then(|directory| directory.sync_all())
                            .err().map(|_| "Editor preferences were written; directory durability needs attention.".to_owned());
                        #[cfg(not(unix))]
                        let warning = None;
                        Ok(warning)
                    }).await.map_err(|_| "Auto Save preference worker failed.".to_owned()).and_then(|r| r);
                    (enabled, result)
                }, move |(enabled, result)| AutoSaveStored(enabled, dismissed, result));
            }
            FirstEditHelp | DismissFirstEdit | AutoSaveToggle => (),
            Documentation | OpenAiUsage | OpenAiBilling => {
                // CC-51 / CC-55. A native app opens documentation in the
                // default browser, separate from its workspace. No URL is
                // fabricated before the documentation site is configured.
                let Some(url) = (if matches!(message, OpenAiUsage) {
                    Some("https://platform.openai.com/usage")
                } else if matches!(message, OpenAiBilling) {
                    Some("https://platform.openai.com/settings/organization/billing/overview")
                } else { option_env!("NEXYRA_DOCS_URL") })
                    .filter(|url| url.starts_with("https://") && url.len() <= 2048
                        && !url.chars().any(char::is_whitespace))
                else {
                    self.info = "Documentation is not available yet.".into();
                    return Task::none();
                };
                return Task::perform(async move {
                    tokio::task::spawn_blocking(move || {
                        #[cfg(target_os = "windows")]
                        let mut command = {
                            let mut c = std::process::Command::new("rundll32.exe");
                            c.arg("url.dll,FileProtocolHandler"); c
                        };
                        #[cfg(target_os = "macos")]
                        let mut command = std::process::Command::new("open");
                        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
                        let mut command = std::process::Command::new("xdg-open");
                        let status = command.arg(url).stdin(std::process::Stdio::null())
                            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
                            .status().map_err(|_| "Cannot open the documentation browser.".to_owned())?;
                        if status.success() { Ok(()) } else { Err("The documentation browser could not be opened.".into()) }
                    }).await.map_err(|_| "Documentation launcher failed.".to_owned())?
                }, DocumentationOpened);
            }
            MediaPopupOpen(popup) => {
                self.browser.popup = popup.map(|p| (p, self.media_revision));
                if let Some(MediaPopup::Card(index)) = popup {
                    self.browser.selected = Some((self.library, index, self.media_revision));
                }
                self.browser.capture = self.browser.capture.wrapping_add(1);
                self.browser.pending = None;
                self.browser.backdrop = None;
                self.browser.properties = false;
                self.browser.background = 0;
                if let Some(MediaPopup::Preview(index)) = popup {
                    // Capture before drawing the modal. Only the dock rectangle is
                    // sampled. Retain neither a full-window image nor a stale result.
                    self.browser.popup = None;
                    self.browser.pending = Some(index);
                    let token = self.browser.capture;
                    let rev = self.media_revision;
                    let camera = self.appearance.primary;
                    let capture =
                        iced::widget::container::visible_bounds(iced::widget::container::Id::new("media-browser"))
                            .then(move |bounds| match (camera, bounds) {
                                (Some(id), Some(rect)) => window::screenshot(id).then(move |shot| {
                                    Task::perform(
                                        async move {
                                            tokio::task::spawn_blocking(move || {
                                                let (w, h) = (shot.size.width, shot.size.height);
                                                let scale = shot.scale_factor;
                                                if !(scale.is_finite() && scale > 0.)
                                                    || u64::from(w) * u64::from(h) > 33_554_432
                                                {
                                                    return None;
                                                }
                                                let pixels = image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(
                                                    w, h, shot.bytes,
                                                )?;
                                                let px = |v: f32| (f64::from(v) * scale).round() as u32;
                                                let (x, y) = (px(rect.x), px(rect.y));
                                                let (cw, ch) = (
                                                    px(rect.width).min(w.saturating_sub(x)),
                                                    px(rect.height).min(h.saturating_sub(y)),
                                                );
                                                if cw == 0 || ch == 0 {
                                                    return None;
                                                }
                                                let crop = image::imageops::crop_imm(&pixels, x, y, cw, ch);
                                                let ratio = (640. / ch.max(cw) as f32).min(0.5);
                                                let (tw, th) = (
                                                    ((cw as f32 * ratio) as u32).max(1),
                                                    ((ch as f32 * ratio) as u32).max(1),
                                                );
                                                let small = image::imageops::thumbnail(&*crop, tw, th);
                                                let blurred = image::imageops::blur(&small, 1.8);
                                                Some(iced::widget::image::Handle::from_rgba(
                                                    tw,
                                                    th,
                                                    blurred.into_raw(),
                                                ))
                                            })
                                            .await
                                            .ok()
                                            .flatten()
                                        },
                                        move |handle| MediaBackdrop(token, rev, handle),
                                    )
                                }),
                                _ => Task::done(MediaBackdrop(token, rev, None)),
                            });
                    return Task::batch([
                        capture,
                        Task::perform(
                            async {
                                tokio::time::sleep(Duration::from_millis(400)).await;
                            },
                            move |_| MediaBackdrop(token, rev, None),
                        ),
                    ]);
                }
            }
            MediaBackground => self.browser.background = (self.browser.background + 1) % 3,
            MediaProperties => self.browser.properties = !self.browser.properties,
            MediaGroup(group, collapse) => {
                let state = &mut self.browser.collapsed[self.library as usize];
                if let Some(g) = group {
                    state[g] = collapse;
                } else {
                    state.fill(collapse);
                }
                self.media_row = 0;
                return iced::widget::scrollable::snap_to(
                    iced::widget::scrollable::Id::new("asset-cards"),
                    iced::widget::scrollable::RelativeOffset::START,
                );
            }
            MediaChoose(index) => {
                self.browser.selected = Some((self.library, index, self.media_revision));
                if !self.library {
                    return self.dispatch(Select(index));
                }
                if let Some(card) = self.library_cards.get(index)
                    && let Some(i) = self
                        .session
                        .items
                        .iter()
                        .position(|a| a.source_id.or(a.identity.map(|v| v.0)) == Some(card.source_id))
                {
                    return self.dispatch(Select(i));
                }
            }
            MediaCheckout(index, rev) => {
                if self.library
                    && rev == self.media_revision
                    && !self.busy
                    && !self.export.busy
                    && self.recorder.commands.is_none()
                    && let Some(card) = self.library_cards.get(index)
                    && card.state == "Available"
                {
                    let mut session = self.session.clone();
                    session.placement_choice = Some(("checkout", true));
                    return self.begin(Job::Import(Some(vec![card.path.clone()]), session));
                }
                self.info = "Library item unavailable or project busy.".into();
            }
            MediaBackdrop(..) | MediaThumbnail(..) | MediaThumbnailReady(..) => (),
            MediaPlacement(index, revision, remove) => {
                if revision != self.media_revision
                    || self.busy
                    || self.export.busy
                    || self.recorder.commands.is_some()
                {
                    self.info = "Project changed or busy. Select the media again.".into();
                } else if let Some(asset) = self.session.items.get(index) {
                    if remove {
                        self.confirm = Some(crate::Intent::UnplaceMedia(index, revision));
                    } else if asset.unavailable.is_none() {
                        return self.begin(Job::Import(Some(vec![asset.path.clone()]), self.session.clone()));
                    }
                }
            }
            CaptionResult(..)=>(),
            CaptionTrack(track)=>self.caption_track=Some(track),
            CaptionTarget(index)=>self.caption_target=index,
            CaptionRequest(track,translate)=>{
                if !self.busy && self.caption_owner.is_none() && self.scene.cloud && self.scene.saved_account.is_some() {
                    self.confirm=Some(crate::Intent::CaptionShare(track,translate.then_some(self.caption_target),self.media_revision));
                }
            }
            CaptionStop=>{
                if let Some(ctx)=self.caption_owner.take(){ctx.cancelled.store(true,Ordering::Release);}
                self.caption_note="Stopped.".into();
            }
            CaptionReset=>{self.caption_draft=None;self.caption_page=0;self.caption_note.clear();}
            CaptionPage(page)=>self.caption_page=page,
            CaptionEdit(index,value)=>{
                if self.caption_owner.is_some() || value.len()>2048{return Task::none();}
                let draft=self.caption_draft.get_or_insert_with(||(self.session.band.clone(),self.session.band_locale.clone(),self.media_revision));
                if draft.2==self.media_revision && let Some(line)=std::sync::Arc::make_mut(&mut draft.0).get_mut(index){
                    line.2=value;
                }
            }
            CaptionApply(remove)=>{
                if self.busy || self.export.busy || self.recorder.commands.is_some() || self.caption_owner.is_some(){return Task::none();}
                let mut session=self.session.clone();
                if remove {session.band=Default::default();}
                else if let Some((lines,locale,rev))=&self.caption_draft && *rev==self.media_revision {
                    session.band=lines.clone();
                    session.band_locale=locale.clone();
                }else{return Task::none();}
                session.edit_band=true;
                return self.begin(Job::Splices(session,vec![],None,vec![]));
            }
            DeleteMedia(index, revision) => {
                if !self.busy && !self.export.busy && self.recorder.commands.is_none()
                    && revision == self.media_revision && let Some(asset) = self.session.items.get(index)
                {
                    self.confirm = Some(crate::Intent::DeleteMedia(index, asset.name(), revision));
                } else {
                    self.info = "Project changed or busy. Select the media again.".into();
                }
            }
            Import(path) => {
                let mut session=self.session.clone();
                session.inventory_only=path.is_none();
                return self.begin(Job::Import(path.map(|file| vec![file]),session));
            }
            Locate => {
                if self.session.project.is_none() {
                    self.info = "Save a .ccp project before relinking originals.".into();
                } else if let Some(selected) = self.session.selected {
                    return self.begin(Job::Locate(self.session.clone(), selected));
                } else {
                    self.info = "Select the missing source, then choose Locate.".into();
                }
            }
            RelinkFolder => {
                if self.session.project.is_some() {
                    return self.begin(Job::RelinkFolder(self.session.clone()));
                }
                self.info = "Save a .ccp project before relinking originals.".into();
            }
            Portable => {
                self.file = false;
                if self.session.project.is_none() {
                    self.info = "Save a .ccp project before creating a portable snapshot.".into();
                } else {
                    self.portable = true;
                    self.portable_sources = self
                        .session
                        .items
                        .iter()
                        .filter_map(|asset| asset.source_id)
                        .collect();
                }
            }
            PortableSource(..) | PortableAll(_) | CreatePortable => (),
            Undo | Redo if self.session.project.is_none() => {
                self.info = "Open a .ccp project to use edit history.".into()
            }
            Sequence | PrepareReview => {
                if let Some(active) = self.viewer.owner.take() {
                    active.cancelled.store(true, Ordering::Release);
                }
                let retired = std::mem::take(&mut self.viewer);
                self.layers.clear();
                self.viewer.inputs = retired.inputs.clone();
                self.viewer.pause_default=retired.pause_default;
                self.viewer.pause_ms=retired.pause_ms;
                self.viewer.pause_max=retired.pause_max;
                self.viewer.camera.pause_ticks=retired.pause_default;
                if matches!(self.panel,Panel::Action(_, "CC-92")){
                    self.viewer.pause_input=retired.pause_input.clone();
                    self.viewer.camera=retired.camera.clone();
                    self.viewer.scan_input=retired.scan_input.clone();
                    self.viewer.depth_slot=retired.depth_slot;
                }
                self.viewer.hovering = retired.hovering;
                self.viewer.controls_alpha = if retired.hovering { 1. } else { 0. };
                for (kind, target) in [
                    ("Video", &mut self.visual_target[0]),
                    ("Audio", &mut self.audio_target),
                ] {
                    if *target != 0
                        && !self.session.rows.iter().any(|(id, _, role)| {
                            *id == 2 + u64::from(*target)
                                && if kind == "Video" {
                                    *role == kind
                                } else {
                                    !matches!(*role, "Graphics" | "Video")
                                }
                        })
                    {
                        *target = 0;
                    }
                }
                if !self
                    .session
                    .rows
                    .iter()
                    .any(|(id, _, role)| *role == "Graphics" && *id == 2 + u64::from(self.visual_target[1]))
                {
                    self.visual_target[1] = 0;
                }
                if let Ok(runtime) = tokio::runtime::Handle::try_current() {
                    runtime.spawn_blocking(move || drop(retired));
                }
                // A same-source layer edit does not change the verified
                // presentation index. Keep it only for still-approved media.
                let keep = self.perf.proxy.as_ref().is_some_and(|(digest, _)| {
                    self.session.items.iter().any(|a| {
                        a.identity.is_some_and(|id| id.0 == *digest && self.session.approved.get(&a.path) == Some(&id))
                            && a.inspected && a.unavailable.is_none()
                    })
                });
                let proxy = if keep { self.perf.proxy.take() } else { None };
                self.perf.invalidate();
                self.perf.proxy = proxy;
                if let Some(pieces) = &self.session.splices {
                    self.viewer.sequence = true;
                    let duration = pieces.iter().map(|p| p.start + p.len).max().unwrap_or(0);
                    self.viewer.duration = Some(duration);
                    self.session.selected = self.session.selected.filter(|&i| self.session.items.get(i)
                        .is_some_and(|a| pieces.iter().any(|p| a.source_id == Some(p.source))))
                        .or_else(|| pieces
                        .iter()
                        .find(|p| p.lanes & 1 != 0)
                        .or(pieces.first())
                        .and_then(|p| {
                            self.session
                                .items
                                .iter()
                                .position(|a| a.source_id.or_else(|| a.identity.map(|s| s.0)) == Some(p.source))
                        }));
                    if duration == 0 {
                        return Task::none();
                    }
                    self.viewer.position = self.sequence_cursor.clamp(0, duration - 1);
                }
                // CC-89. The range audition starts below the edit commit.
                // A concurrent one-frame seek would contend for the same
                // scratch graph and can overwrite the playback input list.
                if matches!(message,PrepareReview) { return self.schedule(); }
                return Task::batch([self.schedule(), self.dispatch(Scrub(self.viewer.position))]);
            }
            ConnectClip(id,parent)=>{
                if self.busy || self.closing || self.export.busy{return Task::none()}
                if parent==Some(id) {
                    self.viewer.group_anchor=Some((id,self.media_revision));
                    self.info="Select another occurrence, then choose Follow this moment.".into();
                    return Task::none();
                }
                let mut s=self.session.clone();
                if s.poses.get(&id).is_some_and(|p|p.locked){self.info="Unlock this layer first.".into();return Task::none()}
                let Some(cuts)=s.splices.as_deref().cloned() else{return Task::none()};
                let links=std::sync::Arc::make_mut(&mut s.connections);
                if links.get(&id).copied()==parent{return Task::none()}
                if let Some(parent)=parent{links.insert(id,parent);}else{links.remove(&id);}
                return self.begin(Job::Splices(s,cuts,None,vec![]));
            }
            PlaceVideo(mode,sound) => {
                if self.busy || self.closing {return Task::none();}
                let mut s=self.session.clone();
                let mut at=self.viewer.edit_cursor.unwrap_or(if self.viewer.sequence {self.viewer.position}else{self.sequence_cursor});
                let mut end=None;
                let mut track=0;
                if let Some((a,b,mask))=self.viewer.range.filter(|r|r.2&1!=0) {
                    at=a;
                    if mode!="insert" {end=Some(b);}
                    if mask!=7 {track=self.viewer.range_track;}
                }
                if mode=="over" {
                    let Some(stop)=s.splices.iter().flat_map(|p|p.iter()).map(|p|p.start+p.len).max().filter(|t|*t>at)
                        else {self.info="Choose a moment inside the narration.".into();return Task::none()};
                    end=Some(end.unwrap_or(stop).min(stop));
                    track=0;
                }else if mode!="insert" && end.is_none(){
                    self.info="Select a video range to replace first.".into();return Task::none()
                }
                s.placement_choice=Some((mode,sound));
                self.sequence_cursor=at;
                return self.begin(Job::Layer(s,1,track,at,end,None));
            }
            Layer(lanes, track, clicked) => {
                if self.busy || self.closing || self.recorder.challenge.is_some() {
                    return Task::none();
                }
                let pause = if self.viewer.playing { self.dispatch(PlayPause) } else { Task::none() };
                let (at, end) = if !self.viewer.sequence && self.session.splices.is_some() {
                    (self.sequence_cursor, None)
                } else if let Some((from, to, mask)) = self.viewer.range
                    && mask & lanes != 0 && (mask == 7 || track == self.viewer.range_track)
                {
                    (from, Some(to))
                } else {
                    (clicked, None)
                };
                self.viewer.level = None;
                if lanes == 2 && self.session.rows.iter().any(|r| r.0 == 2 + u64::from(track) && r.2 == "Narration") {
                    self.narration_track = track;
                    self.recorder.narration_at = Some(self.viewer.position);
                    self.show(Panel::Action("Record narration", "CC-119"));
                    self.recorder.note.clear();
                    if self.recorder.allowed[0] {
                        return Task::batch([pause, self.record_action(recording::Action::Refresh)]);
                    }
                    return pause;
                }
                self.sequence_cursor = at;
                if lanes == 2 { self.audio_target = track; }
                return Task::batch([pause, self.begin(Job::Layer(
                    self.session.clone(), lanes, track, at, end, None,
                ))]);
            }
            ToggleLayer(track, selected) => {
                if selected {
                    self.layers.insert(track);
                } else {
                    self.layers.remove(&track);
                }
            }
            Combine if !self.busy && self.viewer.sequence && !self.closing => {
                let Some(pieces) = &self.session.splices else {
                    return Task::none();
                };
                let v = &self.viewer;
                let (from, to) = v.range.map(|(a,b,_)|(a,b))
                    .or_else(|| pieces.iter().find(|p|Some(p.id)==v.piece).map(|p|(p.start,p.start+p.len)))
                    .unwrap_or((v.start, if v.end > 0 { v.end } else { v.duration.unwrap_or(0) }));
                let layers = self.layers.clone();
                self.sequence_cursor = from;
                return self.begin(Job::Splices(
                    self.session.clone(),
                    Vec::new(),
                    Some(session::CombineSelection {
                        start: from,
                        end: to,
                        layers,
                        inputs: self.viewer.inputs.clone(),
                    }), Vec::new(),
                ));
            }
            Combine => (),
            ScrollTracks(delta, precise) => {
                if self.rename_layer.is_none() && delta.is_finite() {
                    let limit = self.session.rows.len().saturating_sub(6) as f32;
                    let base = if precise { self.track_scroll } else { self.track_goal };
                    let goal = (base + delta).clamp(0., limit);
                    // CC-58.01–04. Wheel notches redirect the spring, while
                    // direct gestures and active edits stay under the pointer.
                    if precise || self.modal.reduced || self.piece_press.is_some() || goal == self.track_scroll {
                        self.track_scroll = goal;
                        self.track_motion = None;
                    } else if goal != self.track_goal {
                        use creator_contracts::domain::{MotionCurve, MotionSample, Point};
                        let now = Instant::now();
                        let row = |y| MotionSample {
                            offset: Point { x: 0., y }, scale: 1., opacity: 1.,
                        };
                        let initial = self.track_scroll;
                        let (start, curve) = self.track_motion.get_or_insert_with(|| (now,
                            MotionCurve { keys: vec![(Duration::ZERO, row(initial))] }));
                        if curve.keys.len() >= 64 {
                            *start = now;
                            curve.keys.clear();
                            curve.keys.push((Duration::ZERO, row(initial)));
                        }
                        curve.keys.push((now.duration_since(*start), row(goal)));
                    }
                    self.track_goal = goal;
                }
            }
            PickLayer(id, name, rect) => {
                if self.busy || self.closing {
                    return Task::none();
                }
                let track = id.saturating_sub(2) as u32;
                match self.session.rows.iter().find(|r| r.0 == id).map(|r| r.2) {
                    Some("Video") => self.visual_target[0] = track,
                    Some("Graphics") => self.visual_target[1] = track,
                    _ if id >= 2 => self.audio_target = track,
                    _ => (),
                }
                self.selected_layer = Some((id, name.clone()));
                self.multi=Default::default();
                self.viewer.range = None;
                self.viewer.piece = None;
                self.viewer.level = None;
                if self.session.layouts_v1.parallax.values().any(|rows|rows.contains(&track)) {
                    self.viewer.range_track=track;
                    self.viewer.selection_revision=Some(self.media_revision);
                    self.viewer.range_fields=Default::default();
                    self.viewer.range=self.session.splices.iter().flat_map(|cuts|cuts.iter())
                        .filter(|p| p.lanes==4 && p.track==Some(track))
                        .map(|p|(p.start,p.start+p.len,4))
                        .reduce(|(a,b,_),(c,d,_)|(a.min(c),b.max(d),4));
                    if !matches!(self.panel,Panel::Action(_, "CC-92")) {
                        self.show(Panel::Action("Focus here","CC-92"));
                    }
                    let _=self.dispatch(CameraTab(creator_contracts::domain::CameraMode::Parallax));
                }
                if let Some(bounds) = rect {
                    self.rename_layer = Some((name, bounds));
                    let id = iced::widget::text_input::Id::new("row-name");
                    return iced::widget::text_input::focus(id.clone())
                        .chain(iced::widget::text_input::select_all(id));
                }
                // Focus a non-field target to release media search and
                // inspector fields before Delete becomes a row action.
                return iced::widget::text_input::focus(iced::widget::text_input::Id::new(
                    "timeline-selection",
                ));
            }
            LayerText(name) => {
                if let Some((value, _)) = &mut self.rename_layer {
                    *value = name.chars().filter(|c| !c.is_control()).take(64).collect();
                }
            }
            EndRename(save) => {
                if let Some((value, _)) = self.rename_layer.take()
                    && let Some((id, old)) = &self.selected_layer
                    && save
                    && !value.trim().is_empty()
                    && old != value.trim()
                {
                    return self.dispatch(EditLayer(*id, value.trim().into()));
                }
            }
            DeleteRange if self.selected_layer.is_some() && !self.busy => {
                if let Some((id, name)) = &self.selected_layer {
                    self.confirm = Some(crate::Intent::DeleteLayer(*id, name.clone()));
                }
            }
            ClipPan(value) => self.viewer.level_mix.pan = value,
            ClipMute => self.viewer.level_mix.muted ^= true,
            ClipSolo => self.viewer.level_mix.solo ^= true,
            ClipTiming(index, value) => {
                if index < 3 && self.viewer.level.is_some() {
                    self.viewer.level_fields[index] = value;
                    self.viewer.fades_changed |= index != 0;
                }
            }
            ClipLevel(id, level) => {
                if self.viewer.level.map(|v|v.0) != Some(id) {
                    let clip = self.session.splices.iter().flat_map(|s| s.iter()).find(|p| p.id == id);
                    let mix = clip.and_then(|p| p.mix).unwrap_or_default();
                    self.viewer.level_revision = self.media_revision;
                    self.viewer.level_mix = mix;
                    self.viewer.fades_changed = false;
                    let mut fields = [clip.map_or(0, |p|p.start), 0, 0];
                    if let (Some(f), Some(p)) = (mix.envelope,clip) {
                        // Show only the portion intersecting this cut. Editing a
                        // handle reanchors both ramps to the visible occurrence.
                        let span = p.source_len.unwrap_or(p.len);
                        let mapped = |ticks:i64| {
                            let local = (f.offset - p.offset) as f64 + ticks as f64 * f.span as f64 / f.duration as f64;
                            (local * p.len as f64 / span as f64).round().clamp(0., p.len as f64) as i64
                        };
                        if f.fade_in > 0 { fields[1] = mapped(f.fade_in); }
                        if f.fade_out > 0 { fields[2] = p.len - mapped(f.duration - f.fade_out); }
                    }
                    self.viewer.level_fields = fields.map(|v|v.to_string());
                }
                self.viewer.level = Some((id, level));
                self.viewer.piece = Some(id);
                self.viewer.range = None;
            }
            DismissLevel | Back | Cancel if self.viewer.level.is_some() => self.viewer.level = None,
            DismissLevel => (),
            SelectTool(select) => {
                self.select_range = select;
                self.piece_press = None;
                self.info = if select { "Select range · drag across any layer to highlight time" }
                    else { "Drag to move the whole layer. Double-click and hold to move one clip. Drag an edge to trim." }.into();
            }
            DropPiece(press, id, start, rev, target) => {
                // CC-81. Validate at dispatch, even when press and release
                // were collected before Iced painted an intermediate frame.
                if self.piece_press == Some(press) && self.media_revision == rev {
                    if self.busy && self.file_navigation {
                        self.queued_move = Some((id,start,rev,target));
                        self.piece_press = None;
                        self.info = "Finishing save before moving clip…".into();
                    } else {
                        return self.dispatch(MovePiece(id,start,rev,Some(target)));
                    }
                }
            }
            ToggleSnap => {
                self.snap = !self.snap;
                self.info = if self.snap { "Snapping on · hold Alt to bypass" } else { "Snapping off" }.into();
            }
            TimeDilation(input) => {
                // Keep partial MM:SS input local until Enter or blur. In
                // particular, typing the colon cannot reflow the tracks.
                let input=input.trim();
                if !input.bytes().all(|b|b.is_ascii_digit() || b==b':') || input.matches(':').count()>1 {
                    self.info="Time dilation accepts minutes or MM:SS.".into();
                    return Task::none();
                }
                self.dilation_input=Some(input.to_owned());
                if input.is_empty() {
                    return self.dispatch(EndDilation(true))
                }
            }
            EndDilation(commit) => {
                let Some(input)=self.dilation_input.take().filter(|_|commit) else{return Task::none()};
                let value=input.trim();
                let parse=|| {
                    if value.is_empty(){return Some(0)}
                    let (minutes,seconds)=value.split_once(':').unwrap_or((value,"00"));
                    if !minutes.bytes().all(|c|c.is_ascii_digit()) || seconds.len()!=2
                        || !seconds.bytes().all(|c|c.is_ascii_digit()) {return None}
                    let seconds=seconds.parse::<i64>().ok().filter(|&n|n<60)?;
                    minutes.parse::<i64>().ok()?.checked_mul(60)?.checked_add(seconds)?
                        .checked_mul(48_000).filter(|&n|n<=i64::MAX/4)
                };
                let Some(ticks)=parse() else {
                    self.info="Time dilation accepts minutes or MM:SS. Seconds must be 00–59.".into();
                    return Task::none()
                };
                self.time_dilation=ticks;
                // Only a temporary selection outside the new ruler is stale.
                // Never pass a view change to the cut or ripple commands.
                let v=&mut self.viewer;
                let limit=ticks.max(v.duration.unwrap_or(0));
                if v.range.is_some_and(|(_,end,_)|end>limit) {
                    v.range=None;
                    v.range_fields[..2].fill(None);
                }
                v.edit_cursor=v.edit_cursor.filter(|&t|t<=limit && ticks>v.duration.unwrap_or(0));
            }
            RangeField(i, value) => {
                if i < 5 && value.len() <= 18 { self.viewer.range_fields[i] = Some(value); }
            }
            ApplyRange => {
                let extent=if self.viewer.sequence || self.session.splices.is_none(){self.time_dilation}else{0};
                let total = self.viewer.duration.unwrap_or(0).max(extent);
                let (from, to, mask) = self.viewer.range.unwrap_or((self.viewer.position, self.viewer.position, 7));
                let field = |i: usize, default| self.viewer.range_fields[i].as_deref()
                    .map_or(Some(default), |v| v.trim().parse::<i64>().ok()?.checked_mul(48));
                if let (Some(a), Some(b)) = (field(0, from), field(1, to))
                    && a >= 0 && b > a && b <= total {
                    return self.dispatch(SetSelection(a, b, mask, self.viewer.range_track));
                }
                self.info = "Enter From and To in milliseconds within the timeline, with To after From.".into();
            }
            CutSide(before) => {
                let end = self.viewer.duration.unwrap_or(0);
                let pos = self.viewer.position;
                if pos <= 0 || pos >= end || self.busy || self.viewer.playing {
                    self.info = "Pause inside the timeline before cutting.".into();
                    return Task::none();
                }
                let (from,to) = if before { (0,pos) } else { (pos,end) };
                self.selected_layer = None;
                let _ = self.dispatch(SetSelection(from,to,7,0));
                return self.dispatch(DeleteRange);
            }
            SetSelection(from, to, mask, track) => {
                let extent=if self.viewer.sequence || self.session.splices.is_none(){self.time_dilation}else{0};
                if from < 0 || to < from || self.viewer.duration.is_some_and(|n| to > n.max(extent)) { return Task::none(); }
                self.viewer.selection_revision = Some(self.media_revision);
                self.viewer.range_fields[..2].fill(None);
                self.transition_style=None;
                self.viewer.audition=None;
                if from == to && self.panel == Panel::Action("Combine","CC-119") {
                    self.layers.clear();
                }
                if mask != 7 && mask & 2 != 0 && (self.viewer.sequence || self.session.splices.is_none()) {
                    self.audio_target = track;
                }
                self.viewer.level = None;
                self.viewer.piece = None;
                if mask == 1 || mask == 4 { self.visual_target[usize::from(mask == 4)] = track; }
                self.viewer.range_track = track;
                self.multi=Default::default();
                self.viewer.range = (from < to).then_some((from, to, mask));
                if mask==4 && self.session.layouts_v1.parallax.values().any(|rows|rows.contains(&track)) {
                    if !matches!(self.panel,Panel::Action(_, "CC-92")) {
                        self.show(Panel::Action("Focus here","CC-92"));
                    }
                    let _=self.dispatch(CameraTab(creator_contracts::domain::CameraMode::Parallax));
                }
            }
            TogglePiece(id) => {
                let Some(cuts)=self.session.splices.as_deref() else{return Task::none()};
                let Some(p)=cuts.iter().find(|p|p.id==id) else{return Task::none()};
                let mut ids=std::mem::take(&mut self.multi);
                let set=std::sync::Arc::make_mut(&mut ids);
                if let Some(anchor)=cuts.iter().find(|q|Some(q.id)==self.viewer.piece && q.track==p.track && q.lanes&p.lanes!=0) {
                    set.insert(anchor.id);
                } else {set.clear()}
                if !set.insert(id) && set.len()>1 {set.remove(&id);}
                let selected=if set.contains(&id){id}else{*set.first().unwrap()};
                let task=self.dispatch(PickPiece(selected,0,Some(Instant::now()),false));
                self.multi=ids;
                self.piece_press=None;
                return task
            }
            TimelineClick(hit) => {
                self.multi=Default::default();
                if let Some(id) = hit {
                    let _ = self.dispatch(PickPiece(id, 0, Some(std::time::Instant::now()), false));
                }
                self.piece_press = None;
                if !matches!(self.panel,Panel::Action(_, "CC-83" | "CC-89" | "CC-92" | "CC-118")) && !self.busy {
                    self.show(Panel::Chooser);
                }
            }
            EndPieceDrag => (),
            PickPiece(id, clicked, pressed, lifting) => {
                if lifting || !self.multi.contains(&id){self.multi=Default::default();}
                self.transition_style=None;
                self.viewer.audition=None;
                self.viewer.selection_revision = Some(self.media_revision);
                self.viewer.range_fields = Default::default();
                self.piece_press = pressed;
                self.lifting_piece = lifting;
                self.viewer.level = None;
                if let Some(p) = self
                    .session
                    .splices
                    .iter()
                    .flat_map(|s| s.iter())
                    .find(|p| p.id == id)
                {
                    let track = p.track.unwrap_or_default();
                    if p.lanes & 2 != 0 { self.audio_target = track; }
                    if p.lanes & 1 != 0 { self.visual_target[0] = track; }
                    if p.lanes == 4 { self.visual_target[1] = track; }
                    self.viewer.range_track=track;
                }
                self.viewer.range = None;
                self.viewer.piece = Some(id);
                if self.session.layouts_v1.parallax.values().any(|rows|rows.contains(&self.viewer.range_track)){
                    if !matches!(self.panel,Panel::Action(_, "CC-92")) {
                        self.show(Panel::Action("Focus here","CC-92"));
                    }
                    let _=self.dispatch(CameraTab(creator_contracts::domain::CameraMode::Parallax));
                }
                // CC-52.01 / CC-81.04. Pointer selection never seeks. Keyboard
                // navigation and media cards still locate the requested clip.
                if pressed.is_none() {
                    return self.dispatch(Scrub(clicked));
                }
            }
            AnimationToVideo(id, revision) => {
                if self.busy || self.closing || self.export.busy || self.recorder.commands.is_some()
                    || !self.viewer.sequence || revision!=self.media_revision
                    || !self.session.scene_placements.get(&id).is_some_and(|(_,x,y,scale,target)|
                        (*x,*y,*scale,*target)==(0,0,100,None)) {
                    self.info="Select an available full-frame animation on Graphics.".into();
                    return Task::none();
                }
                let mut session=self.session.clone();
                let Some(track)=session.audio_rows.checked_add(2) else {return Task::none()};
                let Some(mut cuts)=session.splices.as_deref().cloned() else {return Task::none()};
                let Some(p)=cuts.iter_mut().find(|p|p.id==id && p.lanes==4) else {return Task::none()};
                // Preserve the occurrence, source receipt, clock and history.
                p.lanes=1;
                p.track=Some(track);
                session.audio_rows+=1;
                std::sync::Arc::make_mut(&mut session.track_types).insert(track,"Video".into());
                self.sequence_cursor=self.viewer.range.map_or(p.start,|r|r.0);
                return self.begin(Job::Splices(session,cuts,None,Vec::new()));
            }
            ListenApply | ListenScope{..} | ChooseTransition(_) | SaveTransition(..) | Precision(..) | Show(Panel::Action("Split", "CC-82")) |
            FindWaits(..) | ApplySpeed(..) | EditLayer(..) | AddTrack(_) | AddDepth(_) | ApplyLevel | CopyRange | PasteRange | DeleteRange | ConfirmedDelete(_) | MovePiece(..) => {
                use creator_contracts::domain::Splice;
                use creator_timeline::{
                    cc_081::resolve_selection_drag, cc_082::plan_magnetic_trim, cc_085::plan_media_placement,
                };
                if self.busy || self.closing {
                    if let ChooseTransition(style)=message {
                        self.transition_style=Some(style);
                        if self.file_navigation && !self.closing && self.viewer.range.is_none()
                            && let Some(p)=self.session.splices.iter().flat_map(|s|s.iter())
                                .find(|p| Some(p.id)==self.viewer.piece && p.lanes & 5 != 0)
                        {
                            self.viewer.range=Some((p.start,p.start+p.len,p.lanes&5));
                            self.viewer.range_track=p.track.unwrap_or_default();
                            self.viewer.piece=None;
                        }
                        if self.file_navigation && !self.closing && let Some(range)=self.viewer.range {
                            self.queued_transition=Some((style,self.media_revision,range,self.viewer.range_track));
                            self.info="Saving project · Your transition will play next.".into();
                            return Task::none();
                        }
                    }
                    self.info = "Wait for the current edit to finish.".into();
                    return Task::none();
                }
                let mut descendants = Vec::new();
                let preserve_cursor = matches!(message,MovePiece(..) | Precision(..));
                let drag = matches!(message, MovePiece(..) | Precision(_, Some(_)));
                let old_cursor = self.viewer.position;
                let v = &self.viewer;
                let asset = self.session.selected.and_then(|i| self.session.items.get(i))
                    .or_else(|| (self.session.items.len() == 1).then(|| &self.session.items[0]));
                let raw = asset.and_then(|a| {
                    let lanes =
                        u8::from(a.width > 0) | (u8::from(a.streams.iter().any(|s| s.kind == "audio")) << 1);
                    if !a.inspected || a.duration_ms == 0 || lanes == 0 {
                        return None;
                    }
                    Some(Splice {
                        id: 1,
                        source: a.source_id.or_else(|| a.identity.map(|s| s.0))?,
                        start: 0,
                        offset: 0,
                        len: i64::try_from(a.duration_ms).ok()?.checked_mul(48)?,
                        source_len: None,
                        paired_audio: None,
                        lanes,
                        track: None,
                        gain: None, mix: None,
                    })
                });
                let current = if v.sequence {
                    self.session.splices.as_deref().map(Vec::as_slice).unwrap_or(&[])
                } else {
                    raw.as_slice()
                };
                let picked = current.iter().find(|p| Some(p.id) == v.piece);
                let range = v
                    .range
                    .or_else(|| picked.map(|p| (p.start, p.start + p.len, p.lanes)))
                    .or_else(|| {
                        (v.start > 0 || v.end > 0).then(|| {
                            (
                                v.start,
                                if v.end > 0 {
                                    v.end
                                } else {
                                    current.iter().map(|p| p.start + p.len).max().unwrap_or(0)
                                },
                                3,
                            )
                        })
                    });
                let mut at = if v.sequence || self.session.splices.is_none() {
                    v.position
                } else {
                    self.sequence_cursor
                };
                let latest = self
                    .session
                    .splices
                    .as_deref()
                    .map(Vec::as_slice)
                    .unwrap_or(current)
                    .iter()
                    .map(|p| p.start + p.len)
                    .max()
                    .unwrap_or(0);
                at = at.min(latest);
                if latest.saturating_sub(at) < 800 {
                    at = latest;
                }
                let track = if v.range.is_some() {
                    v.range_track
                } else { picked.and_then(|p| p.track).unwrap_or_default() };
                // CC-119.02–05. Resolve numeric placement through the drag
                // transaction. No changes to the clip or its partner on error.
                let mut edited_audio = None;
                let message = if matches!(message, ApplyLevel) {
                    let (Some((id, gain)), Some(mut clip)) = (v.level, picked.copied()) else {
                        return Task::none();
                    };
                    if v.level_revision != self.media_revision || clip.id != id {
                        self.info = "Timeline changed. Reopen the clip controls.".into();
                        self.viewer.level = None;
                        return Task::none();
                    }
                    let [Ok(start), Ok(fade_in), Ok(fade_out)] =
                        v.level_fields.each_ref().map(|s| s.trim().parse::<i64>()) else {
                        self.info = "Enter whole sample counts for position and fades.".into();
                        return Task::none();
                    };
                    if start < 0 || start > i64::MAX / 4 - clip.len {
                        self.info = "Enter a sample position within the timeline clock.".into();
                        return Task::none();
                    }
                    let row = clip.track.unwrap_or_default();
                    let fades = v.fades_changed.then_some([fade_in, fade_out]);
                    if let Err(error) = creator_media::cc_041::place_waveform_clip(
                        &mut clip, row, gain, Some((v.level_mix, fades)),
                    ) {
                        self.info = error.into();
                        return Task::none();
                    }
                    edited_audio = Some(clip);
                    if start == clip.start { ApplyLevel } else { MovePiece(id, start, self.media_revision, None) }
                } else { message };
                let mut lifted_to_layer=None;
                let result = match message {
                    Precision(mut op, pointer) => {
                        use creator_contracts::domain::TrimKind;
                        let Some(piece) = picked else {
                            self.info = "Select a timeline segment first.".into();
                            return Task::none();
                        };
                        if (!v.sequence && self.session.splices.is_some()) || v.playing || self.export.busy || self.recorder.commands.is_some()
                            || v.selection_revision != Some(self.media_revision)
                            || pointer.is_some_and(|(_,id,rev)| id != piece.id || rev != self.media_revision) {
                            self.info = "Pause playback and select a current timeline clip.".into();
                            return Task::none();
                        }
                        self.piece_press = None;
                        let mut delta = pointer.map(|p| p.0).unwrap_or(0);
                        if matches!(op, TrimKind::Overwrite { .. }) {
                            let read = |i:usize| v.range_fields[i].as_ref()?.trim().parse::<i64>().ok()?.checked_mul(48);
                            let (Some(source), Some(from), Some(to)) = (read(2), read(3), read(4)) else {
                                self.info = "Enter source in and both timeline points in milliseconds.".into();
                                return Task::none();
                            };
                            op = TrimKind::Overwrite {from, to};
                            delta = source;
                        } else if pointer.is_none() && matches!(op, TrimKind::Head | TrimKind::Tail
                            | TrimKind::Slip | TrimKind::Roll | TrimKind::Slide) {
                            let Some(ticks) = v.range_fields[2].as_deref().unwrap_or("1")
                                .parse::<i64>().ok().and_then(|n| n.checked_mul(if self.session.frame_ticks > 0 { self.session.frame_ticks } else { 800 }))
                                .filter(|n| n.unsigned_abs() <= i64::MAX as u64 / 4) else {
                                self.info = "Enter a signed frame count.".into();
                                return Task::none();
                            };
                            delta = ticks;
                        }
                        let limits = self.session.items.iter().filter_map(|a| Some((a.source_id.or_else(|| a.identity.map(|id| id.0))?,
                            i64::try_from(a.duration_ms).ok()?.checked_mul(48)?))).collect();
                        // CC-82. Move the suffix before validating the new
                        // edge. A touching cut stays closed in either direction.
                        // With a gap, only extension beyond it pushes clips.
                        let mut shifted = None;
                        if pointer.is_some() && op == TrimKind::Tail && piece.lanes == 4
                            && self.session.source_index.get(&piece.source)
                                .and_then(|&i| self.session.items.get(i))
                                .is_some_and(|item| creator_probe::is_still(&item.format))
                        {
                            let end = piece.start + piece.len;
                            let row = piece.track.unwrap_or_default();
                            if let Some(next) = current.iter().find(|p| p.lanes == 4
                                && p.track.unwrap_or_default() == row && p.start >= end)
                            {
                                let shift = if next.start == end { delta } else {
                                    (delta - (next.start - end)).max(0)
                                };
                                if shift != 0 {
                                    shifted = Some(plan_magnetic_trim(current, end, end, 4,
                                        shift, row, &mut descendants));
                                }
                            }
                        }
                        match creator_timeline::cc_083::plan_precision_trim(&Default::default(),
                            shifted.as_deref().unwrap_or(current), piece.id, op, delta, &mut descendants, &limits) {
                            Ok(next) if next != current => next,
                            Ok(_) => return Task::none(),
                            Err(creator_contracts::Failure::Invalid(reason)) => {
                                self.info = reason.into();
                                return Task::none();
                            }
                            Err(_) => return Task::none(),
                        }
                    }
                    // CC-55.01–03. The scissors and the editable Split chord
                    // both route to the same trim and one undoable commit.
                    Show(Panel::Action("Split", "CC-82")) => {
                        if !v.sequence && self.session.splices.is_some() {
                            self.info = "Return to the project timeline to split a clip.".into();
                            return Task::none();
                        }
                        if self.export.busy || self.recorder.commands.is_some() {
                            self.info = "Finish recording or exporting before splitting a clip.".into();
                            return Task::none();
                        }
                        // CC-82.01. Use the displayed scrub position even while a
                        // frame is decoding. Selection prefers a lane, never an old cut.
                        at = v.position;
                        let lane = picked.map(|p| (p.lanes, p.track.unwrap_or_default()))
                            .or_else(|| v.range.filter(|r| r.2 != 7).map(|r| (r.2, v.range_track)));
                        let target = current.iter()
                            .filter(|p| p.start <= at && at < p.start + p.len)
                            .max_by_key(|p| {
                                let row = p.track.unwrap_or_default();
                                let same_lane = lane.is_some_and(|(mask, track)| mask & p.lanes != 0 && track == row);
                                (Some(p.id) == v.piece, same_lane, p.lanes & 1 != 0, p.lanes & 2 != 0, row)
                            });
                        // Resolve the top clip before checking the boundary. Repeating
                        // Split on the same cut must not cut the music underneath.
                        let Some(target) = target.filter(|p| p.start < at) else {
                            self.info = "Move the playhead inside a clip, away from its edges.".into();
                            return Task::none();
                        };
                        let partner = target.paired_audio.or_else(|| current.iter()
                            .find(|p| p.paired_audio == Some(target.id)).map(|p| p.id));
                        if let Some(id) = partner && !current.iter().any(|p| p.id == id
                            && p.start == target.start && p.len == target.len && p.source == target.source)
                        {
                            self.info = "The linked sound no longer matches this clip.".into();
                            return Task::none();
                        }
                        let max_id = current.iter().map(|p| p.id).max().unwrap_or(0);
                        if max_id > u64::MAX - 2 {
                            self.info = "No free clip identifiers.".into();
                            return Task::none();
                        }
                        let mut pieces = Vec::with_capacity(current.len() + 2);
                        for p in current {
                            if p.id != target.id && Some(p.id) != partner {
                                pieces.push(*p);
                                continue;
                            }
                            let parts = plan_magnetic_trim(std::slice::from_ref(p), at, at,
                                p.lanes, 0, p.track.unwrap_or_default(), &mut Vec::new());
                            let [left, right] = parts.as_slice() else { return Task::none(); };
                            if left.source_len.unwrap_or(left.len) + right.source_len.unwrap_or(right.len)
                                != p.source_len.unwrap_or(p.len)
                            {
                                self.info = "Move the cut farther from the source boundary.".into();
                                return Task::none();
                            }
                            pieces.push(*left);
                            let id = if p.id == target.id { max_id + 1 } else { max_id + 2 };
                            descendants.push((p.id,id));
                            pieces.push(Splice {
                                id,
                                paired_audio: p.paired_audio.map(|id|
                                    if id == target.id { max_id + 1 } else { max_id + 2 }),
                                ..*right
                            });
                        }
                        pieces.sort_by_key(|p| (p.start, p.id));
                        self.viewer.resume_after_scrub = false;
                        if self.viewer.playing {
                            if let Some(owner) = self.viewer.owner.take() {
                                owner.cancelled.store(true, Ordering::Release);
                            }
                            self.viewer.playing = false;
                        }
                        pieces
                    }
                    ListenScope{track,whole,play,proxy} => {
                        use std::sync::Arc;
                        if self.export.busy || self.recorder.commands.is_some() {return Task::none();}
                        let cuts=self.session.splices.as_deref().map(Vec::as_slice).unwrap_or(current);
                        let mut audio:Vec<_>=cuts.iter().filter(|p|p.lanes&2!=0 && p.track.unwrap_or_default()==track)
                            .map(|p|Splice{lanes:2,track:None,paired_audio:None,..*p}).collect();
                        if let Some((clip,_))=proxy {audio.retain(|p|p.id==clip);}
                        audio.sort_by_key(|p|p.start);
                        let selection=if whole {
                            audio.first().zip(audio.last()).map(|(p,q)|(p.start,q.start+q.len))
                        } else {v.range.map(|(a,b,_)|(a,b))};
                        let Some((start,end))=selection.filter(|(a,b)|audio.iter().any(|p|p.start<*b && p.start+p.len>*a)) else {
                            self.info="Select a range containing sound on this track.".into();
                            return Task::none();
                        };
                        let mut session=self.session.clone();
                        if session.project.is_none() && let Some(asset)=asset && let Some(id)=asset.identity {
                            Arc::make_mut(&mut session.approved).insert(asset.path.clone(),id);
                        }
                        let mut gains=[100;11];
                        let mut muted=[false;11];
                        let mut tracking=false;
                        let mut tuning=[75,65,90];
                        let mut spike=None;
                        let mut snips=Vec::new();
                        let mut snip_map:Arc<[(i64,u16)]>=Arc::default();
                        let mut levels_open=false;
                        let mut compare=false;
                        let chosen=resolve_selection_drag(&audio,start,end,2,0);
                        let clips=chosen.iter().map(|p| {
                            let name=session.items.iter().find(|item|item.source_id.or_else(||item.identity.map(|id|id.0))==Some(p.source))
                                .map(|item|item.name()).unwrap_or_else(||"Audio".to_owned());
                            (p.id,format!("#{} · {}",p.id,name))
                        }).collect();
                        // CC-118. Open on the saved mix, including non-uniform
                        // edits. All explicitly returns to the unedited source.
                        let mut mixed_regions=chosen.iter().any(|p|session.acoustic.iter().any(|e|
                            e.clip==p.id && e.start<p.offset+p.source_len.unwrap_or(p.len) && e.end>p.offset));
                        let monitor=Arc::new(AcousticMonitor::default());
                        let profiles=Arc::new(std::sync::Mutex::new(Vec::<Vec<f32>>::new()));
                        let (mut zoom,mut zoom_origin)=(1.,iced::Point::ORIGIN);
                        monitor.cutoff.store(45,Ordering::Release);
                        if let Some(old)=self.acoustic.take() {
                            old.monitor.context.cancelled.store(true,Ordering::Release);
                            let same=(old.start,old.end,old.track)==(start,end,track);
                            if (same && old.proxy.is_some()==proxy.is_some() || proxy.is_some() && old.track==track)
                                && (old.revision==self.media_revision || self.history.last_operation=="acoustic-edit")
                            {
                                tracking=old.tracking;
                                tuning=old.tuning;
                                if old.revision==self.media_revision && (proxy.is_some() || same && old.proxy.is_none()) {
                                    spike=old.spike;
                                    if let Some(ref event)=spike && proxy.is_none() {
                                        let protection=event.blocks.first().map_or(0.,|b|
                                            f32::from(b.2.continuity)*f32::from(tuning[2])/10000.);
                                        let _=monitor.cue.set(Arc::new(event.sound.iter().map(|s|
                                            [s[0]+s[2]*(1.-protection),s[1]+s[3]*(1.-protection)]).collect()));
                                        monitor.detected.store(old.monitor.detected.load(Ordering::Acquire),Ordering::Release);
                                        if let Ok(history)=old.monitor.history.lock() {
                                            *monitor.history.lock().unwrap()=history.clone();
                                        }
                                        // Move the rolling cache instead of cloning seconds of PCM on a click.
                                        if let Ok(mut events)=old.monitor.spikes.lock() {
                                            *monitor.spikes.lock().unwrap()=std::mem::take(&mut *events);
                                        }
                                        monitor.analyzed.store(old.monitor.analyzed.load(Ordering::Acquire),Ordering::Release);
                                    }
                                }
                                if same {zoom=old.zoom; zoom_origin=old.zoom_origin;}
                                if same && old.revision==self.media_revision
                                    && old.proxy.map(|p|p.0)==proxy.map(|p|p.0) {
                                    snips=old.snips;
                                    snip_map=old.snip_map;
                                    if spike.is_none() {*monitor.next_snips.lock().unwrap()=(true,snip_map.clone());}
                                }
                                if tracking {
                                    monitor.cutoff.store(old.monitor.cutoff.load(Ordering::Acquire),Ordering::Release);
                                }
                                if tracking && old.revision==self.media_revision && old.error.is_none() {
                                    if let Ok(saved)=old.profiles.lock() {
                                        monitor.voices.store(saved.len(),Ordering::Release);
                                        profiles.lock().unwrap().clone_from(&saved);
                                    }
                                    if (same || proxy.is_some()) && let Some(profile)=old.monitor.envelope.get() {
                                        let _=monitor.envelope.set(*profile);
                                    }
                                    if same && let Some(turns)=old.monitor.turns.get() {
                                        if let Some(stats)=old.monitor.voice_stats.get() {
                                            let _=monitor.voice_stats.set(*stats);
                                            monitor.dominant.store(old.monitor.dominant.load(Ordering::Acquire),Ordering::Release);
                                        }
                                        let _=monitor.turns.set(turns.clone());
                                    }
                                }
                                levels_open=old.levels_open;
                                if old.revision==self.media_revision && proxy.is_none() && old.proxy.is_none() {
                                    gains=old.gains;
                                    muted=old.muted;
                                    mixed_regions=old.mixed_regions;
                                }
                                compare=old.revision==self.media_revision && (spike.is_none() || proxy.is_some()) && old.compare && proxy==old.proxy;
                            }
                        }
                        if let Some((_,removed))=proxy {
                            // A removal preview starts from the saved mix. Solo
                            // and slider experiments are never additional deletions.
                            muted=std::array::from_fn(|i|removed & (1<<i)!=0);
                            gains=[100;11];
                            if let Some(event)=&spike {monitor.detected.fetch_or(1<<event.slot,Ordering::Release);}
                            levels_open=false;
                        }
                        let levels:[u8;11]=std::array::from_fn(|i|if compare {100} else if muted[i]{0}else{gains[i]});
                        monitor.controls.store(u64::from_le_bytes([levels[8],levels[9],tuning[0],tuning[1],tuning[2],u8::from(proxy.is_some() || mixed_regions && !compare),levels[10],u8::from(compare)]),Ordering::Release);
                        monitor.mix.store(u64::from_le_bytes(levels[..8].try_into().unwrap()),Ordering::Release);
                        monitor.playing.store(play,Ordering::Release);
                        self.acoustic=Some(AcousticPanel{profiles:profiles.clone(),monitor:monitor.clone(),revision:self.media_revision,
                            track,whole,start,end,gains,muted,tracking,tuning,spike:spike.clone(),levels_open,mixed_regions,clips,proxy,
                            scrub:None,marked:None,snips,snip_map,
                            zoom,zoom_target:zoom,zoom_origin,zoom_focus:iced::Point::ORIGIN,zoom_tick:Instant::now(),
                            compare,done:false,error:None});
                        if self.viewer.playing {let _=self.dispatch(PlayPause);}
                        session.splices=Some(Arc::new(audio));
                        session.monitor_stems=true;
                        let state=monitor.clone();
                        let volume=self.volume.clone();
                        let budget=self.perf.config.as_ref().map(|c|c.hw.budget(&c.settings));
                        let threads=budget.as_ref().map_or(1,|b|b.threads);
                        let memory=budget.as_ref().map_or(0,|b|b.memory_bytes.saturating_sub(b.cache_bytes) as u64);
                        return Task::perform(async move {
                            tokio::task::spawn_blocking(move || -> Result<(),String> {
                                include!("acoustic_monitor.rs")
                            }).await.unwrap_or_else(|_|Err("Audio analysis stopped. Reopen Acoustic Signal Tracing.".into()))
                        },move |result|ListenEnded(monitor.clone(),result));
                    }
                    ListenApply => {
                        use creator_contracts::domain::AcousticEdit;
                        let Some(a)=&self.acoustic else {return Task::none()};
                        if a.compare || a.spike.is_some() && a.proxy.is_none() || a.proxy.is_some_and(|(_,removed)|removed==0) && a.snips.is_empty() {return Task::none();}
                        if a.revision!=self.media_revision || self.export.busy || !a.monitor.ready.load(Ordering::Acquire)
                            || a.error.is_some() || !a.whole && v.range.map(|(x,y,_)|(x,y))!=Some((a.start,a.end)) {
                            self.info="Refresh the selected range before applying.".into();
                            return Task::none();
                        }
                        let mut session=self.session.clone();
                        let cuts=session.splices.as_deref().map(Vec::as_slice).unwrap_or(current).to_vec();
                        // Listening controls in a deletion preview never commit extra deletions.
                        let levels:[u8;11]=std::array::from_fn(|i|if let Some((_,mask))=a.proxy {
                            if mask&(1<<i)!=0 {0}else{100}
                        } else if a.muted[i]{0}else{a.gains[i]});
                        let separate=a.tracking && levels[4..8].iter().any(|&g|g!=levels[0]);
                        let detailed=!a.snips.is_empty() || separate || (a.tracking && levels[10]!=levels[0]) || levels[8..10].iter().any(|g| levels[..4].iter().any(|v|v!=g));
                        if detailed && a.monitor.masks.get().is_none() {
                            // Finish the unplayed tail on the same worker, retaining its
                            // speaker anchors. No partially analyzed gain map is committed.
                            if !a.done {
                                a.monitor.playing.store(false,Ordering::Release);
                                a.monitor.finish_mix.store(true,Ordering::Release);
                            }
                            return Task::none();
                        }
                        let frames=if detailed {a.monitor.masks.get().map_or(&[][..],|v|v.as_slice())} else {&[]};
                        let project=include!("acoustic_mask.rs");
                        let cutoff=a.monitor.cutoff.load(Ordering::Acquire);
                        for p in resolve_selection_drag(&cuts,a.start,a.end,2,a.track) {
                            if a.proxy.is_some_and(|(id,_)|id!=p.id) {continue;}
                            let start=p.offset;
                            let end=start+p.source_len.unwrap_or(p.len);
                            for prior in std::mem::take(&mut session.acoustic) {
                                if prior.clip!=p.id || prior.end<=start || prior.start>=end {
                                    session.acoustic.push(prior);
                                } else {
                                    if prior.start<start {session.acoustic.push(AcousticEdit{end:start,..prior});}
                                    if prior.end>end {session.acoustic.push(AcousticEdit{start:end,..prior});}
                                }
                            }
                            // Collapse the routed speech into ordinary source-relative
                            // gains. Preview, export and undo need no biometric data.
                            let map=|at:i64| start+(i128::from((at-p.start-a.start).clamp(0,p.len))
                                * i128::from(end-start)/i128::from(p.len)) as i64;
                            // Resolve once per occurrence, including snips spanning a cut or a retime.
                            let mut boundaries=a.snip_map.iter().map(|&(tick,bits)|(map(tick),bits)).peekable();
                            let mut bits=0u16;
                            let mut add=|session:&mut session::Session,lo,hi,frame:&AcousticFrame| {
                                if lo>=hi {return;}
                                let prior=&self.session.acoustic;
                                let mut index=prior.partition_point(|e|(e.clip,e.end)<=(p.id,lo));
                                let mut at=lo;
                                while at<hi {
                                    while let Some((_,mask))=boundaries.next_if(|&(tick,_)|tick<=at) {bits=mask;}
                                    let mut until=boundaries.peek().map_or(hi,|&(tick,_)|tick.min(hi));
                                    let levels=std::array::from_fn(|i|if bits&(1<<i)!=0 {0}else{levels[i]});
                                    let removal=a.proxy.is_some() || bits!=0;
                                    let mut result=project(frame,&levels,a.tuning,cutoff,removal);
                                    let mut retired=0;
                                    if levels[10]==0 && a.tuning[0]>0 && frame.residual.iter().any(|&x|x>0) {
                                        retired|=4;
                                    }
                                    if frame.event>=8 && levels[frame.event as usize]==0 && a.tuning[1]!=0
                                        && u16::from(frame.strength)+u16::from(a.tuning[1])>=100 {
                                        retired|=1<<(frame.event-8);
                                    }
                                    if (a.proxy.is_some() || a.mixed_regions) && let Some(e)=prior.get(index).filter(|e|e.clip==p.id) {
                                        if e.start>at {until=until.min(e.start);}
                                        else {
                                            until=until.min(e.end);
                                            retired|=e.removed_events.unwrap_or_default();
                                            if e.removed_events.unwrap_or_default() & 4 != 0 {
                                                // Never subtract the same saved estimate twice.
                                                result=project(&AcousticFrame{residual:[0;10],..*frame},&levels,a.tuning,cutoff,removal);
                                            }
                                            let saved=e.bands.unwrap_or_else(||std::array::from_fn(|k|
                                                if (2..8).contains(&k){e.gains[k/2]}else if k%2==1{e.right_speech.unwrap_or(e.gains[0])}else{e.gains[0]}));
                                            for (g,base) in result.iter_mut().zip(saved) {
                                                *g=((u16::from(*g)*u16::from(base)+50)/100).min(200) as u8;
                                            }
                                            if until==e.end {index+=1;}
                                        }
                                    }
                                    if result!=[100;16] {
                                        let gains=[result[0],result[2],result[4],result[6]];
                                        let right_speech=(result[0]!=result[1]).then_some(result[1]);
                                        let bands=(result.iter().enumerate().any(|(i,&g)|
                                            g!=if (2..8).contains(&i){result[i & !1]}else{result[i%2]})).then_some(result);
                                        session.acoustic.push(AcousticEdit{clip:p.id,start:at,end:until,gains,right_speech,bands,removed_events:(retired!=0).then_some(retired)});
                                    }
                                    at=until;
                                }
                            };
                            let mut cursor=start;
                            let first=frames.partition_point(|&(_,hi,..)|hi<=a.start+p.start);
                            for &(lo,hi,ref frame) in frames[first..].iter().take_while(|&&(lo,..)|lo<a.start+p.start+p.len) {
                                add(&mut session,cursor,map(lo),&AcousticFrame::default());
                                add(&mut session,map(lo),map(hi),frame);
                                cursor=map(hi);
                            }
                            add(&mut session,cursor,end,&AcousticFrame::default());
                        }
                        session.acoustic.sort_by_key(|e|(e.clip,e.start));
                        session.acoustic.dedup_by(|right,left| {
                            if left.clip==right.clip && left.end==right.start && left.gains==right.gains && left.right_speech==right.right_speech && left.bands==right.bands && left.removed_events==right.removed_events {
                                left.end=right.end;
                                true
                            } else {false}
                        });
                        if session.acoustic==self.session.acoustic {
                            self.info="This range already uses the selected mix.".into();
                            return Task::none();
                        }
                        self.sequence_cursor=a.start;
                        a.monitor.playing.store(false,Ordering::Release);
                        return self.begin(Job::Splices(session,cuts,None,Vec::new()));
                    }
                    ChooseTransition(style) => {
                        self.transition_style=Some(style);
                        let selected=range.or_else(||self.session.transitions.iter()
                            .find(|t|t.start<=v.position && v.position<t.end).map(|t|(t.start,t.end,7)))
                            .or_else(|| {
                                // A playhead alone proposes a one-second review.
                                // Keep both sides of a cut, including the last frame.
                                let end=at.saturating_add(24_000).min(latest);
                                let start=end.saturating_sub(48_000).max(0);
                                (latest>0).then_some((start,(start+48_000).min(latest),7))
                            });
                        let Some((start,end,mask))=selected.filter(|(_,_,mask)|mask&5!=0) else {
                            self.info="Select a cut on Graphics, Video or the ruler.".into();
                            return Task::none();
                        };
                        let row=(mask!=7).then_some((mask&5,if v.range.is_some() {v.range_track}
                                else {picked.and_then(|p|p.track).unwrap_or_default()}));
                        let saved=self.session.transitions.iter().find(|t|row.is_none() && t.start==start && t.end==end);
                        let (t,..)=match creator_timeline::cc_089::plan_cut_transition(current,(start,end),
                            row,saved,style,|p| self.session.items.iter().find(|a|
                                a.source_id.or_else(||a.identity.map(|i|i.0))==Some(p.source))
                                .filter(|a|a.inspected && a.unavailable.is_none())
                                .map(|a|(a.duration_ms as i64).saturating_mul(48))) {
                            Ok(result)=>result,
                            Err(why)=>{self.info=why.into();return Task::none();}
                        };
                        let source=if v.sequence {None} else {raw};
                        if v.range.is_none() {
                            let row=|id|current.iter().find(|p|p.id==id).map(|p|(p.lanes&5,p.track.unwrap_or_default()));
                            let (lane,track)=row(t.left).filter(|r|Some(*r)==row(t.right)).unwrap_or((7,0));
                            self.viewer.piece=None;
                            self.viewer.selection_revision=Some(self.media_revision);
                            self.viewer.range=Some((start,end,lane));
                            self.viewer.range_track=track;
                        }
                        self.viewer.audition=Some((t,self.media_revision,source));
                        self.info="Preview only · Apply to timeline to keep this transition.".into();
                        return self.dispatch(ReviewTransition(t,self.media_revision));
                    }
                    SaveTransition(t, revision, remove) => {
                        if self.export.busy {
                            self.info="Finish the export before changing the transition.".into();
                            return Task::none();
                        }
                        if revision != self.media_revision || (!v.sequence && self.session.splices.is_some()) {
                            self.info="Select a current picture range first.".into();
                            return Task::none();
                        }
                        let mut session=self.session.clone();
                        if remove {
                            session.transitions.retain(|old|*old!=t);
                        } else {
                            session.transitions.retain(|old| old.start>=t.end || old.end<=t.start);
                            session.transitions.push(t);
                            session.transitions.sort_by_key(|old|old.start);
                        }
                        self.sequence_cursor=t.start;
                        return self.begin(Job::Splices(session,current.to_vec(),None,Vec::new()));
                    }
                    FindWaits(target, revision, selection) => {
                        if revision != self.media_revision || self.wait_context.is_some() || self.export.busy
                            || self.recorder.commands.is_some() || (!v.sequence && self.session.splices.is_some()) {
                            self.info = "Pause other media jobs and select a current video layer.".into();
                            return Task::none();
                        }
                        let (lo,hi) = selection.unwrap_or((0,latest));
                        if lo < 0 || hi > latest || hi-lo < 48_000 {
                            self.info = "Choose at least one second of video to check for waiting.".into();
                            return Task::none();
                        }
                        let mut scan = self.session.clone();
                        if !v.sequence { scan.splices = Some(std::sync::Arc::new(raw.into_iter().collect())); }
                        scan.wait_scan = true;
                        let ctx = std::sync::Arc::new(creator_contracts::TaskContext {
                            project: scan.project.map(|p| p.0), revision: scan.project.map(|p| p.1), ..Default::default()
                        });
                        let owner = ctx.clone();
                        let threads = self.perf.config.as_ref().map_or(1, |c| c.hw.budget(&c.settings).threads);
                        self.wait_context = Some((revision, ctx.clone()));
                        self.viewer.waits = None;
                        self.info = "Looking for quiet, still video. You can keep editing.".into();
                        return Task::perform(async move {
                            tokio::task::spawn_blocking(move || -> Result<Vec<(i64,i64)>, String> {
                                let cuts = scan.splices.clone().ok_or("No video selected.")?;
                                let mut windows = cuts.iter().filter(|p| p.lanes & 1 != 0 && p.track.unwrap_or_default()==target)
                                    .map(|p|(lo.max(p.start), hi.min(p.start+p.len)))
                                    .filter(|(a,b)| b-a>=48_000).collect::<Vec<_>>();
                                windows.sort_unstable();
                                if windows.is_empty() { return Ok(Vec::new()); }
                                // Keep music beds out of speech detection. Never infer silence
                                // from a muted narration, a solo button or a cleanup preset.
                                let mut inputs: export::TimelineInputs = (tempfile::tempdir().map_err(|_|"Cannot stage the wait scan.")?, Default::default());
                                let music = scan.rows.iter().filter_map(|(id,_,kind)| {
                                    let track = id.checked_sub(2)? as u32;
                                    (scan.buses.get(&track).map_or(*kind, |v|v.0.as_str())=="Music").then_some(track)
                                }).collect::<std::collections::BTreeSet<_>>();
                                let mut protect = scan.transitions.iter().map(|t| (t.start,t.end)).collect::<Vec<_>>();
                                for p in cuts.iter() {
                                    if p.lanes==4 || p.lanes&1!=0 && p.track.unwrap_or_default()>target || scan.focus.contains_key(&p.id) || !scan.layouts_v1.camera.is_empty()
                                        || scan.scene_placements.contains_key(&p.id) {
                                        protect.push((p.start,p.start+p.len));
                                    }
                                    if scan.connections.contains_key(&p.id) { protect.push((p.start,p.start+1)); }
                                }
                                for t in scan.chapters.iter().filter_map(|c|c.at) { protect.push((t,t.saturating_add(1))); }
                                protect.sort_unstable();
                                for visual in [true,false] {
                                    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {return Err("Wait scan cancelled.".into());}
                                    if !visual {
                                        let audio = cuts.iter().filter(|p| p.lanes&2!=0 && p.start<hi && p.start+p.len>lo
                                            && !music.contains(&p.track.unwrap_or_default())).map(|p|
                                                Splice { gain:None, mix:None, lanes:2, ..*p }).collect::<Vec<_>>();
                                        if audio.is_empty() { break; }
                                        scan.splices=Some(std::sync::Arc::new(audio));
                                        scan.acoustic.clear();
                                        scan.buses=Default::default();
                                        scan.trade_show=Default::default();
                                    }
                                    let (cmd,_) = export::render_splices(&ctx,&scan,None,threads,None,
                                        Some((visual,lo,hi,48_000,540,None)),&mut inputs)?;
                                    let data=creator_delivery::cc_214::capture(&ctx,cmd,4<<20,std::time::Duration::from_secs(3600),None)
                                        .map_err(|_|"Cannot scan this range. Check source access or select a shorter range.")?;
                                    let prefix=if visual {"lavfi.freezedetect.freeze_"} else {"lavfi.silence_"};
                                    let mut open=None;
                                    let mut quiet=Vec::new();
                                    for line in String::from_utf8_lossy(&data).lines() {
                                        let Some((kind,time))=line.strip_prefix(prefix).and_then(|s|s.split_once('=')) else {continue};
                                        let stamp=time.parse::<f64>().ok().filter(|v|v.is_finite()).ok_or("Invalid wait timing.")?;
                                        let tick=lo.saturating_add((stamp*48000.).round() as i64).clamp(lo,hi);
                                        if kind=="start" {open=Some(tick);}
                                        if kind=="end" && let Some(a)=open.take() {quiet.push((a,tick));}
                                    }
                                    if let Some(a)=open {quiet.push((a,hi));}
                                    let mut overlap=Vec::new();
                                    let mut j=0;
                                    for (a,b) in windows {
                                        while j<quiet.len() && quiet[j].1<=a {j+=1;}
                                        for &(start,end) in quiet[j..].iter().take_while(|(s,_)|*s<b) {
                                            let span=(start.max(a),end.min(b));
                                            if span.1-span.0>=48_000 {overlap.push(span);}
                                        }
                                    }
                                    windows=overlap;
                                    if windows.is_empty(){break;}
                                }
                                // Preserve 250 ms on both sides of every action or word.
                                let mut waits=Vec::new();
                                let mut i=0;
                                for (mut a,b) in windows {
                                    while i<protect.len() && protect[i].1<=a {i+=1;}
                                    for &(x,y) in protect[i..].iter().take_while(|(x,_)|*x<b) {
                                        if x-a>=60_000 {waits.push((a+12_000,x-12_000));}
                                        a=a.max(y);
                                    }
                                    if b-a>=60_000 {waits.push((a+12_000,b-12_000));}
                                }
                                waits.reverse();
                                Ok(waits)
                            }).await.unwrap_or_else(|_| Err("Wait analysis stopped.".into()))
                        }, move |result| WaitsReady(owner.clone(),target,revision,result));
                    }
                    ApplySpeed(target, milli, revision, selection) => {
                        if revision != self.media_revision || self.export.busy || !(250..=4000).contains(&milli)
                            || (!v.sequence && self.session.splices.is_some())
                        {
                            self.info = "Select a video layer and a speed from 0.25× to 4×.".into();
                            return Task::none();
                        }
                        if let Some((start,end,shorten)) = selection {
                            if start<0 || end<=start || end>latest { self.info="Reselect the speed range.".into(); return Task::none(); }
                            if !shorten && !current.iter().any(|p| p.lanes & 1 != 0 && p.track.unwrap_or_default()==target
                                && p.start<end && p.start+p.len>start && i128::from(p.source_len.unwrap_or(p.len))*1000 != i128::from(milli)*i128::from(p.len)) {
                                self.info="The selected picture is already at this speed.".into();
                                return Task::none();
                            }
                            self.sequence_cursor=start;
                            self.viewer.options=None;
                            let rate = creator_contracts::domain::Rate {
                                numerator: milli.try_into().unwrap(), denominator: 1000.try_into().unwrap()
                            };
                            return self.begin(Job::Retime(self.session.clone(), raw, target, rate, Some((start,end,shorten))));
                        }
                        // CC-87. Remain on the same original frame after the journal commit.
                        let mut shift = 0;
                        let mut changed = false;
                        let mut cursor = v.position;
                        for p in current.iter().filter(|p| p.lanes & 1 != 0 && p.track.unwrap_or_default() == target) {
                            let source = i128::from(p.source_len.unwrap_or(p.len));
                            let len = ((source * 1000 + i128::from(milli) / 2) / i128::from(milli)).max((source + 3) / 4) as i64;
                            changed |= len != p.len;
                            if at >= p.start && at < p.start + p.len {
                                cursor = p.start + shift
                                    + (i128::from(at - p.start) * i128::from(len) / i128::from(p.len)) as i64;
                            }
                            shift += len - p.len;
                        }
                        self.viewer.options = None;
                        if !changed { return Task::none(); }
                        self.sequence_cursor = cursor;
                        let rate = creator_contracts::domain::Rate {
                            numerator: milli.try_into().unwrap(),
                            denominator: 1000.try_into().unwrap(),
                        };
                        return self.begin(Job::Retime(self.session.clone(), raw, target, rate, None));
                    }
                    EditLayer(id, name) if v.sequence || self.session.splices.is_none() => {
                        if self.selected_layer.as_ref().map(|s| s.0) != Some(id) {
                            return Task::none();
                        }
                        self.selected_layer = None;
                        let mut session = self.session.clone();
                        let mut pieces = current.to_vec();
                        if name.is_empty() {
                            // Break only the removed side of linked placements.
                            // Adjacent tracks retain their clocks and role IDs.
                            pieces.retain_mut(|p| {
                                match id {
                                    0 if p.track.unwrap_or_default() == 0 => p.lanes &= !4,
                                    1 if p.track.unwrap_or_default() == 0 => p.lanes &= !1,
                                    row if row == 2 + u64::from(p.track.unwrap_or_default()) => {
                                        if row == 2 { p.lanes &= !2; } else { p.lanes = 0; }
                                        p.gain = None; p.mix = None;
                                    }
                                    _ => (),
                                }
                                p.lanes != 0
                            });
                        }
                        if name.is_empty(){
                            let track=id.saturating_sub(2) as u32;
                            std::sync::Arc::make_mut(&mut session.layouts_v1).parallax.retain(|_,order|{order.retain(|t|*t!=track); !order.is_empty()});
                        }
                        std::sync::Arc::make_mut(&mut session.layer_labels).insert(id, name);
                        self.sequence_cursor = v.position;
                        return self.begin(Job::Splices(session, pieces, None, Vec::new()));
                    }
                    AddDepth(group) if v.sequence || self.session.splices.is_none()=>{
                        let mut s=self.session.clone();
                        let Some(track)=s.audio_rows.checked_add(2) else{return Task::none()};
                        let Some(rows)=std::sync::Arc::make_mut(&mut s.layouts_v1).parallax.get_mut(&group) else{return Task::none()};
                        rows.insert(0,track);
                        s.audio_rows+=1;
                        std::sync::Arc::make_mut(&mut s.track_types).insert(track,"Graphics".into());
                        self.visual_target[1]=track;
                        self.sequence_cursor=v.position;
                        let pieces=current.to_vec();
                        self.show(Panel::Action("Focus here","CC-92"));
                        return self.begin(Job::Splices(s,pieces,None,vec![]))
                    }
                    AddTrack("Parallax") if v.sequence || self.session.splices.is_none()=>{
                        let mut s=self.session.clone();
                        let Some(first)=s.audio_rows.checked_add(2).filter(|t|*t<=u32::MAX-2) else{return Task::none()};
                        let order=[first,first+1,first+2];
                        for track in order {
                            std::sync::Arc::make_mut(&mut s.track_types).insert(track,"Graphics".into());
                        }
                        std::sync::Arc::make_mut(&mut s.layouts_v1).parallax.insert(first,order.to_vec());
                        self.visual_target[1]=first+2;
                        s.audio_rows+=3;
                        self.sequence_cursor=v.position;
                        let pieces=current.to_vec();
                        self.show(Panel::Action("Focus here","CC-92"));
                        return self.begin(Job::Splices(s,pieces,None,vec![]))
                    }
                    AddTrack(kind) if v.sequence || self.session.splices.is_none() => {
                        let mut session = self.session.clone();
                        session.audio_rows = session.audio_rows.saturating_add(1);
                        let track = session.audio_rows.saturating_add(1);
                        std::sync::Arc::make_mut(&mut session.track_types).insert(track, kind.into());
                        match kind {
                            "Video" => self.visual_target[0] = track,
                            "Graphics" => self.visual_target[1] = track,
                            _ => self.audio_target = track,
                        }
                        self.sequence_cursor = v.position;
                        return self.begin(Job::Splices(session, current.to_vec(), None, Vec::new()));
                    }
                    ApplyLevel if v.sequence || self.session.splices.is_none() => {
                        let Some(clip) = edited_audio else { return Task::none(); };
                        at = v.position;
                        current.iter().map(|p| if p.id == clip.id {clip} else {*p}).collect()
                    }
                    CopyRange => {
                        let Some((from, to, mask)) = range else {
                            self.info = "Drag across the video or audio row to copy a range.".into();
                            return Task::none();
                        };
                        self.clipboard_roles.clear();
                        if let Some(p)=picked.filter(|_|v.range.is_none()) {
                            // Snapshot whole occurrences. The range clipboard keeps its
                            // existing insert/overwrite semantics and source offsets.
                            self.clipboard.clear();
                            self.clipboard_all=false;
                            let partner=current.iter().find(|q|p.paired_audio==Some(q.id) || q.paired_audio==Some(p.id));
                            for clip in std::iter::once(p).chain(partner) {
                                for lane in [1,2,4] {
                                    if clip.lanes&lane==0 {continue}
                                    let row=clip.track.filter(|t|*t!=0).map(|t|u64::from(t)+2)
                                        .unwrap_or(match lane {1=>1,2=>2,_=>0});
                                    let role=self.session.rows.iter().find(|r|r.0==row).map(|r|r.2)
                                        .unwrap_or(match lane {1=>"Video",2=>"Audio",_=>"Graphics"});
                                    let group=clip.track.and_then(|t|self.session.layouts_v1.parallax.iter()
                                        .find_map(|(&key,rows)|rows.contains(&t).then_some(key)));
                                    self.clipboard_roles.push((role,group));
                                    self.clipboard.push(Splice{lanes:lane,paired_audio:None,
                                        gain:if lane==2 {clip.gain}else{None},
                                        mix:if lane==2 {clip.mix}else{None},..*clip});
                                }
                            }
                            self.info="Clip copied. Paste at the playhead on a new layer.".into();
                            return Task::none()
                        }
                        let clips =
                            resolve_selection_drag(current, from, to, mask, track);
                        if clips.is_empty() {
                            self.clipboard.clear();
                            self.info = "No media in this selection.".into();
                            return Task::none();
                        }
                        self.clipboard_all = mask == 7;
                        self.clipboard = clips;
                        self.info = "Copied. Choose a timeline position and paste.".into();
                        return Task::none();
                    }
                    PasteRange => {
                        if let Some(cursor)=v.edit_cursor {at=cursor;}
                        if self.clipboard.is_empty() {
                            self.info = "Copy a range first.".into();
                            return Task::none();
                        }
                        let base = self
                            .session
                            .splices
                            .as_deref()
                            .map(Vec::as_slice)
                            .unwrap_or(current);
                        if self.clipboard.iter().any(|p| !self.session.items.iter().any(|a| {
                            a.inspected && a.unavailable.is_none()
                                && a.source_id.or_else(|| a.identity.map(|s| s.0)) == Some(p.source)
                        })) {
                            self.info = "Reconnect the copied original or copy the range again.".into();
                            return Task::none();
                        }
                        if !self.clipboard_roles.is_empty() {
                            let mut session=self.session.clone();
                            let mut pieces=base.to_vec();
                            let mut next=pieces.iter().map(|p|p.id).max().unwrap_or(0);
                            let mut audio=None;
                            let mut video=None;
                            let at=v.edit_cursor.unwrap_or(if v.sequence {v.position} else {self.sequence_cursor});
                            for (clip,&(role,group)) in self.clipboard.iter().zip(&self.clipboard_roles) {
                                let (Some(track),Some(id))=(session.audio_rows.checked_add(2),next.checked_add(1)) else{
                                    self.info="No more timeline layers available.".into();return Task::none()
                                };
                                next=id;
                                session.audio_rows+=1;
                                std::sync::Arc::make_mut(&mut session.track_types).insert(track,role.into());
                                if let Some(key)=group && let Some(rows)=std::sync::Arc::make_mut(&mut session.layouts_v1).parallax.get_mut(&key) {
                                    rows.insert(0,track);
                                }
                                match clip.lanes {
                                    1=>{video=Some(pieces.len());self.visual_target[0]=track;}
                                    4=>self.visual_target[1]=track,
                                    _=>{audio=Some(id);self.audio_target=track;}
                                }
                                descendants.push((clip.id,id));
                                pieces.push(Splice{id,start:at,track:Some(track),..*clip});
                            }
                            if let Some(i)=video {pieces[i].paired_audio=audio;}
                            pieces.sort_by_key(|p|(p.start,p.id));
                            self.sequence_cursor=at;
                            return self.begin(Job::Splices(session,pieces,None,descendants))
                        }
                        let both = self.clipboard_all || self.clipboard.iter().fold(0, |m, p| m | p.lanes) == 3;
                        let mut incoming = self.clipboard.clone();
                        if !both {
                            for clip in incoming.iter_mut().filter(|p| matches!(p.lanes,1|4)) {
                                let target = self.visual_target[usize::from(clip.lanes == 4)];
                                clip.track = (target != 0).then_some(target);
                            }
                            for clip in incoming.iter_mut().filter(|p| p.lanes == 2) {
                                let level = clip.gain.unwrap_or(100);
                                if let Err(e) =
                                    creator_media::cc_041::place_waveform_clip(clip, self.audio_target, level, None)
                                {
                                    self.info = e.into();
                                    return Task::none();
                                }
                            }
                        }
                        // An empty lead-in in the selection must not erase
                        // picture already under the paste location.
                        if !both && let Some(first) = incoming.iter().map(|p| p.start).min() {
                            for p in &mut incoming { p.start -= first; }
                        }
                        plan_media_placement(base, at, &incoming, both, &mut descendants)
                    }
                    DeleteRange | ConfirmedDelete(_) => {
                        if !v.sequence && self.session.splices.is_some() {
                            self.info = "Switch to Timeline to delete from the edit.".into();
                            return Task::none();
                        }
                        let Some((from, to, mask)) = range.filter(|&(lo, hi, _)| lo < hi) else {
                            self.info = "Shift-drag the ruler or a layer to select a time range.".into();
                            return Task::none();
                        };
                        let intent = crate::Intent::DeleteTime {
                            project: self.session.project,
                            from,
                            to,
                            mask,
                            track,
                            splice: v.piece,
                        };
                        // Recheck the exact scope and revision after the modal.
                        let ConfirmedDelete(confirmed) = message else {
                            self.confirm = Some(intent);
                            return Task::none();
                        };
                        if confirmed != intent {
                            self.info = "The selection changed. Select the range again.".into();
                            return Task::none();
                        }
                        at = from;
                        let shift = if v.piece.is_none() || mask == 3 { from - to } else { 0 };
                        let next = plan_magnetic_trim(current, from, to, mask, shift, track, &mut descendants);
                        if current == next {
                            self.info = "No clips to remove or shift on the selected layers.".into();
                            return Task::none();
                        }
                        next
                    }
                    MovePiece(id, start, revision, target) if v.sequence || self.session.splices.is_none() => {
                        // CC-81 / CC-82. Recheck the document and row roles
                        // at release, even if grouping changed during the hold.
                        if revision != self.media_revision || v.piece != Some(id)
                            || self.export.busy || self.recorder.commands.is_some() {
                            return Task::none();
                        }
                        let Some(mut piece) = edited_audio.or_else(|| picked.copied()) else { return Task::none(); };
                        if start < 0 || start > i64::MAX / 4 - piece.len {
                            self.info = "The move exceeds the timeline clock.".into();
                            return Task::none();
                        }
                        if matches!(target, Some(PieceDrop::Together(_)))
                            || target.is_none() && self.multi.len()>1 && self.multi.contains(&id) {
                            let mut moving = match target {
                                Some(PieceDrop::Together(ids)) => ids,
                                _ => (*self.multi).clone(),
                            };
                            if !moving.contains(&id) { return Task::none(); }
                            for p in current {
                                if let Some(sound)=p.paired_audio && (moving.contains(&p.id)||moving.contains(&sound)) {
                                    moving.insert(p.id);
                                    moving.insert(sound);
                                }
                            }
                            let earliest=current.iter().filter(|p|moving.contains(&p.id)).map(|p|p.start).min().unwrap_or(0);
                            let delta=(start-piece.start).max(-earliest);
                            if delta==0 {return Task::none()}
                            let mut pieces=current.to_vec();
                            for p in &mut pieces {
                                if moving.contains(&p.id) {
                                    if p.start > i64::MAX / 4 - p.len - delta {
                                        self.info = "The move exceeds the timeline clock.".into();
                                        return Task::none();
                                    }
                                    p.start+=delta;
                                }
                            }
                            pieces.sort_by_key(|p|(p.start,p.id));
                            // Only collisions across the moving/stationary boundary are new.
                            let mut ends=std::collections::BTreeMap::new();
                            for p in &pieces {
                                let side=usize::from(moving.contains(&p.id));
                                for lane in [1,2,4] {
                                    if p.lanes&lane==0 { continue; }
                                    let row=ends.entry((p.track.unwrap_or_default(),lane)).or_insert([0i64;2]);
                                    row[side]=row[side].max(p.start+p.len);
                                    if row[1-side]>p.start {
                                        self.info="Move the selection to free space on the row.".into();
                                        return Task::none()
                                    }
                                }
                            }
                            self.sequence_cursor=v.position;
                            let pending=std::sync::Arc::new(pieces.clone());
                            let task=self.begin(Job::Splices(self.session.clone(),pieces,None,descendants));
                            if self.busy {self.pending_cuts=Some(pending);}
                            return task
                        }
                        let linked = piece.paired_audio.or_else(|| current.iter()
                            .find(|p| p.paired_audio == Some(id)).map(|p| p.id));
                        let mut partner = current.iter().find(|p| Some(p.id) == linked).copied();
                        let mut kept: Vec<_> = current.iter()
                            .filter(|p| p.id != id && Some(p.id) != linked).copied().collect();
                        if let Some(PieceDrop::Lift(lane, dest)) = target {
                            let from = piece.track.map_or(match lane { 4 => 0, 2 => 2, _ => 1 }, |t| 2 + u64::from(t));
                            let role = |row| self.session.rows.iter().find(|r| r.0 == row).map(|r| r.2);
                            if !matches!(lane, 1 | 2 | 4) || piece.lanes & lane == 0
                                || role(from).is_none() || role(from) != role(dest) {
                                return Task::none();
                            }
                            if dest != from {
                                // A paired main-row clip has only one track field.
                                // Retain the other component at its original time.
                                if piece.lanes == 3 {
                                    let next = current.iter().map(|p| p.id).max().unwrap_or(0) + 1;
                                    descendants.push((piece.id,next));
                                    // Keep the original video ID when lifting only sound.
                                    // Its camera, transitions and visual links stay attached.
                                    let stays_linked=piece.start==start && piece.source_len.is_none();
                                    kept.push(Splice {
                                        id: if lane==2 {piece.id}else{next}, lanes: 3 ^ lane,
                                        paired_audio: (lane == 2 && stays_linked).then_some(next),
                                        gain: if lane == 1 { piece.gain } else { None },
                                        mix: if lane == 1 { piece.mix } else { None },
                                        ..piece
                                    });
                                    if lane==2 {piece.id=next;}
                                    piece.paired_audio = (lane == 1 && stays_linked).then_some(next);
                                    piece.lanes = lane;
                                    if lane == 1 { piece.gain = None; piece.mix = None; }
                                }
                                piece.track = (dest > 2).then(|| (dest - 2) as u32);
                                lifted_to_layer=Some(piece.id);
                                piece.gain=None;
                                piece.mix=None;
                                // Reset playback rate without losing source in/out.
                                // Detach a retimed partner rather than retiming it.
                                if let Some(span)=piece.source_len.take() {
                                    if start>i64::MAX/4-span {
                                        self.info="The move exceeds the timeline clock.".into();
                                        return Task::none()
                                    }
                                    piece.len=span;
                                    piece.paired_audio=None;
                                    if let Some(mut other)=partner.take() {
                                        other.paired_audio=None;
                                        kept.push(other);
                                        kept.sort_by_key(|p|(p.start,p.id));
                                    }
                                }
                            } else if piece.start == start {
                                return Task::none();
                            }
                        } else if piece.start == start {
                            return Task::none();
                        }
                        // CC-82. Keep a separately linked soundtrack in
                        // sync. Its own row may differ from the picture row.
                        at = start;
                        if let Some(q) = partner {
                            if q.start != picked.unwrap().start || q.len != piece.len || q.source != piece.source {
                                self.info = "Unlink mismatched sound before moving the clip.".into();
                                return Task::none();
                            }
                        }
                        // An explicit lift cannot displace unrelated clips.
                        // Numeric placement and nudges retain magnetic assembly.
                        let mut frontier = std::collections::BTreeMap::new();
                        for side in std::iter::once(piece).chain(partner) {
                            for mask in [1,2,4] {
                                if side.lanes & mask != 0 {
                                    frontier.insert((side.track.unwrap_or_default(),mask), at + side.len);
                                }
                            }
                        }
                        let mut links = std::collections::BTreeMap::new();
                        for (i,p) in kept.iter().enumerate() {
                            if let Some(sound) = p.paired_audio { links.insert(sound,i); }
                        }
                        let mut paired = std::collections::BTreeMap::new();
                        for (i,p) in kept.iter().enumerate() {
                            if let Some(&j) = links.get(&p.id) {
                                paired.insert(i,j);
                                paired.insert(j,i);
                            }
                        }
                        for i in 0..kept.len() {
                            let p = kept[i];
                            if p.start+p.len <= at { continue; }
                            let other = paired.get(&i).copied();
                            if other.is_some_and(|j| j < i) { continue; }
                            let mut placement = p.start;
                            for j in std::iter::once(i).chain(other) {
                                let side = kept[j];
                                for mask in [1,2,4] {
                                    if side.lanes & mask != 0 {
                                        placement = placement.max(*frontier.get(&(side.track.unwrap_or_default(),mask)).unwrap_or(&0));
                                    }
                                }
                            }
                            if placement != p.start {
                                if target.is_some() {
                                    self.info = "Drop the lifted clip in free space on a matching layer.".into();
                                    return Task::none();
                                }
                                if placement > i64::MAX / 4 - p.len {
                                    self.info = "The move exceeds the timeline clock.".into();
                                    return Task::none();
                                }
                                for j in std::iter::once(i).chain(other) {
                                    kept[j].start = placement;
                                    let side = kept[j];
                                    for mask in [1,2,4] {
                                        if side.lanes & mask != 0 {
                                            frontier.insert((side.track.unwrap_or_default(),mask), placement + side.len);
                                        }
                                    }
                                }
                            }
                        }
                        if let Some(q) = partner { kept.push(Splice {start:at,..q}); }
                        kept.push(Splice { start: at, ..piece });
                        kept.sort_by_key(|p| (p.start, p.id));
                        kept
                    }
                    _ => return Task::none(),
                };
                if edited_audio.is_some() { self.viewer.level = None; }
                if result == current { return Task::none(); }
                self.sequence_cursor = if preserve_cursor { old_cursor } else { at };
                let pending = drag.then(|| std::sync::Arc::new(result.clone()));
                let mut session=self.session.clone();
                session.lifted_to_layer=lifted_to_layer;
                let task = self.begin(Job::Splices(session, result, None, descendants));
                if self.busy { self.pending_cuts = pending; }
                return task;
            }
            ListenEnded(monitor,result) => {
                if let Some(a)=&mut self.acoustic && std::sync::Arc::ptr_eq(&monitor,&a.monitor) {
                    a.done=true;
                    a.scrub=None;
                    a.error=result.err();
                    monitor.playing.store(false,Ordering::Release);
                    if monitor.finish_mix.swap(false,Ordering::AcqRel) && a.error.is_none()
                        && self.panel==Panel::Action(ACOUSTIC_TRACING,"CC-118")
                        && !self.busy && a.revision==self.media_revision
                    {
                        return self.dispatch(ListenApply);
                    }
                }
            }
            ListenSeek(tick,release) => {
                let Some(a)=&mut self.acoustic else {return Task::none()};
                let m=&a.monitor;
                if release && a.scrub.is_none() || a.done || a.revision!=self.media_revision || !m.ready.load(Ordering::Acquire)
                    || m.finish_mix.load(Ordering::Acquire) {return Task::none();}
                a.zoom_target=a.zoom;
                let resume=a.scrub.map_or_else(||m.playing.swap(false,Ordering::AcqRel),|v|v.1);
                let tick=tick.clamp(0,(a.end-a.start-1).max(0));
                if release {
                    a.scrub=None;
                    m.seek_to.store(tick as u64+1,Ordering::Release);
                    m.ended.store(false,Ordering::Release);
                    m.playing.store(resume,Ordering::Release);
                } else {
                    a.scrub=Some((tick,resume));
                }
            }
            ListenPan(origin) => {
                if let Some(a)=&mut self.acoustic && origin.is_finite() {
                    a.zoom_target=a.zoom;
                    a.zoom_origin.x=origin.clamp(0.,(1.-a.zoom.recip()).max(0.));
                }
            }
            ListenMark(mark) => {
                if let Some(a)=&mut self.acoustic && a.revision==self.media_revision
                    && a.spike.is_none() && !a.monitor.finish_mix.load(Ordering::Acquire) {
                    a.marked=mark.filter(|&(slot,l,r)|slot<11 && a.start<=l && l<r && r<=a.end);
                }
            }
            ListenSnip | ListenUndoSnip => {
                let Some(a)=&mut self.acoustic else {return Task::none()};
                if self.busy || self.export.busy || a.revision!=self.media_revision || a.error.is_some()
                    || a.spike.is_some() || a.compare || a.monitor.finish_mix.load(Ordering::Acquire)
                    || !a.whole && self.viewer.range.map(|(l,r,_)|(l,r))!=Some((a.start,a.end)) {
                    return Task::none();
                }
                if matches!(message,ListenSnip) {
                    let Some(mark @ (slot,_,_))=a.marked.take() else {return Task::none()};
                    if a.proxy.is_some_and(|(_,mask)|mask & (1<<slot)!=0) {return Task::none();}
                    if !a.snips.contains(&mark) {a.snips.push(mark);}
                } else {
                    a.snips.pop();
                }
                // Sweep once per edit. Overlapping snips on the same signal share a
                // counter, so ending one never unmutes another. Audio reads boundaries only.
                let mut edges=Vec::with_capacity(a.snips.len()*2);
                for &(slot,l,r) in &a.snips {
                    edges.push((l,slot,1i32));
                    edges.push((r,slot,-1));
                }
                edges.sort_unstable();
                let mut counts=[0i32;11];
                let mut changes=Vec::new();
                let mut mask=0u16;
                for group in edges.chunk_by(|x,y|x.0==y.0) {
                    let before=mask;
                    for &(_,slot,delta) in group {
                        counts[slot]+=delta;
                        if counts[slot]>0 {mask|=1<<slot;} else {mask&=!(1<<slot);}
                    }
                    if before!=mask {changes.push((group[0].0,mask));}
                }
                a.snip_map=changes.into();
                *a.monitor.next_snips.lock().unwrap()=(true,a.snip_map.clone());
            }
            ListenZoom(delta,focus) => {
                if let Some(a)=&mut self.acoustic {
                    // Keep at least a quarter second in view on normal clips.
                    // Clamp the target itself so reversing at a limit is immediate.
                    let max=((a.end-a.start) as f32/12000.).clamp(1.,8.);
                    if a.zoom_target==a.zoom {a.zoom_tick=Instant::now();}
                    a.zoom_focus=focus;
                    a.zoom_target=if delta==0. {1.} else {
                        (a.zoom_target*delta.clamp(-0.3,0.3).exp()).clamp(1.,max)
                    };
                    if self.modal.reduced {return self.dispatch(Pulse);}
                }
            }
            ListenSpike(at) => {
                let Some(a)=&mut self.acoustic else {return Task::none()};
                if a.proxy.is_some() && at.is_some() || self.busy || self.export.busy || a.revision!=self.media_revision
                    || a.monitor.finish_mix.load(Ordering::Acquire) {return Task::none();}
                let chosen=if let Some(at)=at {
                    let Some(event)=a.monitor.spikes.lock().ok().and_then(|v|v.iter().find(|e|e.at==at).cloned()) else {
                        self.info="This event left the audio cache. Highlight its time range to hear it again.".into();
                        return Task::none();
                    };
                    Some(event)
                }else{None};
                if !a.whole && self.viewer.range.map(|(l,r,_)|(l,r))!=Some((a.start,a.end)) {
                    self.info="Refresh the highlighted range first.".into();
                    return Task::none();
                }
                a.spike=chosen;
                let (track,whole)=(a.track,a.whole);
                return self.dispatch(ListenScope{track,whole,play:at.is_some(),proxy:None});
            }
            ListenTuning(i,value) => {
                if let Some(a)=&mut self.acoustic && i<3 && a.proxy.is_none() && !a.monitor.finish_mix.load(Ordering::Acquire) {
                    a.tuning[i]=value.min(100);
                    let mut ctrl=a.monitor.controls.load(Ordering::Acquire).to_le_bytes();
                    ctrl[2+i]=a.tuning[i];
                    a.monitor.controls.store(u64::from_le_bytes(ctrl),Ordering::Release);
                }
            }
            ListenCutoff(value) => {
                if let Some(a)=&mut self.acoustic && !a.monitor.finish_mix.load(Ordering::Acquire) {
                    a.monitor.cutoff.store(value.clamp(45,85),Ordering::Release);
                }
            }
            SignalMenu(slot) => {
                let Some(a)=&self.acoustic else {return Task::none()};
                if a.revision!=self.media_revision || self.busy || self.export.busy || a.clips.is_empty()
                    || !a.monitor.ready.load(Ordering::Acquire) || a.monitor.finish_mix.load(Ordering::Acquire)
                    || slot>=11 || slot<8 && slot>=4+a.monitor.voices.load(Ordering::Acquire) {return Task::none();}
                if let Some((clip,mask))=a.proxy && mask&(1<<slot)!=0 {
                    let remaining=mask & !(1<<slot);
                    return self.dispatch(ListenScope{track:a.track,whole:true,play:true,
                        proxy:Some((clip,remaining))});
                }
                let index=if let Some(event)=&a.spike {
                    if event.slot!=slot {return Task::none();}
                    let Some(index)=a.clips.iter().position(|(id,_)|self.session.splices.as_ref().is_none_or(|cuts|
                        cuts.iter().any(|p|p.id==*id && p.lanes&2!=0 && p.start<=event.at && event.at<p.start+p.len))) else {return Task::none()};
                    index
                } else {a.clips.iter().position(|p|Some(p.0)==self.viewer.piece).unwrap_or_default()};
                self.confirm=Some(crate::Intent::DeleteSignal(slot,index,a.revision));
            }
            ListenLevels => {
                if let Some(a)=&mut self.acoustic {a.levels_open=!a.levels_open;}
            }
            ListenVoices => {
                if self.busy || self.export.busy || self.recorder.commands.is_some() {return Task::none();}
                let Some(a)=&mut self.acoustic else {return Task::none()};
                if !a.whole && self.viewer.range.map(|(lo,hi,_)|(lo,hi))!=Some((a.start,a.end)) {
                    self.info="Refresh the highlight before changing voice tracking.".into();
                    return Task::none();
                }
                if a.snips.iter().any(|&(i,_,_)|matches!(i,0|4..=7|10)) {
                    self.info="Apply or undo speech snips before changing voice tracking.".into();
                    return Task::none();
                }
                a.tracking=!a.tracking;
                a.compare=false;
                if !a.tracking && (4..4+a.monitor.voices.load(Ordering::Acquire))
                    .any(|i| a.muted[i]!=a.muted[0] || !a.muted[i] && a.gains[i]!=a.gains[0]) {
                    // Forgetting must not silently broaden a speaker solo.
                    a.gains[0]=100;
                    a.muted[0]=true;
                }
                for i in 4..8 { a.muted[i]=a.muted[0]; a.gains[i]=a.gains[0]; }
                a.muted[10]=a.muted[0];
                a.gains[10]=a.gains[0];
                let (track,whole,proxy)=(a.track,a.whole,a.proxy);
                return self.dispatch(ListenScope{track,whole,play:false,proxy});
            }
            ListenToggle | ListenSource(..) | ListenSolo(..) | ListenGain(..) | ListenCompare | ListenReset => {
                let Some(a)=&mut self.acoustic else {return Task::none()};
                if let ListenSolo(i,false)=message && let Some((clip,_))=a.proxy
                    && a.spike.is_none() && (4..4+a.monitor.voices.load(Ordering::Acquire)).contains(&i)
                    && !a.monitor.finish_mix.load(Ordering::Acquire) {
                    // Lock the listening copy to this identity, even if new
                    // speakers or bursts are discovered later in the clip.
                    let track=a.track;
                    return self.dispatch(ListenScope{track,whole:true,play:true,proxy:Some((clip,0x7ff & !(1<<i)))});
                }
                if a.scrub.is_some() || a.monitor.finish_mix.load(Ordering::Acquire)
                    || a.spike.is_some() && a.proxy.is_none() && !matches!(message,ListenToggle)
                    || a.proxy.is_some() && !matches!(message,ListenToggle|ListenCompare|ListenSource(..)) {return Task::none();}
                let mut play=a.monitor.playing.load(Ordering::Relaxed);
                let count=4+a.monitor.voices.load(Ordering::Acquire);
                match message {
                    ListenReset=>{
                        a.mixed_regions=false;a.muted=[false;11];a.gains=[100;11];a.compare=false;
                        a.marked=None;
                        a.snips.clear();
                        a.snip_map=Default::default();
                        *a.monitor.next_snips.lock().unwrap()=(true,a.snip_map.clone());
                    }
                    ListenToggle=>play=!play,
                    ListenSource(i,audition) if i<count || (8..11).contains(&i)=>{
                        if a.spike.is_some() || a.proxy.is_some_and(|(_,mask)|mask&(1<<i)!=0) {return Task::none();}
                        let active=a.compare || !a.muted[i] && a.gains[i]>0;
                        if audition {
                            // Play auditions this source alone, exactly like a trace click.
                            // A second press pauses it without changing the listening mix.
                            let solo=active && !a.compare && (0..11).all(|j|j==i || a.muted[j] || a.gains[j]==0);
                            play=!(play && solo);
                            a.muted=std::array::from_fn(|j|i!=j);
                        } else {
                            a.muted[i]=active;
                        }
                        a.compare=false;
                        if !a.muted[i] && a.gains[i]==0 {a.gains[i]=100;}
                    },
                    ListenCompare=>{a.compare=!a.compare; play=true;}
                    ListenSolo(i,multi) if i<count || (8..11).contains(&i)=>{
                        a.compare=false;
                        if multi {
                            a.muted[i]=!a.muted[i] && a.gains[i]>0;
                            a.muted[count..8].fill(true);
                        }
                        else { a.muted=std::array::from_fn(|j|i!=j); }
                        if !a.muted[i] && a.gains[i]==0 {a.gains[i]=100;}
                        play=true;
                    }
                    ListenGain(i,g) if i<count || (8..11).contains(&i)=>{ a.compare=false; a.gains[i]=g.min(200); a.muted[i]=false; }
                    _=>return Task::none()
                }
                let levels:[u8;11]=std::array::from_fn(|i| if a.compare {100} else if a.muted[i]{0}else{a.gains[i]});
                a.monitor.controls.store(u64::from_le_bytes([levels[8],levels[9],a.tuning[0],a.tuning[1],a.tuning[2],u8::from(a.proxy.is_some() || a.mixed_regions && !a.compare),levels[10],u8::from(a.compare)]),Ordering::Release);
                a.monitor.mix.store(u64::from_le_bytes(levels[..8].try_into().unwrap()),Ordering::Release);
                if a.done && play {
                    let (track,whole)=(a.track,a.whole);
                    let proxy=a.proxy;
                    return self.dispatch(ListenScope{track,whole,play:true,proxy});
                }
                if play && a.monitor.ended.swap(false,Ordering::AcqRel) {
                    a.monitor.seek_to.store(1,Ordering::Release);
                }
                a.monitor.playing.store(play,Ordering::Release);
            }
            Undo => return self.begin(Job::Undo(self.session.clone())),
            Redo => return self.begin(Job::Redo(self.session.clone())),
            Select(_) if self.busy && !self.file_navigation => (),
            Select(i) => {
                if i < self.session.items.len() {
                    if self.session.items[i].unavailable.is_some() && self.session.project.is_some() {
                        self.session.selected = Some(i);
                        return self.dispatch(Locate);
                    }
                    self.media_drawer = false;
                    if let Some(cuts) = &self.session.splices {
                        let asset = &self.session.items[i];
                        if let Some(clip) = cuts
                            .iter()
                            .filter(|p| Some(p.source) == asset.source_id)
                            .min_by_key(|p| (p.lanes == 2, p.start))
                        {
                            let (id, at) = (clip.id, clip.start);
                            self.session.selected = Some(i);
                            self.sequence_cursor = at;
                            if !self.viewer.sequence {
                                return self.dispatch(Sequence);
                            }
                            self.viewer.start = 0;
                            self.viewer.end = 0;
                            return self.dispatch(PickPiece(id, at, None, false));
                        }
                        // Unplaced originals open in the source viewer. Placement is explicit.
                    }
                    // CC-45.06 / CC-54.04. Keep the existing generation for
                    // repeated clicks on the same active selection. A stopped,
                    // finished or replaced request must still be revalidated.
                    if self.viewer.sequence { self.sequence_cursor = self.viewer.position; }
                    if !self.viewer.closed && !self.viewer.sequence && self.session.selected == Some(i)
                        && self.perf.active.as_ref().is_some_and(|p| !p.cancelled())
                    {
                        return Task::none();
                    }
                    if self.viewer.closed || self.viewer.sequence || self.session.selected != Some(i) {
                        if let Some(active) = self.viewer.owner.take() {
                            active.cancelled.store(true, Ordering::Release);
                        }
                        // CC-45 / CC-52. Release the old source and decoded
                        // pictures off the window thread when switching assets.
                        let retired = std::mem::take(&mut self.viewer);
                        self.viewer.inputs = retired.inputs.clone();
                        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
                            runtime.spawn_blocking(move || drop(retired));
                        }
                    }
                    self.session.selected = Some(i);
                    return self.schedule();
                }
            }
            Search(s) => {
                self.search = s;
                self.media_row = 0;
                return iced::widget::scrollable::snap_to(iced::widget::scrollable::Id::new("asset-cards"),
                    iced::widget::scrollable::RelativeOffset::START);
            }
            ToggleMedia => self.media_drawer = false,
            TrackerScroll(y) => self.tracker_scroll=y,
            TrackerGrip(mut point,size) => {
                // Canvas events include the global scroll translation. Window
                // pointer events during capture use viewport coordinates.
                point.y-=self.tracker_scroll;
                if self.panel==Panel::Action(ACOUSTIC_TRACING,"CC-118") {
                    self.tracker_opened=None;
                    self.tracker_size=Some(size);
                    self.tracker_drag=Some((point,size));
                }
            }
            TrackerMove(point) => {
                if let Some((anchor,size))=self.tracker_drag {
                    // Project onto the bottom-left diagonal. One scale
                    // keeps both dimensions proportional even with hand jitter.
                    let distance=(anchor.x-point.x)*size.width+(point.y-anchor.y)*size.height;
                    let diagonal=size.width*size.width+size.height*size.height;
                    let scale=(1.+distance/diagonal.max(1.)).max(0.01);
                    self.tracker_size=Some(Size::new(size.width*scale,size.height*scale));
                }
            }
            TrackerRelease => self.tracker_drag=None,
            MediaResizeStart => {
                if self.appearance.ready && !self.appearance.saving && self.browser.popup.is_none() {
                    self.browser.resize = Some(0);
                }
            }
            MediaResizeMove(x) => {
                if self.browser.resize.is_some() && x.is_finite() {
                    let zoom = self.ui_scale() as f32;
                    let area = ui::layout(self, Size::new(self.window_size.width / zoom,
                        (self.window_size.height / zoom - 32.).max(1.)));
                    self.browser.resize = Some((x - area.media_left).clamp(220., area.media_limit).round() as u16);
                }
            }
            DividerStart => {
                if self.appearance.ready && !self.appearance.saving {
                    self.divider_drag = Some(0);
                }
            }
            DividerMove(y) => {
                if self.divider_drag.is_some() && y.is_finite() {
                    let zoom = self.ui_scale() as f32;
                    let area = ui::layout(self, Size::new(self.window_size.width / zoom,
                        (self.window_size.height / zoom - 32.).max(1.)));
                    if self.panel==Panel::Action(ACOUSTIC_TRACING,"CC-118") {
                        self.tracker_opened=None;
                        self.tracker_size=Some(Size::new(area.tools_w,0.));
                    }
                    let (min, max) = area.divider_bounds;
                    if min <= max {
                        self.divider_drag = Some((y + area.row_gap * 0.5).clamp(min, max).round() as u16);
                    }
                }
            }
            DividerEnd | MediaResizeEnd => {
                let media = self.browser.resize.take();
                if let Some(y) = media.or_else(|| self.divider_drag.take()).filter(|y| *y > 0) {
                    let mut prefs = self.appearance.active;
                    let profile = [1024., 1600.].partition_point(|w| *w <= self.window_size.width);
                    if media.is_some() {
                        prefs.media_widths[profile] = Some(y);
                        prefs.default_media_width = Some(y);
                        self.appearance.active.default_media_width = prefs.default_media_width;
                        self.appearance.draft.default_media_width = prefs.default_media_width;
                        self.appearance.active.media_widths = prefs.media_widths;
                        self.appearance.draft.media_widths = prefs.media_widths;
                    } else {
                        prefs.dividers[profile] = Some(y);
                    }
                    self.appearance.saving = true;
                    return Task::perform(async move {
                        tokio::task::spawn_blocking(move || prefs.save().map(|_| prefs)).await
                            .unwrap_or_else(|_| Err("Could not save workspace layout.".into()))
                    }, |r| Appearance(accessibility::Action::LayoutSaved(r)));
                }
            }
            MediaScroll(row) => self.media_row = row,
            Rail(i) => {
                if i>=ui::RAIL.len() {return Task::none();}
                self.media_row = 0;
                self.media_drawer =
                    i == 0 && !ui::media_docked(self) && (!self.media_drawer || self.rail != 0);
                self.tools_drawer = false;
                self.rail = i;
                self.file = false;
                self.search.clear();
                self.library = false;
                if i > 0 {
                    self.show(Panel::Action(ui::RAIL[i], ui::TICKETS[i]));
                }
                return ui::show_controls();
            }
            Library(b) => {
                let reset=iced::widget::scrollable::snap_to(iced::widget::scrollable::Id::new("asset-cards"),
                    iced::widget::scrollable::RelativeOffset::START);
                self.media_row = 0;
                self.library = b;
                self.search.clear();
                if b && !self.library_loaded.is_some_and(|(key, at)|
                    Some(key) == self.session.project && at.elapsed() < Duration::from_secs(30))
                    && !self.library_owner.as_ref().is_some_and(|owner|
                        owner.project.zip(owner.revision) == self.session.project)
                {
                    return Task::batch([reset,self.dispatch(LibraryRefresh(false))]);
                }
                return reset;
            }
            LibraryRefresh(add) => {
                // CC-51.04 / CC-182. Keep the live editor fully responsive.
                // Only a committed project and source ID can index media;
                // stored paths never authorize reading an original.
                let Some(project) = self.session.project else {
                    self.library_note = "Save a project before opening its local library.".into();
                    return Task::none();
                };
                let Some(path) = self.session.file.clone() else {
                    self.library_note = "Open a saved project first.".into();
                    return Task::none();
                };
                let selected = if add {
                    self.session.selected
                        .and_then(|i| self.session.items.get(i))
                        .and_then(|asset| asset.source_id)
                } else { None };
                if add && selected.is_none() {
                    self.library_note = "Select a saved project asset before adding it.".into();
                    return Task::none();
                }
                if let Some(owner) = self.library_owner.take() {
                    owner.cancelled.store(true, Ordering::Release);
                }
                let owner = std::sync::Arc::new(creator_contracts::TaskContext {
                    project: Some(project.0), revision: Some(project.1),
                    ..Default::default()
                });
                self.library_owner = Some(owner.clone());
                self.library_writing = add;
                self.library_loaded = None;
                self.library_epoch = self.library_epoch.wrapping_add(1);
                let epoch = self.library_epoch;
                let workspace = self.session.workspace.clone();
                let approved = self.session.approved.clone();
                self.library_note = if add { "Adding selected media…" } else { "Opening local library…" }.into();
                return Task::perform(async move {
                    tokio::task::spawn_blocking(move || -> Result<Vec<LibraryCard>, String> {
                        let _workspace = workspace;
                        use creator_contracts::domain::{ProjectCommand, RelinkState};
                        use creator_studio::cc_182::{self as catalog, LibraryAction, Collection, LibraryResult};
                        use std::sync::atomic::Ordering;
                        if owner.cancelled.load(Ordering::Acquire) {
                            return Err("Library request cancelled.".into());
                        }
                        let library_path = creator_resources::Settings::path()?
                            .with_file_name("nexyra-local-library.sqlite");
                        // An empty library needs no second project read.
                        if !add && !library_path.try_exists().map_err(|_| "Cannot inspect the local library.")? {
                            return Ok(Vec::new());
                        }
                        let stored = creator_storage::cc_032::save_transactional_snapshot(
                            owner.as_ref(), ProjectCommand::Open, &path,
                        ).map_err(|_| "The project is no longer at this revision.")?;
                        if stored.project.revision.0 != project.1 ||
                            stored.project.project_id != project.0.to_string() {
                            return Err("The project changed. Open its library again.".into());
                        }
                        if let Some(id) = selected {
                            let media = stored.project.media.iter()
                                .find(|media| media.id.0 == id)
                                .ok_or("The selected source is not in this project.")?;
                            let mut library_media = media.clone();
                            if _workspace.as_ref().is_some_and(|workspace|
                                media.original.path.starts_with(workspace.path()))
                            {
                                // CC-36 / CC-182.01, .06–07. A reusable-library
                                // entry must outlive the packet workspace. Only
                                // explicit Add preserves this verified original;
                                // browsing never copies or grants access to media.
                                use sha2::{Digest as _, Sha256};
                                use std::{fs, io::{Read, Write}, path::{Component, Path}};
                                if approved.get(&media.original.path)
                                    != Some(&(media.original.sha256, media.original.bytes))
                                {
                                    return Err("Import or locate this original before adding it to the library.".into());
                                }
                                let check = || -> Result<(), String> {
                                    if owner.cancelled.load(Ordering::Acquire) {
                                        Err("Library request cancelled.".into())
                                    } else { Ok(()) }
                                };
                                let directory = |path: &Path| -> Result<fs::Metadata, String> {
                                    if !path.is_absolute() || path.components().any(|part|
                                        matches!(part, Component::ParentDir | Component::CurDir))
                                    {
                                        return Err("The library media directory is unsafe.".into());
                                    }
                                    for ancestor in path.ancestors().filter(|part| !part.as_os_str().is_empty()) {
                                        check()?;
                                        let metadata = ancestor.symlink_metadata()
                                            .map_err(|_| "Cannot inspect the library media directory.")?;
                                        if !metadata.is_dir() || metadata.is_symlink() {
                                            return Err("Linked library media directories are not supported.".into());
                                        }
                                        #[cfg(windows)]
                                        {
                                            use std::os::windows::fs::MetadataExt;
                                            if metadata.file_attributes() & 0x400 != 0 {
                                                return Err("Redirected library media directories are not supported.".into());
                                            }
                                        }
                                    }
                                    path.symlink_metadata().map_err(|_| "Cannot inspect the library media directory.".into())
                                };
                                let same = |before: &fs::Metadata, after: &fs::Metadata| {
                                    if before.is_file() != after.is_file() || before.len() != after.len()
                                        || before.modified().ok() != after.modified().ok()
                                    { return false; }
                                    #[cfg(unix)]
                                    {
                                        use std::os::unix::fs::MetadataExt;
                                        if before.dev() != after.dev() || before.ino() != after.ino()
                                            || before.ctime() != after.ctime() || before.ctime_nsec() != after.ctime_nsec()
                                        { return false; }
                                    }
                                    #[cfg(windows)]
                                    {
                                        use std::os::windows::fs::MetadataExt;
                                        if before.creation_time() != after.creation_time()
                                            || (before.file_attributes() | after.file_attributes()) & 0x400 != 0
                                        { return false; }
                                    }
                                    true
                                };
                                let stream = |source: &Path, consume: &mut dyn FnMut(&[u8]) -> Result<(), String>| -> Result<(), String> {
                                    check()?;
                                    directory(source.parent().ok_or("The library source has no directory.")?)?;
                                    let before = source.symlink_metadata().map_err(|_| "Cannot inspect the library source.")?;
                                    if !before.is_file() || before.len() != media.original.bytes {
                                        return Err("The library source changed or is unavailable.".into());
                                    }
                                    #[cfg(unix)]
                                    {
                                        use std::os::unix::fs::MetadataExt;
                                        if before.nlink() != 1 {
                                            return Err("Linked library media files are not supported.".into());
                                        }
                                    }
                                    let mut options = fs::OpenOptions::new();
                                    options.read(true);
                                    #[cfg(unix)]
                                    {
                                        use std::os::unix::fs::OpenOptionsExt;
                                        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
                                    }
                                    #[cfg(windows)]
                                    {
                                        use std::os::windows::fs::OpenOptionsExt;
                                        options.custom_flags(0x0020_0000);
                                    }
                                    let mut input = options.open(source).map_err(|_| "Cannot read the library source.")?;
                                    if !same(&before, &input.metadata().map_err(|_| "Cannot inspect the library source.")?) {
                                        return Err("The library source changed while opening.".into());
                                    }
                                    let mut buffer = [0u8; 65_536];
                                    let mut remaining = media.original.bytes;
                                    let mut digest = Sha256::new();
                                    while remaining != 0 {
                                        check()?;
                                        let length = remaining.min(buffer.len() as u64) as usize;
                                        input.read_exact(&mut buffer[..length]).map_err(|_| "Cannot read the complete library source.")?;
                                        digest.update(&buffer[..length]);
                                        consume(&buffer[..length])?;
                                        remaining -= length as u64;
                                    }
                                    if digest.finalize()[..] != media.original.sha256
                                        || !same(&before, &input.metadata().map_err(|_| "Cannot inspect the library source.")?)
                                        || !same(&before, &source.symlink_metadata().map_err(|_| "The library source disappeared.")?)
                                    {
                                        return Err("The library source changed. Nothing was indexed.".into());
                                    }
                                    check()
                                };
                                let folder = library_path.with_file_name("nexyra-local-library-media");
                                directory(folder.parent().ok_or("The library directory is unavailable.")?)?;
                                let mut directories = fs::DirBuilder::new();
                                #[cfg(unix)]
                                {
                                    use std::os::unix::fs::DirBuilderExt;
                                    directories.mode(0o700);
                                }
                                match directories.create(&folder) {
                                    Ok(()) => (),
                                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => (),
                                    Err(_) => return Err("Cannot create the library media directory.".into()),
                                }
                                let before = directory(&folder)?;
                                let filename = media.original.sha256.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
                                let destination = folder.join(filename);
                                match destination.symlink_metadata() {
                                    Ok(_) => stream(&destination, &mut |_| Ok(()))?,
                                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                                        let mut staged = tempfile::NamedTempFile::new_in(&folder)
                                            .map_err(|_| "Cannot stage the library original. Check free space.")?;
                                        stream(&media.original.path, &mut |bytes|
                                            staged.write_all(bytes).map_err(|_| "Cannot preserve the library original. Check free space.".into()))?;
                                        staged.as_file().sync_all().map_err(|_| "Cannot flush the library original.")?;
                                        stream(staged.path(), &mut |_| Ok(()))?;
                                        let after = directory(&folder)?;
                                        #[cfg(unix)]
                                        {
                                            use std::os::unix::fs::MetadataExt;
                                            if before.dev() != after.dev() || before.ino() != after.ino() {
                                                return Err("The library media directory changed. Nothing was indexed.".into());
                                            }
                                        }
                                        #[cfg(windows)]
                                        {
                                            use std::os::windows::fs::MetadataExt;
                                            if before.creation_time() != after.creation_time() {
                                                return Err("The library media directory changed. Nothing was indexed.".into());
                                            }
                                        }
                                        check()?;
                                        match staged.persist_noclobber(&destination) {
                                            Ok(file) => drop(file),
                                            Err(error) if error.error.kind() == std::io::ErrorKind::AlreadyExists => {
                                                stream(&destination, &mut |_| Ok(()))?;
                                            }
                                            Err(_) => return Err("Cannot publish the library original. Nothing was indexed.".into()),
                                        }
                                        #[cfg(unix)]
                                        {
                                            fs::File::open(&folder).and_then(|directory| directory.sync_all())
                                                .and_then(|_| fs::File::open(folder.parent().unwrap()).and_then(|directory| directory.sync_all()))
                                                .map_err(|_| "Cannot synchronize the library media directory. Retry adding the source.")?;
                                        }
                                    }
                                    Err(_) => return Err("Cannot inspect the library media destination.".into()),
                                }
                                library_media.original.path = destination;
                            }
                            let generation = if library_path.exists() {
                                match catalog::group_alternate_takes(
                                    owner.as_ref(), &library_path, &stored.project,
                                    LibraryAction::Browse(Collection::Library),
                                ) {
                                    Ok(LibraryResult::View(g, _)) => g,
                                    _ => return Err("Cannot inspect the local library.".into()),
                                }
                            } else { 0 };
                            let organization = catalog::Organization::default();
                            let changes = [catalog::Change::Index(&library_media, &organization)];
                            catalog::group_alternate_takes(
                                owner.as_ref(), &library_path, &stored.project,
                                LibraryAction::Organize { expected: generation, changes: &changes },
                            ).map_err(|_| "Cannot add this source to the library.")?;
                        }
                        let result = catalog::group_alternate_takes(
                            owner.as_ref(), &library_path, &stored.project,
                            LibraryAction::Browse(Collection::Library),
                        ).map_err(|_| "Cannot open the local media library.")?;
                        let LibraryResult::View(_, view) = result else {
                            return Err("Unexpected local library response.".into());
                        };
                        let mut cards = Vec::with_capacity(view.items.len());
                        for item in view.items {
                            if owner.cancelled.load(Ordering::Acquire) {
                                return Err("Library request cancelled.".into());
                            }
                            let state = match item.state {
                                RelinkState::Ready | RelinkState::Matched => "Available",
                                RelinkState::Missing => "Missing original",
                                RelinkState::Changed => "Original changed",
                                RelinkState::Inaccessible => "Original inaccessible",
                                RelinkState::Ambiguous => "Needs review",
                            };
                            cards.push(LibraryCard {
                                path: item.path.clone(),
                                source_id: item.id.0,
                                title: item.label.unwrap_or_else(|| item.path.file_name().unwrap_or_default()
                                    .to_string_lossy().into_owned()),
                                summary: item.summary,
                                state,
                                favorite: item.organization.favorite,
                            });
                        }
                        Ok(cards)
                    }).await.map_err(|_| "Local library worker failed.".to_owned())?
                }, move |result| LibraryReady(epoch, Some(project), result));
            }
            LibraryReady(epoch, expected, result) => {
                if epoch != self.library_epoch { return Task::none(); }
                self.library_owner = None;
                self.library_writing = false;
                if self.session.project != expected { return Task::none(); }
                match result {
                    Ok(cards) => {
                        self.library_loaded = expected.map(|key| (key, Instant::now()));
                        self.library_note = if cards.is_empty() {
                            "No library assets yet. Add an imported project asset to begin.".into()
                        } else { String::new() };
                        self.library_cards = std::sync::Arc::new(cards);
                    }
                    Err(reason) => self.library_note = reason,
                }
            }
            Show(Panel::Record) if !self.recorder.allowed[3] => {
                self.file = false;
                self.menu = None;
                if self.recorder.access_configured {
                    let open = self.dispatch(Performance(performance::Msg::Open));
                    return Task::batch([open, self.record_action(recording::Action::Security)]);
                }
                return self.record_action(recording::Action::Access(3, true));
            }
            Show(p) => {
                if p==Panel::Action("Focus here","CC-92") && !self.viewer.sequence && self.session.splices.is_some(){
                    self.show(p);
                    self.info="Select a video or image range on the timeline.".into();
                    return Task::batch([ui::show_controls(),self.dispatch(Sequence)]);
                }
                if p==Panel::Action("Shot suggestions","CC-142") {self.perf.shot_time=None;}
                if p==Panel::Action("Transitions","CC-89") {
                    self.transition_style=None;
                    self.viewer.audition=None;
                    // A source preview has its own clock. Return to the authored
                    // timeline before accepting a transition range.
                    if !self.viewer.sequence && self.session.splices.is_some() {
                        self.show(p);
                        self.info="Select a cut on Graphics, Video or the ruler.".into();
                        return Task::batch([ui::show_controls(),self.dispatch(Sequence)]);
                    }
                }
                if p == Panel::Action("Overwrite","CC-83") {
                    self.viewer.range_fields[2..].fill(None);
                }
                if p == Panel::Action("Combine", "CC-119") {
                    self.layers.clear();
                    if let Some((_,_,mask)) = self.viewer.range {
                        for &(id,_,role) in self.session.rows.iter() {
                            let lane = match role { "Video" => 1, "Graphics" => 4, _ => 2 };
                            if mask == 7 || (mask & lane != 0 && id.saturating_sub(2) == u64::from(self.viewer.range_track)) {
                                self.layers.insert(id);
                            }
                        }
                    }
                }
                self.show(p);
                if p==Panel::Action(ACOUSTIC_TRACING,"CC-118") && self.panel==p {
                    let mut track=self.viewer.range.filter(|r|r.2==2).map_or(self.audio_target, |_|self.viewer.range_track);
                    if let Some(pieces)=self.session.splices.as_ref() {
                        if !pieces.iter().any(|p|p.lanes&2!=0 && p.track.unwrap_or_default()==track) {
                            track=pieces.iter().find(|p|p.lanes&2!=0).and_then(|p|p.track).unwrap_or(0);
                        }
                    }else{track=0;}
                    return Task::batch([ui::show_controls(),self.dispatch(ListenScope{track,whole:self.viewer.range.is_none(),play:false,proxy:None})]);
                }
                if p == Panel::Record && self.panel == p {
                    return Task::batch([ui::show_controls(), self.record_action(recording::Action::Refresh)]);
                }
                if p == Panel::Export && self.panel == Panel::Export {
                    return Task::batch([ui::show_controls(), self.export_action(export::Msg::Open)]);
                }
                if p != Panel::Hidden {
                    return ui::show_controls();
                }
            }
            Back | Cancel if self.media_drawer && !ui::media_docked(self) => {
                self.media_drawer = false
            }
            Back | Cancel if self.viewer.fullscreen => return self.update(ViewerFullscreen),
            // CC-08 / CC-55. Escape dismisses overlays first. At the editor
            // root it restores the resizable window without changing tools.
            Back if self.parents.is_empty()
                && (self.panel == Panel::Hidden
                    || (self.panel == Panel::Tools && !self.tools_drawer)) =>
            {
                // Keyboard and pointer restoration use the same bounded size.
                if self.fullscreen_titlebar.active {
                    return self.update(TitlebarRestore);
                }
            }
            Back | Cancel | Close => {
                if matches!(message, Close) {
                    self.show(Panel::Hidden);
                } else {
                    self.panel = self.parents.pop().unwrap_or(Panel::Hidden);
                    self.tools_drawer = self.panel != Panel::Hidden;
                }
                if self.panel == Panel::Chooser && !self.viewer.playing
                    && self.viewer.duration.is_some_and(|n| n > 0)
                {
                    return iced::widget::text_input::focus("timeline-position");
                }
                if ui::media_docked(self) {
                    return iced::widget::text_input::focus("media-search");
                }
            }
            Mode(value) => {
                self.pan = value;
                self.viewer.drag = None;
            }
            // CC-52.01–05 / CC-55. Every source inspection action uses the
            // same bounds, clock and grant regardless of the input device.
            ViewerFullscreen if self.viewer.fullscreen || self.session.selected.is_some() => {
                self.viewer.fullscreen = !self.viewer.fullscreen;
                self.viewer.drag = None;
                if self.viewer.fullscreen {
                    return window::get_oldest().and_then(|id| {
                        window::get_mode(id).then(move |mode| Task::done(ViewerMode(id, mode)))
                    });
                }
                if let Some((id, mode)) = self.viewer.restore.take() {
                    return window::change_mode(id, mode)
                        .chain(Task::done(TitlebarMode(mode)));
                }
            }
            ViewerMode(id, mode) if self.viewer.fullscreen => {
                self.viewer.restore = Some((id, mode));
                self.fullscreen_titlebar.active = true;
                return window::change_mode(id, window::Mode::Fullscreen);
            }
            ViewerMode(..) | ViewerFullscreen => (),
            MonitorHover(over) => {
                let v = &mut self.viewer;
                if v.hovering == over { return Task::none(); }
                if !over { v.options = None; v.volume_open = false; }
                v.hovering = over;
                if self.modal.reduced {
                    v.controls_alpha = if over { 1. } else { 0. };
                    v.controls_fade = None;
                } else {
                    // CC-58.02. Redirect the running spring without resetting
                    // its velocity. Only alpha changes, never viewer bounds.
                    use creator_contracts::domain::{MotionCurve, MotionSample, Point};
                    let now = Instant::now();
                    let key = |opacity| MotionSample {
                        offset: Point { x: 0., y: 0. }, scale: 1., opacity,
                    };
                    let alpha = v.controls_alpha;
                    let (start, curve) = v.controls_fade.get_or_insert_with(|| (now,
                        MotionCurve { keys: vec![(Duration::ZERO, key(alpha))] }));
                    if curve.keys.len() >= 64 {
                        *start = now;
                        curve.keys.clear();
                        curve.keys.push((Duration::ZERO, key(alpha)));
                    }
                    curve.keys.push((now.duration_since(*start), key(if over { 1. } else { 0. })));
                }
            }
            MonitorOptions(menu) => {
                let v = &mut self.viewer;
                v.volume_open = false;
                v.speed_input.clear();
                v.options = (v.options != Some(menu)).then_some(menu);
            }
            WaitsReady(ctx, track, revision, result) => {
                if self.wait_context.as_ref().is_some_and(|(_, current)| std::sync::Arc::ptr_eq(current, &ctx)) {
                    self.wait_context = None;
                    if revision == self.media_revision {
                        match result {
                            Ok(waits) => {
                                self.info = if waits.is_empty() { "No quiet, still waits found.".into() }
                                    else { format!("{} possible waits. Review them under Speed.", waits.len()) };
                                self.viewer.waits = Some((track, revision, waits));
                            }
                            Err(reason) => self.info = reason,
                        }
                    }
                }
            }
            CancelWaitScan => {
                if let Some((_,ctx)) = self.wait_context.take() {
                    ctx.cancelled.store(true, std::sync::atomic::Ordering::Release);
                    self.info = "Wait scan cancelled.".into();
                }
            }
            SkipWait => {
                if let Some((_,revision,waits)) = &mut self.viewer.waits && *revision == self.media_revision {
                    waits.pop();
                    self.info = "Wait retained at its current speed.".into();
                }
            }
            SpeedInput(value) => {
                if value.len() <= 8 { self.viewer.speed_input = value; }
            }
            PreviewBackdrop(gray) => {
                self.preview_backdrop = gray;
                self.viewer.options = None;
            }
            StudioRate(rate) => {
                if !self.scene.studio || self.scene.movie.is_none() || !(250..=4000).contains(&rate) {
                    return Task::none();
                }
                let v = &mut self.viewer;
                v.options = None;
                if rate == v.studio_rate.unwrap_or(1000) { return Task::none(); }
                v.studio_rate = Some(rate);
                if v.playing {
                    v.playing = false;
                    return self.dispatch(PlayPause);
                }
            }
            PreviewQuality(height) => {
                self.viewer.options = None;
                if self.preview_height == height { return Task::none(); }
                self.preview_height = height;
                let v = &mut self.viewer;
                v.scrub = None;
                if v.playing {
                    v.playing = false;
                    return self.dispatch(PlayPause);
                }
                let tick = v.position;
                let layer = self.selected_layer.take();
                let task = self.dispatch(Scrub(tick));
                self.selected_layer = layer;
                return task;
            }
            VolumePanel => {
                self.viewer.options = None;
                self.viewer.volume_open = !self.viewer.volume_open;
            }
            Volume(value) => self.volume.store(value.min(100), Ordering::Release),
            ShotSensitivity(level) => {
                self.perf.sensitivity=Some(level.min(100));
                self.perf.shot_time=None;
            }
            ShotTime(time,tick) => {
                self.perf.shot_time=Some(time);
                return self.dispatch(Scrub(tick));
            }
            ShotDecision(id,time,approved,revision) => {
                if self.busy || self.media_revision!=revision || !self.session.items.iter().any(|a|a.identity.is_some_and(|v|v.0==id))
                    || !self.perf.shots.get(&id).is_some_and(|v|v.binary_search_by_key(&time,|s|s.0).is_ok()) {
                    return Task::none();
                }
                let mut s=self.session.clone();
                let decisions=std::sync::Arc::make_mut(&mut s.shots);
                match decisions.binary_search_by_key(&(id,time),|s|(s.0,s.1)) {
                    Ok(i) if decisions[i].2==approved=>return Task::none(),
                    Ok(i)=>decisions[i].2=approved,
                    Err(i)=>decisions.insert(i,(id,time,approved)),
                }
                return self.begin(Job::Splices(s,Vec::new(),None,Vec::new()));
            }
            PointerScrub(tick) => {
                let end=self.viewer.duration.unwrap_or(0);
                if (self.viewer.sequence || self.session.splices.is_none()) && self.time_dilation>end
                    && (end..=self.time_dilation).contains(&tick) {
                    let pause=if self.viewer.playing {self.dispatch(PlayPause)} else {Task::none()};
                    self.viewer.resume_after_scrub=false;
                    self.viewer.edit_cursor=Some(tick);
                    return pause
                }
                self.viewer.resume_after_scrub |= self.viewer.playing;
                return self.dispatch(Scrub(tick));
            }
            ReleaseScrub => {
                if std::mem::take(&mut self.viewer.resume_after_scrub)
                    && !self.viewer.playing && !self.viewer.closed
                {
                    // The latest cursor already owns the requested tick. Play cancels
                    // a pending picture and opens fresh audio at that same position.
                    return self.dispatch(PlayPause);
                }
                // Retire a distant cold seek when a paused drag has settled.
                // Nearby forward samples can still use the active decoder queue.
                let v = &mut self.viewer;
                if let Some(active) = v.scrub
                    && (v.position < active || v.position - active >= 79 * 800)
                {
                    let tick = v.position;
                    v.scrub = None;
                    return self.dispatch(Scrub(tick));
                }
            }
            StopViewer => return self.dispatch(Scrub(self.viewer.start)),
            CloseViewer => {
                if let Some(active) = self.viewer.owner.take() {
                    active.cancelled.store(true, Ordering::Release);
                }
                self.viewer.closed = true;
                self.viewer.picture = None;
                self.viewer.playing = false;
                self.viewer.volume_open = false;
                self.viewer.scrub = None;
                self.viewer.status = None;
                if self.viewer.fullscreen {
                    return self.dispatch(ViewerFullscreen);
                }
            }
            Pulse => {
                if let Some(a)=&mut self.acoustic && a.zoom!=a.zoom_target {
                    let now=Instant::now();
                    let step=1.-(-now.duration_since(a.zoom_tick).as_secs_f32()/0.060).exp();
                    a.zoom_tick=now;
                    let old=a.zoom;
                    a.zoom=if self.modal.reduced || (a.zoom_target-old).abs()<0.001 {
                        a.zoom_target
                    } else {old+(a.zoom_target-old)*step};
                    let shift=old.recip()-a.zoom.recip();
                    let limit=(1.-a.zoom.recip()).max(0.);
                    a.zoom_origin.x=(a.zoom_origin.x+a.zoom_focus.x*shift).clamp(0.,limit);
                    // Only time zooms. All source lanes remain in view.
                }
                if self.tracker_opened.is_some_and(|t|t.elapsed()>=ui::TRACKER_GROW) {
                    self.tracker_opened=None;
                }
                // Capture only after the destination has actually painted, including
                // scroll offsets and the File/Help flyout. No screenshot is saved.
                if let Some(spot) = &mut self.spotlight && !spot.capturing
                    && let Some(rect) = spot.bounds.get()
                {
                    spot.capturing = true;
                    let size = spot.window.get();
                    let owner = spot.start;
                    return window::get_oldest().then(move |id| {
                        let Some(id) = id else { return Task::done(GuideReady(owner, None)); };
                        window::screenshot(id).then(move |shot| Task::stream(iced::stream::channel(2, move |mut tx| async move {
                            use iced::futures::SinkExt;
                            let mut first = tx.clone();
                            let result = tokio::task::spawn_blocking(move || {
                                use iced::widget::image::Handle;
                                let (w, h) = (shot.size.width, shot.size.height);
                                if w == 0 || h == 0 || u64::from(w) * u64::from(h) > 33_554_432
                                    || size.width < 1. || size.height < 1. { return None; }
                                let rect = rect.intersection(&iced::Rectangle::with_size(size))?;
                                let sx = w as f32 / size.width;
                                let sy = h as f32 / size.height;
                                let pixels = image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(w, h, shot.bytes)?;
                                let x = (rect.x * sx).round() as u32;
                                let y = (rect.y * sy).round() as u32;
                                let cw = ((rect.width * sx).round() as u32).min(w.saturating_sub(x));
                                let ch = ((rect.height * sy).round() as u32).min(h.saturating_sub(y));
                                if cw == 0 || ch == 0 { return None; }
                                let crop = image::imageops::crop_imm(&pixels, x, y, cw, ch).to_image();
                                let item = Handle::from_rgba(cw, ch, crop.into_raw());
                                let smooth = |t: f32| { let t = t.clamp(0., 1.); t * t * (3. - 2. * t) };
                                // CC-55. Match the horizontal blueAqua gradient in
                                // assets/brand/concept-04/nexyra-mark.svg. Alpha
                                // depends only on distance from the control.
                                let width = (rect.width.ceil() as u32 + 28) * 2;
                                let height = (rect.height.ceil() as u32 + 28) * 2;
                                let colors: Vec<[u8; 3]> = (0..width).map(|x| {
                                    let u = x as f32 / (width - 1) as f32;
                                    let (a, b, fraction) = if u <= 0.43 {
                                        ([0x16, 0x50, 0xff], [0x0d, 0x85, 0xff], u / 0.43)
                                    } else {
                                        ([0x0d, 0x85, 0xff], [0x02, 0xd2, 0xe8], (u - 0.43) / 0.57)
                                    };
                                    std::array::from_fn(|i| (a[i] as f32 * (1. - fraction)
                                        + b[i] as f32 * fraction).round() as u8)
                                }).collect();
                                let mut rgba = Vec::with_capacity((width * height * 4) as usize);
                                for y in 0..height {
                                    let dy = (y as f32 + 0.5 - height as f32 * 0.5).abs() * 0.5 - rect.height * 0.5;
                                    for (x, &[r, g, b]) in colors.iter().enumerate() {
                                        let dx = (x as f32 + 0.5 - width as f32 * 0.5).abs() * 0.5 - rect.width * 0.5;
                                        let d = ((dx + 3.).max(0.).powi(2) + (dy + 3.).max(0.).powi(2)).sqrt() - 3.;
                                        let t = (d / 14.).clamp(0., 1.);
                                        let alpha = smooth(1. - (2. * t - 1.).abs());
                                        rgba.extend([r, g, b, (255. * alpha) as u8]);
                                    }
                                }
                                let halo = Handle::from_rgba(width, height, rgba);
                                // Send the sharp crop and halo before the full-window
                                // reduction. Both replies share this click's identity.
                                first.try_send(GuideReady(owner, Some(ui::GuideFrame {
                                    rect, item, halo, shown: Instant::now(), background: None,
                                }))).ok()?;
                                // CC-55 / CC-58. Bound the blur like the modal backdrop.
                                // A circular opening surrounds the sharp rectangular crop.
                                let ratio = (480. / w.max(h) as f32).min(1.);
                                let small = image::imageops::thumbnail(&pixels,
                                    (w as f32 * ratio).round().max(1.) as u32,
                                    (h as f32 * ratio).round().max(1.) as u32);
                                let mut blurred = image::imageops::blur(&small, 1.95);
                                let (bw, bh) = blurred.dimensions();
                                let radius = rect.width.hypot(rect.height) * 0.5 + 75.;
                                for (x, y, pixel) in blurred.enumerate_pixels_mut() {
                                    let dx = (x as f32 + 0.5) * size.width / bw as f32 - rect.center_x();
                                    let dy = (y as f32 + 0.5) * size.height / bh as f32 - rect.center_y();
                                    let dim = 1. - 0.5 * smooth(((dx * dx + dy * dy).sqrt() - radius) / 25.);
                                    for channel in &mut pixel.0[..3] {
                                        *channel = (f32::from(*channel) * dim).round() as u8;
                                    }
                                    pixel.0[3] = 255;
                                }
                                let background = Handle::from_rgba(bw, bh, blurred.into_raw());
                                Some(GuideBackdrop(owner, background))
                            }).await.ok().flatten();
                            let _ = tx.send(result.unwrap_or(GuideReady(owner, None))).await;
                        })))
                    });
                }
                if let Some((started, curve)) = &self.viewer.controls_fade {
                    let target = if self.viewer.hovering { 1. } else { 0. };
                    self.viewer.controls_alpha = creator_ui::cc_058::sample_liquid_motion(
                        &Default::default(), curve, started.elapsed(), self.modal.reduced,
                    ).map_or(target, |sample| sample.opacity);
                    if self.viewer.controls_alpha == target { self.viewer.controls_fade = None; }
                }
                if let Some((started, curve)) = &self.track_motion {
                    let goal = self.track_goal;
                    let row = creator_ui::cc_058::sample_liquid_motion(
                        &Default::default(), curve, started.elapsed(), self.modal.reduced,
                    ).map_or(goal, |sample| sample.offset.y);
                    // Do not overshoot a row or change the timeline clock.
                    self.track_scroll = row.clamp(self.track_scroll.min(goal), self.track_scroll.max(goal));
                    if self.track_scroll == goal { self.track_motion = None; }
                }
                if let Some((index, started, _)) = self.pulse {
                    use creator_contracts::domain::{MotionCurve, MotionSample, Point};
                    let key = |y| MotionSample {
                        offset: Point { x: 0., y },
                        scale: 1.,
                        opacity: 1.,
                    };
                    let elapsed = started.elapsed();
                    let curve = MotionCurve {
                        keys: vec![(Duration::ZERO, key(1.)), (Duration::ZERO, key(0.))],
                    };
                    let pressure = creator_ui::cc_058::sample_liquid_motion(
                        &Default::default(),
                        &curve,
                        elapsed,
                        self.modal.reduced,
                    )
                    .map_or(0., |s| s.offset.y);
                    self.pulse = (elapsed.as_millis() < 260 && !self.modal.reduced)
                        .then_some((index, started, pressure));
                }
            }
            FrameRecipe(_) | Layout(..) | SaveDestination(_)=>{
                let save=if let SaveDestination(copy)=message {Some(copy)}else{None};
                use creator_contracts::domain::Splice;
                if self.busy || self.export.busy || self.recorder.commands.is_some(){return Task::none();}
                let mut session=self.session.clone();
                let asset = self.session.selected.and_then(|i| self.session.items.get(i))
                    .or_else(|| (self.session.items.len() == 1).then(|| &self.session.items[0]));
                let raw = asset.and_then(|a| {
                    let lanes =
                        u8::from(a.width > 0) | (u8::from(a.streams.iter().any(|s| s.kind == "audio")) << 1);
                    if !a.inspected || lanes == 0 {
                        return None;
                    }
                    Some(Splice {
                        id: 1,
                        source: a.source_id.or_else(|| a.identity.map(|s| s.0))?,
                        start: 0,
                        offset: 0,
                        len: if a.duration_ms==0{240_000}else{i64::try_from(a.duration_ms).ok()?.checked_mul(48)?},
                        source_len: None,
                        paired_audio: None,
                        lanes:if a.duration_ms==0{4}else{lanes},
                        track: None,
                        gain: None, mix: None,
                    })
                });
                let action=if save.is_some(){
                    let (profile,_)=match self.export.configuration(){Ok(c)=>c,Err(e)=>{self.export.error=e;return Task::none();}};
                    let Some(video)=profile.video else{return Task::none()};
                    Layout([video.width,video.height],None,session.layouts_v1.size!=[video.width,video.height],None)
                }else{message};
                let (size,select,reflow,caption)=match action {
                    FrameRecipe(value)=>{
                        session.frame_recipe=value;
                        (None,None,false,None)
                    }
                    Layout(size,select,reflow,caption)=>(Some(size),select,reflow,caption),
                    _=>unreachable!(),
                };
                let destination = save.map(|copy| {
                    let values=&self.export;
                    (copy, creator_contracts::domain::DeliveryDraft{
                        fields:[
                            ("preset".into(),values.preset.to_string()),
                            ("container".into(),values.container.to_string()),
                            ("codec".into(),values.codec.to_string()),
                            ("width".into(),values.width.to_string()),
                            ("height".into(),values.height.to_string()),
                            ("fps".into(),values.fps.to_string()),
                            ("aspect".into(),values.aspect.to_string()),
                            ("rate_control".into(),values.rate_control.to_string()),
                            ("bitrate".into(),values.bitrate.to_string()),
                            ("quality".into(),values.quality.to_string()),
                            ("compression".into(),values.compression.to_string()),
                            ("audio".into(),values.audio.to_string()),
                            ("audio_rate".into(),values.audio_rate.to_string()),
                            ("audio_bitrate".into(),values.audio_bitrate.to_string()),
                            ("channels".into(),values.channels.to_string()),
                            ("audio_quality".into(),values.audio_quality.to_string()),
                            ("target_size".into(),values.target_size.to_string()),
                        ].into_iter().collect(),
                        match_recording:values.match_recording,
                    })
                });
                self.sequence_cursor=self.viewer.position;
                return self.begin(Job::Layout{session,raw,size,select,reflow,caption,destination});
            }
            ChapterTitle(title)=>self.viewer.chapter=title,
            Chapter(action,index)=>{
                if self.busy || self.closing {return Task::none()}
                let mut s=self.session.clone();
                let Some(cuts)=s.splices.as_deref() else{return Task::none()};
                let markers=std::sync::Arc::make_mut(&mut s.chapters);
                match action {
                    "copy"=>{
                        let mut text=String::new();
                        for c in markers {
                            let Some(t)=c.at else{self.info="Resolve missing chapter anchors first.".into();return Task::none()};
                            text.push_str(&format!("{:02}:{:02}:{:02}.{:03} {}\n",t/172800000,t/2880000%60,t/48000%60,t/48%1000,c.title));
                        }
                        self.info="Chapter list copied.".into();
                        return iced::clipboard::write(text)
                    }
                    "remove" if index<markers.len()=>{markers.remove(index);}
                    "fixed"|"follow"=>{
                        let t=self.viewer.position;
                        let title=self.viewer.chapter.trim().to_string();
                        if title.is_empty(){self.info="Enter a chapter name.".into();return Task::none()}
                        let source=if action=="fixed"{None}else{
                            let Some(p)=cuts.iter().find(|p|Some(p.id)==self.viewer.piece && t>=p.start && t<p.start+p.len)
                                else{self.info="Select a clip under the playhead.".into();return Task::none()};
                            let tick=p.offset+(i128::from(t-p.start)*i128::from(p.source_len.unwrap_or(p.len))/i128::from(p.len)) as i64;
                            Some((p.id,p.source,tick))
                        };
                        markers.push(creator_contracts::domain::Chapter{title,at:Some(t),source});
                    }
                    _=>return Task::none()
                }
                let cuts=cuts.clone();
                return self.begin(Job::Splices(s,cuts,None,vec![]))
            }
            Card(id,card,save)=>{
                if !save {self.scene.card=Some((id,card));return Task::none();}
                if self.busy || self.export.busy || self.recorder.commands.is_some(){return Task::none();}
                let mut session=self.session.clone();
                session.new_card=Some((id,card.clone()));
                let (at,end)=self.viewer.range.map_or((self.viewer.position,None),|(a,b,_)|(a,Some(b)));
                let (at,end)=if id.is_none() && matches!(card.kind.as_str(),"Intro"|"Ending"|"Chapter"){
                    session.placement_choice=Some(("insert",false));
                    let start=match card.kind.as_str(){
                        "Intro"=>0,
                        "Ending"=>session.splices.iter().flat_map(|s|s.iter()).map(|p|p.start+p.len).max().unwrap_or(0),
                        _=>at,
                    };
                    (start,Some(start+end.map_or(144000,|t|t-at)))
                }else{(at,end)};
                let row=if let Some(id)=id {
                    let Some(p)=session.splices.iter().flat_map(|s|s.iter()).find(|p|p.id==id && p.lanes==4 && session.poses.get(&id).is_some_and(|v|v.card.is_some()))else{return Task::none()};
                    p.track.unwrap_or_default()
                }else{
                    let used=session.splices.iter().flat_map(|s|s.iter()).filter(|p|p.lanes==4 && p.start<end.unwrap_or(at+240000) && p.start+p.len>at).map(|p|p.track.unwrap_or_default()).collect::<std::collections::BTreeSet<_>>();
                    if !used.contains(&0){0}else{
                        let row=session.audio_rows+2;
                        session.audio_rows+=1;
                        std::sync::Arc::make_mut(&mut session.track_types).insert(row,"Graphics".into());
                        row
                    }
                };
                self.scene.card=Some((id,card));
                return self.begin(Job::Layer(session,4,row,at,end,None));
            }
            PhaseDrag(id,i,ms)=>self.viewer.phase_drag=Some((id,self.media_revision,i,ms)),
            SoundLink(id,target)=>{
                if self.busy || self.export.busy || self.closing || self.recorder.commands.is_some(){return Task::none();}
                let mut session=self.session.clone();
                let Some(cuts)=session.splices.as_deref().cloned() else{return Task::none()};
                if !cuts.iter().any(|p|p.id==id && p.lanes==4){return Task::none();}
                let poses=std::sync::Arc::make_mut(&mut session.poses);
                if target.is_some() && poses.iter().any(|(&other,p)|other!=id && p.entrance_sound.map(|s|s.0)==target) {
                    self.info="This sound is already linked to another entrance.".into();return Task::none();
                }
                let Some(pose)=poses.get_mut(&id).filter(|p|!p.locked) else{return Task::none()};
                pose.entrance_sound=target.map(|id|(id,0));
                return self.begin(Job::Splices(session,cuts,None,Vec::new()));
            }
            AudioBus(track,role,clean) => {
                if self.busy || self.export.busy || self.closing || self.recorder.commands.is_some() {return Task::none();}
                let mut session=self.session.clone();
                let Some(cuts)=session.splices.as_ref() else{return Task::none()};
                if !cuts.iter().any(|p|p.lanes&2!=0 && p.track.unwrap_or_default()==track){return Task::none();}
                let value=(role,clean);
                if session.buses.get(&track)==Some(&value) {return Task::none();}
                std::sync::Arc::make_mut(&mut session.buses).insert(track,value);
                let cuts=cuts.as_ref().clone();
                return self.begin(Job::Splices(session,cuts,None,Vec::new()));
            }
            StemsDone(context, result) => {
                if self.stem_context.as_ref().is_some_and(|v| std::sync::Arc::ptr_eq(v, &context)) {
                    self.stem_context = None;
                    self.info = match result {
                        Ok(Change::Stems(path, credited)) => format!("Audio stems saved in {}{}", path.display(),
                            if credited { " · Includes asset-credits.txt" } else { "" }),
                        Ok(Change::Cancelled) => "Stem export cancelled.".into(),
                        Err(_) if context.cancelled.load(std::sync::atomic::Ordering::Acquire) => "Stem export cancelled.".into(),
                        Err(reason) => reason,
                        _ => "Stem export returned no files.".into(),
                    };
                }
            }
            CancelStems => {
                if let Some(context) = &self.stem_context {
                    context.cancelled.store(true, std::sync::atomic::Ordering::Release);
                }
            }
            ExportStems if self.stem_context.is_none() && !self.busy && !self.export.busy && !self.closing && self.recorder.commands.is_none() => {
                return self.begin(Job::Stems(self.session.clone()));
            }
            ExportStems=>(),
            CanvasEdit(id,key,n) => {
                if self.busy || self.export.busy || self.closing || self.recorder.commands.is_some(){return Task::none();}
                let mut session=self.session.clone();
                let Some(cuts)=session.splices.as_deref().cloned() else{return Task::none()};
                let Some(p)=cuts.iter().find(|p|p.id==id && p.lanes==4) else{return Task::none()};
                let (x,y,z)=session.scene_placements.get(&id).map_or((0.,0.,1.),|(_,x,y,z,_)|(*x as f32/100.,*y as f32/100.,*z as f32/100.));
                let aspect=session.items.iter().find(|a|a.source_id==Some(p.source)&&a.height>0).map_or(1.,|a|a.width as f32/a.height as f32*if session.layouts_v1.size[1]>0{session.layouts_v1.size[1] as f32/session.layouts_v1.size[0] as f32}else{9./16.});
                let (w,h)=(z*aspect.min(1.),z*aspect.recip().min(1.));
                let poses=std::sync::Arc::make_mut(&mut session.poses);
                let old=poses.get(&id).cloned().unwrap_or(creator_contracts::domain::CanvasPose{
                    rect:[0.5+x-w/2.,0.5+y-h/2.,w,h],z:p.track.unwrap_or_default() as i32,..Default::default()});
                if old.locked && key!="lock"{self.info="Unlock this overlay first.".into();return Task::none();}
                let mut pose=old.clone();
                let mut rect=old.rect;
                match key {
                    "motion"=>{pose.motion=None;pose.phase_locks=[false;2];pose.entrance_sound=None;}
                    "handle"=>{
                        let Some((target,rev,i,ms))=self.viewer.phase_drag.take() else{return Task::none()};
                        if target!=id || rev!=self.media_revision || pose.phase_locks[i]{return Task::none();}
                        if let Some(m)=pose.motion.as_mut(){m[3+i]=ms;}
                    }
                    "sound ms"=>if let Some((_,delay))=&mut pose.entrance_sound{*delay=delay.saturating_add(i64::from(n)*48);},
                    "phase lock"=>pose.phase_locks[n as usize]=!pose.phase_locks[n as usize],
                    "in ms" if pose.phase_locks[0]=>return Task::none(),
                    "out ms" if pose.phase_locks[1]=>return Task::none(),
                    "enter"|"during"|"exit"|"in ms"|"out ms"|"dx"|"dy"|"strength"|"speed"|"curve"=>{
                        let m=pose.motion.get_or_insert([0,0,0,400,400,-25,0,100,100,1]);
                        let (i,min,max)=match key {
                            "enter"=> (0,0,8),"during"=>(1,0,3),"exit"=>(2,0,4),
                            "in ms"=>(3,1,i64::MAX/48),"out ms"=>(4,1,i64::MAX/48),
                            "dx"=>(5,-300,300),"dy"=>(6,-300,300),"strength"=>(7,1,300),
                            "speed"=>(8,1,500),_=>(9,0,2)
                        };
                        let value=if i<3 || i==9 {i64::from(n)}else{m[i].saturating_add(n.into())};
                        m[i]=value.clamp(min,max);
                    }
                    "lock"=>pose.locked=!pose.locked,
                    "pin"=>pose.pinned=!pose.pinned,
                    "snap"=>pose.snap=!pose.snap,
                    "group"=>pose.group=if old.group==0 {1}else{0},
                    "x"=>rect[0]+=n as f32/100.,
                    "y"=>rect[1]+=n as f32/100.,
                    "zoom"=>{let s=(1.+n as f32/100.).clamp(0.05/rect[2].max(rect[3]),3./rect[2].max(rect[3]));
                        for i in 0..2 {rect[i]+=rect[i+2]*(1.-s)*0.5;rect[i+2]*=s;}},
                    "align"=>rect[0]=0.05+(0.9-rect[2])*(n+1) as f32/2.,
                    "center"=>rect[1]=(1.-rect[3])*0.5,
                    "angle"=>pose.degrees=(i32::from(pose.degrees)+n).clamp(-180,180) as i16,
                    "alpha"=>pose.transparency=(i32::from(pose.transparency)-n).clamp(0,100) as u8,
                    "blend"=>pose.blend=(pose.blend+1)%3,
                    "crop"=>{let i=(n.unsigned_abs()-1) as usize;if let Some(v)=pose.crop.get_mut(i){*v=(i32::from(*v)+5*n.signum()).clamp(0,45) as u8;}},
                    "reset"=>{rect=[(1.-w)/2.,(1.-h)/2.,w,h];pose.crop=[0;4];pose.degrees=0;pose.recording=None;}
                    "recover"=>{pose.recording=None;for i in 0..2 {rect[i]=(1.-rect[i+2])/2.;}}
                    "front"|"back"=>{
                        let limits=cuts.iter().filter(|p|p.lanes==4).map(|p|poses.get(&p.id).map_or(p.track.unwrap_or_default() as i32,|v|v.z));
                        pose.z=if key=="front" {limits.max().unwrap_or(0).saturating_add(1)} else {limits.min().unwrap_or(0).saturating_sub(1)};
                    }
                    "attach"=>{
                        let at=self.viewer.position;
                        let parent=cuts.iter().filter(|p|p.lanes&1!=0 && p.start<=at && p.start+p.len>at &&
                            old.recording.is_none_or(|v|v.0==p.id)).max_by_key(|p|p.track);
                        let Some(parent)=parent else {self.info="Move the playhead onto the recording.".into();return Task::none()};
                        let mut current=[0.,0.,1.];
                        if let Some(&(lo,hi,[l,t,r,b],zoom,smooth))=session.focus.get(&parent.id) {
                            let tick=parent.offset+((at-parent.start) as i128*parent.source_len.unwrap_or(parent.len) as i128/parent.len as i128) as i64;
                            let d=(((hi-lo)/20).clamp(1,16800)) as f32;
                            let mut phase=((tick-lo).min(hi-tick) as f32/d).clamp(0.,1.);
                            if smooth {phase=phase*phase*(3.-2.*phase);}
                            let ratio=session.items.iter().find(|a|a.source_id==Some(parent.source)&&a.height>0).map_or(1.,|a|a.width as f32/a.height as f32*if session.layouts_v1.size[1]>0{session.layouts_v1.size[1] as f32/session.layouts_v1.size[0] as f32}else{9./16.});
                            let (sx,sy)=(ratio.min(1.),ratio.recip().min(1.));
                            let size=(100./zoom as f32).max((sx*(r-l) as f32).max(sy*(b-t) as f32)/8000.).min(1.);
                            let origin=|v:u16,s:f32| ((1.-s)*0.5+s*v as f32/20000.-size/2.).clamp(0.,1.-size)*phase;
                            current=[origin(l+r,sx),origin(t+b,sy),1.-phase*(1.-size)];
                        }
                        let anchor=old.recording.is_none().then_some((parent.id,current));
                        match creator_graphics::cc_096::reanchor_overlay(&Default::default(),&old,anchor,old.z,current) {
                            Ok(next)=>{rect=next.rect;pose=next;}
                            Err(_)=>return Task::none()
                        }
                    }
                    _=>return Task::none()
                }
                pose.rect=rect;
                if pose==old{return Task::none();}
                poses.insert(id,pose);
                self.sequence_cursor=self.viewer.position;
                return self.begin(Job::Splices(session,cuts,None,Vec::new()));
            }
            CanvasCancel=>self.viewer.canvas_move=None,
            CanvasMove(id,revision,rect,commit) => {
                if revision!=self.media_revision || self.busy || self.export.busy || self.closing ||
                    self.viewer.playing || self.pan || self.recorder.commands.is_some() {
                    self.viewer.canvas_move=None; return Task::none();
                }
                if !commit {
                    if self.viewer.piece!=Some(id) {
                        let _=self.dispatch(PickPiece(id,0,Some(Instant::now()),false));
                        self.piece_press=None;
                    }
                    self.viewer.canvas_move=Some((id,rect));
                } else if self.viewer.canvas_move.take().is_some_and(|v|v.0==id) {
                    let mut session=self.session.clone();
                    let Some(cuts)=session.splices.as_deref().cloned() else{return Task::none()};
                    if !cuts.iter().any(|p|p.id==id && p.lanes==4) {return Task::none();}
                    let poses=std::sync::Arc::make_mut(&mut session.poses);
                    let pose=poses.entry(id).or_default();
                    if pose.locked {return Task::none();}
                    let mut rect=rect;
                    if pose.snap {
                        for i in 0..2 {
                            for guide in [0.05,(1.-rect[i+2])*0.5,0.95-rect[i+2]] {
                                if (guide-rect[i]).abs()<0.015 {rect[i]=guide;break;}
                            }
                        }
                    }
                    if let Some((id,[x,y,k]))=pose.recording {
                        let at=self.viewer.position;
                        if let Some(parent)=cuts.iter().find(|q|q.id==id && q.start<=at && at<q.start+q.len) {
                            let mut current=[0.,0.,1.];
                        if let Some(&(lo,hi,[l,t,r,b],zoom,smooth))=session.focus.get(&parent.id) {
                            let tick=parent.offset+((at-parent.start) as i128*parent.source_len.unwrap_or(parent.len) as i128/parent.len as i128) as i64;
                            let d=(((hi-lo)/20).clamp(1,16800)) as f32;
                            let mut phase=((tick-lo).min(hi-tick) as f32/d).clamp(0.,1.);
                            if smooth {phase=phase*phase*(3.-2.*phase);}
                            let ratio=session.items.iter().find(|a|a.source_id==Some(parent.source)&&a.height>0).map_or(1.,|a|a.width as f32/a.height as f32*if session.layouts_v1.size[1]>0{session.layouts_v1.size[1] as f32/session.layouts_v1.size[0] as f32}else{9./16.});
                            let (sx,sy)=(ratio.min(1.),ratio.recip().min(1.));
                            let size=(100./zoom as f32).max((sx*(r-l) as f32).max(sy*(b-t) as f32)/8000.).min(1.);
                            let origin=|v:u16,s:f32| ((1.-s)*0.5+s*v as f32/20000.-size/2.).clamp(0.,1.-size)*phase;
                            current=[origin(l+r,sx),origin(t+b,sy),1.-phase*(1.-size)];
                        }
                        let [u,v,s]=current;
                            rect=[(u+s*rect[0]-x)/k,(v+s*rect[1]-y)/k,rect[2]*s/k,rect[3]*s/k];
                        }
                    }
                    let old=pose.rect;
                    if matches!(self.panel,Panel::Action("Endpoint","CC-97")) && self.viewer.piece==Some(id) {
                        let m=pose.motion.get_or_insert([0,3,0,400,400,-25,0,100,100,1]);
                        for i in 0..2 {m[5+i]=(((rect[i]-old[i])*10000./m[7].max(1) as f32).round() as i64).clamp(-300,300);}
                        rect=old;
                    }
                    pose.rect=rect;
                    let group=pose.group;
                    if group!=0 {
                        for (&other,item) in poses.iter_mut() {
                            if other!=id && item.group==group && !item.locked {
                                item.rect[0]+=rect[0]-old[0];
                                item.rect[1]+=rect[1]-old[1];
                            }
                        }
                    }
                    self.sequence_cursor=self.viewer.position;
                    return self.begin(Job::Splices(session,cuts,None,Vec::new()));
                }
            }
            Depth(i,3,value)=>self.viewer.camera.distance[i]=value,
            Depth(i,j,value)=>self.viewer.camera.depth[i][j]=value,
            OrderDepth(from,to)=>{
                if self.busy || self.closing || self.export.busy || self.recorder.commands.is_some() {return Task::none()}
                let mut s=self.session.clone();
                let Some(order)=std::sync::Arc::make_mut(&mut s.layouts_v1).parallax.values_mut()
                    .find(|rows|rows.contains(&from) && rows.contains(&to)) else{return Task::none()};
                let a=order.iter().position(|t|*t==from).unwrap();
                let b=order.iter().position(|t|*t==to).unwrap();
                if a<b {order[a..=b].rotate_left(1)}else{order[b..=a].rotate_right(1)}
                self.viewer.depth_slot=2usize.saturating_sub(order.len()-1-b);
                let cuts=s.splices.as_deref().cloned().unwrap_or_default();
                self.sequence_cursor=self.viewer.position;
                return self.begin(Job::Splices(s,cuts,None,vec![]))
            }
            CameraTab(mode) => {
                use creator_contracts::domain::CameraMode;
                let v=&mut self.viewer;
                if mode==CameraMode::Parallax && let Some(rank)=self.session.layouts_v1.parallax.values()
                    .find_map(|rows|rows.iter().rev().position(|t|*t==v.range_track)) {
                    let slot=2usize.saturating_sub(rank);
                    v.depth_slot=slot;
                    let saved=self.session.splices.iter().flat_map(|cuts|cuts.iter())
                        .filter(|p|p.track==Some(v.range_track) && v.piece.is_none_or(|id|id==p.id))
                        .find_map(|p|{
                            let t=v.range.map_or(p.start,|r|r.0.max(p.start));
                            if t>=p.start+p.len{return None}
                            let source=p.offset+((t-p.start) as i128*p.source_len.unwrap_or(p.len) as i128/p.len as i128) as i64;
                            self.session.layouts_v1.camera.get(&p.id)?.iter()
                                .find(|m|m.mode==mode && m.start<=source && source<m.end)
                        });
                    v.camera=saved.cloned().unwrap_or_else(||{
                        let mut m=creator_contracts::domain::CameraMove{mode,zoom:118,..Default::default()};
                        if rank>2 {
                            m.depth[0][0]=(60/(rank+1)) as u16;
                            m.depth[0][1]=100+(6/(rank+1)) as u16;
                            m.distance[0]=(1500+500*(rank-2)).min(5000) as u16;
                        }
                        m
                    });
                } else if v.camera.mode!=mode {
                    v.camera=creator_contracts::domain::CameraMove{mode,zoom:if mode==CameraMode::Parallax{118}else{200},
                        scan_speed:(mode==CameraMode::KenBurns).then_some(100),..Default::default()};
                    if mode!=CameraMode::Parallax {
                        v.camera.pause_ticks=v.pause_default;
                    }
                    v.pause_input=None;
                    v.scan_input=None;
                }
                v.aiming=true;
                self.pan=false;
                if v.playing {return self.dispatch(PlayPause)}
            }
            CameraCurve(curve) => {
                self.viewer.camera.curve=curve;
                self.viewer.aiming=true;
                self.pan=false;
                if self.viewer.playing {return self.dispatch(PlayPause)}
            }
            CameraPoint(i,point) => {
                let v=&mut self.viewer;
                if !v.aiming || v.playing || !matches!(self.panel, Panel::Action(_, "CC-92")) {return Task::none()}
                let points=&mut v.camera.points;
                if i<points.len(){points[i]=point}
                else if points.len()<64 && points.last()!=Some(&point){points.push(point)}
            }
            CameraShape(shape)=>{
                self.viewer.camera.shape=shape;
                self.viewer.aiming=true;
                self.pan=false;
                if self.viewer.playing {return self.dispatch(PlayPause)}
            }
            CameraResize(size)=>{
                let v=&mut self.viewer;
                if v.aiming && !v.playing && matches!(self.panel,Panel::Action(_, "CC-92"))
                    && v.camera.mode==creator_contracts::domain::CameraMode::Focus {
                    v.camera.size=size;
                }
            }
            CameraPause(input)=>{
                use creator_contracts::domain::CameraMode;
                let v=&mut self.viewer;
                if v.camera.mode==CameraMode::Parallax {return Task::none()}
                // Allow an incomplete decimal while typing. Never apply the
                // previous value silently after a malformed paste or overflow.
                let ticks=input.parse::<f64>().ok()
                    .filter(|_|input.len()<=24 && input.bytes().all(|b|b.is_ascii_digit() || b==b'.'))
                    .map(|value|value*if v.pause_ms {48.}else{48000.})
                    .filter(|&t|t==0. || (0.5..=(i64::MAX/256) as f64).contains(&t))
                    .map(|t|t.round() as i64);
                if let Some(t)=ticks {
                    v.camera.pause_ticks=(t>0).then_some(t);
                    v.pause_default=v.camera.pause_ticks;
                    // A typed duration expands the slider. Keep its scale
                    // stable while dragging back toward zero.
                    v.pause_max=if t==0 {0}else{v.pause_max.max(t)};
                }
                v.pause_input=Some((input.chars().take(25).collect(),ticks.is_some()));
            }
            CameraSpeed(input)=>{
                let v=&mut self.viewer;
                if v.camera.mode!=creator_contracts::domain::CameraMode::KenBurns {return Task::none()}
                if input.bytes().all(|b|b.is_ascii_digit()) && let Ok(speed)=input.parse::<u16>()
                    && (1..=1200).contains(&speed) {
                    v.camera.scan_speed=Some(speed);
                }
                v.scan_input=Some(input.chars().take(12).collect());
            }
            CameraEdit(field,value) if field!="apply"=>{
                let v=&mut self.viewer;
                let m=&mut v.camera;
                match field{
                    "zoom"=>m.zoom=value,
                    "cover"=>m.overscan=value,
                    "slot"=>v.depth_slot=value.min(2) as usize,
                    "perspective"=>m.perspective=value!=0,
                    "travel"=>m.travel=value,
                    "grain"=>m.grain=value,
                    "warmth"=>m.warmth=value as i16-20,
                    "speed"=>m.speed=value,
                    "scan"=>{m.scan_speed=Some(value.clamp(1,1200));v.scan_input=None;}
                    "pause_ms"=>{v.pause_ms=value!=0;v.pause_input=None;}
                    "width"=>m.size[0]=value,
                    "height"=>m.size[1]=value,
                    "glow"=>m.glow=value!=0,
                    "fade"=>m.fade=value!=0,
                    "vignette"=>m.vignette=value!=0,
                    "opacity"=>m.opacity=value,
                    "blur"=>m.blur=value,
                    "red"=>m.ink[0]=value as u8,
                    "green"=>m.ink[1]=value as u8,
                    "blue"=>m.ink[2]=value as u8,
                    "vr"=>m.tint[0]=value as u8,
                    "vg"=>m.tint[1]=value as u8,
                    "vb"=>m.tint[2]=value as u8,
                    "undo"=>{m.points.pop();}
                    "finish"=>v.aiming=false,
                    "clear"=>{m.points.clear();v.aiming=true;self.pan=false;}
                    _=>{}
                }
            }
            CameraEdit(..) | CameraSaved(..)=>{
                use creator_contracts::domain::{Splice,CameraMode};
                if self.busy || self.closing || self.export.busy || self.recorder.commands.is_some(){return Task::none()}
                let mut session=self.session.clone();
                let v=&mut self.viewer;
                let mut pieces=if let Some(cuts)=&session.splices {
                    if !v.sequence {self.info="Select the clip on the timeline first.".into();return Task::none()}
                    (**cuts).clone()
                }else if let Some(a)=session.selected.and_then(|i|session.items.get(i)).filter(|a|a.inspected && a.width>0) {
                    let Some(source)=a.source_id.or_else(||a.identity.map(|s|s.0)) else{return Task::none()};
                    vec![Splice{id:1,source,start:0,offset:0,len:if a.duration_ms==0 {
                        240_000
                    }else{a.duration_ms as i64*48},lanes:if a.duration_ms==0{4}else{1|(u8::from(a.streams.iter().any(|s|s.kind=="audio"))<<1)},
                    track:None,source_len:None,gain:None,mix:None,paired_audio:None}]
                }else{self.info="Select a video or image first.".into();return Task::none()};
                let book=std::sync::Arc::make_mut(&mut session.layouts_v1);
                let moves=&mut book.camera;
                if let CameraSaved(id,index,remove)=message {
                    if index==usize::MAX {
                        std::sync::Arc::make_mut(&mut session.focus).remove(&id);
                    } else {
                        let Some(paths)=moves.get_mut(&id) else{return Task::none()};
                        let Some(m)=paths.get(index) else{return Task::none()};
                        if !remove {
                            let Some(p)=pieces.iter().find(|p|p.id==id) else{return Task::none()};
                            let span=p.source_len.unwrap_or(p.len);
                            let tick=|x:i64|p.start+((x-p.offset).clamp(0,span) as i128*p.len as i128/span as i128) as i64;
                            v.range=Some((tick(m.start),tick(m.end),p.lanes));
                            v.range_track=p.track.unwrap_or_default();
                            v.piece=Some(id);
                            v.selection_revision=Some(self.media_revision);
                            v.camera=m.clone();
                            v.pause_input=None;
                            v.pause_max=v.pause_max.max(m.pause_ticks.unwrap_or(0));
                            v.scan_input=None;
                            if m.mode==CameraMode::KenBurns {
                                v.camera.scan_speed.get_or_insert(100);
                            }
                            self.pan=false;
                            v.aiming=true;
                            let start=tick(m.start);
                            return self.dispatch(Scrub(start))
                        }
                        paths.remove(index);
                        if paths.is_empty(){moves.remove(&id);}
                    }
                } else {
                    let Some((a,b,mask))=v.range.or_else(||pieces.iter().find(|p|Some(p.id)==v.piece || !v.sequence)
                        .map(|p|(p.start,p.start+p.len,p.lanes))) else {
                        self.info="Highlight a timeline range or select a clip.".into();return Task::none()};
                    let mut m=v.camera.clone();
                    let selected_end=b;
                    let mut b=b;
                    if m.mode==CameraMode::Parallax && m.points.is_empty(){
                        m.points=vec![[0,5000],[10000,5000]];
                    }
                    if m.points.is_empty() || m.mode!=CameraMode::Focus && m.points.iter().all(|x|*x==m.points[0]) {
                        self.info="Select a curve and place your target or path.".into();return Task::none()
                    }
                    if m.mode==CameraMode::Parallax {
                        if mask!=4 || !book.parallax.values().any(|rows|rows.contains(&v.range_track)) {
                            self.info="Click a Parallax layer name or highlight part of that row.".into();
                            return Task::none()
                        }
                        m.layer_only = Some(true);
                        m.depth=[m.depth[v.depth_slot];3];
                        m.distance=[m.distance[v.depth_slot];3];
                        let mut applied=false;
                        for p in pieces.iter().filter(|p|p.lanes==4 && p.track==Some(v.range_track)
                            && p.start<b && p.start+p.len>a) {
                            let source=|x:i64|p.offset+((x-p.start) as i128*p.source_len.unwrap_or(p.len) as i128/p.len as i128) as i64;
                            m.start=source(a.max(p.start));
                            m.end=source(b.min(p.start+p.len));
                            if m.end-m.start<3 {self.info="Choose a longer range.".into();return Task::none()}
                            let paths=moves.entry(p.id).or_default();
                            let mut tails=Vec::new();
                            paths.retain(|x|{
                                if x.end<=m.start || x.start>=m.end {return true}
                                if m.start-x.start>=3 {tails.push(creator_contracts::domain::CameraMove{end:m.start,..x.clone()});}
                                if x.end-m.end>=3 {tails.push(creator_contracts::domain::CameraMove{start:m.end,..x.clone()});}
                                false
                            });
                            paths.extend(tails);
                            paths.push(m.clone());
                            paths.sort_by_key(|x|x.start);
                            applied=true;
                        }
                        if !applied {self.info="Add media to this layer or select an occupied range.".into();return Task::none()}
                        v.aiming=false;
                        v.range=Some((a,b,4));
                        self.sequence_cursor=a;
                        return self.begin(Job::Splices(session,pieces,None,Vec::new()))
                    }
                    // Resolve the original highlight once. Growing it must
                    // never switch the edit to a longer clip on another row.
                    let Some(mut target)=pieces.iter().filter(|p|p.lanes&5!=0 && p.start<=a && a<b
                        && b<=p.start+p.len && (mask==7 || mask&p.lanes&5!=0
                            && p.track.unwrap_or_default()==v.range_track))
                        .max_by_key(|p|(Some(p.id)==v.piece,p.lanes==4,p.track)).copied() else {
                        self.info="Highlight a range within one video or image.".into();return Task::none()
                    };
                    if v.pause_input.as_ref().is_some_and(|(_,valid)| !valid) {
                        self.info="Enter a non-negative pause in seconds, for example 1.5.".into();
                        return Task::none()
                    }
                    let focus=m.mode==CameraMode::Focus;
                    let highlighted=v.range.is_some();
                    m.fit_highlight=highlighted.then_some(true);
                    let duration=if focus {
                        if highlighted {
                            if let Some(hold)=m.pause_ticks {
                                if hold>=b-a {
                                    self.info="Shorten the pause or give Focus more time to zoom and return.".into();
                                    return Task::none()
                                }
                                b=b.min((a+hold).saturating_add(38400));
                            }
                            None
                        } else {
                            m.pause_ticks.map(|t|t+28800)
                        }
                    }else{
                        if !highlighted && v.scan_input.as_ref().is_some_and(|s| !s.bytes().all(|c|c.is_ascii_digit())
                            || s.parse::<u16>().map_or(true,|x|!(1..=1200).contains(&x))) {
                            self.info="Enter a whole camera speed from 1 to 1200.".into();return Task::none()
                        }
                        let Some(plan)=v.scan_plan.as_ref().filter(|_|v.scan_key.as_ref()
                            .is_some_and(|(draft,size)|draft==&v.camera && *size==book.size)) else {
                            self.info="Zoom above 100% and place two distinct anchors.".into();return Task::none()
                        };
                        if highlighted {
                            let hold=m.pause_ticks.unwrap_or(0)*plan.anchors.len() as i64;
                            if hold>=b-a {
                                self.info="Shorten the pauses or give Ken Burns more time to move between anchors.".into();
                                return Task::none()
                            }
                            None
                        } else {
                            let duration=(plan.seconds*48000.).ceil() as i64;
                            (duration>b-a).then_some(duration)
                        }
                    };
                    if let Some(duration)=duration {
                        let Some(end)=a.checked_add(duration).filter(|&end|end<=i64::MAX/4) else {
                            self.info="Choose a shorter camera path.".into();return Task::none()
                        };
                        let required=end+if focus {9600}else{0};
                        let span=target.source_len.unwrap_or(target.len);
                        let source=|t:i64|i128::from(target.offset)
                            + i128::from(t-target.start)*i128::from(span)/i128::from(target.len);
                        if moves.get(&target.id).is_some_and(|paths|paths.iter()
                            .any(|path|i128::from(path.start)>=source(b) && i128::from(path.start)<source(required))) {
                            self.info="Another camera move follows this highlight. Shorten the pause or move that edit.".into();
                            return Task::none()
                        }
                        let old_end=target.start+target.len;
                        let extra=required-old_end;
                        if extra>0 {
                            let limits=session.items.iter().filter_map(|item|Some((
                                item.source_id.or_else(||item.identity.map(|i|i.0))?,
                                i64::try_from(item.duration_ms).ok()?.checked_mul(48)?))).collect();
                            if target.lanes==4 && !session.source_index.get(&target.source)
                                .and_then(|&i| session.items.get(i)).or_else(||session.items.iter()
                                    .find(|item|item.source_id.or_else(||item.identity.map(|i|i.0))==Some(target.source)))
                                .is_some_and(|item|creator_probe::is_still(&item.format)) {
                                self.info="This graphic has a fixed duration. Shorten the camera move.".into();
                                return Task::none()
                            }
                            // CC-82/83. Consume empty space first. Shift the whole
                            // following row and only its linked sound. Validate the
                            // resulting timeline and source handles as one edit.
                            let follows=|p:&Splice|p.start>=old_end && p.lanes&target.lanes&5!=0
                                && p.track.unwrap_or_default()==target.track.unwrap_or_default();
                            if let Some(next)=pieces.iter().filter(|p|follows(p)).map(|p|p.start).min()
                                && next<required {
                                let shift=required-next;
                                let linked:std::collections::BTreeSet<_>=pieces.iter().filter(|p|follows(p))
                                    .filter_map(|p|p.paired_audio).collect();
                                for p in &mut pieces {
                                    if follows(p) || linked.contains(&p.id) {
                                        let Some(start)=p.start.checked_add(shift).filter(|&t|t<=i64::MAX-p.len) else {
                                            self.info="Choose a shorter camera path.".into();return Task::none()
                                        };
                                        p.start=start;
                                    }
                                }
                            }
                            let Ok(extended)=creator_timeline::cc_083::plan_precision_trim(&Default::default(),
                                &pieces,target.id,creator_contracts::domain::TrimKind::Tail,extra,&mut Vec::new(),&limits)
                            else {
                                self.info="The move needs more source footage or space for linked sound. Shorten the move or its pause.".into();
                                return Task::none()
                            };
                            let Some(changed)=extended.iter().find(|p|p.id==target.id) else{return Task::none()};
                            target=*changed;
                            pieces=extended;
                        }
                        b=end;
                    }
                    let p=target;
                    let source=|x:i64|p.offset+((x-p.start) as i128*p.source_len.unwrap_or(p.len) as i128/p.len as i128) as i64;
                    m.start=source(a);m.end=source(b);
                    if m.end-m.start<3 {self.info="Choose a longer range.".into();return Task::none()}
                    if pieces.iter().any(|q|{
                        if q.id==p.id || q.start>=b || q.start+q.len<=a{return false}
                        let span=q.source_len.unwrap_or(q.len) as i128;
                        let rel=|x:i64| (x-q.offset) as i128*q.len as i128;
                        moves.get(&q.id).is_some_and(|list|list.iter().any(|x|x.mode!=CameraMode::Parallax &&
                            rel(x.end)>(a-q.start) as i128*span && rel(x.start)<(b-q.start) as i128*span))
                    }){
                        self.info="Another camera move overlaps this range. Edit it or choose a different time.".into();
                        return Task::none()
                    }
                    let paths=moves.entry(p.id).or_default();
                    paths.retain(|x|x.end<=m.start || x.start>=m.end);
                    v.aiming=false;
                    v.range=Some((a,if highlighted {selected_end}else{b},mask));
                    v.camera=m.clone();
                    paths.push(m);
                    paths.sort_by_key(|m|m.start);
                    std::sync::Arc::make_mut(&mut session.focus).remove(&p.id);
                    self.sequence_cursor=a;
                }
                return self.begin(Job::Splices(session,pieces,None,Vec::new()))
            }
            Hand(down) => {
                self.viewer.drag = (down && self.pan).then_some(iced::Point::new(-1., -1.));
            }
            Zoom(_) | Pointer(_) | Step(_) | Scrub(_) | PlayPause | PreviewSelection | ReviewTransition(..) | NarrationPlayback(_) | SetIn | SetOut | ClearRange => {
                use creator_contracts::domain::{
                    FileRecord, MediaMetadata, Point, Rate, Rect, ResourceBudget, TimeSpan,
                    Timestamp, Transport, TransportAction as Cmd, ViewState, ViewerAction as Act,
                };
                use creator_ui::cc_052::{Preview, apply_viewer_navigation as navigate};
                // A different (possibly offline) media card must not own
                // the transition's transport or block the visible cut.
                let standalone = self.scene.movie.as_ref().filter(|_| self.scene.studio
                    && self.scene.parked.is_some() && self.scene.target.is_none());
                let live=self.scene.live.as_ref().filter(|_|self.scene.studio && self.scene.parked.is_some());
                let asset = if let Some((_,part))=live {Some(part)}
                else if let Some(movie) = standalone {
                    Some(&movie.asset)
                } else if let ReviewTransition(t,_) = message {
                    self.session.splices.iter().flat_map(|s| s.iter()).find(|p|p.id==t.left)
                        .or_else(||self.viewer.audition.as_ref().and_then(|(_,rev,raw)|
                            raw.as_ref().filter(|p|*rev==self.media_revision && p.id==t.left && self.session.splices.is_none())))
                        .and_then(|p|self.session.items.iter().find(|a|
                            a.source_id.or_else(||a.identity.map(|i|i.0))==Some(p.source)))
                } else {
                    self.session.selected.and_then(|i|self.session.items.get(i))
                };
                let Some(asset) = asset else {
                    if matches!(message, ReviewTransition(..)) {
                        self.viewer.status=Some("Reconnect the outgoing picture to preview this transition.");
                    }
                    return Task::none();
                };
                self.viewer.closed = false;
                let total = self
                    .viewer
                    .duration
                    .or_else(|| {
                        i64::try_from(asset.duration_ms)
                            .ok()
                            .and_then(|ms| ms.checked_mul(48))
                    })
                    .unwrap_or(0);
                let scale = self.ui_scale() as f32;
                let v = &mut self.viewer;
                let still = !v.sequence && creator_probe::is_still(&asset.format);
                let gesture = matches!(message, Zoom(_) | Pointer(_));
                if still && !gesture { return Task::none(); }
                if (total <= 0 && !still) || !asset.inspected || asset.unavailable.is_some() {
                    v.status = Some("Missing source · Import to reconnect");
                    v.picture = None;
                    return Task::none();
                }
                let at = |ticks| Timestamp {
                    ticks,
                    rate: Rate {
                        numerator: 48000.try_into().unwrap(),
                        denominator: 1.try_into().unwrap(),
                    },
                };
                let mut view = ViewState {
                    viewport: Rect {
                        origin: Point { x: 0., y: 0. },
                        width: self.window_size.width / scale,
                        height: self.window_size.height / scale,
                    },
                    pan: Point {
                        x: v.pan.x,
                        y: v.pan.y,
                    },
                    zoom: v.zoom.max(1.),
                    transport: (!still).then_some(Transport {
                        position: at(v.position),
                        playing: v.playing,
                        generation: v.generation,
                    }),
                    presenter_notes: None,
                };
                let mut lo = v.start;
                let mut hi = if v.end == 0 { total } else { v.end };
                // CC-156. Borrow the regular viewer for the chosen video row.
                // Keep its in/out points and the original placement anchor intact.
                let studio_track=self.scene.target.filter(|_|self.scene.studio && v.sequence && self.scene.movie.is_some());
                if studio_track.is_some() && let Some(movie)=&self.scene.movie {
                    let b=&movie.binding;
                    lo=movie.range.map_or(self.scene.anchor,|r|r.0);
                    hi=total.min(lo.saturating_add((b.frames*48000*u64::from(b.fps_denominator)).div_ceil(u64::from(b.fps)) as i64));
                    if hi<=lo {return Task::none();}
                }
                // CC-61.02. Run the existing player from the selected
                // interval only. A stale highlight must never play everything.
                if matches!(message, PreviewSelection) {
                    let Some((from, to, _)) = v.range.filter(|&(a,b,_)|
                        v.selection_revision == Some(self.media_revision) && a >= 0 && b > a && b <= total)
                    else { return Task::none(); };
                    if self.scene.studio || self.busy { return Task::none(); }
                    lo = from;
                    hi = to;
                    // Review the return to the original framing without moving
                    // either selection boundary or changing the source trim.
                    if matches!(self.panel, Panel::Action(_, "CC-92")) && v.sequence
                        && let Some(cuts)=&self.session.splices {
                        for p in cuts.iter().filter(|p|p.start<=from && p.start+p.len>to) {
                            if self.session.layouts_v1.camera.get(&p.id).is_some_and(|paths| paths.iter().any(|m|
                                m.mode==creator_contracts::domain::CameraMode::Focus &&
                                (p.start+((m.end-p.offset) as i128*p.len as i128/p.source_len.unwrap_or(p.len) as i128) as i64
                                    -to).abs()<=1)) {
                                hi=(to+9600).min(total).min(p.start+p.len);
                                break
                            }
                        }
                    }
                    let transport = view.transport.as_mut().unwrap();
                    transport.position = at(from);
                    transport.playing = false;
                }
                let narration_origin = if let NarrationPlayback(origin) = message {
                    let Some(start) = self.recorder.narration_at.filter(|&at| at >= 0 && at < total) else {
                        return Task::none();
                    };
                    if !v.sequence || self.recorder.project != self.session.project {
                        return Task::none();
                    }
                    if start < lo || start >= hi {
                        lo = 0;
                        hi = total;
                    }
                    let transport = view.transport.as_mut().unwrap();
                    transport.position = at(start);
                    transport.playing = false;
                    Some(origin)
                } else { None };
                let review=if let ReviewTransition(t,rev)=message {
                    if rev!=self.media_revision || t.end>total || (!v.sequence &&
                        !v.audition.is_some_and(|(plan,r,raw)|r==rev && raw.is_some() && plan.left==t.left && plan.right==t.right)) {
                        self.info="Timeline changed. Select the transition again.".into();
                        return Task::none();
                    }
                    lo=t.start;
                    hi=t.end;
                    let transport=view.transport.as_mut().unwrap();
                    transport.position=at(lo);
                    transport.playing=false;
                    Some(t)
                } else {None};
                let pause = matches!(message, PlayPause) && v.playing;
                let action = match message {
                    Pointer(p) if self.pan && v.drag.is_some() => {
                        let last = v.drag.replace(p).unwrap();
                        if last.x < 0. || last.y < 0. {
                            return Task::none();
                        }
                        Act::Pan(Point {
                            x: p.x - last.x,
                            y: p.y - last.y,
                        })
                    }
                    Pointer(_) => return Task::none(),
                    Zoom(n) => Act::Zoom(n),
                    PlayPause if self.scene.studio && self.scene.deploy.is_some() && !v.playing => return Task::none(),
                    PlayPause if v.playing => Act::Playback(Cmd::Pause),
                    PlayPause | PreviewSelection | ReviewTransition(..) | NarrationPlayback(_) => {
                        // At the exclusive edge replay starts at In. Mark a
                        // fresh device generation even for an unchanged cursor.
                        let t = view.transport.as_mut().unwrap();
                        if t.position.ticks >= hi {
                            t.position = at(lo);
                        }
                        let Some(g) = t.generation.checked_add(1) else {
                            return Task::none();
                        };
                        t.generation = g;
                        Act::Playback(Cmd::Play)
                    }
                    // CC-40.02. The session's 60 Hz project grid has 800
                    // ticks per frame at the 48 kHz viewer time base.
                    Step(delta) => Act::Playback(Cmd::Step(delta.saturating_mul(800))),
                    Scrub(t) => {
                        // CC-40 / CC-52. A drag inspects paused frames. Retire live
                        // sound once instead of launching a device at every move.
                        view.transport.as_mut().unwrap().playing = false;
                        Act::Playback(Cmd::Seek(at(t.clamp(lo, hi - 1))))
                    }
                    SetIn | SetOut | ClearRange => {
                        match message {
                            SetIn if v.position < hi => lo = v.position,
                            SetOut if v.position > lo => hi = v.position,
                            ClearRange => {
                                lo = 0;
                                hi = total;
                            }
                            _ => {
                                self.info = "Choose an end later than the start.".into();
                                return Task::none();
                            }
                        }
                        Act::Playback(Cmd::Seek(at(v.position)))
                    }
                    _ => unreachable!(),
                };
                let span = (!still).then_some(TimeSpan {
                    start: at(lo),
                    end_exclusive: at(hi),
                });
                let Ok(view) = navigate(&Default::default(), &view, action, span, None) else {
                    self.info = "Unable to navigate this selection.".into();
                    return Task::none();
                };
                v.pan = iced::Vector::new(view.pan.x, view.pan.y);
                v.zoom = view.zoom;
                if gesture {
                    return Task::none();
                }
                let transport = view.transport.as_ref().unwrap();
                let scrub = matches!(message, Scrub(_)) && (v.sequence || asset.width > 0);
                let target = transport.position.ticks;
                if scrub && let Some(active) = v.scrub && v.owner.is_some() {
                    // While moving in one direction let a useful decode finish.
                    // On reversal retire a sample that would move the picture
                    // the wrong way, including its pending presentation slot.
                    let reversal = (v.position > active && target < v.position)
                        || (v.position < active && target > v.position);
                    if !reversal || target == active {
                        v.position = target;
                        v.status = Some("Scrubbing…");
                        return Task::none();
                    }
                }
                v.scrub = None;
                if let Some(previous) = v.owner.take() {
                    previous.cancelled.store(true, Ordering::Release);
                }
                if matches!(message, SetIn | SetOut | ClearRange) {
                    v.selection_revision = Some(self.media_revision);
                    v.piece = None;
                    v.range_track = 0;
                    v.range_fields[..2].fill(None);
                    v.range = (!matches!(message, ClearRange) && lo < hi).then_some((lo,hi,7));
                }
                if review.is_none() && studio_track.is_none() && !matches!(message, PreviewSelection) {
                    v.start = lo;
                    v.end = if hi == total { 0 } else { hi };
                }
                v.reviewing = review.is_some();
                v.warming_review = None;
                v.generation = transport.generation;
                v.position = transport.position.ticks;
                v.playing = transport.playing;
                v.status = None;
                if pause && (v.picture.is_some() || asset.width == 0) {
                    return Task::none();
                }
                if v.position == hi {
                    // Preserve only a picture already inside the range.
                    if v.picture_tick < lo || v.picture_tick >= hi {
                        v.picture = None;
                    }
                    return Task::none();
                }
                if !scrub && (v.picture_tick != v.position || !matches!(message, PlayPause)) {
                    v.picture = None;
                }
                let Some((sha256, bytes)) = asset.identity.filter(|id| {
                    // CC-155 verified this exact private staging file. It is
                    // never added to the project's source grants by preview.
                    standalone.is_some() || live.is_some() || self.session.project.is_none()
                        || self.session.approved.get(&asset.path) == Some(id)
                }) else {
                    v.status = Some("Missing source · Import to reconnect");
                    v.playing = false;
                    v.picture = None;
                    return Task::none();
                };
                let source = FileRecord {
                    path: asset.path.clone(),
                    sha256,
                    bytes,
                };
                let metadata = MediaMetadata {
                    format: asset.format.clone(),
                    duration_ms: asset.duration_ms,
                    width: asset.width,
                    height: asset.height,
                };
                let settings = self
                    .perf
                    .config
                    .as_ref()
                    .map(|s| s.settings)
                    .unwrap_or_default();
                let owner = std::sync::Arc::new(creator_contracts::TaskContext {
                    project: self.session.project.map(|p| p.0),
                    revision: self.session.project.map(|p| p.1),
                    job: Some(u128::from(v.generation)),
                    ..Default::default()
                });
                v.owner = Some(owner.clone());
                v.scrub = scrub.then_some(target);
                v.status = Some(if scrub { "Scrubbing…" } else { "Buffering…" });
                let play = v.playing;
                // The direct scrub decoder cannot reproduce authored camera
                // transforms. While aiming, edit the pre-camera composition
                // so a saved zoom cannot transform the new target twice.
                let aiming = !play && v.aiming && matches!(self.panel,Panel::Action(_, "CC-92"))
                    && v.camera.mode!=creator_contracts::domain::CameraMode::Parallax;
                let camera_frame = v.sequence && !play && !aiming && studio_track.is_none()
                    && self.session.layouts_v1.camera.iter().any(|(id,moves)| {
                        let Some(p)=self.session.occurrence_index.get(id)
                            .and_then(|&i|self.session.splices.as_ref()?.get(i)) else{return false};
                        if target<p.start || target>=p.start+p.len {return false}
                        let scale=p.source_len.unwrap_or(p.len) as i128;
                        let time=(target-p.start) as i128*scale;
                        let at=|tick:i64|(tick-p.offset) as i128*p.len as i128;
                        let n=moves.partition_point(|m|at(m.start)<=time);
                        n>0 && {
                            let m=&moves[n-1];
                            let tail=if m.mode==creator_contracts::domain::CameraMode::Focus {9600*scale}else{0};
                            time<at(m.end)+tail
                        }
                    });
                let composite = review.is_some() || camera_frame || v.sequence && (play || studio_track.is_none() && (!self.session.band.is_empty() || self.session.transitions.iter()
                    .any(|t|!t.bypass && t.start<=target && target<t.end) || self.session.splices.iter().flat_map(|s| s.iter())
                    .any(|p| p.lanes == 4 && target >= p.start && target < p.start + p.len)));
                let timeline = composite.then(|| {
                    let mut preview=self.session.clone();
                    preview.camera_targeting=aiming;
                    if let Some(row)=studio_track && let Some(cuts)=&mut preview.splices {
                        preview.band=Default::default();
                        std::sync::Arc::make_mut(cuts).retain(|p|p.lanes&1!=0 && p.track.unwrap_or_default()==row);
                        preview.transitions.clear();
                    }
                    if let Some(t)=review {
                        if preview.splices.is_none() && let Some((_,_,Some(raw)))=v.audition {
                            preview.splices=Some(std::sync::Arc::new(vec![raw]));
                            // The user's freshly inspected import owns this handle.
                            // Only the transient playback session needs the grant.
                            if preview.project.is_none() {
                                std::sync::Arc::make_mut(&mut preview.approved).insert(asset.path.clone(),(sha256,bytes));
                            }
                        }
                        preview.transitions.retain(|old|old.end<=t.start||old.start>=t.end);
                        if !t.bypass {preview.transitions.push(t);}
                        preview.transitions.sort_by_key(|t|t.start);
                    }
                    (preview,v.inputs.clone())
                });
                // CC-52 / CC-82. A stopped playhead seeks the original at the
                // cut offset directly. Playback streams both lanes from that position.
                let mut view = view;
                let mut span = span;
                let mut source = source;
                let mut preview_asset = asset;
                let mut metadata = metadata;
                let direct = v.sequence && !composite;
                if direct {
                    let piece = self
                        .session
                        .splices
                        .iter()
                        .flat_map(|s| s.iter())
                        .filter(|p| p.lanes & 1 != 0 && target >= p.start && target < p.start + p.len
                            && studio_track.is_none_or(|row|p.track.unwrap_or_default()==row))
                        .max_by_key(|p| p.track.unwrap_or_default());
                    let Some(piece) = piece else {
                        // A 1x1 scaled raster can paint outside the damaged viewer
                        // on software backends. Gaps have no source picture.
                        v.picture = None;
                        v.picture_tick = target;
                        v.status = Some("Video gap");
                        v.scrub = None;
                        v.owner = None;
                        return Task::none();
                    };
                    let Some(input) = self.session.items.iter().find(|a| {
                        a.source_id == Some(piece.source)
                            && a.inspected
                            && a.unavailable.is_none()
                            && a.identity
                                .is_some_and(|id| self.session.approved.get(&a.path) == Some(&id))
                    }) else {
                        v.picture = None;
                        v.status = Some("Missing source · Import to reconnect");
                        v.scrub = None;
                        v.owner = None;
                        return Task::none();
                    };
                    let (sha256, bytes) = input.identity.unwrap();
                    source = FileRecord {
                        path: input.path.clone(),
                        sha256,
                        bytes,
                    };
                    metadata = MediaMetadata {
                        format: input.format.clone(),
                        duration_ms: input.duration_ms,
                        width: input.width,
                        height: input.height,
                    };
                    preview_asset = input;
                    let source_len = piece.source_len.unwrap_or(piece.len);
                    let pos = piece.offset + (i128::from(target - piece.start)
                        * i128::from(source_len) / i128::from(piece.len)) as i64;
                    view.transport.as_mut().unwrap().position = at(pos);
                    span = Some(TimeSpan {
                        start: at(piece.offset),
                        end_exclusive: at(piece.offset + source_len),
                    });
                }
                // CC-43 / CC-52. Keep one background derivative across scrub
                // generations. A composite, recording or export never requests it.
                let proxy = if !play && !composite && !self.export.busy && self.recorder.commands.is_none()
                    && let Some(video) = preview_asset.streams.iter().find(|s| s.kind == "video")
                    && !video.alpha && video.rotation == 0
                    && matches!(video.codec.as_str(), "vp8" | "vp9" | "av1" | "hevc" | "h264")
                {
                    if self.perf.proxy.as_ref().is_some_and(|(digest, _)| digest != &source.sha256)
                        && let Some((_, old)) = self.perf.proxy.take()
                    {
                        old.owner.cancelled.store(true, Ordering::Release);
                    }
                    let slot = self.perf.proxy.get_or_insert_with(|| (source.sha256, Default::default()));
                    Some((slot.1.clone(), video.clone()))
                } else { None };
                let quality = self.preview_height;
                let preview_rate = if standalone.is_some() || studio_track.is_some() {
                    v.studio_rate.unwrap_or(1000)
                } else { 1000 };
                let chunks = self.perf.chunks.clone();
                let direct_chunks = chunks.get(&source.sha256).cloned();
                // A fitted single-shot blend reads both halves up to the
                // selected source end. Convert retimed ticks before looking
                // up the last five-second shard. A ready index never retries.
                if let Some(t) = review && t.left == t.right && quality.unwrap_or(720) <= 720
                    && asset.format == "WEBM"
                    && let Some(piece) = self.session.splices.iter().flat_map(|s| s.iter()).find(|p| p.id == t.left)
                {
                    let end = i128::from(piece.offset) + i128::from(t.end - piece.start)
                        * i128::from(piece.source_len.unwrap_or(piece.len)) / i128::from(piece.len);
                    let needed = (end as u64).div_ceil(240_000);
                    if direct_chunks.as_ref().is_none_or(|s| !s.cancelled.load(Ordering::Acquire)
                        && !s.complete.load(Ordering::Acquire) && s.ready.load(Ordering::Acquire) < needed)
                    {
                        v.warming_review = Some((t, self.media_revision, source.sha256, needed));
                    }
                }
                let volume = self.volume.clone();
                let trade_show = asset.streams.iter().find(|s| s.kind == "audio")
                    .is_some_and(|s| self.session.trade_show.get(&asset.source_id.unwrap_or(sha256)) == Some(&s.index));
                let grant = v.grant.clone();
                let gate = self.preview_gate.clone();
                let workspace = (self.session.workspace.clone(), standalone.cloned());
                let slot = std::sync::Arc::new(std::sync::Mutex::new(None));
                // CC-40.04 / CC-52.05. Only one generation can open a
                // decoder. Rapid scrub commands retire while waiting for
                // the owner, without allocating per-frame UI tasks.
                return Task::stream(iced::stream::channel(1, move |mut tx| async move {
                    use iced::futures::SinkExt;
                    if owner.cancelled.load(Ordering::Acquire) {
                        return;
                    }
                    let lock = gate.lock_owned().await;
                    if owner.cancelled.load(Ordering::Acquire) {
                        return;
                    }
                    let active = owner.clone();
                    let mut wake = tx.clone();
                    let frames = slot.clone();
                    let result = tokio::task::spawn_blocking(move || {
                        let _lock = lock;
                        let _workspace = workspace;
                        if active.cancelled.load(Ordering::Acquire) {
                            return (false, None);
                        }
                        let Ok(mut cache) = grant.lock() else {
                            return (false, None);
                        };
                        // CC-45 / CC-52. Avoid probing the OS for every pointer sample.
                        static HARDWARE: std::sync::Mutex<Option<(Instant, creator_resources::Hardware)>> = std::sync::Mutex::new(None);
                        let budget = {
                            let mut hw = HARDWARE.lock().unwrap_or_else(|e| e.into_inner());
                            if !scrub || hw.as_ref().is_none_or(|(t,_)| t.elapsed() >= std::time::Duration::from_millis(500)) {
                                *hw = Some((Instant::now(), creator_resources::Hardware::detect()));
                            }
                            hw.as_ref().unwrap().1.budget(&settings)
                        };
                        let mut publish =
                            |pos, frame: Option<creator_contracts::domain::VideoFrame>, status| {
                                if active.cancelled.load(Ordering::Acquire) {
                                    return;
                                }
                                let pos = if direct {target} else {pos};
                                let image = frame.map(|f| {
                                    (
                                        if direct {target} else {f.pts.ticks},
                                        iced::widget::image::Handle::from_rgba(
                                            f.size[0], f.size[1], f.pixels,
                                        ),
                                    )
                                });
                                let Ok(mut pending) = frames.lock() else {
                                    return;
                                };
                                let first = pending.is_none();
                                let image = image
                                    .or_else(|| pending.take().and_then(|(_, picture, _)| picture));
                                *pending = Some((pos, image, status));
                                drop(pending);
                                if first
                                    && wake
                                        .try_send(Present(active.clone(), frames.clone(), None))
                                        .is_err_and(|e| e.is_disconnected())
                                {
                                    active.cancelled.store(true, Ordering::Release);
                                }
                            };
                        let timeline_audio = timeline.as_ref().is_some_and(|(session, _)| {
                            session
                                .splices
                                .iter()
                                .flat_map(|s| s.iter())
                                .any(|p| p.lanes & 2 != 0 && p.start < hi && p.start + p.len > target)
                        });
                        let height = quality.unwrap_or(720);
                        if let Some((session,_))=&timeline {
                            let [a,b]=session.layouts_v1.size;
                            let (a,b)=if b==0{(16,9)}else{(a,b)};
                            let height=height.min((3840*b/a/2*2).max(2));
                            metadata.width=(height*a/b/2*2).max(2);
                            metadata.height = height;
                            metadata.duration_ms = (total as u64).div_ceil(48);
                        }
                        let mut make = |visual, rate, sources: &creator_ui::cc_052::MonitorSources| {
                            let (session, inputs) = timeline.as_ref().ok_or("No timeline.")?;
                            let mut cached = inputs.lock().map_err(|_| "Cannot access preview cache.")?;
                            if cached.is_none() {
                                *cached = Some((
                                    tempfile::tempdir().map_err(|_| "Cannot reserve preview storage.")?,
                                    Default::default(),
                                ));
                            }
                            let pixels = session.items.iter().map(|item| {
                                u64::from(item.width) * u64::from(item.height)
                            }).max().unwrap_or(0).max(1);
                            let available = budget.memory_bytes.saturating_sub(budget.cache_bytes) as u64;
                            let surfaces = (available / pixels / 8).saturating_sub(4).max(1);
                            export::render_splices(
                                &active,
                                session,
                                None,
                                budget.threads.min(surfaces as usize),
                                None,
                                Some((visual, target, if play { hi } else { hi.min(target + 800) }, rate, height, Some((&chunks, sources)))),
                                cached.as_mut().unwrap(),
                            )
                        };
                        let preview = Preview {
                            quality, preview_rate,
                            chunks: direct_chunks,
                            cpu_only: settings.mode == creator_resources::Mode::Cpu,
                            prefer_device: settings.mode == creator_resources::Mode::Accelerated,
                            proxy,
                            timeline: if timeline.is_some() { Some(&mut make) } else { None },
                            timeline_audio: timeline_audio && narration_origin.is_none(),
                            narration_origin,
                            trade_show,
                            source: &source,
                            metadata: &metadata,
                            budget: ResourceBudget {
                                threads: budget.threads,
                                ram_bytes: budget.memory_bytes.saturating_sub(budget.cache_bytes) as u64,
                                ..Default::default()
                            },
                            grant: &mut cache,
                            volume,
                            owner: active.clone(),
                            publish: &mut publish,
                        };
                        let op = if play { Cmd::Play } else { Cmd::Pause };
                        let success =
                            navigate(&active, &view, Act::Playback(op), span, Some(preview))
                                .is_ok();
                        (success, if timeline.is_some() {None} else {cache.as_ref().and_then(|c| c.end)})
                    })
                    .await
                    .unwrap_or_default();
                    if !owner.cancelled.load(Ordering::Acquire) {
                        let _ = tx.send(Present(owner, slot, Some(result))).await;
                    }
                }));
            }
        }
        // CC-08 / CC-54. Terminal preference results can complete startup
        // after the timed line has stopped; no idle timer is needed then.
        if self.splash.is_some() { self.advance(self.elapsed); }
        Task::none()
    }
    /// CC-55. Native Command on Mac, Control elsewhere.
    fn subscription(&self) -> Subscription<Message> {
        let mut streams = vec![window::events().map(|(id, e)| Message::Window(id, e))];
        // CC-62. Monitor removal need not resize or focus the main window.
        if self.appearance.ready && !self.closing {
            streams.push(iced::time::every(Duration::from_secs(2))
                .map(|_|Message::Appearance(accessibility::Action::ProbeDisplays)));
        }
        if self.tracker_drag.is_some() {
            streams.push(iced::event::listen_with(|event, _, _| match event {
                iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) =>
                    Some(Message::TrackerMove(position)),
                iced::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left)) =>
                    Some(Message::TrackerRelease),
                _ => None,
            }));
        }
        // CC-49. Track the captured divider outside its narrow hit area.
        if self.browser.resize.is_some() {
            streams.push(iced::event::listen_with(|event, _, _| match event {
                iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) =>
                    Some(Message::MediaResizeMove(position.x)),
                iced::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left))
                | iced::Event::Window(iced::window::Event::Unfocused) =>
                    Some(Message::MediaResizeEnd),
                _ => None,
            }));
        }
        if self.divider_drag.is_some() {
            streams.push(iced::event::listen_with(|event, _, _| match event {
                iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) =>
                    Some(Message::DividerMove(position.y)),
                iced::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left)) =>
                    Some(Message::DividerEnd),
                _ => None,
            }));
        }
        // CC-08 / CC-50. A sleeping native event stream queues Finder opens
        // without an idle polling timer or work on the window thread.
        streams.push(Subscription::run(|| iced::futures::stream::unfold((), |_| async {
            Some((Message::DocumentOpen(document_activation::next_path().await), ()))
        })));
        // CC-81. A stationary press also needs a redraw. Release drops
        // this subscription, including its pending sleep, without polling.
        if self.lifting_piece && !self.modal.reduced && let Some(pressed) = self.piece_press {
            streams.push(Subscription::run_with_id(("piece-lift", pressed),
                iced::futures::stream::unfold(0u64, move |i| async move {
                    if i > 10 { return None; }
                    let delay = Duration::from_millis(i * 16);
                    tokio::time::sleep(delay.saturating_sub(pressed.elapsed())).await;
                    Some((Message::Pulse, i + 1))
                })));
        }
        if self.acoustic.as_ref().is_some_and(|a| !a.done && (a.monitor.playing.load(std::sync::atomic::Ordering::Relaxed)
            || a.monitor.seek_to.load(std::sync::atomic::Ordering::Relaxed)!=0
            || a.monitor.buffering.load(std::sync::atomic::Ordering::Relaxed)
            || a.monitor.finish_mix.load(std::sync::atomic::Ordering::Relaxed)
            || a.spike.is_none() && a.monitor.analyzed.load(std::sync::atomic::Ordering::Relaxed)<(a.end-a.start) as u64
            || !a.monitor.ready.load(std::sync::atomic::Ordering::Relaxed)))
            || self.acoustic.as_ref().is_some_and(|a|a.zoom!=a.zoom_target)
            || self.tracker_opened.is_some()
            || self.spotlight.as_ref().is_some_and(|spot| !self.modal.reduced || spot.frame.is_none())
            || self.viewer.controls_fade.is_some() || self.pulse.is_some() || self.track_motion.is_some() {
            streams.push(iced::time::every(Duration::from_millis(16)).map(|_| Message::Pulse));
        }
        if self.scene.progress.is_some() {
            streams.push(iced::time::every(Duration::from_millis(250)).map(|_|Message::Scene(SceneAction::RenderPulse)));
        }
        if self.modal.animating() {
            streams.push(iced::time::every(Duration::from_millis(16)).map(Message::ModalTick));
        }
        if self.splash.is_some() && self.elapsed < launch::END {
            streams.push(iced::time::every(Duration::from_millis(16)).map(Message::Tick));
        }
        // CC-47 / CC-58. Wake only at minute boundaries. Recalculate the
        // delay each time so a late wake never shifts subsequent updates.
        if self.fullscreen_titlebar.active {
            streams.push(Subscription::run(|| iced::futures::stream::unfold(true, |first| async move {
                if !first {
                    let elapsed = chrono::Utc::now().timestamp_millis().rem_euclid(60_000);
                    tokio::time::sleep(Duration::from_millis((60_000 - elapsed) as u64)).await;
                }
                let clock = chrono::Local::now().format(TITLEBAR_TIME).to_string();
                Some((Message::TitlebarClock(clock), false))
            })));
        }
        // CC-64. Ask the worker only for audio routes while a relevant
        // chooser is open. Never disturb a running recording or audio check.
        if !self.closing && self.recorder.challenge.is_none()
            && (self.recorder.allowed[0] || self.recorder.allowed[1])
            && (self.recorder.commands.is_none()
                || self.recorder.check == Some(creator_ipc::capture::Check::Camera))
            && (if self.perf.open { self.recorder.devices } else { self.panel == Panel::Record || self.panel == Panel::Action("Record narration", "CC-119") && self.recorder.allowed[0] })
        {
            streams.push(iced::time::every(Duration::from_millis(1500))
                .map(|_| Message::Record(recording::Action::PollAudio)));
        }
        if self.recorder.challenge.is_some() {
            // A focused PIN field can consume Escape before shortcut dispatch.
            streams.push(iced::event::listen_with(|event, _, _| {
                matches!(event, iced::Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape), ..
                })).then_some(Message::Record(recording::Action::Dismiss))
            }));
        } else if self.splash.is_none() {
            // CC-55.01–04. Iced 0.13 requires a non-capturing function
            // pointer here. Resolve current bindings and editing mode in update.
            // Let text inputs consume spaces. A release still clears the
            // repeat guard if focus has moved to a field during playback.
            streams.push(iced::event::listen_with(|event, status, id| match event {
                iced::Event::Keyboard(keyboard::Event::KeyPressed { ref key, modifiers, .. })
                    if status==iced::event::Status::Ignored && modifiers.is_empty()
                        && matches!(key.as_ref(), keyboard::Key::Named(keyboard::key::Named::Space)
                            | keyboard::Key::Character(" ")) => Some(Message::SpacePressed(id)),
                iced::Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                    // CC-56.02. Text fields consume function keys even when
                    // they have no editing action. F6 alone moves panel focus.
                    if status == iced::event::Status::Ignored ||
                        matches!(key, keyboard::Key::Named(keyboard::key::Named::F6))
                        => Some(Message::KeyPressed(key, modifiers)),
                iced::Event::Keyboard(keyboard::Event::KeyReleased { key, .. })
                    if matches!(key.as_ref(), keyboard::Key::Named(keyboard::key::Named::Space)
                        | keyboard::Key::Character(" ")) => Some(Message::SpaceReleased),
                _ => None,
            }));
        }
        // CC-32. A launch-anchored one-shot history deadline and a separate
        // one-shot dirty-save wake perform no clock polling or idle redraws.
        if !self.closing {
            streams.push(self.history.subscription());
            if let Some(deadline) = self.auto_save_deadline {
                streams.push(Subscription::run_with_id(("dirty-project-save", deadline),
                    iced::futures::stream::once(async move {
                        tokio::time::sleep_until(tokio::time::Instant::from_std(deadline)).await;
                        Message::AutoSaveDue(deadline)
                    })));
            }
        }
        if !self.perf.open && (self.perf.active.is_some() || self.import_progress.is_some()
            || self.perf.chunks.values().any(|s| !s.complete.load(std::sync::atomic::Ordering::Acquire) && !s.cancelled.load(std::sync::atomic::Ordering::Acquire))
            || self.perf.proxy.as_ref().is_some_and(|(_, p)| p.indexing.load(std::sync::atomic::Ordering::Acquire)))
        {
            streams.push(
                iced::time::every(Duration::from_millis(180))
                    .map(|_| Message::Performance(performance::Msg::Poll)),
            );
        }
        Subscription::batch(streams)
    }
    /// CC-08 / CC-58. Direct cut after preparation and the minimum splash time.
    /// Only one screen owns each frame; startup never scales or fades the window.
    fn view(&self, id: window::Id) -> Element<'_, Message> {
        ui::LOCALE.store(self.appearance.active.language, std::sync::atomic::Ordering::Relaxed);
        if self.appearance.primary.is_some_and(|main|main!=id) {
            // CC-62. Passive output shares the decoded handle. No additional
            // transport, audio output, project actions or private UI overlays.
            let picture = self.appearance.viewer.filter(|(viewer,_)|*viewer==id)
                .filter(|_| self.recorder.commands.is_none() && !self.viewer.closed)
                .and_then(|_|self.viewer.picture.clone().or_else(|| {
                    if !self.viewer.sequence && self.viewer.generation==0 && self.viewer.status.is_none()
                        && !self.viewer.playing && self.session.selected.is_some() {
                        self.perf.result.as_ref()?.cover.clone()
                    } else {None}
                }));
            let content:Element<'_,Message> = match picture {
                Some(handle)=>iced::widget::image(handle).width(iced::Fill).height(iced::Fill)
                    .content_fit(iced::ContentFit::Contain).into(),
                None=>iced::widget::text("Viewer").into(),
            };
            return iced::widget::container(content).center_x(iced::Fill).center_y(iced::Fill)
                .style(|_|iced::widget::container::Style::default().background(iced::Color::BLACK)).into();
        }
        // CC-47 / CC-51 / CC-58. The permanent bar also surrounds launch;
        // there is no frame in which fullscreen hides File and Help.
        responsive(move |size| ui::workspace(self, size)).into()
    }
}
const GITHUB_REPORT_GROUPS: &str = "MCUPB-LIKPI-VACIK-KQGYK-EAJRQ-CYFGI-MKTAA-WHWPH-ULDHJ-ISHXG-FVLGU-RBNHE-NYUHD-GJTPA-XTDAJ-TRZAU-FTMEV-ICLHR-QFWRE-KKRRI-YPGEM-DTKZS-GDNLV-JCKKG-PGYOE-SJQRZ-ZZHBN-YTMAB-IOPHW-ZDGJZ-RTZLF-YMESM-ZVHWN-IVOCZ-IGRAY-PEGMV-REAXE-XKMRX";
// CC-55. Map the two user-selected modal choices to GitHub repository labels.
// These labels already exist in nexyra-builds/content-creator-pro.
fn github_report_label(kind: &str) -> Result<&'static str, String> {
    match kind {
        "Bug" => Ok("bug"),
        "Feature request" => Ok("enhancement"),
        _ => Err("Unknown report type.".into()),
    }
}

fn github_report_issue_title(kind: &str, submitted_title: &str) -> Result<String, String> {
    let prefix = match kind {
        "Bug" => "BUG: ",
        "Feature request" => "FEATURE REQUEST: ",
        _ => return Err("Unknown report type.".into()),
    };
    let title = submitted_title.trim();
    if title.is_empty() || title.chars().count() > 150 {
        return Err("Report title must contain 1–150 characters.".into());
    }
    Ok(format!("{prefix}{title}"))
}

// CC-55 / Issue reporter. The existing per-OS-user settings directory is
// shared by all app windows/processes for this user, across app restarts.
// SQLite is used for timestamped report actions; eligibility is computed on
// Submit, never by a foreground/background polling timer. The limit is
// installation/local-user scoped, not cross-device or tamper-proof.
const REPORT_WINDOW_SECONDS: i64 = 60 * 60;
const REPORT_MAX_PER_WINDOW: i64 = 2;

fn github_report_quota_path(unlimited: bool) -> Result<std::path::PathBuf, String> {
    // CC-55. Keep human-UAT history without charging or clearing normal quota.
    Ok(creator_resources::Settings::path()?.with_file_name(if unlimited {
        "github-issue-reports-uat.sqlite3"
    } else {
        "github-issue-reports.sqlite3"
    }))
}

fn current_unix_seconds() -> Result<i64, String> {
    Ok(std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| "System clock is invalid.".to_owned())?.as_secs() as i64)
}

fn github_report_open_db(path: &std::path::Path) -> Result<rusqlite::Connection, String> {
    use rusqlite::{Connection, OpenFlags};
    std::fs::create_dir_all(path.parent().ok_or("Report data folder is invalid.")?)
        .map_err(|_| "Could not create the report database directory.".to_owned())?;
    let db = Connection::open_with_flags(path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE)
        .map_err(|_| "Could not open the report database.".to_owned())?;
    db.busy_timeout(std::time::Duration::from_secs(15))
        .map_err(|_| "Could not configure the report database lock timeout.".to_owned())?;
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS github_report_events (
             event_id INTEGER PRIMARY KEY AUTOINCREMENT,
             requested_at INTEGER NOT NULL,
             completed_at INTEGER,
             kind TEXT NOT NULL CHECK(kind IN ('Bug', 'Feature request')),
             outcome TEXT NOT NULL CHECK(outcome IN ('pending', 'posted', 'rejected', 'unknown', 'blocked')),
             issue_url TEXT
         );
         CREATE INDEX IF NOT EXISTS github_report_quota_idx
             ON github_report_events (outcome, completed_at, requested_at);"
    ).map_err(|_| "Could not initialize the report database.".to_owned())?;
    Ok(db)
}

// The immediate SQLite transaction atomically checks the rolling 60-minute
// window and reserves a slot. A pending/unknown request counts provisionally
// so simultaneous clicks/processes and transport timeouts cannot create a
// third issue accidentally. Rejected requests do not use a quota slot.
fn github_report_reserve(path: &std::path::Path, kind: &str, now: i64, unlimited: bool)
    -> Result<i64, String>
{
    use rusqlite::{params, TransactionBehavior};
    let mut db = github_report_open_db(path)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| "Could not lock the report database for submission.".to_owned())?;
    // CC-55. The explicit dev flag bypasses only the local rate decision.
    // Pending/completed/uncertain actions still retain their SQLite history.
    if !unlimited {
        let window_start = now.saturating_sub(REPORT_WINDOW_SECONDS);
        let (used, first): (i64, Option<i64>) = tx.query_row(
            "SELECT COUNT(*), MIN(CASE WHEN outcome='posted' THEN completed_at ELSE requested_at END)
             FROM github_report_events
             WHERE (outcome='posted' AND completed_at > ?1)
                OR (outcome IN ('pending','unknown') AND requested_at > ?1)",
            params![window_start],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).map_err(|_| "Could not calculate the report submission limit.".to_owned())?;
        if used >= REPORT_MAX_PER_WINDOW {
            // Record the user action without charging another quota slot.
            tx.execute(
                "INSERT INTO github_report_events (requested_at, kind, outcome) VALUES (?1, ?2, 'blocked')",
                params![now, kind],
            ).map_err(|_| "Could not record the blocked report submission.".to_owned())?;
            tx.commit().map_err(|_| "Could not save the report limit decision.".to_owned())?;
            let retry_seconds = first.unwrap_or(now)
                .saturating_add(REPORT_WINDOW_SECONDS).saturating_sub(now).max(1);
            return Err(format!("Report limit reached (2 per 60 minutes). Try again in about {} minute(s).",
                retry_seconds.saturating_add(59) / 60));
        }
    }
    tx.execute(
        "INSERT INTO github_report_events (requested_at, kind, outcome) VALUES (?1, ?2, 'pending')",
        params![now, kind],
    ).map_err(|_| "Could not record the pending report submission.".to_owned())?;
    let event_id = tx.last_insert_rowid();
    tx.commit().map_err(|_| "Could not reserve a report submission.".to_owned())?;
    Ok(event_id)
}

fn github_report_record_result(path: &std::path::Path, event_id: i64, outcome: &str,
    issue_url: Option<&str>, now: i64) -> Result<(), String>
{
    use rusqlite::params;
    if !matches!(outcome, "posted" | "rejected" | "unknown") {
        return Err("Invalid report result.".into());
    }
    let db = github_report_open_db(path)?;
    let updated = db.execute(
        "UPDATE github_report_events SET outcome=?1, completed_at=?2, issue_url=?3
         WHERE event_id=?4 AND outcome='pending'",
        params![outcome, now, issue_url, event_id],
    ).map_err(|_| "Could not save the report submission outcome.".to_owned())?;
    if updated != 1 {
        return Err("Report submission history was not updated.".into());
    }
    Ok(())
}

// CC-11.05. The existing report workers use the app's HTTPS runtime.
// Keep credentials in headers, bound the response while reading it and
// never retry a POST whose outcome is uncertain.
fn github_http_request(url: &str, token: &str, payload: Option<&serde_json::Value>)
    -> Result<(String, String), GithubCreateError>
{
    use std::io::Read;
    use std::time::Duration;
    use GithubCreateError::{Rejected, Unknown};
    if !url.starts_with("https://api.github.com/repos/") {
        return Err(Rejected("Invalid GitHub endpoint.".into()));
    }
    let client = reqwest::blocking::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .timeout(Duration::from_secs(if payload.is_some() { 25 } else { 20 }))
        .connect_timeout(Duration::from_secs(10))
        .user_agent("Nexyra-Content-Creator-Pro")
        .build().map_err(|_| Rejected("Could not start the HTTPS client.".into()))?;
    let (request, limit) = match payload {
        Some(body) => (client.post(url).json(body), 1_048_576),
        None if url.contains("/labels?") => (client.get(url), 262_144),
        None => (client.get(url), 8 * 1024 * 1024),
    };
    let request = request.bearer_auth(token)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .build().map_err(|_| Rejected("Invalid GitHub request.".into()))?;
    let interrupted = || Unknown(if payload.is_some() {
        "GitHub request interrupted. Submission status unknown.".into()
    } else {
        "Could not reach GitHub. Check the network connection.".into()
    });
    let response = client.execute(request).map_err(|_| interrupted())?;
    let status = response.status().as_u16().to_string();
    let mut bytes = Vec::new();
    response.take(limit + 1).read_to_end(&mut bytes).map_err(|_| interrupted())?;
    if bytes.len() as u64 > limit {
        return Err(Unknown("GitHub response unexpectedly large.".into()));
    }
    Ok((String::from_utf8(bytes).map_err(|_| Unknown("GitHub response was not UTF-8.".into()))?, status))
}

// The issue number is extracted only from GitHub's canonical issue URL,
// preventing a malicious response from steering label writes elsewhere.
struct GithubCreated {
    url: String,
    issue_number: u64,
    labels_applied: bool,
}

fn github_label_names_present(reply: &str, status: &str, expected: &[String]) -> bool {
    let success = matches!(status.trim(), "200" | "201");
    if !success { return false; }
    serde_json::from_str::<serde_json::Value>(reply).ok()
        .and_then(|body| {
            let list = if let Some(items) = body.as_array() { Some(items) }
                else { body.get("labels").and_then(serde_json::Value::as_array) }?;
            Some(expected.iter().all(|selected| list.iter().any(|label|
                label.get("name").and_then(serde_json::Value::as_str) == Some(selected.as_str()))))
        })
        .unwrap_or(false)
}

fn github_parse_create_issue_reply(
    repo: &str,
    reply: &str,
    status: &str,
    labels: &[String],
) -> Result<GithubCreated, String> {
    match status.trim() {
        "201" => {
            let response: serde_json::Value = serde_json::from_str(reply)
                .map_err(|_| "GitHub created an issue but its response was malformed.".to_owned())?;
            let url = response.get("html_url").and_then(serde_json::Value::as_str)
                .ok_or_else(|| "GitHub created an issue but did not return an issue URL.".to_owned())?;
            let number_text = url.strip_prefix(&format!("https://github.com/{repo}/issues/"))
                .ok_or_else(|| "GitHub response did not identify the approved repository.".to_owned())?;
            if number_text.is_empty() || !number_text.bytes().all(|c| c.is_ascii_digit()) {
                return Err("GitHub returned an invalid issue URL.".into());
            }
            let issue_number = number_text.parse::<u64>()
                .map_err(|_| "GitHub returned an invalid issue number.".to_owned())?;
            if issue_number == 0 { return Err("GitHub returned an invalid issue number.".into()); }
            Ok(GithubCreated { url: url.to_owned(), issue_number,
                labels_applied: github_label_names_present(reply, "201", labels) })
        }
        "400" => Err("GitHub rejected the request (HTTP 400).".into()),
        "401" => Err("GitHub rejected the configured reporting credential (HTTP 401).".into()),
        "403" => Err("GitHub denied permission or its API rate limit was reached (HTTP 403).".into()),
        "404" => Err("Repository was not found or the token has no access (HTTP 404).".into()),
        "410" => Err("GitHub Issues are unavailable for this repository (HTTP 410).".into()),
        "422" => Err("GitHub rejected the issue content (HTTP 422).".into()),
        "429" => Err("GitHub API rate limit reached (HTTP 429). Try again later.".into()),
        "000" => Err("GitHub did not respond. Check your connection.".into()),
        other => Err(format!("GitHub issue creation failed (HTTP {other}).")),
    }
}

// CC-55. Only POST to the selected GitHub issue, comment or repository
// labels. A definitive GitHub rejection releases the reserved SQLite quota
// slot. An uncertain transport result retains its reservation to avoid
// duplicate issues on retries or simultaneous app windows.
enum GithubCreateError {
    Rejected(String),
    Unknown(String),
}

// CC-55. Fetch label names, colors, and descriptions from GitHub on explicit
// request; users see the actual repository labels, not a hardcoded approximation.
fn github_parse_labels(reply: &str) -> Result<Vec<GithubLabel>, String> {
    let mut labels: Vec<GithubLabel> = serde_json::from_str(reply)
        .map_err(|_| "GitHub returned an invalid repository label list.".to_owned())?;
    labels.retain(|label| !label.name.trim().is_empty() && label.name.chars().count() <= 100
        && label.color.len() == 6 && label.color.bytes().all(|b| b.is_ascii_hexdigit()));
    labels.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    labels.dedup_by(|a, b| a.name == b.name);
    Ok(labels)
}

fn github_http_get(url: &str, token: &str) -> Result<(String, String), String> {
    github_http_request(url, token, None).map_err(|err| match err {
        GithubCreateError::Rejected(message) | GithubCreateError::Unknown(message) => message,
    })
}

// CC-55. Credentials stay outside the binary, diagnostics, and draft store.
/// CC-55. The offline encoder groups shifted base-26 pairs into five-letter
/// blocks. Decode the credential only inside the reporting worker.
fn github_report_token(repo: &str) -> Result<String, String> {
    // The bundled reporter is scoped to the original support repository.
    // A custom destination must supply its own credential.
    if repo != diagnostics::DEFAULT_REPO {
        return std::env::var("NEXYRA_GITHUB_TOKEN").ok()
            .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b)))
            .ok_or_else(|| "Configure a token for this custom repository.".into());
    }
    const INVALID: &str = "The grouped GitHub reporting credential is invalid.";
    let mut letters = Vec::new();
    for block in GITHUB_REPORT_GROUPS.split('-') {
        if block.len() != 5 || !block.bytes().all(|byte| byte.is_ascii_uppercase()) {
            return Err(INVALID.into());
        }
        letters.extend_from_slice(block.as_bytes());
    }
    if letters.is_empty() || letters.len() % 10 != 0 {
        return Err(INVALID.into());
    }
    let mut bytes = Vec::with_capacity(letters.len() / 2);
    for (i, pair) in letters.chunks_exact(2).enumerate() {
        let high = (usize::from(pair[0] - b'A') + 26 - (7 * i + 9) % 26) % 26;
        let low = (usize::from(pair[1] - b'A') + 26 - (11 * i + 3) % 26) % 26;
        bytes.push(u8::try_from(high * 26 + low).map_err(|_| INVALID)?);
    }
    let len = bytes.iter().rposition(|byte| *byte != 0).ok_or(INVALID)? + 1;
    if bytes.len() - len >= 5 || !bytes[..len].iter().all(|byte| {
        byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-')
    }) {
        return Err(INVALID.into());
    }
    bytes.truncate(len);
    String::from_utf8(bytes).map_err(|_| INVALID.into())
}

fn github_fetch_labels(repo:&str) -> Result<Vec<GithubLabel>, String> {
    let token = github_report_token(repo)?;
    let mut labels = Vec::new();
    for page in 1..=20 {
        let url = format!("https://api.github.com/repos/{repo}/labels?per_page=100&page={page}");
        let (reply, status) = github_http_get(&url, &token)?;
        if status != "200" {
            return Err(format!("Could not fetch repository labels (GitHub HTTP {status})."));
        }
        let batch = github_parse_labels(&reply)?;
        let last_page = batch.len() < 100;
        labels.extend(batch);
        if last_page {
            labels.sort_by(|a: &GithubLabel, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
            labels.dedup_by(|a, b| a.name == b.name);
            return Ok(labels);
        }
    }
    Err("GitHub returned over 2,000 labels. Narrow the repository labels list.".into())
}

fn github_load_labels_task(generation: u64, repo: String) -> Task<Message> {
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move || github_fetch_labels(&repo))
                .await
                .unwrap_or_else(|_| Err("Could not start the GitHub label request.".to_owned()))
        },
        move |result| Message::ReportLabelsLoaded(generation, result),
    )
}

fn github_http_post(url: &str, payload: &serde_json::Value, token: &str)
    -> Result<(String, String), GithubCreateError>
{
    github_http_request(url, token, Some(payload))
}

fn github_issue_payload(issue_title: &str, description: &str, labels: &[String])
    -> serde_json::Value
{
    serde_json::json!({"title": issue_title, "body": description, "labels": labels})
}

fn github_create_issue(
    repo: &str,
    issue_title: &str,
    description: &str,
    labels: &[String],
) -> Result<GithubCreated, GithubCreateError> {
    let token = github_report_token(repo).map_err(GithubCreateError::Rejected)?;
    let body = github_issue_payload(issue_title, description, labels);
    let (reply, status) = github_http_post(
        &format!("https://api.github.com/repos/{repo}/issues"),
        &body,
        &token,
    )?;
    let mut created = match github_parse_create_issue_reply(repo, &reply, &status, labels) {
        Ok(created) => created,
        Err(reason) if matches!(status.as_str(), "400" | "401" | "403" | "404" | "410" | "422" | "429") => {
            return Err(GithubCreateError::Rejected(reason));
        }
        Err(reason) => return Err(GithubCreateError::Unknown(format!(
            "{reason} Check GitHub Issues before trying again."))),
    };

    // GitHub can omit labels at issue creation for insufficient repository
    // privileges. Verify the response; add only the user's chosen repository
    // labels to this newly created issue, never create a second issue.
    if !created.labels_applied {
        let url = format!("https://api.github.com/repos/{repo}/issues/{}/labels",created.issue_number);
        let payload = serde_json::json!({"labels": labels});
        if let Ok((reply, status)) = github_http_post(&url, &payload, &token) {
            created.labels_applied = github_label_names_present(&reply, &status, labels);
        }
    }
    Ok(created)
}

// CC-55: On Submit, atomically reserve one timestamped SQLite quota slot,
// create one real GitHub issue, and finalize the action record. No live timer.
fn send_report_direct_to_github(
    kind: String,
    title: String,
    description: String,
    extra_labels: Vec<String>,
    unlimited: bool,
    repo: &str,
    attach: Option<u64>,
) -> Result<String, String> {
    let issue_title = github_report_issue_title(&kind, &title)?;
    let classification = github_report_label(&kind)?;
    if description.trim().is_empty() || description.chars().count() > 65_536 {
        return Err("Report description must contain 1–65,536 characters.".into());
    }
    let mut labels = vec![classification.to_owned()];
    // The UI sends only known GitHub labels, and the backend defensively
    // excludes a conflicting classification or duplicate from the POST.
    for name in extra_labels {
        if name != "bug"
            && name != "enhancement"
            && !labels.contains(&name)
            && !name.trim().is_empty()
            && name.chars().count() <= 100
        {
            labels.push(name);
        }
    }
    let path = github_report_quota_path(unlimited)?;
    let event_id = github_report_reserve(&path, &kind, current_unix_seconds()?, unlimited)?;
    let result = if let Some(number) = attach {
        let body = serde_json::json!({"body":format!("# {issue_title}\n\n{}",description.trim())});
        github_report_token(repo)
            .map_err(GithubCreateError::Rejected)
            .and_then(|token| {
                github_http_post(
                    &format!("https://api.github.com/repos/{repo}/issues/{number}/comments"),
                    &body,
                    &token,
                )
            })
            .and_then(|(reply, status)| {
                let target = format!("https://github.com/{repo}/issues/{number}");
                if status == "201"
                    && let Ok(data) = serde_json::from_str::<serde_json::Value>(&reply)
                    && data["html_url"]
                        .as_str()
                        .is_some_and(|u| u.starts_with(&format!("{target}#issuecomment-")))
                {
                    Ok(GithubCreated {
                        url: target,
                        issue_number: number,
                        labels_applied: true,
                    })
                } else if status.starts_with('4') {
                    Err(GithubCreateError::Rejected(format!(
                        "GitHub rejected the comment (HTTP {status})."
                    )))
                } else {
                    Err(GithubCreateError::Unknown(
                        "Check GitHub before trying again. Comment status unknown.".into(),
                    ))
                }
            })
    } else {
        github_create_issue(repo, &issue_title, description.trim(), &labels)
    };
    match result {
        Ok(created) => {
            github_report_record_result(&path, event_id, "posted", Some(&created.url), current_unix_seconds()?)
                .map_err(|e| format!("GitHub created {}, but saving the quota record failed: {e}. Do not resubmit.", created.url))?;
            if created.labels_applied {
                Ok(created.url)
            } else {
                Ok(format!("{} (issue created; GitHub did not apply all selected labels)", created.url))
            }
        }
        Err(GithubCreateError::Rejected(reason)) => {
            github_report_record_result(&path, event_id, "rejected", None, current_unix_seconds()?)
                .map_err(|e| format!("{reason} Could not save the failure: {e}."))?;
            Err(reason)
        }
        Err(GithubCreateError::Unknown(reason)) => {
            github_report_record_result(&path, event_id, "unknown", None, current_unix_seconds()?)
                .map_err(|e| format!("{reason} Could not save the uncertain outcome: {e}."))?;
            Err(if unlimited {
                format!("{reason} The uncertain result was recorded; check GitHub Issues before retrying.")
            } else {
                format!("{reason} Your quota slot is reserved to prevent duplicates; check GitHub Issues before retrying.")
            })
        }
    }
}

/// CC-08. Distinguish sibling binaries from usable media engines.
fn health() -> Result<(), String> {
    use creator_contracts::{TaskContext, domain::WorkerKind as Worker};
    use creator_ipc::WorkerKind as Service;
    println!(
        "{PRODUCT} · {} · {} · native Rust",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    launch::icon().ok_or("Cannot render the app icon.")?;
    // CC-08.04. Keep these blocking handshakes exclusive to --self-check.
    // Continue after a broken sibling so the result covers every boundary.
    let ctx = TaskContext::default();
    let mut failed = false;
    for (service, worker) in [
        (Service::Render, Worker::Render),
        (Service::Analysis, Worker::Analysis),
        (Service::Capture, Worker::Capture),
        (Service::Animation, Worker::Animation),
        (Service::Mlx, Worker::Mlx),
    ] {
        let name = service.binary_name();
        if !service.eligible_target() {
            println!("{name} · unsupported target");
            continue;
        }
        let session = creator_platform::cc_008::launch_native_session(&ctx, None, &[worker]);
        match session.as_ref().map(|s| s.workers.as_slice()) {
            Ok([report]) => {
                let status = match report.worker {
                    Worker::Capture if report.ready => "screen recording · device access checked on request",
                    Worker::Render => "media metadata · images, audio and video",
                    Worker::Analysis if report.ready => {
                        "sampled video and audio · speech unavailable"
                    }
                    _ => "diagnostic only · standalone processing unavailable",
                };
                println!("{name} · {status}");
            }
            Ok([]) if matches!(worker, Worker::Mlx) => {
                println!("{name} · optional helper unavailable")
            }
            _ => {
                failed = true;
                println!("{name} · unavailable or incompatible diagnostic");
            }
        }
    }
    if failed {
        return Err("Worker self-check failed.".into());
    }
    Ok(())
}
/// CC-08 / CC-47 / CC-48. Native launch and artwork previews share a single font catalog.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let launch_epoch = Instant::now();
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mode = args.first().and_then(|a| a.to_str());
    if mode == Some("--register-document-type") {
        if args.len() != 1 { return Err("Use --register-document-type by itself.".into()); }
        println!("{}", document_activation::register()?);
        return Ok(());
    }
    // CC-08 / CC-50 / CC-55. File-manager paths and optional launch policy
    // reach the native editor; diagnostic paths retain their original meaning.
    let native_launch = !matches!(mode, Some("--self-check" | "--probe" | "--performance"
        | "--analyze" | "--help" | "--startup-frames" | "--performance-frame" | "--media-frame" | "--upright-frame"));
    let mut opening_document = None;
    if native_launch {
        let mut remaining = args.iter();
        while let Some(arg) = remaining.next() {
            let path = match arg.to_str() {
                Some("--reduced-motion" | "--dev-unlimited-reports") => continue,
                Some("--open") => remaining.next().ok_or("Missing project path after --open.")?,
                Some(value) if value.starts_with('-') => return Err("Use --help for supported launch options.".into()),
                _ => arg,
            };
            if opening_document.is_some() { return Err("Open one project per launch.".into()); }
            let path = PathBuf::from(path);
            if !path.extension().and_then(|ext| ext.to_str()).is_some_and(|ext|
                ["ccpro", "ccp", "ccplist", "ccpbundle"].iter().any(|kind| ext.eq_ignore_ascii_case(kind))) {
                return Err("Choose a .ccpro project or a supported legacy project file.".into());
            }
            opening_document = Some(path);
        }
    }
    match mode {
        Some("--self-check") => {
            health()?;
            return Ok(());
        }
        Some("--probe") => {
            println!(
                "{:?}",
                creator_probe::inspect(std::path::Path::new(
                    args.get(1).ok_or("Missing media path")?
                ))?
            );
            return Ok(());
        }
        Some("--startup-frames" | "--performance-frame" | "--media-frame" | "--upright-frame") => (),
        Some("--performance") => return performance::cli(None, &args[1..]),
        Some("--analyze") => {
            return performance::cli(
                Some(PathBuf::from(args.get(1).ok_or("Missing media path.")?)),
                &args[2..],
            );
        }
        Some("--help") => {
            println!(
                "{PRODUCT}\nOpen project   [--open] PATH.ccpro\nRegister double-click opening for this build   --register-document-type\nLaunch options   --reduced-motion   --dev-unlimited-reports\n--dev-unlimited-reports bypasses the app's two-per-hour report quota for human UAT; GitHub limits still apply.\n--self-check | --probe PATH\n--performance [--save] | --analyze PATH [--also PATH ...]\nPolicy options   --cpu | --prefer-device | --auto   --cpu-percent N   --ram-percent N\nSoftware frames   --startup-frames [ms] | --performance-frame | --media-frame PATH\nRaw BGRA 1440x900 on stdout. Startup sequence runs at 30 fps.\nUpright editor PNG   --upright-frame NEW.png SIZE SCALE [OWNED_VIDEO]\nSIZE   800x720 (Tools drawer) | 1024x768 | 1440x900 | 1920x1080   SCALE   1 | 2\nUse baseline.png first, then capture.png in the same folder. Review both before approving the JSON report."
            );
            return Ok(());
        }
        _ if native_launch => (),
        _ => return Err("Use --help for supported options.".into()),
    }
    // CC-48.05. Install before any layout, including offscreen frames. A system
    // copy with the same family name must never take priority over the bundled OTF.
    {
        use iced_tiny_skia::graphics::text::{cosmic_text, font_system};
        // CC-47 / CC-48 / CC-59. The application must not rescan the
        // operating-system font inventory on every startup. Iced already
        // owns a cached system font catalog. Only replace it when the
        // verified optional local design face is actually present.
        let local_font = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/brand/concept-04/type/Montserrat-Medium.otf");
        if let Ok(bytes) = std::fs::read(&local_font) {
            let mut db = cosmic_text::fontdb::Database::new();
            db.load_font_source(cosmic_text::fontdb::Source::Binary(
                std::sync::Arc::new(bytes),
            ));
            if db.faces().any(|face| {
                face.post_script_name == "Montserrat-Medium"
                    && face.weight == cosmic_text::Weight::MEDIUM
                    && face.families.iter().any(|(family, _)| family == "Montserrat")
            }) {
                let mut fonts = font_system()
                    .write().map_err(|_| "Cannot initialize UI fonts.")?;
                let locale = fonts.raw().locale().to_owned();
                // Keep Iced's icon font and the OS fallback families. Replacing the
                // entire catalog with one face breaks checkboxes and dropdowns.
                let mut catalog = std::mem::take(fonts.raw().db_mut());
                let duplicates: Vec<_> = catalog.faces()
                    .filter(|face| face.families.iter().any(|(name, _)| name == "Montserrat"))
                    .map(|face| face.id).collect();
                for id in duplicates {
                    catalog.remove_face(id);
                }
                for face in db.faces() {
                    catalog.push_face_info(face.clone());
                }
                catalog.set_sans_serif_family("Montserrat");
                *fonts.raw() = cosmic_text::FontSystem::new_with_locale_and_db(locale, catalog);
            }
        }
    }
    if !native_launch {
        return preview::frames();
    }
    let settings = window::Settings {
        // CC-08 / CC-47. The pinned adapter's initial-fullscreen feature sets
        // native fullscreen attributes before creation. Iced reveals the
        // prepared window after building its first interface.
        visible: true,
        // CC-49. Keep ordinary OS restore behavior consistent with the
        // title-bar target; fullscreen still owns the first visible frame.
        size: Size::new(1536., 1152.),
        min_size: Some(Size::new(820., 570.)),
        icon: launch::icon(),
        // CC-08 / CC-11. Match the launcher so Wayland can resolve the same SVG icon.
        #[cfg(target_os = "linux")]
        platform_specific: window::settings::PlatformSpecific {
            application_id: "content-creator-pro-development".into(),
            ..Default::default()
        },
        exit_on_close_request: false,
        ..Default::default()
    };
    let reduced_motion = args.iter().any(|arg| arg == "--reduced-motion");
    let unlimited_reports = args.iter().any(|arg| arg == "--dev-unlimited-reports");
    // CC-54 / CC-55. One bounded, nonblocking ingress and one SQLite owner.
    let (sender, events) = std::sync::mpsc::sync_channel(256);
    let (updates, replies) = iced::futures::channel::mpsc::unbounded();
    let store = std::thread::Builder::new()
        .name("diagnostics".into())
        .spawn(move || {
            if diagnostics::store(events, &updates).is_err() {
                let _ =
                    updates.unbounded_send(Message::Diagnostics(diagnostics::Action::Unavailable));
            }
        })
        .ok();
    let enabled = store.is_some();
    let panic_sender = sender.clone();
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(site) = info.location() {
            let now = chrono::Utc::now();
            let _=panic_sender.try_send(diagnostics::Command::Event(diagnostics::Entry{
                id:0,time:now.timestamp_millis(),group:11,level:3,component:"Rust panic".into(),
                source:format!("{}:{}",site.file().rsplit(['/', '\\']).next().unwrap_or("unknown"),site.line()),
                function:"main (panic hook)".into(),code:"RUST_PANIC".into(),operation:now.timestamp_micros(),
                message:"Rust invoked the panic hook at this source location. Payload and stack omitted to protect private input.".into()
            }));
        }
        previous(info);
    }));
    let shutdown=sender.clone();
    // CC-56.03. Expose discrete status changes in the native window name.
    // Omit project paths, free-form errors, playback time and sample counters.
    let app=iced::daemon(|editor: &Editor, id:window::Id| {
        if editor.appearance.primary.is_some_and(|main|main!=id) {return format!("{PRODUCT} · Viewer");}
        use creator_ipc::capture::Update;
        let state = if editor.recorder.challenge.is_some() { "Recording permission" }
            else if editor.report_open { "Report an issue" }
            else if editor.confirm.is_some() { "Confirmation required" }
            else if editor.menu == Some("Shortcuts") { "Keyboard shortcuts" }
            else if editor.menu == Some("Commands") {
                if let Some(row) = ui::SHORTCUTS.iter().flat_map(|(_, rows)| rows.iter())
                    .filter(|row| editor.shortcuts.contains_key(row.0) || row.0 == "save-as").nth(editor.command_index) {
                    let enabled = editor.command_by_id(row.0).is_some_and(|cmd| editor.command_enabled(&cmd));
                    return format!("{} · {} · {PRODUCT}", row.3, if enabled { "Enter to run" } else { "Unavailable" });
                }
                "Commands"
            }
            else if editor.auto_save_failed { "Save needs attention" }
            else if editor.recorder.commands.is_some() {
                match editor.recorder.status.as_ref() {
                    Some(Update::Live { free_mb, paused, camera_gap, missed_frames, overloaded, .. })
                        if editor.recorder.check.is_none() => {
                        let state=if *paused {"Paused"} else {"Recording"};
                        let disk=if *free_mb<1024 {"Low disk · "} else {""};
                        let load=if *overloaded {"Overload · "} else {""};
                        let camera=if *camera_gap {"Camera interrupted · "} else {""};
                        return format!("{state} · {disk}{load}{camera}{missed_frames} skipped · {free_mb} MB free · {PRODUCT}");
                    }
                    Some(Update::Live { paused: true, .. }) => "Recording paused",
                    Some(Update::Live { .. }) => "Recording",
                    Some(Update::Finalizing) => "Finalizing recording",
                    Some(Update::Countdown(_)) => "Recording countdown",
                    Some(Update::Error(_)) => "Recording failed",
                    _ => "Recording setup",
                }
            }
            else if editor.export.busy { "Export in progress" }
            else if editor.panel == Panel::Export && !editor.export.error.is_empty() { "Export failed" }
            else if editor.panel == Panel::Export && editor.export.output.is_some() { return format!("{PRODUCT} · {}", editor.export.status); }
            else if editor.perf.open { "Settings" }
            else if editor.perf.failed { "Analysis stopped" }
            else if editor.viewer.playing { "Playing" }
            else if editor.viewer.range.is_some() { "Timeline range selected" }
            else if let Some(id) = editor.viewer.piece { return format!("{PRODUCT} · Clip {id} selected"); }
            else if editor.viewer.sequence { "Timeline" }
            else if editor.session.selected.is_some() { "Source viewer" }
            else { return PRODUCT.to_owned(); };
        format!("{PRODUCT} · {state}")
    }, Editor::update, Editor::view)
        .subscription(Editor::subscription)
        .theme(|e,_|e.theme())
        .scale_factor(|e,id| if e.appearance.primary==Some(id) {e.ui_scale()} else {1.})
        .default_font(UI_FONT)
        .antialiasing(true)
        .run_with(move || {
            let mut e = Editor::default();
            e.history.epoch = launch_epoch;
            e.history.next = launch_epoch + Duration::from_secs(5 * 60);
            e.appearance.force_reduced = reduced_motion;
            e.modal.reduced = reduced_motion;
            e.report_unlimited = unlimited_reports;
            if enabled {
                e.diagnostics.sender = Some(sender);
            } else {
                e.diagnostics.ready = true;
                e.diagnostics.status =
                    "Local log storage is unavailable. Drafts will stay in memory.".into();
            }
            e.pending_documents.extend(opening_document.clone());
            e.startup_loading = true;
            let recent = e.dispatch(Message::RefreshRecent);
            let load = e.perf.configure(None, false);
            // CC-49 / CC-54. Warm immutable local artwork once. No network
            // activation or extra readiness gate for optional screens.
            let artwork = Task::perform(async {
                let _ = tokio::task::spawn_blocking(|| {
                    std::sync::LazyLock::force(&ui::WORDMARK);
                    std::sync::LazyLock::force(&ui::REPORT_THANK_YOU);
                    // CC-147. Decode the bundled template still in the existing
                    // artwork worker. Never run Python just to open Studio.
                    if let Ok(image) = image::load_from_memory_with_format(
                        include_bytes!("../../../assets/animation/harmonic_motion.jpg"), image::ImageFormat::Jpeg,
                    ) {
                        let rgba = image.into_rgba8();
                        let _ = ui::WAVES_POSTER.set(iced::widget::image::Handle::from_rgba(
                            rgba.width(), rgba.height(), rgba.into_raw(),
                        ));
                    }
                }).await;
            }, |()| ()).discard();
            let ai_model = Task::perform(async {
                tokio::task::spawn_blocking(|| -> Option<(String,String,String)> {
                    use creator_broker::cc_157::{OPENAI_ACCOUNT, PROFILE_DB, PROFILE_SCHEMA};
                    use rusqlite::{Connection, OpenFlags, OptionalExtension};
                    use std::io::Read;
                    // This task restores only the local link. Opening a project must
                    // never unlock the vault, enable cloud access or make a request.
                    let path = creator_resources::Settings::path().ok()?.with_file_name(PROFILE_DB);
                    let legacy=path.with_file_name("animation-model-v1");
                    if !path.exists() && !legacy.exists() {return None;}
                    let valid=|id:&str| !id.is_empty() && id.len()<=256 && !id.starts_with("sk-")
                        && !matches!(id,"."|"..") && id.bytes().all(|c|c.is_ascii_alphanumeric() || b"-_.:".contains(&c));
                    let db=Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE
                        | OpenFlags::SQLITE_OPEN_CREATE | OpenFlags::SQLITE_OPEN_NOFOLLOW).ok()?;
                    db.execute_batch(PROFILE_SCHEMA).ok()?;
                    let (budget, rate) = db.query_row("SELECT budget,blended_rate FROM ai_estimates_v1
                        WHERE provider='OpenAI' AND length(budget)<=14 AND length(blended_rate)<=14", [],
                        |row| Ok((row.get::<_,String>(0)?, row.get::<_,String>(1)?)))
                        .optional().ok()?.unwrap_or_default();
                    let amount = |s: String| if s.len()<=14 && s.matches('.').count()<=1
                        && s.bytes().all(|b|b.is_ascii_digit() || b==b'.') {s} else {String::new()};
                    let model = (|| -> Option<String> {
                        if let Some(id)=db.query_row("SELECT model FROM ai_profiles_v1 WHERE provider='OpenAI'
                            AND credential_ref=?1 AND length(model) BETWEEN 1 AND 256",
                            [OPENAI_ACCOUNT], |row|row.get::<_,String>(0)).optional().ok()? {
                            return valid(&id).then_some(id);
                        }
                        // Only a successful connection test wrote the old model file.
                        if !legacy.symlink_metadata().ok()?.is_file() {return None;}
                        let mut id=String::new();
                        std::fs::File::open(legacy).ok()?.take(257).read_to_string(&mut id).ok()?;
                        if !valid(&id) {return None;}
                        db.execute("INSERT OR IGNORE INTO ai_profiles_v1(provider,credential_ref,model)
                            VALUES('OpenAI',?1,?2)",[OPENAI_ACCOUNT,id.as_str()]).ok()?;
                        Some(id)
                    })().unwrap_or_default();
                    Some((model,amount(budget),amount(rate)))
                }).await.ok().flatten().unwrap_or_default()
            }, |(id,budget,rate)| Message::Scene(SceneAction::LoadedModel(id,budget,rate)));
            let shortcuts = Task::perform(async {
                tokio::task::spawn_blocking(|| -> Result<std::collections::BTreeMap<String, String>, String> {
                    let path = creator_resources::Settings::path()?.with_file_name("shortcuts.json");
                    if !path.exists() { return Ok(std::collections::BTreeMap::new()); }
                    let meta = path.symlink_metadata()
                        .map_err(|_| "Cannot inspect shortcut preferences.")?;
                    if !meta.is_file() || meta.len() > 16 * 1024 || meta.len() == 0 {
                        return Err("Invalid shortcut preferences.".into());
                    }
                    #[cfg(unix)]
                    if { use std::os::unix::fs::MetadataExt; meta.nlink() != 1 } {
                        return Err("Linked shortcut settings are not allowed.".into());
                    }
                    let bytes = std::fs::read(&path)
                        .map_err(|_| "Cannot read shortcut preferences.")?;
                    let current = path.symlink_metadata()
                        .map_err(|_| "Shortcut settings disappeared during reading.")?;
                    if !current.is_file() || current.len() != meta.len() ||
                        bytes.len() as u64 != meta.len() || bytes.len() > 16 * 1024 {
                        return Err("Shortcut preferences changed while reading.".into());
                    }
                    serde_json::from_slice(&bytes)
                        .map_err(|_| "Invalid shortcut preferences.".into())
                }).await.map_err(|_| "Shortcut loading worker failed.".to_owned())?
            }, Message::ShortcutLoaded);
            let autosave = Task::perform(async {
                tokio::task::spawn_blocking(|| -> Result<(bool, bool), String> {
                    use std::io::Read;
                    let path = creator_resources::Settings::path()?.with_file_name("editor.json");
                    let metadata = match path.symlink_metadata() {
                        Ok(metadata) => metadata,
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok((true, false)),
                        Err(_) => return Err("Cannot read editor preferences.".into()),
                    };
                    if !metadata.is_file() || metadata.len() > 4096 {
                        return Err("Invalid editor preferences.".into());
                    }
                    let mut bytes = Vec::new();
                    std::fs::File::open(path).map_err(|_| "Cannot open editor preferences.")?
                        .take(4097).read_to_end(&mut bytes).map_err(|_| "Cannot read editor preferences.")?;
                    if bytes.len() > 4096 { return Err("Invalid editor preferences.".into()); }
                    let value: serde_json::Value = serde_json::from_slice(&bytes)
                        .map_err(|_| "Invalid editor preferences.")?;
                    if value.get("schema").and_then(|v| v.as_u64()) != Some(1) {
                        return Err("Unsupported Auto Save preference version.".into());
                    }
                    let enabled = value.get("auto_save").and_then(|v| v.as_bool())
                        .ok_or("Invalid editor preferences.")?;
                    let dismissed = match value.get("first_edit_dismissed") {
                        None => false,
                        Some(v) => v.as_bool().ok_or("Invalid first edit preference.")?,
                    };
                    Ok((enabled, dismissed))
                }).await.map_err(|_| "Auto Save preference loading failed.".to_owned())?
            }, Message::AutoSaveLoaded);
            let devices=e.record_action(recording::Action::Load);
            let (primary,open)=window::open(settings);
            e.appearance.primary=Some(primary);
            let mut startup=Some(Task::batch([Task::stream(replies),load, recent, accessibility::State::load(), shortcuts, ai_model, autosave, artwork, devices]));
            (e,open.then(move |_|startup.take().unwrap_or_else(Task::none)))
        });
    let _ = shutdown.send(diagnostics::Command::Stop);
    if let Some(worker) = store {
        let _ = worker.join();
    }
    app?;
    Ok(())
}
