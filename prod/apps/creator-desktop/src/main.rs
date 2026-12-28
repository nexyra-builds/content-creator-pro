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
#[cfg(not(feature = "gpu-ui"))]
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
    Open,
    OpenPath(PathBuf),
    DeleteLayer(u64, String),
    DeleteMedia(usize, String, u64),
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
#[derive(Debug, Clone)]
enum Message {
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
    SpaceReleased,
    Intent(Intent),
    // CC-08 / CC-50. Native document requests wait for startup and the
    // existing Save/Discard/Cancel guard; they never become media imports.
    DocumentOpen(PathBuf),
    Save,
    SaveAs,
    Upload(&'static str),
    Documentation,
    DocumentationOpened(Result<(), String>),
    AutoSaveToggle,
    AutoSaveLoaded(Result<bool, String>),
    AutoSaveStored(bool, Result<Option<String>, String>),
    AutoSaveDue(Instant),
    StillImageReady(std::sync::Arc<creator_contracts::TaskContext>, PathBuf, [u8; 32],
        Result<iced::widget::image::Handle, String>),
    Undo,
    Redo,
    ConfirmSave,
    Discard,
    Cancel,
    Import(Option<PathBuf>),
    DeleteMedia(usize, u64),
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
    RecentLoaded(u64, Result<Vec<PathBuf>, String>),
    Rail(usize),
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
    TradeShow,
    Scrub(i64),
    PointerScrub(i64),
    ReleaseScrub,
    SetIn,
    SetOut,
    ClearRange,
    MonitorHover(bool),
    MonitorOptions(MonitorMenu),
    PreviewQuality(Option<u32>),
    PreviewBackdrop(Option<u8>),
    SpeedInput(String),
    ApplySpeed(u32, u32, u64),
    VolumePanel,
    Volume(u8),
    StopViewer,
    CloseViewer,
    Pulse,
    SetSelection(i64, i64, u8, u32),
    PickLayer(u64, String, Option<iced::Rectangle>),
    LayerText(String),
    EndRename(bool),
    EditLayer(u64, String),
    ScrollTracks(f32, bool),
    AddTrack(&'static str),
    Layer(u8, u32, i64),
    ToggleLayer(u64,bool),
    Combine,
    ClipLevel(u64, u16),
    ApplyLevel,
    DismissLevel,
    PickPiece(u64, i64, Option<Instant>, bool),
    EndPieceDrag,
    MovePiece(u64, i64, u64, Option<(u8, u64)>),
    CopyRange,
    PasteRange,
    DeleteRange,
    ConfirmedDelete(Intent),
    Sequence,
    ViewerFullscreen,
    ViewerMode(window::Id, window::Mode),
    Zoom(f32),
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
    controls_alpha: f32,
    controls_fade: Option<(Instant, f32)>,
    options: Option<MonitorMenu>,
    speed_input: String,
    closed: bool,
    sequence: bool,
    range: Option<(i64,i64,u8)>,
    range_track: u32,
    piece: Option<u64>,
    level: Option<(u64, u16)>,
    inputs: std::sync::Arc<std::sync::Mutex<Option<export::TimelineInputs>>>,
    fullscreen: bool,
    restore: Option<(window::Id, window::Mode)>,
    picture: Option<iced::widget::image::Handle>,
    picture_tick: i64,
    // CC-52.01/.05. One in-flight scrub, with position holding the
    // latest requested tick. Motion never queues a task per pointer event.
    scrub: Option<i64>,
    // CC-40 / CC-52. Only a playing transport interrupted by a pointer seek resumes.
    resume_after_scrub: bool,
    duration: Option<i64>,
    status: Option<&'static str>,
    zoom: f32,
    pan: iced::Vector,
    drag: Option<iced::Point>,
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
    source_id: [u8; 32],
    title: String,
    state: &'static str,
    favorite: bool,
}
struct Editor {
    modal: modal::State,
    viewer: Viewer,
    volume: std::sync::Arc<std::sync::atomic::AtomicU8>,
    guide: bool,
    spotlight: Option<ui::Spotlight>,
    pulse: Option<(usize,Instant,f32)>,
    clipboard: Vec<creator_contracts::domain::Splice>,
    clipboard_all: bool,
    sequence_cursor: i64,
    // CC-49. The viewport belongs to the editor, independent of decoder resets.
    track_scroll: f32,
    track_goal: f32,
    piece_press: Option<Instant>,
    lifting_piece: bool,
    audio_target: u32,
    visual_target: [u32; 2],
    narration_track: u32,
    pending_media: std::collections::VecDeque<std::path::PathBuf>,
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
    recent_projects: Option<Result<Vec<PathBuf>, String>>,
    // CC-32 / CC-50 / CC-54. Optional periodic saves share the file-operation
    // owner. This preference never disables the durable edit journal.
    auto_save: bool,
    auto_save_pending: bool,
    auto_save_failed: bool,
    auto_save_in_flight: bool,
    auto_save_error: String,
    auto_save_deadline: Option<Instant>,
    auto_save_due: bool,
    file_operation: Option<&'static str>,
    closing: bool,
    // CC-51 / CC-55. Transient desktop menu state is never project data.
    menu: Option<&'static str>,
    shortcuts: std::sync::Arc<std::collections::BTreeMap<String, String>>,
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
            pulse: None, clipboard: Vec::new(), clipboard_all: false, sequence_cursor: 0, track_scroll: 0., track_goal: 0., piece_press: None, lifting_piece: false, audio_target: 0, visual_target: [0;2], narration_track: 2, pending_media: Default::default(), selected_layer: None, rename_layer: None, layers: Default::default(),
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
            session: Default::default(),
            pending_documents: Default::default(),
            media_revision: 0,
            file: false,
            recent_epoch: 0,
            recent_projects: None,
            auto_save: true,
            auto_save_pending: true,
            auto_save_failed: false,
            auto_save_in_flight: false,
            auto_save_error: String::new(),
            auto_save_deadline: None,
            auto_save_due: false,
            file_operation: None,
            closing: false,
            menu: None,
            shortcuts: std::sync::Arc::new(shortcuts.clone()),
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
            return Theme::Dark;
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
        // CC-50.03–06. New Video supplies a fresh, unbound session. Name and
        // publish it before switching. Cancel or failure must leave even a
        // discarded-but-still-open project intact until its successor exists.
        if session.file.is_none() {
            return self.begin(Job::New);
        }
        // CC-32 / CC-50. Abandoned recovery data remains intact until its
        // validated replacement actually becomes the active editor session.
        if let Some(workspace) = &session.workspace { workspace.accept(); }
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
        let old = std::mem::replace(&mut self.session, session);
        self.clipboard.clear();
        self.sequence_cursor = 0;
        self.selected_layer = None;
        self.rename_layer = None;
        self.audio_target = 0;
        self.visual_target = [0; 2];
        self.pending_media.clear();
        self.track_scroll = 0.;
        self.track_goal = 0.;
        self.layers.clear();
        self.perf.bars = Default::default();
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
        self.file = false;
        self.busy = true;
        self.file_navigation = matches!(&job,
            Job::Save(_) | Job::SaveAs(_) | Job::AutoSave(_)
                | Job::Snapshot(..) | Job::History(_));
        self.info.clear();
        self.file_operation = match &job {
            Job::Import(..) | Job::Take(..) | Job::Upload(..) => Some("media-import"),
            Job::Retime(..) => Some("retime"),
            Job::Layer(..) | Job::Splices(..) | Job::DeleteMedia(..) => Some("timeline-edit"),
            Job::Undo(_) => Some("undo-edit"),
            Job::Redo(_) => Some("redo-edit"),
            Job::ApplyRelink(..) => Some("media-relink"),
            Job::New => Some("project-created"),
            Job::Restore(..) => Some("version-restoration"),
            _ => None,
        };
        let op = chrono::Utc::now().timestamp_micros();
        self.diagnostics.job = op;
        self.diagnostics.last_failure = None;
        let component = self.file_operation.unwrap_or(match &job {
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
        let owner = if matches!(job, Job::Open | Job::OpenPath(_) | Job::OpenSnapshot(_) | Job::New | Job::ResolvePortable(_) | Job::Restore(..)) {
            None
        } else {
            self.session.project
        };
        let context = std::sync::Arc::new(creator_contracts::TaskContext {
            project: owner.map(|(id, _)| id),
            revision: owner.map(|(_, revision)| revision),
            ..Default::default()
        });
        self.file_context = Some(context.clone());
        // CC-51 / CC-84. An unowned portal dialog can appear behind the
        // maximized editor. Configure its native parent on the window thread,
        // then continue the existing asynchronous import/save transaction.
        self.import_progress = matches!(job, Job::Layer(..) | Job::Import(..) | Job::Take(..) | Job::Upload(..))
            .then(Default::default);
        let mut pending = Some((job, context, self.import_progress.clone()));
        window::get_latest()
            .then(|id| match id {
                Some(id) => window::run_with_handles(id, |handles| {
                    rfd::AsyncFileDialog::new().set_parent(&handles)
                }).map(Ok),
                None => Task::done(Err("The application window is unavailable. Retry the file action.".to_owned())),
            })
            .then(move |dialog| {
                let Some((job, context, progress)) = pending.take() else { return Task::none(); };
                match dialog {
                    Ok(dialog) => Task::perform(session::handle(job, context, dialog, progress), Message::Done),
                    Err(error) => Task::done(Message::Done(Err(error))),
                }
            })
    }
    /// CC-50.06. Retire active preview only after quit has been resolved.
    fn proceed(&mut self, next: Intent) -> Task<Message> {
        match next {
            Intent::Quit => {
                self.closing = true;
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
            confirmed @ Intent::DeleteTime { .. } => self.dispatch(Message::ConfirmedDelete(confirmed)),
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
        if matches!(&result, Ok(Change::Imported(_) | Change::Edited(..) | Change::Restored(_) | Change::Reopened(_))) {
            if let Some(operation) = operation { self.history.last_operation = operation; }
        }
        // CC-50.06 / CC-52. Only an accepted replacement retires the
        // current presentation. A dismissed picker leaves it untouched.
        if match &result {
            Ok(Change::Imported(_)) => true,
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
                Ok(Change::Cancelled) if self.auto_save_in_flight && !self.auto_save_failed => {
                    self.auto_save_failed = true;
                    self.auto_save_error = "Auto Save paused after cancellation.".into();
                }
                _ => (),
            }
        }
        self.auto_save_in_flight = false;
        let next = self.after_save.take();
        self.busy = false;
        self.file_context = None;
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
            Ok(Change::Cancelled) => (),
            Ok(Change::History(session)) => {
                // CC-32. Snapshot completion can give an untitled project its
                // first durable owner. It does not reset selection or the viewer.
                let bind = self.session.project != session.project || self.session.file != session.file;
                self.session = session;
                if snapshot { self.info = "Project history is up to date.".into(); }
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
                self.portable_review = Some(review);
                self.info = "Choose the required originals before reopening this snapshot.".into();
            }
            Ok(Change::DependencyIssues(issues)) => {
                self.dependency_issues = Some(issues);
                self.info =
                    "Resolve these dependencies before creating the portable project.".into();
            }
            Ok(Change::Imported(asset)) => {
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
                    "Empty project. Import media to begin.".into()
                } else if self.session.splices.is_some() {
                    "Timeline restored. Shift-drag to select part of a splice.".into()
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
                let show_sequence = session.items.len() < self.session.items.len() || (session.splices.is_some() && !self.viewer.sequence) || self.session.splices != session.splices || self.session.audio_rows != session.audio_rows ||
                    (self.viewer.sequence && self.session.trade_show != session.trade_show);
                let refresh = previous != selected
                    || (self.perf.active.is_some()
                        && !self.perf.failed
                        && self.session.project != session.project);
                let added = (session.audio_rows > self.session.audio_rows).then(|| 3 + u64::from(session.audio_rows));
                if let Some(id) = added && let Some(index) = session.rows.iter().position(|r| r.0 == id) {
                    self.track_scroll = self.track_scroll.min(index as f32).max(index.saturating_sub(5) as f32);
                    self.track_goal = self.track_scroll;
                }
                let limit = session.rows.len().saturating_sub(6) as f32;
                self.track_scroll = self.track_scroll.min(limit);
                self.track_goal = self.track_goal.min(limit);
                // CC-55.05. Keep a moved clip targeted for repeated nudges.
                // A replacement, split or deleted clip must not inherit focus.
                let moved = self.viewer.piece.filter(|&id|
                    operation == Some("timeline-edit") && self.viewer.sequence
                    && self.session.splices.iter().flat_map(|s| s.iter()).find(|p| p.id == id)
                        .is_some_and(|prior| session.splices.iter().flat_map(|s| s.iter()).any(|p|
                            p.start != prior.start && *p == creator_contracts::domain::Splice {
                                start: p.start, ..*prior
                            })));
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
                } else {
                    message.into()
                };
                if show_sequence {
                    let resume = operation == Some("retime") && self.viewer.playing;
                    let sequence = self.dispatch(Message::Sequence);
                    if self.viewer.sequence { self.viewer.piece = moved; }
                    let play = if resume { self.dispatch(Message::PlayPause) } else { Task::none() };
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
            } else if self.session.selected.is_none() {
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
            let destination = match target {
                Panel::Tools => InspectorPanel::Tools,
                Panel::Export => InspectorPanel::Export,
                Panel::Chooser => InspectorPanel::Chooser,
                Panel::More => InspectorPanel::More,
                Panel::Action(_, "CC-92" | "CC-94") => InspectorPanel::Focus,
                Panel::Action(_, "CC-127") => InspectorPanel::Impact,
                Panel::Action(_, "CC-128" | "CC-119") => InspectorPanel::Music,
                Panel::Action(_, "CC-112" | "CC-113") => InspectorPanel::Captions,
                Panel::Action(_, "CC-117") => InspectorPanel::Cleanup,
                Panel::Action(_, "CC-103" | "CC-104") => InspectorPanel::Camera,
                Panel::Action(..) => InspectorPanel::Graphics,
                Panel::Record | Panel::Hidden => unreachable!(),
            };
            let context = creator_contracts::TaskContext::default();
            if creator_ui::cc_053::navigate_timeline_inspector(
                &context, &selection, &[], PanelAction::Push(destination),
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
            self.parents.push(self.panel);
        } else {
            self.parents.clear();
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
        match command {
            Some("new") => Some(Message::Intent(Intent::New)),
            Some("open") => Some(Message::Intent(Intent::Open)),
            Some("save") => Some(Message::Save),
            Some("import") => Some(Message::Import(None)),
            Some("undo") => Some(Message::Undo),
            Some("redo") => Some(Message::Redo),
            Some("settings") => Some(Message::Performance(performance::Msg::Open)),
            Some("quit") => Some(Message::Intent(Intent::Quit)),
            Some(_) if self.file || self.menu.is_some() || self.perf.open || self.modal.open
                || self.modal.waiting || self.confirm.is_some() || self.closing => None,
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
            Some("split") => Some(Message::Show(Panel::Action("Split", "CC-82"))),
            Some("play") => Some(Message::PlayPause),
            Some("stop") => Some(Message::StopViewer),
            Some("in") => Some(Message::SetIn),
            Some("out") => Some(Message::SetOut),
            None if save_as => Some(Message::SaveAs),
            _ => None,
        }
    }
    /// CC-54 / CC-58. Reconcile the shared modal after every action, including
    /// early-returning asynchronous routes. Decoration never delays the action.
    fn update(&mut self, message: Message) -> Task<Message> {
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
        let before = self.session.project;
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
        let mut task = match message {
            Message::Diagnostics(action) => self.diagnostics_action(action),
            Message::TitlebarClock(clock) => {
                self.fullscreen_titlebar.clock = clock;
                return Task::none();
            }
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
            && let Some(path) = self.pending_media.pop_front()
        {
            task = Task::batch([task, self.begin(Job::Import(Some(path), self.session.clone()))]);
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
        } else if self.splash.is_none() && !self.busy && self.recorder.commands.is_none() && self.recorder.challenge.is_none() && self.confirm.is_none()
            && self.after_save.is_none() && !self.perf.open && !self.report_open
            && self.relink.is_none() && !self.portable && self.portable_review.is_none()
            && self.dependency_issues.is_none() && self.menu != Some("Shortcuts")
            && let Some(path) = self.pending_documents.pop_front()
        {
            self.file = false;
            self.menu = None;
            task = Task::batch([task, self.dispatch(Message::Intent(Intent::OpenPath(path)))]);
        }
        if let Some((owner, _)) = &self.export.preparing
            && (self.panel != Panel::Export
                || self.closing
                || self.viewer.playing
                || self.perf.open
                || self.recorder.commands.is_some()
                || self.session.project != owner.project.zip(owner.revision))
        {
            owner.cancelled.store(true, std::sync::atomic::Ordering::Release);
            self.export.preparing = None;
            self.export.preparation.clear();
        }
        if before != self.session.project
            && self.panel == Panel::Export
            && !self.export.busy
            && !self.closing
            && self.session.splices.is_some()
        {
            task = Task::batch([task, self.export_action(export::Msg::Open)]);
        }
        if !self.perf.open { self.recorder.mic_test = None; }
        let open = self.recorder.challenge.is_some() || self.report_open || self.confirm.is_some() || self.relink.is_some()
            || self.portable || self.portable_review.is_some() || self.dependency_issues.is_some()
            || self.menu == Some("Shortcuts");
        Task::batch([task, self.modal.sync(open)])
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
        if self.spotlight.as_ref().is_some_and(|spot|
            spot.frame.as_ref().map_or(spot.start, |frame| frame.shown).elapsed() >= ui::GUIDE_TIME)
            || matches!(message, Performance(performance::Msg::Open) | Back | MenuDismiss
                | Window(_, window::Event::Resized(_) | window::Event::Unfocused)
                | MenuCommand(_) | Show(_) | KeyPressed(..) | HideGuide) {
            self.spotlight = None;
        }
        if !self.perf.open || matches!(message, Appearance(accessibility::Action::Tab(_))
            | Record(recording::Action::Devices | recording::Action::Security)) {
            self.guide = false;
        }
        // CC-55.02. A held Space produces exactly one transport command.
        if matches!(message, SpaceReleased | Window(_, window::Event::Unfocused)) {
            self.space_down = false;
        }
        if matches!(message, Window(_, window::Event::Unfocused) | PlayPause | StopViewer
            | CloseViewer | Sequence | Select(_) | Step(_) | Undo | Redo | Cancel | Back
            | PickPiece(..) | SetSelection(..) | SetIn | SetOut | ClearRange | Intent(_))
        {
            self.viewer.resume_after_scrub = false;
        }
        if matches!(message, EndPieceDrag | MovePiece(..) | Window(_, window::Event::Unfocused)
            | Sequence | Select(_) | Undo | Redo | Back | Cancel) {
            self.piece_press = None;
        }
        if matches!(message, PickLayer(..) | SetSelection(..) | PickPiece(..) | Layer(..) | ClipLevel(..) | Scrub(_)) {
            self.track_goal = self.track_scroll;
        }
        if matches!(message, Select(_) | SetSelection(..) | ClipLevel(..) | MovePiece(..)
            | Undo | Redo | AddTrack(_) | Layer(..) | PasteRange | CloseViewer | Scrub(_)
            | Show(_) | Sequence | Search(_) | File | Menu(_)) {
            self.selected_layer = None;
            self.rename_layer = None;
        }
        match message {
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
                | Performance(performance::Msg::Open) | Intent(crate::Intent::Open | crate::Intent::New)) => (),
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
            Export(message) => {
                if let export::Msg::Finished(_, _, Err(_)) = &message {
                    diagnostic!(
                        self.diagnostics,
                        7,
                        3,
                        "Export",
                        "Editor::dispatch",
                        "EXPORT_FAILED",
                        chrono::Utc::now().timestamp_micros(),
                        "The export worker returned an error during preparation, encoding or publication. No successful delivery was confirmed. The local export panel retains the error."
                    );
                }
                return self.export_action(message);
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
            KeyPressed(keyboard::Key::Named(keyboard::key::Named::Tab), mods)
                if !self.file && !self.modal.waiting && (mods.is_empty() || mods == keyboard::Modifiers::SHIFT) => {
                return if mods.shift() { iced::widget::focus_previous() } else { iced::widget::focus_next() };
            }
            SpaceReleased => (),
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
                                    let to = (piece.start + i64::from(sign) * 800).max(0);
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
                        return self.dispatch(PlayPause);
                    }
                    return if matches!(&command, Back | File | Menu(_)) {
                        self.update(command)
                    } else {
                        self.update(MenuCommand(Box::new(command)))
                    };
                }
            }
            RecentLoaded(epoch, result) => {
                if self.menu == Some("Recent") && epoch == self.recent_epoch {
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
                    Ok(enabled) => self.auto_save = enabled,
                    Err(error) if self.auto_save_failed => self.info = error,
                    Err(error) => self.auto_save_error = error,
                }
            }
            AutoSaveStored(enabled, result) => {
                self.auto_save_pending = false;
                match result {
                    Ok(warning) => {
                        self.auto_save = enabled;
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
            AutoSaveDue(deadline) => {
                if self.auto_save_deadline == Some(deadline) {
                    self.auto_save_deadline = None;
                    self.auto_save_due = true;
                }
            }
            DocumentationOpened(result) => {
                if let Err(reason) = result { self.info = reason; }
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
                | Appearance(accessibility::Action::Loaded(_) | accessibility::Action::Saved(_))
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
                        && pts >= v.start
                        && pts <= pos
                        && (v.end == 0 || pts < v.end)
                    {
                        v.picture = Some(picture);
                        v.picture_tick = pts;
                    }
                }
                if let Some((success, duration)) = done {
                    if let Some(total) = duration.filter(|_| !v.sequence) {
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
                return window::get_scale_factor(id).map(Density);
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
                self.window_size = size;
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
                if !project && self.busy && self.file_operation == Some("media-import") {
                    if self.pending_media.len() < 256 {
                        self.pending_media.push_back(path);
                    } else {
                        self.info = "Import queue full. Drop remaining files after this batch.".into();
                    }
                    return Task::none();
                }
                return self.update(if project { DocumentOpen(path) } else { Import(Some(path)) });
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
            Appearance(action) => {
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
                return Task::batch([closing, exit, snap_to(Id::new("workspace-content"), offset),
                    snap_to(Id::new("shortcut-menu"), if id == "quit" { RelativeOffset::END } else { RelativeOffset::START })]);
            }
            Guide | RevealShortcut(..) | HideGuide => (),
            GuideReady(owner, frame) => {
                if let Some(spot) = &mut self.spotlight && spot.start == owner {
                    if let Some(mut frame) = frame {
                        frame.shown = Instant::now();
                        spot.frame = Some(frame);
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
            _ if self.perf.open && !matches!(&message,
                File | Menu(_) | MenuHover(_) | MenuCommand(_) | AutoSaveToggle | Documentation | ShortcutLoaded(_) | ShortcutSaved(_)
                | LibraryReady(..) | LibraryRefresh(false)
            ) => (),
            Intent(crate::Intent::Quit) if self.splash.is_some() => return iced::exit(),
            // CC-08 / CC-55. Startup preference completions must not be
            // discarded by the loading screen's input guard.
            _ if self.splash.is_some() && !matches!(&message,
                ShortcutLoaded(_) | LibraryReady(..) | LibraryRefresh(false) | Sequence | Scrub(_)) => (),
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
            _ if self.confirm.is_some() => (),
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
                        self.recent_epoch = self.recent_epoch.wrapping_add(1);
                        let epoch = self.recent_epoch;
                        self.recent_projects = None;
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
            AutoSaveToggle if !self.auto_save_pending => {
                let enabled = !self.auto_save;
                self.auto_save_pending = true;
                if !self.auto_save_failed { self.auto_save_error.clear(); }
                return Task::perform(async move {
                    let result = tokio::task::spawn_blocking(move || -> Result<Option<String>, String> {
                        let file = creator_resources::Settings::path()?.with_file_name("editor.json");
                        let parent = file.parent().ok_or("No preferences directory.")?;
                        std::fs::create_dir_all(parent).map_err(|_| "Cannot create preferences directory.")?;
                        let mut staged = tempfile::NamedTempFile::new_in(parent)
                            .map_err(|_| "Cannot stage Auto Save preference.")?;
                        serde_json::to_writer(&mut staged, &serde_json::json!({"schema":1,"auto_save":enabled}))
                            .map_err(|_| "Cannot serialize Auto Save preference.")?;
                        staged.as_file().sync_all().map_err(|_| "Cannot sync Auto Save preference.")?;
                        staged.persist(&file).map_err(|_| "Cannot save Auto Save preference.")?;
                        #[cfg(unix)]
                        let warning = std::fs::File::open(parent).and_then(|directory| directory.sync_all())
                            .err().map(|_| "Auto Save preference was written; directory durability needs attention.".to_owned());
                        #[cfg(not(unix))]
                        let warning = None;
                        Ok(warning)
                    }).await.map_err(|_| "Auto Save preference worker failed.".to_owned()).and_then(|r| r);
                    (enabled, result)
                }, |(enabled, result)| AutoSaveStored(enabled, result));
            }
            AutoSaveToggle => (),
            Documentation => {
                // CC-51 / CC-55. A native app opens documentation in the
                // default browser, separate from its workspace. No URL is
                // fabricated before the documentation site is configured.
                let Some(url) = option_env!("NEXYRA_DOCS_URL")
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
            DeleteMedia(index, revision) => {
                if !self.busy && !self.export.busy && self.recorder.commands.is_none()
                    && revision == self.media_revision && let Some(asset) = self.session.items.get(index)
                {
                    self.confirm = Some(crate::Intent::DeleteMedia(index, asset.name(), revision));
                } else {
                    self.info = "Project changed or busy. Select the media again.".into();
                }
            }
            Import(path) => return self.begin(Job::Import(path, self.session.clone())),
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
            Sequence => {
                if let Some(active) = self.viewer.owner.take() {
                    active.cancelled.store(true, Ordering::Release);
                }
                let retired = std::mem::take(&mut self.viewer);
                self.layers.clear();
                self.viewer.inputs = retired.inputs.clone();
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
                return Task::batch([self.schedule(), self.dispatch(Scrub(self.viewer.position))]);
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
                    }),
                ));
            }
            Combine => (),
            ScrollTracks(delta, precise) => {
                if self.rename_layer.is_none() && delta.is_finite() {
                    let limit = self.session.rows.len().saturating_sub(6) as f32;
                    let base = if precise { self.track_scroll } else { self.track_goal };
                    self.track_goal = (base + delta).clamp(0., limit);
                    if precise || self.modal.reduced {
                        self.track_scroll = self.track_goal;
                    }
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
                self.viewer.range = None;
                self.viewer.piece = None;
                self.viewer.level = None;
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
            ClipLevel(id, level) => {
                self.viewer.level = Some((id, level));
                self.viewer.piece = Some(id);
                self.viewer.range = None;
            }
            DismissLevel => self.viewer.level = None,
            SetSelection(from, to, mask, track) => {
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
                self.viewer.range = (from < to).then_some((from, to, mask));
            }
            EndPieceDrag => (),
            PickPiece(id, clicked, pressed, lifting) => {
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
                }
                self.viewer.range = None;
                self.viewer.piece = Some(id);
                // A click establishes the visible paste position, including
                // when the clipboard belongs to another source.
                return self.dispatch(Scrub(clicked));
            }
            Show(Panel::Action("Split", "CC-82")) |
            ApplySpeed(..) | EditLayer(..) | AddTrack(_) | ApplyLevel | CopyRange | PasteRange | DeleteRange | ConfirmedDelete(_) | MovePiece(..) => {
                use creator_contracts::domain::Splice;
                use creator_timeline::{
                    cc_081::resolve_selection_drag, cc_082::plan_magnetic_trim, cc_085::plan_media_placement,
                };
                if self.busy || self.closing {
                    return Task::none();
                }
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
                        gain: None,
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
                let result = match message {
                    // CC-55.01–03. The scissors and the editable Split chord
                    // both route to the same trim and one undoable commit.
                    Show(Panel::Action("Split", "CC-82")) => {
                        if (!v.sequence && self.session.splices.is_some()) || self.export.busy || v.playing {
                            self.info = "Pause the timeline and select a clip to split.".into();
                            return Task::none();
                        }
                        at = v.position;
                        let crosses = |p: &Splice| p.start < at && at < p.start + p.len;
                        let target = if v.piece.is_some() {
                            picked.filter(|p| crosses(p))
                        } else {
                            current.iter().filter(|p| crosses(p) && (p.lanes & 1 != 0 || current.len() == 1))
                                .max_by_key(|p| p.track.unwrap_or_default())
                        };
                        let Some(target) = target else {
                            self.info = "Place the playhead inside the clip to split it.".into();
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
                                p.lanes, 0, p.track.unwrap_or_default());
                            let [left, right] = parts.as_slice() else { return Task::none(); };
                            if left.source_len.unwrap_or(left.len) + right.source_len.unwrap_or(right.len)
                                != p.source_len.unwrap_or(p.len)
                            {
                                self.info = "Move the cut farther from the source boundary.".into();
                                return Task::none();
                            }
                            pieces.push(*left);
                            pieces.push(Splice {
                                id: if p.id == target.id { max_id + 1 } else { max_id + 2 },
                                paired_audio: p.paired_audio.map(|id|
                                    if id == target.id { max_id + 1 } else { max_id + 2 }),
                                ..*right
                            });
                        }
                        pieces.sort_by_key(|p| (p.start, p.id));
                        pieces
                    }
                    ApplySpeed(target, milli, revision) => {
                        if revision != self.media_revision || self.export.busy || !(250..=4000).contains(&milli)
                            || (!v.sequence && self.session.splices.is_some())
                        {
                            self.info = "Select a video layer and a speed from 0.25× to 4×.".into();
                            return Task::none();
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
                        return self.begin(Job::Retime(self.session.clone(), raw, target, rate));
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
                                        p.gain = None;
                                    }
                                    _ => (),
                                }
                                p.lanes != 0
                            });
                        }
                        std::sync::Arc::make_mut(&mut session.layer_labels).insert(id, name);
                        self.sequence_cursor = v.position;
                        return self.begin(Job::Splices(session, pieces, None));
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
                        return self.begin(Job::Splices(session, current.to_vec(), None));
                    }
                    ApplyLevel if v.sequence || self.session.splices.is_none() => {
                        let Some((id, level)) = v.level else {
                            return Task::none();
                        };
                        let mut list = current.to_vec();
                        let Some(clip) = list.iter_mut().find(|p| p.id == id) else {
                            return Task::none();
                        };
                        if let Err(e) = creator_media::cc_041::place_waveform_clip(
                            clip,
                            clip.track.unwrap_or_default(),
                            level,
                        ) {
                            self.info = e.into();
                            return Task::none();
                        }
                        self.viewer.level = None;
                        at = self.viewer.position;
                        list
                    }
                    CopyRange => {
                        let Some((from, to, mask)) = range else {
                            self.info = "Drag across the video or audio row to copy a range.".into();
                            return Task::none();
                        };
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
                                    creator_media::cc_041::place_waveform_clip(clip, self.audio_target, level)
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
                        plan_media_placement(base, at, &incoming, both)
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
                        let next = plan_magnetic_trim(current, from, to, mask, shift, track);
                        if current == next {
                            self.info = "No clips to remove or shift on the selected layers.".into();
                            return Task::none();
                        }
                        next
                    }
                    MovePiece(id, start, revision, target) if v.sequence => {
                        // CC-81 / CC-82. Recheck the document and row roles
                        // at release, even if grouping changed during the hold.
                        if revision != self.media_revision || v.piece != Some(id)
                            || self.export.busy || self.recorder.commands.is_some() {
                            return Task::none();
                        }
                        let Some(mut piece) = picked.copied() else { return Task::none(); };
                        let mut kept: Vec<_> = current.iter().filter(|p| p.id != id).copied().collect();
                        if let Some((lane, dest)) = target {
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
                                    kept.push(Splice {
                                        id: next, lanes: 3 ^ lane,
                                        paired_audio: (lane == 2 && piece.start == start).then_some(piece.id),
                                        gain: if lane == 1 { piece.gain } else { None },
                                        ..piece
                                    });
                                    piece.paired_audio = (lane == 1 && piece.start == start).then_some(next);
                                    piece.lanes = lane;
                                    if lane == 1 { piece.gain = None; }
                                }
                                piece.track = (dest > 2).then(|| (dest - 2) as u32);
                            } else if piece.start == start {
                                return Task::none();
                            }
                        } else if piece.start == start {
                            return Task::none();
                        }
                        at = start;
                        kept = plan_magnetic_trim(&kept, at, at + piece.len, piece.lanes, 0,
                            piece.track.unwrap_or_default());
                        let mut next = current.iter().chain(&kept).map(|p| p.id).max().unwrap_or(0);
                        for p in &mut kept {
                            if p.id == id {
                                next += 1;
                                p.id = next;
                            }
                        }
                        kept.push(Splice { start: at, ..piece });
                        kept.sort_by_key(|p| (p.start, p.id));
                        kept
                    }
                    _ => return Task::none(),
                };
                self.sequence_cursor = at;
                return self.begin(Job::Splices(self.session.clone(), result, None));
            }
            TradeShow => {
                if self.busy || self.project_processing() {
                    return Task::none();
                }
                return self.begin(Job::TradeShow(self.session.clone()));
            }
            Undo => return self.begin(Job::Undo(self.session.clone())),
            Redo => return self.begin(Job::Redo(self.session.clone())),
            Select(_) if self.busy && !self.file_navigation => (),
            Select(i) => {
                if i < self.session.items.len() {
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
                        if asset.inspected && asset.unavailable.is_none() {
                            return self.begin(Job::Import(Some(asset.path.clone()), self.session.clone()));
                        }
                        self.info = "Locate this original before adding it to the timeline.".into();
                        return Task::none();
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
            Search(s) => self.search = s,
            ToggleMedia => self.media_drawer = false,
            Rail(i) => {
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
                self.library = b;
                self.search.clear();
                if b && !self.library_loaded.is_some_and(|(key, at)|
                    Some(key) == self.session.project && at.elapsed() < Duration::from_secs(30))
                    && !self.library_owner.as_ref().is_some_and(|owner|
                        owner.project.zip(owner.revision) == self.session.project)
                {
                    return self.dispatch(LibraryRefresh(false));
                }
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
                                RelinkState::Ready | RelinkState::Matched => "Verified",
                                RelinkState::Missing => "Missing original",
                                RelinkState::Changed => "Original changed",
                                RelinkState::Inaccessible => "Original inaccessible",
                                RelinkState::Ambiguous => "Needs review",
                            };
                            cards.push(LibraryCard {
                                source_id: item.id.0,
                                title: item.path.file_name().unwrap_or_default()
                                    .to_string_lossy().into_owned(),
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
                if !over { v.options = None; }
                v.hovering = over;
                if self.modal.reduced {
                    v.controls_alpha = if over { 1. } else { 0. };
                    v.controls_fade = None;
                } else {
                    v.controls_fade = Some((Instant::now(), v.controls_alpha));
                }
            }
            MonitorOptions(menu) => {
                let v = &mut self.viewer;
                v.volume_open = false;
                v.speed_input.clear();
                v.options = (v.options != Some(menu)).then_some(menu);
            }
            SpeedInput(value) => {
                if value.len() <= 8 { self.viewer.speed_input = value; }
            }
            PreviewBackdrop(gray) => {
                self.preview_backdrop = gray;
                self.viewer.options = None;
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
            PointerScrub(tick) => {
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
                // Capture only after the destination has actually painted, including
                // scroll offsets and the File/Help flyout. No screenshot is saved.
                if let Some(spot) = &mut self.spotlight && !spot.capturing
                    && let Some(rect) = spot.bounds.get()
                {
                    spot.capturing = true;
                    let size = spot.window.get();
                    let owner = spot.start;
                    return window::get_latest().then(move |id| {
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
                if let Some((started, initial)) = self.viewer.controls_fade {
                    let progress = (started.elapsed().as_secs_f32() / 0.16).min(1.);
                    let target = if self.viewer.hovering { 1. } else { 0. };
                    self.viewer.controls_alpha = initial + (target - initial) * progress;
                    if progress == 1. { self.viewer.controls_fade = None; }
                }
                let remaining = self.track_goal - self.track_scroll;
                self.track_scroll = if remaining.abs() < 0.015 || self.modal.reduced {
                    self.track_goal
                } else {
                    self.track_scroll + remaining * 0.46
                };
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
            Hand(down) => {
                self.viewer.drag = (down && self.pan).then_some(iced::Point::new(-1., -1.));
            }
            Zoom(_) | Pointer(_) | Step(_) | Scrub(_) | PlayPause | NarrationPlayback(_) | SetIn | SetOut | ClearRange => {
                use creator_contracts::domain::{
                    FileRecord, MediaMetadata, Point, Rate, Rect, ResourceBudget, TimeSpan,
                    Timestamp, Transport, TransportAction as Cmd, ViewState, ViewerAction as Act,
                };
                use creator_ui::cc_052::{Preview, apply_viewer_navigation as navigate};
                let Some(asset) = self
                    .session
                    .selected
                    .and_then(|i| self.session.items.get(i))
                else {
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
                if still && !matches!(message, Zoom(_) | Pointer(_)) { return Task::none(); }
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
                let gesture = matches!(message, Zoom(_) | Pointer(_));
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
                    PlayPause if v.playing => Act::Playback(Cmd::Pause),
                    PlayPause | NarrationPlayback(_) => {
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
                v.start = lo;
                v.end = if hi == total { 0 } else { hi };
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
                    self.session.project.is_none()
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
                let composite = v.sequence && (play || self.session.splices.iter().flat_map(|s| s.iter())
                    .any(|p| p.lanes == 4 && target >= p.start && target < p.start + p.len));
                let timeline = composite.then(||(self.session.clone(),v.inputs.clone()));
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
                        .filter(|p| p.lanes & 1 != 0 && target >= p.start && target < p.start + p.len)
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
                let chunks = self.perf.chunks.clone();
                let direct_chunks = chunks.get(&source.sha256).cloned();
                let volume = self.volume.clone();
                let trade_show = asset.streams.iter().find(|s| s.kind == "audio")
                    .is_some_and(|s| self.session.trade_show.get(&asset.source_id.unwrap_or(sha256)) == Some(&s.index));
                let grant = v.grant.clone();
                let gate = self.preview_gate.clone();
                let workspace = self.session.workspace.clone();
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
                        if timeline.is_some() {
                            metadata.width = height * 16 / 9 / 2 * 2;
                            metadata.height = height;
                            metadata.duration_ms = (total as u64).div_ceil(48);
                        }
                        let mut make = |visual, rate| {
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
                                Some((visual, target, if play { hi } else { hi.min(target + 800) }, rate, height, Some(&chunks))),
                                cached.as_mut().unwrap(),
                            )
                        };
                        let preview = Preview {
                            quality,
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
        if self.spotlight.is_some() || self.viewer.controls_fade.is_some() || self.pulse.is_some() || self.track_goal != self.track_scroll {
            streams.push(iced::time::every(Duration::from_millis(16)).map(|_| Message::Pulse));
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
            streams.push(iced::event::listen_with(|event, status, _| match event {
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
    fn view(&self) -> Element<'_, Message> {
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

// No shell is launched. Credentials and report text are sent to curl over a
// private stdin pipe, never as argv where other processes could inspect them.
// Quote the curl config fields, preventing untrusted report content from
// injecting additional curl options, headers or URLs.
fn github_curl_config_quote(value: &str) -> String {
    let mut result = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '\\' => result.push_str("\\\\"),
            '"' => result.push_str("\\\""),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            other => result.push(other),
        }
    }
    result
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
    use std::io::Write;
    use std::process::{Command, Stdio};
    let config = format!(
        "header = \"Accept: application/vnd.github+json\"\n\
         header = \"X-GitHub-Api-Version: 2022-11-28\"\n\
         header = \"User-Agent: Nexyra-Content-Creator-Pro\"\n\
         header = \"{}\"\n",
        github_curl_config_quote(&format!("Authorization: Bearer {token}")),
    );
    // A page of issue bodies is larger than a page of repository labels.
    let limit = if url.contains("/labels?") {
        262_144
    } else {
        8 * 1024 * 1024
    };
    let mut process = Command::new("curl")
        .args(["--disable", "--silent", "--show-error", "--config", "-", "--max-time", "20",
               "--max-filesize", &limit.to_string(),
               "--connect-timeout", "10", "--proto", "=https", "--max-redirs", "0",
               "--write-out", "\n%{http_code}", "--", url])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().map_err(|_| "Cannot find curl for the GitHub request.".to_owned())?;
    if let Some(mut input) = process.stdin.take() {
        input.write_all(config.as_bytes())
            .map_err(|_| "Cannot configure the GitHub request.".to_owned())?;
    }
    let response = process.wait_with_output()
        .map_err(|_| "GitHub request did not complete.".to_owned())?;
    if response.status.code() == Some(63) || response.stdout.len() > limit {
        return Err("GitHub returned more data than the lookup can display.".into());
    }
    if !response.status.success() {
        return Err("Could not reach GitHub. Check the network connection.".into());
    }
    let output = String::from_utf8(response.stdout)
        .map_err(|_| "GitHub response is not UTF-8.".to_owned())?;
    let (reply, status) = output.rsplit_once('\n')
        .ok_or_else(|| "GitHub label response did not include an HTTP status.".to_owned())?;
    Ok((reply.to_owned(), status.trim().to_owned()))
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

// Curl is spawned without a shell. The token and user text are piped through
// private stdin (never exposed on the process argument list or written to
// temporary files). Escape curl configuration values to prevent injection.
fn github_http_post(url: &str, payload: &serde_json::Value, token: &str)
    -> Result<(String, String), GithubCreateError>
{
    use std::io::Write;
    use std::process::{Command, Stdio};
    let body = payload.to_string();
    let config = format!(
        "request = \"POST\"\nheader = \"Accept: application/vnd.github+json\"\n\
         header = \"X-GitHub-Api-Version: 2022-11-28\"\n\
         header = \"Content-Type: application/json\"\n\
         header = \"User-Agent: Nexyra-Content-Creator-Pro\"\n\
         header = \"{}\"\n\
         data-binary = \"{}\"\n",
        github_curl_config_quote(&format!("Authorization: Bearer {token}")),
        github_curl_config_quote(&body),
    );
    let mut process = Command::new("curl")
        .args(["--disable", "--silent", "--show-error", "--config", "-", "--max-time", "25",
               "--connect-timeout", "10", "--proto", "=https", "--max-redirs", "0",
               "--max-filesize", "1048576", "--write-out", "\n%{http_code}", "--", url])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().map_err(|_| GithubCreateError::Rejected(
            "Cannot find curl. Install curl and make it available on PATH.".into()))?;
    if let Some(mut input) = process.stdin.take() {
        input.write_all(config.as_bytes())
            .map_err(|_| GithubCreateError::Unknown(
                "Failed to send the report to the HTTPS transport. Submission status unknown.".into()))?;
    }
    let response = process.wait_with_output()
        .map_err(|_| GithubCreateError::Unknown(
            "HTTPS transport did not finish. Submission status unknown.".into()))?;
    // A successful response can echo the entire UTF-8 report, JSON
    // escaping and metadata. The draft character limit is not a byte limit.
    if response.stdout.len() > 1_048_576 {
        return Err(GithubCreateError::Unknown(
            "GitHub response unexpectedly large. Submission status unknown.".into()));
    }
    let output = String::from_utf8(response.stdout)
        .map_err(|_| GithubCreateError::Unknown(
            "GitHub response was not UTF-8. Submission status unknown.".into()))?;
    let (body, status) = output.rsplit_once('\n')
        .ok_or_else(|| GithubCreateError::Unknown(
            "HTTPS transport returned no HTTP status. Submission status unknown.".into()))?;
    // Even if a response arrives, a transport failure could mean an issue was
    // created. Never release its quota reservation based on a failed transport.
    if !response.status.success() {
        return Err(GithubCreateError::Unknown(format!(
            "HTTPS request failed (HTTP {}). Submission status unknown.", status.trim())));
    }
    Ok((body.to_owned(), status.trim().to_owned()))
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
        | "--analyze" | "--help" | "--startup-frames" | "--performance-frame" | "--media-frame"));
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
        #[cfg(not(feature = "gpu-ui"))]
        Some("--startup-frames" | "--performance-frame" | "--media-frame") => (),
        Some("--performance") => return performance::cli(None, &args[1..]),
        Some("--analyze") => {
            return performance::cli(
                Some(PathBuf::from(args.get(1).ok_or("Missing media path.")?)),
                &args[2..],
            );
        }
        Some("--help") => {
            println!(
                "{PRODUCT}\nOpen project   [--open] PATH.ccpro\nRegister double-click opening for this build   --register-document-type\nLaunch options   --reduced-motion   --dev-unlimited-reports\n--dev-unlimited-reports bypasses the app's two-per-hour report quota for human UAT; GitHub limits still apply.\n--self-check | --probe PATH\n--performance [--save] | --analyze PATH [--also PATH ...]\nPolicy options   --cpu | --prefer-device | --auto   --cpu-percent N   --ram-percent N\nSoftware frames   --startup-frames [ms] | --performance-frame | --media-frame PATH\nRaw BGRA 1440x900 on stdout. Startup sequence runs at 30 fps."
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
                db.set_sans_serif_family("Montserrat");
                let mut fonts = font_system()
                    .write().map_err(|_| "Cannot initialize UI fonts.")?;
                let locale = fonts.raw().locale().to_owned();
                *fonts.raw() = cosmic_text::FontSystem::new_with_locale_and_db(locale, db);
            }
        }
    }
    #[cfg(not(feature = "gpu-ui"))]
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
    let app=iced::application(|editor: &Editor| {
        use creator_ipc::capture::Update;
        let state = if editor.recorder.challenge.is_some() { "Recording permission" }
            else if editor.report_open { "Report an issue" }
            else if editor.confirm.is_some() { "Confirmation required" }
            else if editor.menu == Some("Shortcuts") { "Keyboard shortcuts" }
            else if editor.auto_save_failed { "Save needs attention" }
            else if editor.recorder.commands.is_some() {
                match editor.recorder.status.as_ref() {
                    Some(Update::Live { camera_gap: true, .. }) => "Recording · Camera interrupted",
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
        .theme(Editor::theme)
        .scale_factor(Editor::ui_scale)
        .default_font(UI_FONT)
        .window(settings)
        .antialiasing(true)
        .run_with(move || {
            let mut e = Editor::default();
            e.history.epoch = launch_epoch;
            e.history.next = launch_epoch + Duration::from_secs(5 * 60);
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
            let load = e.perf.configure(None, false);
            // CC-49 / CC-54. Warm immutable local artwork once. No network
            // activation or extra readiness gate for optional screens.
            let artwork = Task::perform(async {
                let _ = tokio::task::spawn_blocking(|| {
                    std::sync::LazyLock::force(&ui::WORDMARK);
                    std::sync::LazyLock::force(&ui::REPORT_THANK_YOU);
                }).await;
            }, |()| ()).discard();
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
                tokio::task::spawn_blocking(|| -> Result<bool, String> {
                    use std::io::Read;
                    let path = creator_resources::Settings::path()?.with_file_name("editor.json");
                    let metadata = match path.symlink_metadata() {
                        Ok(metadata) => metadata,
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(true),
                        Err(_) => return Err("Cannot read Auto Save preference.".into()),
                    };
                    if !metadata.is_file() || metadata.len() > 4096 {
                        return Err("Invalid Auto Save preference.".into());
                    }
                    let mut bytes = Vec::new();
                    std::fs::File::open(path).map_err(|_| "Cannot open Auto Save preference.")?
                        .take(4097).read_to_end(&mut bytes).map_err(|_| "Cannot read Auto Save preference.")?;
                    if bytes.len() > 4096 { return Err("Invalid Auto Save preference.".into()); }
                    let value: serde_json::Value = serde_json::from_slice(&bytes)
                        .map_err(|_| "Invalid Auto Save preference.")?;
                    if value.get("schema").and_then(|v| v.as_u64()) != Some(1) {
                        return Err("Unsupported Auto Save preference version.".into());
                    }
                    value.get("auto_save").and_then(|v| v.as_bool())
                        .ok_or_else(|| "Invalid Auto Save preference.".into())
                }).await.map_err(|_| "Auto Save preference loading failed.".to_owned())?
            }, Message::AutoSaveLoaded);
            let devices=e.record_action(recording::Action::Load);
            (e, Task::batch([Task::stream(replies),load, accessibility::State::load(), shortcuts, autosave, artwork, devices]))
        });
    let _ = shutdown.send(diagnostics::Command::Stop);
    if let Some(worker) = store {
        let _ = worker.join();
    }
    app?;
    Ok(())
}
