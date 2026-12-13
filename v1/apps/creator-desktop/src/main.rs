//! CC-04, CC-08, CC-47, CC-50, CC-53, CC-54, CC-55, CC-58.
//! Only one user-initiated file operation may own a staged replacement.
//! Launch graphics never enter the asset list.
#![forbid(unsafe_code)]
mod accessibility;
mod icons;
mod launch;
mod performance;
#[cfg(not(feature = "gpu-ui"))]
mod preview;
mod session;
mod ui;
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

#[derive(Clone, Debug, Copy, PartialEq)]
enum Intent {
    New,
    Open,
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
#[derive(Debug, Clone)]
enum Message {
    Appearance(accessibility::Action),
    WindowSize(Size),
    Performance(performance::Msg),
    Tick(Instant),
    Density(f32),
    Window(window::Id, window::Event),
    // CC-47 / CC-49 / CC-58. Fullscreen owns a transient, native-action
    // titlebar. Pointer enter/leave events avoid a global high-rate mouse feed.
    TitlebarReveal,
    TitlebarLeave,
    TitlebarFrame(Instant),
    TitlebarDismiss(u64),
    TitlebarMinimize,
    TitlebarRestore,
    TitlebarQuit,
    TitlebarMode(window::Mode),
    File,
    // CC-51.01 / CC-55.01. All menu surfaces dispatch existing typed
    // editor messages rather than creating a second command implementation.
    Menu(&'static str),
    MenuCommand(Box<Message>),
    // CC-55 / user-directed Help reporting. These messages only edit an
    // unsaved local draft; the restricted service alone may create GitHub issues.
    ReportOpen,
    ReportClose,
    ReportKind(&'static str),
    ReportTitle(String),
    ReportDetails(iced::widget::text_editor::Action),
    // CC-55: search and multiselect the actual labels from GitHub Issues.
    ReportLabelsLoaded(Result<Vec<GithubLabel>, String>),
    ReportLabelsRetry,
    ReportLabelsToggleDropdown,
    ReportLabelSearch(String),
    ReportLabelToggle(String),
    ReportSubmit,
    ReportFinished(Result<String, String>),
    // CC-55.03–04. Rebindings are validated and atomically written away
    // from the window event loop. Invalid edits leave the active set intact.
    ShortcutOpen,
    ShortcutEdit(&'static str, String),
    ShortcutDefaults,
    ShortcutApply,
    ShortcutLoaded(Result<std::collections::BTreeMap<String, String>, String>),
    ShortcutSaved(Result<std::collections::BTreeMap<String, String>, String>),
    // CC-55.01–04. Iced's keypress subscription forwards raw input; the
    // editor resolves shortcuts using its current menu and saved key map.
    KeyPressed(keyboard::Key, keyboard::Modifiers),
    Intent(Intent),
    Save,
    Undo,
    Redo,
    ConfirmSave,
    Discard,
    Cancel,
    Import(Option<PathBuf>),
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
    Camera(bool),
    Mic(bool),
    Mode(bool),
    // CC-40 / CC-52. Gesture messages carry no project mutation.
    PlayPause,
    Step(i32),
    Scrub(i64),
    SetIn,
    SetOut,
    ClearRange,
    Mute,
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
    muted: bool,
    volume: std::sync::Arc<std::sync::atomic::AtomicBool>,
    fullscreen: bool,
    restore: Option<(window::Id, window::Mode)>,
    picture: Option<iced::widget::image::Handle>,
    picture_tick: i64,
    duration: Option<i64>,
    status: Option<&'static str>,
    zoom: f32,
    pan: iced::Vector,
    drag: Option<iced::Point>,
    owner: Option<std::sync::Arc<creator_contracts::TaskContext>>,
    grant: std::sync::Arc<std::sync::Mutex<Option<creator_ui::cc_052::ViewerGrant>>>,
}
// CC-47 / CC-49 / CC-58. The system titlebar is absent in OS fullscreen.
// This bounded in-app control surface is not part of recorded or exported media.
// The edge hotspot and full-width overlay follow the active Iced window.
#[derive(Default)]
struct FullscreenTitlebar {
    active: bool,
    expanded: bool,
    revealed_height: f32,
    dismiss_generation: u64,
    previous_frame: Option<Instant>,
}
// CC-55: GitHub label metadata is returned by GET /repos/{owner}/{repo}/labels.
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
    viewer: Viewer,
    fullscreen_titlebar: FullscreenTitlebar,
    reduced_motion: bool,
    preview_gate: std::sync::Arc<tokio::sync::Mutex<()>>,
    appearance: accessibility::State,
    window_size: Size,
    media_drawer: bool,
    tools_drawer: bool,
    perf: performance::State,
    start: Option<Instant>,
    elapsed: Duration,
    splash: Option<launch::Splash>,
    density: f32,
    session: Session,
    media_revision: u64,
    file: bool,
    // CC-51 / CC-55. Transient desktop menu state is never project data.
    menu: Option<&'static str>,
    shortcuts: std::sync::Arc<std::collections::BTreeMap<String, String>>,
    shortcut_draft: std::collections::BTreeMap<String, String>,
    // CC-55. Help reporting is independent of project/session state.
    report_open: bool,
    report_kind: &'static str,
    report_title: String,
    report_details: iced::widget::text_editor::Content,
    report_busy: bool,
    report_status: String,
    report_labels: Vec<GithubLabel>,
    report_labels_loading: bool,
    report_labels_error: String,
    report_labels_open: bool,
    report_label_search: String,
    report_selected_extra_labels: std::collections::BTreeSet<String>,
    confirm: Option<Intent>,
    after_save: Option<Intent>,
    busy: bool,
    /// CC-35 / CC-36. Cancellation belongs to this one file operation.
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
    library_owner: Option<std::sync::Arc<creator_contracts::TaskContext>>,
    search: String,
    panel: Panel,
    parents: Vec<Panel>,
    cam: bool,
    mic: bool,
    pan: bool,
}
impl Default for Editor {
    // CC-50.06 / CC-52. Start without a media grant.
    fn default() -> Self {
        let primary = if cfg!(target_os = "macos") { "Cmd" } else { "Ctrl" };
        let shortcuts = std::collections::BTreeMap::from([
            ("new".into(), format!("{primary}+N")),
            ("open".into(), format!("{primary}+O")),
            ("save".into(), format!("{primary}+S")),
            ("import".into(), format!("{primary}+I")),
            ("undo".into(), format!("{primary}+Z")),
            ("redo".into(), format!("{primary}+Shift+Z")),
            ("settings".into(), format!("{primary}+Comma")),
            ("quit".into(), format!("{primary}+Q")),
        ]);
        Self {
            viewer: Viewer::default(),
            fullscreen_titlebar: FullscreenTitlebar::default(),
            // CC-58.06. The existing reduced-motion launch mode also
            // disables decorative titlebar motion, without changing controls.
            reduced_motion: std::env::args_os().any(|arg| arg.to_str() == Some("--reduced-motion")),
            preview_gate: Default::default(),
            appearance: accessibility::State::default(),
            window_size: Size::new(1440., 900.),
            media_drawer: false,
            tools_drawer: false,
            perf: performance::State::default(),
            start: None,
            elapsed: Duration::ZERO,
            splash: Some(Default::default()),
            density: 1.,
            session: Default::default(),
            media_revision: 0,
            file: false,
            menu: None,
            shortcuts: std::sync::Arc::new(shortcuts.clone()),
            shortcut_draft: shortcuts.clone(),
            report_open: false,
            report_kind: "Bug",
            report_title: String::new(),
            report_details: iced::widget::text_editor::Content::new(),
            report_busy: false,
            report_status: String::new(),
            report_labels: Vec::new(),
            report_labels_loading: false,
            report_labels_error: String::new(),
            report_labels_open: false,
            report_label_search: String::new(),
            report_selected_extra_labels: std::collections::BTreeSet::new(),
            confirm: None,
            after_save: None,
            busy: false,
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
            library_owner: None,
            search: String::new(),
            panel: Panel::Tools,
            parents: vec![],
            cam: false,
            mic: true,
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

    /// CC-08 / CC-58. Elapsed time, never a count of paint callbacks.
    fn advance(&mut self, t: Duration) {
        self.elapsed = t;
        if t >= launch::END {
            self.splash = None;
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
        if let Some(old) = self.viewer.owner.take() {
            old.cancelled
                .store(true, std::sync::atomic::Ordering::Release);
        }
        let retired = std::mem::take(&mut self.viewer);
        self.perf.invalidate();
        let cache = std::mem::take(&mut self.perf.client);
        let old = std::mem::replace(&mut self.session, session);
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
        self.library_note.clear();
        self.panel = Panel::Tools;
        self.media_drawer = false;
        self.tools_drawer = false;
        self.parents.clear();
        self.cam = false;
        self.mic = true;
        self.pan = false;
        self.relink = None;
        self.portable = false;
        self.portable_sources.clear();
        self.portable_review = None;
        self.dependency_issues = None;
        // CC-45. Unmapping many LRU entries can be slow on a window thread.
        Task::perform(
            async move {
                let _ = tokio::task::spawn_blocking(move || drop((cache, old, retired))).await;
            },
            |_| Message::Performance(performance::Msg::Poll),
        )
    }
    /// CC-35 / CC-36. Give every async file command its own cancellation and
    /// expected revision. Opening a different project has no inherited owner.
    fn begin(&mut self, job: Job) -> Task<Message> {
        self.file = false;
        self.busy = true;
        self.info.clear();
        let owner = if matches!(job, Job::Open | Job::New | Job::ResolvePortable(_)) {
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
        Task::perform(session::handle(job, context), Message::Done)
    }
    /// CC-50.06. Retire active preview only after quit has been resolved.
    fn proceed(&mut self, next: Intent) -> Task<Message> {
        match next {
            Intent::Quit => {
                if let Some(active) = self.viewer.owner.take() {
                    active
                        .cancelled
                        .store(true, std::sync::atomic::Ordering::Release);
                }
                iced::exit()
            }
            Intent::Open => self.begin(Job::Open),
            Intent::New => self.replace(Default::default()),
        }
    }
    /// CC-34 / CC-50 / CC-54. A failed or cancelled save also cancels the dependent close.
    fn finish(&mut self, result: session::Reply) -> Task<Message> {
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
        let next = self.after_save.take();
        self.busy = false;
        self.file_context = None;
        match result {
            Err(reason) => self.info = reason,
            Ok(Change::Cancelled) => (),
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
                let cleanup = self.replace(session);
                self.info = if self.session.maintenance_pending {
                    "Project opened. Reopen to retry its recovery backup.".into()
                } else if let Some(notice) = self.session.job_notice.take() {
                    notice.into()
                } else if self.session.items.is_empty() {
                    "Empty project. Import media to begin.".into()
                } else {
                    "Project opened. Import a source to inspect it again.".into()
                };
                return cleanup;
            }
            Ok(Change::Saved(session)) => {
                // CC-34. Once an untitled selection gains a durable owner,
                // fence off the old session result and bind its analysis to
                // the new revision, including a previously queued selection.
                let bind = self.session.project != session.project
                    && session.project.is_some()
                    && session.selected.is_some()
                    && !self.perf.failed;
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
                self.info = if self.session.project.is_some() {
                    "Project saved".into()
                } else {
                    "Media list saved".into()
                };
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
                let refresh = previous != selected
                    || (self.perf.active.is_some()
                        && !self.perf.failed
                        && self.session.project != session.project);
                self.session = session;
                self.relink = None;
                self.media_revision = self.media_revision.wrapping_add(1);
                self.search.clear();
                self.rail = 0;
                self.library = false;
                let task = if refresh {
                    self.schedule()
                } else {
                    Task::none()
                };
                self.info = if self.session.maintenance_pending {
                    "Edit saved. Recovery backup pending. Save to retry.".into()
                } else {
                    message.into()
                };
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
            let selection = if self.session.selected.is_none() {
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
        let base = match key.as_ref() {
            keyboard::Key::Character(s) => s.to_ascii_lowercase(),
            _ => return None,
        };
        if !m.command() { return None; }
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
                        "command" => "cmd".into(),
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
            _ => None,
        }
    }
    /// CC-08 / CC-35 / CC-36 / CC-50 / CC-55. All keyboard and pointer actions share this dispatcher.
    fn update(&mut self, message: Message) -> Task<Message> {
        use Message::*;
        use std::sync::atomic::Ordering;
        match message {
            // CC-55.01–04. Resolve before modal and performance guards so
            // Escape and Quit retain their original guarded dispatch paths.
            KeyPressed(key, modifiers) => {
                if let Some(command) = self.shortcut_action(key, modifiers) {
                    return self.update(command);
                }
            }
            ReportOpen if !self.perf.open => {
                // Open only via Help. Never collect project contents or logs.
                self.file = false;
                self.menu = None;
                self.report_open = true;
                self.report_status.clear();
                self.report_labels.clear();
                self.report_labels_error.clear();
                self.report_labels_loading = true;
                self.report_labels_open = false;
                self.report_label_search.clear();
                self.report_selected_extra_labels.clear();
                return github_load_labels_task();
            }
            ReportLabelsRetry if self.report_open && !self.report_busy && !self.report_labels_loading => {
                self.report_labels_error.clear();
                self.report_labels_loading = true;
                return github_load_labels_task();
            }
            ReportLabelsLoaded(result) if self.report_open => {
                self.report_labels_loading = false;
                match result {
                    Ok(labels) => {
                        self.report_labels = labels;
                        self.report_labels_error.clear();
                        let available: std::collections::BTreeSet<String> = self.report_labels
                            .iter().map(|label| label.name.clone()).collect();
                        self.report_selected_extra_labels.retain(|selected|
                            available.contains(selected));
                    }
                    Err(reason) => {
                        self.report_labels_error = reason;
                        self.report_labels.clear();
                        self.report_selected_extra_labels.clear();
                    }
                }
            }
            ReportLabelsToggleDropdown if self.report_open && !self.report_busy => {
                self.report_labels_open = !self.report_labels_open;
            }
            ReportLabelSearch(value) if self.report_open && !self.report_busy => {
                if value.chars().count() <= 100 { self.report_label_search = value; }
            }
            ReportLabelToggle(name) if self.report_open && !self.report_busy => {
                // A report always has exactly one type label. Other labels may
                // be selected only from the fetched repository label list.
                if name != "bug" && name != "enhancement"
                    && self.report_labels.iter().any(|label| label.name == name)
                {
                    if !self.report_selected_extra_labels.remove(&name) {
                        self.report_selected_extra_labels.insert(name);
                    }
                }
            }
            ReportKind(kind) if self.report_open && !self.report_busy
                && matches!(kind, "Bug" | "Feature request") => {
                self.report_kind = kind;
                self.report_selected_extra_labels.remove("bug");
                self.report_selected_extra_labels.remove("enhancement");
                self.report_status.clear();
            }
            ReportTitle(value) if self.report_open && !self.report_busy => {
                if value.chars().count() <= 150 { self.report_title = value; }
                self.report_status.clear();
            }
            ReportDetails(action) if self.report_open && !self.report_busy => {
                // Edits are bounded before publication, not silently truncated.
                self.report_details.perform(action);
                self.report_status.clear();
            }
            ReportSubmit if self.report_open && !self.report_busy => {
                let title = self.report_title.trim().to_owned();
                let description = self.report_details.text();
                let description = description.trim();
                if title.is_empty() || description.is_empty() {
                    self.report_status = "Enter a title and description before submitting.".into();
                } else if title.chars().count() > 150 {
                    self.report_status = "Title must be 150 characters or fewer.".into();
                } else if description.chars().count() > 4_000 {
                    self.report_status = "Description must be 4,000 characters or fewer.".into();
                } else {
                    self.report_busy = true;
                    self.report_status = "Submitting to GitHub…".into();
                    let kind = self.report_kind.to_owned();
                    let description = description.to_owned();
                    // Copy only label names from the live repository response;
                    // the required type label is validated and added again in
                    // the submission routine, never supplied by arbitrary text.
                    let labels: Vec<String> = self.report_selected_extra_labels.iter()
                        .filter(|name| self.report_labels.iter().any(|label| &label.name == *name))
                        .cloned().collect();
                    return Task::perform(async move {
                        tokio::task::spawn_blocking(move ||
                            send_report_direct_to_github(kind, title, description, labels)
                        ).await.unwrap_or_else(|_| Err("Reporting worker could not complete.".into()))
                    }, ReportFinished);
                }
            }
            ReportFinished(result) => {
                self.report_busy = false;
                match result {
                    Ok(url) => {
                        self.report_status = format!("Issue created: {url}");
                        self.report_title.clear();
                        self.report_details = iced::widget::text_editor::Content::new();
                    }
                    Err(reason) => self.report_status = reason,
                }
            }
            ReportClose | Back | Cancel if self.report_open => {
                if !self.report_busy { self.report_open = false; }
            }
            // CC-55 / report modal: guarded arms above do not make this
            // match exhaustive. Ignore stale, invalid, or disabled report
            // actions instead of leaving a compile-time E0004 error.
            ReportOpen | ReportClose | ReportKind(_) | ReportTitle(_)
            | ReportDetails(_) | ReportLabelsLoaded(_) | ReportLabelsRetry
            | ReportLabelsToggleDropdown | ReportLabelSearch(_) | ReportLabelToggle(_)
            | ReportSubmit => (),
            _ if self.report_open => (),
            // CC-47 / CC-49 / CC-58. Pointer events originate from a 4 px
            // full-width top-edge hotspot or the visible titlebar only.
            // This avoids a per-movement subscription on the editing UI.
            TitlebarReveal if self.fullscreen_titlebar.active && self.splash.is_none() => {
                self.fullscreen_titlebar.expanded = true;
                self.fullscreen_titlebar.dismiss_generation = self.fullscreen_titlebar
                    .dismiss_generation.wrapping_add(1);
                self.fullscreen_titlebar.previous_frame = None;
                if self.reduced_motion {
                    self.fullscreen_titlebar.revealed_height = 44.;
                }
            }
            TitlebarLeave if self.fullscreen_titlebar.active => {
                // CC-58.02 / .05. A single delayed task, not 40 idle frames,
                // keeps the bar reachable during small pointer overshoots.
                // A new hover invalidates this generation before it can hide.
                let bar = &mut self.fullscreen_titlebar;
                bar.dismiss_generation = bar.dismiss_generation.wrapping_add(1);
                let generation = bar.dismiss_generation;
                return Task::perform(async move {
                    tokio::time::sleep(Duration::from_millis(650)).await;
                    generation
                }, TitlebarDismiss);
            }
            TitlebarDismiss(generation) if self.fullscreen_titlebar.active
                && self.fullscreen_titlebar.dismiss_generation == generation =>
            {
                self.fullscreen_titlebar.expanded = false;
                self.fullscreen_titlebar.previous_frame = None;
            }
            TitlebarFrame(now) if self.fullscreen_titlebar.active => {
                let bar = &mut self.fullscreen_titlebar;
                // CC-58.01–02. Elapsed-time interpolation with clamped
                // steps. No timer runs when the animation has settled.
                let target = if bar.expanded { 44.0_f32 } else { 0.0_f32 };
                let previous = bar.previous_frame.replace(now).unwrap_or(now);
                let elapsed = now.saturating_duration_since(previous)
                    .min(Duration::from_millis(48)).as_secs_f32();
                let increment = 44.0 * elapsed / 0.18;
                if self.reduced_motion {
                    bar.revealed_height = target;
                } else if bar.revealed_height < target {
                    bar.revealed_height = (bar.revealed_height + increment).min(target);
                } else {
                    bar.revealed_height = (bar.revealed_height - increment).max(target);
                }
                if (bar.revealed_height - target).abs() < 0.01 {
                    bar.revealed_height = target;
                    bar.previous_frame = None;
                }
            }
            TitlebarMode(mode) => {
                // CC-47. Do not cover a restored decorated window. The OS
                // regains its normal native titlebar outside fullscreen.
                self.fullscreen_titlebar.active = mode == window::Mode::Fullscreen;
                if !self.fullscreen_titlebar.active {
                    self.fullscreen_titlebar.expanded = false;
                    self.fullscreen_titlebar.revealed_height = 0.;
                    self.fullscreen_titlebar.dismiss_generation = self.fullscreen_titlebar
                        .dismiss_generation.wrapping_add(1);
                    self.fullscreen_titlebar.previous_frame = None;
                }
            }
            TitlebarMinimize if self.fullscreen_titlebar.active => {
                return window::get_oldest().and_then(|id| window::minimize(id, true));
            }
            TitlebarRestore if self.fullscreen_titlebar.active => {
                // CC-08 / CC-47. The square restores ordinary resizable
                // decorations. Preserve the selected source and edit state.
                self.viewer.fullscreen = false;
                self.viewer.restore = None;
                self.fullscreen_titlebar.active = false;
                self.fullscreen_titlebar.expanded = false;
                self.fullscreen_titlebar.revealed_height = 0.;
                self.fullscreen_titlebar.dismiss_generation = self.fullscreen_titlebar
                    .dismiss_generation.wrapping_add(1);
                self.fullscreen_titlebar.previous_frame = None;
                return window::get_oldest()
                    .and_then(|id| window::change_mode(id, window::Mode::Windowed));
            }
            TitlebarQuit if self.fullscreen_titlebar.active => {
                // CC-50 / CC-55. Reuse the guarded Quit flow: unsaved edits
                // still require confirmation and cannot be discarded silently.
                return self.update(Message::Intent(crate::Intent::Quit));
            }
            TitlebarReveal | TitlebarLeave | TitlebarFrame(_) | TitlebarDismiss(_)
            | TitlebarMinimize | TitlebarRestore | TitlebarQuit => (),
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
                    && pos >= v.position
                {
                    v.position = pos;
                    v.status = status;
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
                    if let Some(total) = duration {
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
                    if success {
                        v.status = None;
                    } else {
                        v.picture = None;
                        if v.status.is_none() || v.status == Some("Buffering…") {
                            v.status = Some("Playback interrupted · Retry");
                        }
                    }
                }
            }

            Tick(now) => {
                if self.splash.is_some() {
                    let start = *self.start.get_or_insert(now);
                    self.advance(now.saturating_duration_since(start));
                    if self.splash.is_none() && self.perf.open {
                        return self.performance(performance::Msg::Measure);
                    }
                }
            }
            Window(id, window::Event::Opened { size, .. }) => {
                self.start.get_or_insert_with(Instant::now);
                self.window_size = size;
                self.fullscreen_titlebar.active = true;
                // CC-08 / CC-47. Enter borderless fullscreen on this window's
                // own monitor once. Moving or refocusing must respect restore.
                return window::change_mode(id, window::Mode::Fullscreen)
                    .chain(window::get_scale_factor(id).map(Density));
            }
            Window(id, window::Event::Resized(_)) => {
                // CC-47 / CC-58. OS-level fullscreen changes resize the client
                // area. Query the window mode here, not on every focus or move.
                // The OS logical size avoids feeding accessibility zoom back
                // into the native window size.
                let size = window::get_size(id).map(WindowSize);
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
            Window(_, window::Event::FileDropped(path)) => return self.update(Import(Some(path))),
            Window(..) => (),
            Done(r) => return self.finish(r),
            Appearance(action) => return self.appearance_action(action),
            Back | Cancel if self.perf.open && self.appearance.editing => {
                return self.appearance_action(accessibility::Action::Cancel);
            }
            Performance(performance::Msg::Open) if !self.perf.open => {
                self.menu = None;
                self.file = false;
                if let Some(active) = self.viewer.owner.take() {
                    active.cancelled.store(true, Ordering::Release);
                    self.viewer.playing = false;
                    self.viewer.status = None;
                }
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
                let task = self.performance(m);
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
            _ if self.perf.open => (),
            Intent(crate::Intent::Quit) if self.splash.is_some() => return iced::exit(),
            _ if self.splash.is_some() => (),
            Cancel | Back if self.busy => {
                if let Some(context) = &self.file_context {
                    context
                        .cancelled
                        .store(true, std::sync::atomic::Ordering::Release);
                    self.info = "Cancelling the file operation…".into();
                }
            }
            Intent(_) | Save | ConfirmSave | Import(_) | Undo | Redo | Locate | RelinkFolder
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
                self.menu = None;
                self.file = !self.file;
            }
            // CC-51.01 / CC-55.01. A top-level menu is a view of the
            // existing commands. Close it before running a command; the
            // same validation and undo paths handle keyboard and mouse.
            Menu(name) => {
                self.file = false;
                self.menu = if self.menu == Some(name) { None } else { Some(name) };
            }
            MenuCommand(command) => {
                self.menu = None;
                self.file = false;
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
                let expected = ["new", "open", "save", "import", "undo", "redo", "settings", "quit"];
                if self.shortcut_draft.len() != expected.len() ||
                    expected.iter().any(|name| !self.shortcut_draft.contains_key(*name)) {
                    self.info = "The shortcut set is incomplete.".into();
                    return Task::none();
                }
                let context = creator_contracts::TaskContext::default();
                let mut candidates = Vec::new();
                for name in expected {
                    let chord = self.shortcut_draft.get(name).cloned().unwrap_or_default();
                    // CC-55.02–04. Do not persist accepted chords that the
                    // native Iced key dispatcher cannot actually deliver.
                    // Global shortcuts must contain this OS's primary key
                    // and one printable key or Comma; modifier-only, alien
                    // platform, and multi-key sequences are rejected.
                    let parts: Vec<_> = chord.split('+')
                        .map(|part| part.trim().to_ascii_lowercase()).collect();
                    let primary = if cfg!(target_os = "macos") { "cmd" } else { "ctrl" };
                    let has_primary = parts.iter().any(|part| {
                        part == primary ||
                            (primary == "cmd" && matches!(part.as_str(), "command" | "meta")) ||
                            (primary == "ctrl" && part == "control")
                    });
                    let foreign_primary = parts.iter().any(|part| {
                        if primary == "cmd" { matches!(part.as_str(), "ctrl" | "control") }
                        else { matches!(part.as_str(), "cmd" | "command" | "meta") }
                    });
                    let keys: Vec<_> = parts.iter().filter(|part| !matches!(part.as_str(),
                        "ctrl" | "control" | "cmd" | "command" | "meta" | "alt" | "option" | "shift")
                    ).collect();
                    if !has_primary || foreign_primary || keys.len() != 1 ||
                        !(keys[0].chars().count() == 1 || matches!(keys[0].as_str(), "comma" | ",")) {
                        self.info = "Use the current platform's Ctrl/Cmd+key with optional Shift/Alt.".into();
                        return Task::none();
                    }
                    let replacement = Shortcut {
                        command: name.to_owned(), scope: "global".into(), keys: vec![chord],
                    };
                    match creator_ui::cc_055::rebind_editor_command(
                        &context, &candidates, &replacement,
                    ) {
                        Ok(next) => candidates = next,
                        Err(_) => {
                            self.info = "A shortcut is invalid, duplicated or reserved by the system.".into();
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
                if let Ok(saved) = result && self.menu != Some("Shortcuts") {
                    use creator_contracts::domain::Shortcut;
                    let expected = ["new", "open", "save", "import", "undo", "redo", "settings", "quit"];
                    if saved.len() == expected.len() &&
                        expected.iter().all(|key| saved.contains_key(*key)) {
                        let context = creator_contracts::TaskContext::default();
                        let mut candidates = Vec::new();
                        let mut valid = true;
                        for name in expected {
                            let parts: Vec<_> = saved[name].split('+')
                                .map(|part| part.trim().to_ascii_lowercase()).collect();
                            let primary = if cfg!(target_os = "macos") { "cmd" } else { "ctrl" };
                            let has_primary = parts.iter().any(|part| {
                                part == primary ||
                                    (primary == "cmd" && matches!(part.as_str(), "command" | "meta")) ||
                                    (primary == "ctrl" && part == "control")
                            });
                            let foreign = parts.iter().any(|part| {
                                if primary == "cmd" { matches!(part.as_str(), "ctrl" | "control") }
                                else { matches!(part.as_str(), "cmd" | "command" | "meta") }
                            });
                            let keys: Vec<_> = parts.iter().filter(|part| !matches!(part.as_str(),
                                "ctrl" | "control" | "cmd" | "command" | "meta" | "alt" | "option" | "shift")
                            ).collect();
                            if !has_primary || foreign || keys.len() != 1 ||
                                !(keys[0].chars().count() == 1 || matches!(keys[0].as_str(), "comma" | ",")) {
                                valid = false;
                                break;
                            }
                            let replacement = Shortcut { command: name.into(), scope: "global".into(),
                                keys: vec![saved[name].clone()] };
                            match creator_ui::cc_055::rebind_editor_command(&context, &candidates, &replacement) {
                                Ok(next) => candidates = next,
                                Err(_) => { valid = false; break; }
                            }
                        }
                        if valid {
                            self.shortcuts = std::sync::Arc::new(saved.clone());
                            self.shortcut_draft = saved;
                        }
                    }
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
            Undo => return self.begin(Job::Undo(self.session.clone())),
            Redo => return self.begin(Job::Redo(self.session.clone())),
            Select(_) if self.busy => (),
            Select(i) => {
                if i < self.session.items.len() {
                    self.media_drawer = false;
                    // CC-45.06 / CC-54.04. Keep the existing generation for
                    // repeated clicks on the same active selection. A stopped,
                    // finished or replaced request must still be revalidated.
                    if self.session.selected == Some(i)
                        && self.perf.active.as_ref().is_some_and(|p| !p.cancelled())
                    {
                        return Task::none();
                    }
                    if self.session.selected != Some(i) {
                        if let Some(active) = self.viewer.owner.take() {
                            active.cancelled.store(true, Ordering::Release);
                        }
                        // CC-45 / CC-52. Release the old source and decoded
                        // pictures off the window thread when switching assets.
                        let retired = std::mem::take(&mut self.viewer);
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
                if b { return self.update(LibraryRefresh(false)); }
                if let Some(owner) = self.library_owner.take() {
                    owner.cancelled.store(true, Ordering::Release);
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
                    self.library_note = "Open a saved .ccp project first.".into();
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
                self.library_epoch = self.library_epoch.wrapping_add(1);
                let epoch = self.library_epoch;
                self.library_note = if add { "Adding selected media…" } else { "Opening local library…" }.into();
                return Task::perform(async move {
                    tokio::task::spawn_blocking(move || -> Result<Vec<LibraryCard>, String> {
                        use creator_contracts::domain::{ProjectCommand, RelinkState};
                        use creator_studio::cc_182::{self as catalog, LibraryAction, Collection, LibraryResult};
                        use std::sync::atomic::Ordering;
                        if owner.cancelled.load(Ordering::Acquire) {
                            return Err("Library request cancelled.".into());
                        }
                        let stored = creator_storage::cc_032::save_transactional_snapshot(
                            owner.as_ref(), ProjectCommand::Open, &path,
                        ).map_err(|_| "The project is no longer at this revision.")?;
                        if stored.project.revision.0 != project.1 ||
                            stored.project.project_id != project.0.to_string() {
                            return Err("The project changed. Open its library again.".into());
                        }
                        let library_path = creator_resources::Settings::path()?
                            .with_file_name("nexyra-local-library.sqlite");
                        // An absent catalog is not a missing-media error. Only
                        // explicit Add creates one; browsing never does.
                        if !add && !library_path.exists() { return Ok(Vec::new()); }
                        if let Some(id) = selected {
                            let media = stored.project.media.iter()
                                .find(|media| media.id.0 == id)
                                .ok_or("The selected source is not in this project.")?;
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
                            let changes = [catalog::Change::Index(media, &organization)];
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
                if epoch != self.library_epoch || self.session.project != expected || !self.library {
                    return Task::none();
                }
                self.library_owner = None;
                match result {
                    Ok(cards) => {
                        self.library_note = if cards.is_empty() {
                            "No library assets yet. Add an imported project asset to begin.".into()
                        } else { String::new() };
                        self.library_cards = std::sync::Arc::new(cards);
                    }
                    Err(reason) => self.library_note = reason,
                }
            }
            Show(p) => {
                self.show(p);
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
                self.fullscreen_titlebar.active = false;
                self.fullscreen_titlebar.expanded = false;
                self.fullscreen_titlebar.revealed_height = 0.;
                self.fullscreen_titlebar.dismiss_generation = self.fullscreen_titlebar
                    .dismiss_generation.wrapping_add(1);
                return window::get_oldest()
                    .and_then(|id| window::change_mode(id, window::Mode::Windowed));
            }
            Back | Cancel => {
                self.panel = self.parents.pop().unwrap_or(Panel::Hidden);
                self.tools_drawer = self.panel != Panel::Hidden;
            }
            Close => self.show(Panel::Hidden),
            Camera(value) => self.cam = value,
            Mic(value) => self.mic = value,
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
            Mute => {
                self.viewer.muted = !self.viewer.muted;
                self.viewer
                    .volume
                    .store(self.viewer.muted, Ordering::Release);
            }
            Hand(down) => {
                self.viewer.drag = (down && self.pan).then_some(iced::Point::new(-1., -1.));
            }
            Zoom(_) | Pointer(_) | Step(_) | Scrub(_) | PlayPause | SetIn | SetOut | ClearRange => {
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
                if total <= 0 || !asset.inspected || asset.unavailable.is_some() {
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
                    transport: Some(Transport {
                        position: at(v.position),
                        playing: v.playing,
                        generation: v.generation,
                    }),
                    presenter_notes: None,
                };
                let mut lo = v.start;
                let mut hi = if v.end == 0 { total } else { v.end };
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
                    PlayPause => {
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
                    Scrub(t) => Act::Playback(Cmd::Seek(at(t))),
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
                let span = Some(TimeSpan {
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
                if v.picture_tick != v.position || !matches!(message, PlayPause) {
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
                v.status = Some("Buffering…");
                let play = v.playing;
                let mute = v.volume.clone();
                let grant = v.grant.clone();
                let gate = self.preview_gate.clone();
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
                        if active.cancelled.load(Ordering::Acquire) {
                            return (false, None);
                        }
                        let Ok(mut cache) = grant.lock() else {
                            return (false, None);
                        };
                        let budget = creator_resources::Hardware::detect().budget(&settings);
                        let mut publish =
                            |pos, frame: Option<creator_contracts::domain::VideoFrame>, status| {
                                if active.cancelled.load(Ordering::Acquire) {
                                    return;
                                }
                                let image = frame.map(|f| {
                                    (
                                        f.pts.ticks,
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
                        let preview = Preview {
                            source: &source,
                            metadata: &metadata,
                            budget: ResourceBudget {
                                threads: budget.threads,
                                ram_bytes: budget.memory_bytes.saturating_sub(budget.cache_bytes)
                                    as u64,
                                ..Default::default()
                            },
                            grant: &mut cache,
                            mute,
                            owner: active.clone(),
                            publish: &mut publish,
                        };
                        let op = if play { Cmd::Play } else { Cmd::Pause };
                        let success =
                            navigate(&active, &view, Act::Playback(op), span, Some(preview))
                                .is_ok();
                        (success, cache.as_ref().and_then(|c| c.end))
                    })
                    .await
                    .unwrap_or_default();
                    if !owner.cancelled.load(Ordering::Acquire) {
                        let _ = tx.send(Present(owner, slot, Some(result))).await;
                    }
                }));
            }
        }
        Task::none()
    }
    /// CC-55. Native Command on Mac, Control elsewhere.
    fn subscription(&self) -> Subscription<Message> {
        let mut streams = vec![window::events().map(|(id, e)| Message::Window(id, e))];
        if self.splash.is_some() {
            streams.push(iced::time::every(Duration::from_millis(16)).map(Message::Tick));
        }
        // CC-58.05. Schedule frames only while the bar is moving. A single
        // delayed task handles dismissal; the settled editor performs no
        // extra pointer polling or decorative redraws.
        let titlebar_target = if self.fullscreen_titlebar.expanded { 44. } else { 0. };
        if self.fullscreen_titlebar.active && self.splash.is_none()
            && (self.fullscreen_titlebar.revealed_height - titlebar_target).abs() > 0.01
        {
            streams.push(iced::time::every(Duration::from_millis(16)).map(Message::TitlebarFrame));
        }
        if self.splash.is_none() {
            // CC-55.01–04. Iced 0.13 requires a non-capturing function
            // pointer here. Resolve current bindings and editing mode in update.
            streams.push(keyboard::on_key_press(|key, modifiers| {
                Some(Message::KeyPressed(key, modifiers))
            }));
        }
        if !self.perf.open && self.perf.active.is_some() {
            streams.push(
                iced::time::every(Duration::from_millis(180))
                    .map(|_| Message::Performance(performance::Msg::Poll)),
            );
        }
        Subscription::batch(streams)
    }
    /// CC-08 / CC-58. Direct cut at 2.250 s. Only one screen owns each frame.
    fn view(&self) -> Element<'_, Message> {
        responsive(move |size| {
            let content: Element<'_, Message> = match &self.splash {
                Some(s) => s.layer(size, self.elapsed, self.density, self.appearance.active),
                None => ui::workspace(self, size),
            };
            if !self.fullscreen_titlebar.active || self.splash.is_some() {
                return content;
            }
            // CC-47 / CC-49 / CC-58. A true OS fullscreen has no system
            // decorations on Linux, Windows or macOS. Render equivalent
            // native-action controls *inside* the existing fullscreen window.
            // A four-pixel edge sensor spans its entire width. It produces
            // only on-enter events; there is no global pointer polling.
            let h = self.fullscreen_titlebar.revealed_height.clamp(0., 44.);
            let top: Element<'_, Message> = if h == 0. {
                iced::widget::mouse_area(iced::widget::Space::new(iced::Fill, 4.))
                    .on_enter(Message::TitlebarReveal)
                    .into()
            } else {
                let control = |label: &'static str, message: Message| {
                    iced::widget::button(iced::widget::text(label).size(17))
                        .width(34)
                        .height(30)
                        .padding(0)
                        .on_press(message)
                        .style(|_, status| {
                            let hovered = matches!(status,
                                iced::widget::button::Status::Hovered
                                | iced::widget::button::Status::Pressed);
                            iced::widget::button::Style {
                                background: Some(
                                    (if hovered { iced::Color::from_rgb8(72, 72, 72) }
                                     else { iced::Color::from_rgb8(43, 43, 43) }).into()),
                                text_color: iced::Color::WHITE,
                                border: iced::Border::default().rounded(6),
                                ..Default::default()
                            }
                        })
                };
                let controls = iced::widget::row![
                    control("−", Message::TitlebarMinimize),
                    control("□", Message::TitlebarRestore),
                    control("×", Message::TitlebarQuit)
                ]
                .spacing(6)
                .align_y(iced::Center);
                let row = iced::widget::row![
                    iced::widget::Space::with_width(114),
                    iced::widget::horizontal_space(),
                    iced::widget::text(PRODUCT).size(14),
                    iced::widget::horizontal_space(),
                    controls,
                ]
                .spacing(0)
                .align_y(iced::Center)
                .padding([4, 11]);
                let bar = iced::widget::container(row)
                    .width(iced::Fill)
                    .height(44)
                    .style(|_| iced::widget::container::Style::default()
                        .background(iced::Color::from_rgb8(43, 43, 43))
                        .color(iced::Color::WHITE)
                        .border(iced::Border::default()
                            .color(iced::Color::from_rgb8(63, 63, 63)).width(1)));
                // CC-58.01 / .04. Slide the same stable 44px hit region down
                // from negative y; clip until exposed rather than resizing
                // the buttons or pushing the editor/timeline down.
                let surface = iced::widget::mouse_area(iced::widget::opaque(bar))
                    .on_enter(Message::TitlebarReveal)
                    .on_exit(Message::TitlebarLeave);
                iced::widget::container(surface)
                    .padding(iced::Padding {
                        top: h - 44., bottom: 0., left: 0., right: 0.,
                    })
                    .width(iced::Fill)
                    .height(h)
                    .clip(true)
                    .into()
            };
            iced::widget::stack![content, top]
                .width(iced::Fill)
                .height(iced::Fill)
                .into()
        })
        .into()
    }
}
// CC-55 / Help → Report a Bug or Feature Request. Explicitly authorized
// direct GitHub issue creation to the one hard-coded Nexyra repository.
// The user requested a Base64-embedded PAT decoded immediately before POST.
// IMPORTANT: Base64 is reversible; this is obfuscation, NOT credential security.
// Re-distribution of the binary exposes the token to extraction. The GitHub
// token must be restricted to this repository with Issues:write permission.
const GITHUB_REPORT_TOKEN_B64: &str = "Z2l0aHViX3BhdF8xMUNVTDdCN1EwTlIyZklUREtRQ2N5X3FOdnp5VkZ2OFV4UkdwZ0RVa2hsV3B3eUcwS2l5VEZXNHVKelB6SENIczNBVENSSTJQSU1Gc25BbHBo";
const GITHUB_REPORT_API: &str = "https://api.github.com/repos/nexyra-builds/content-creator-pro/issues";
const GITHUB_LABELS_API: &str = "https://api.github.com/repos/nexyra-builds/content-creator-pro/labels";
const GITHUB_REPORT_URL_PREFIX: &str = "https://github.com/nexyra-builds/content-creator-pro/issues/";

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

fn github_report_quota_path() -> Result<std::path::PathBuf, String> {
    Ok(creator_resources::Settings::path()?.with_file_name("github-issue-reports.sqlite3"))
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
fn github_report_reserve(path: &std::path::Path, kind: &str, now: i64)
    -> Result<i64, String>
{
    use rusqlite::{params, TransactionBehavior};
    let mut db = github_report_open_db(path)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| "Could not lock the report database for submission.".to_owned())?;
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

fn github_parse_create_issue_reply(reply: &str, status: &str, labels: &[String])
    -> Result<GithubCreated, String>
{
    match status.trim() {
        "201" => {
            let response: serde_json::Value = serde_json::from_str(reply)
                .map_err(|_| "GitHub created an issue but its response was malformed.".to_owned())?;
            let url = response.get("html_url").and_then(serde_json::Value::as_str)
                .ok_or_else(|| "GitHub created an issue but did not return an issue URL.".to_owned())?;
            let number_text = url.strip_prefix(GITHUB_REPORT_URL_PREFIX)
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
        "401" => Err("GitHub rejected the report token (HTTP 401). Verify or replace it.".into()),
        "403" => Err("GitHub denied permission or its API rate limit was reached (HTTP 403).".into()),
        "404" => Err("Repository was not found or the token has no access (HTTP 404).".into()),
        "410" => Err("GitHub Issues are unavailable for this repository (HTTP 410).".into()),
        "422" => Err("GitHub rejected the issue content (HTTP 422).".into()),
        "429" => Err("GitHub API rate limit reached (HTTP 429). Try again later.".into()),
        "000" => Err("GitHub did not respond. Check your connection.".into()),
        other => Err(format!("GitHub issue creation failed (HTTP {other}).")),
    }
}

// CC-55. Only POST to the fixed repository issue endpoint or that issue's
// labels. A definitive GitHub rejection releases the reserved SQLite quota
// slot. An uncertain transport result retains its reservation to avoid
// duplicate issues on retries or simultaneous app windows.
enum GithubCreateError {
    Rejected(String),
    Unknown(String),
}

// CC-55. Fetch label names, colors, and descriptions from GitHub on modal
// open; users see the actual repository labels, not a hardcoded approximation.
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
    let mut process = Command::new("curl")
        .args(["--silent", "--show-error", "--config", "-", "--max-time", "20",
               "--connect-timeout", "10", "--proto", "=https", "--max-redirs", "0",
               "--write-out", "\n%{http_code}", "--", url])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().map_err(|_| "Cannot find curl to load GitHub labels.".to_owned())?;
    if let Some(mut input) = process.stdin.take() {
        input.write_all(config.as_bytes())
            .map_err(|_| "Cannot configure the GitHub label request.".to_owned())?;
    }
    let response = process.wait_with_output()
        .map_err(|_| "GitHub label request did not complete.".to_owned())?;
    if !response.status.success() {
        return Err("Could not load GitHub labels; check the network connection.".into());
    }
    if response.stdout.len() > 262_144 {
        return Err("GitHub returned too many labels.".into());
    }
    let output = String::from_utf8(response.stdout)
        .map_err(|_| "GitHub label list is not UTF-8.".to_owned())?;
    let (reply, status) = output.rsplit_once('\n')
        .ok_or_else(|| "GitHub label response did not include an HTTP status.".to_owned())?;
    Ok((reply.to_owned(), status.trim().to_owned()))
}

fn github_fetch_labels() -> Result<Vec<GithubLabel>, String> {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    // Decode the user-provided, Base64-embedded repository token in memory
    // only when an API request is required; never log its decoded value.
    let token = String::from_utf8(STANDARD.decode(GITHUB_REPORT_TOKEN_B64)
        .map_err(|_| "Embedded GitHub reporting credential is invalid.".to_owned())?)
        .map_err(|_| "Embedded GitHub reporting credential is not UTF-8.".to_owned())?;
    let mut labels = Vec::new();
    for page in 1..=20 {
        let url = format!("{GITHUB_LABELS_API}?per_page=100&page={page}");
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

fn github_load_labels_task() -> Task<Message> {
    Task::perform(async {
        tokio::task::spawn_blocking(github_fetch_labels).await
            .unwrap_or_else(|_| Err("Could not start the GitHub label request.".to_owned()))
    }, Message::ReportLabelsLoaded)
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
        .args(["--silent", "--show-error", "--config", "-", "--max-time", "25",
               "--connect-timeout", "10", "--proto", "=https", "--max-redirs", "0",
               "--write-out", "\n%{http_code}", "--", url])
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
    if response.stdout.len() > 65_536 {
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

fn github_create_issue(issue_title: &str, description: &str, labels: &[String])
    -> Result<GithubCreated, GithubCreateError>
{
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    // User-directed: Base64-embedded PAT decoded immediately before POST.
    // Base64 is reversible and does not protect a distributed credential.
    let token_bytes = STANDARD.decode(GITHUB_REPORT_TOKEN_B64)
        .map_err(|_| GithubCreateError::Rejected("Embedded GitHub token is invalid Base64.".into()))?;
    let token = String::from_utf8(token_bytes)
        .map_err(|_| GithubCreateError::Rejected("Embedded GitHub token is not UTF-8.".into()))?;
    let body = github_issue_payload(issue_title, description, labels);
    let (reply, status) = github_http_post(GITHUB_REPORT_API, &body, &token)?;
    let mut created = match github_parse_create_issue_reply(&reply, &status, labels) {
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
        let url = format!("{}/{}/labels", GITHUB_REPORT_API, created.issue_number);
        let payload = serde_json::json!({"labels": labels});
        if let Ok((reply, status)) = github_http_post(&url, &payload, &token) {
            created.labels_applied = github_label_names_present(&reply, &status, labels);
        }
    }
    Ok(created)
}

// CC-55: On Submit, atomically reserve one timestamped SQLite quota slot,
// create one real GitHub issue, and finalize the action record. No live timer.
fn send_report_direct_to_github(kind: String, title: String, description: String,
    extra_labels: Vec<String>) -> Result<String, String>
{
    let issue_title = github_report_issue_title(&kind, &title)?;
    let classification = github_report_label(&kind)?;
    if description.trim().is_empty() || description.chars().count() > 4_000 {
        return Err("Report description must contain 1–4,000 characters.".into());
    }
    let mut labels = vec![classification.to_owned()];
    // The UI sends only known GitHub labels, and the backend defensively
    // excludes a conflicting classification or duplicate from the POST.
    for name in extra_labels {
        if name != "bug" && name != "enhancement" && !labels.contains(&name)
            && !name.trim().is_empty() && name.len() <= 100
        { labels.push(name); }
    }
    let path = github_report_quota_path()?;
    let event_id = github_report_reserve(&path, &kind, current_unix_seconds()?)?;
    match github_create_issue(&issue_title, description.trim(), &labels) {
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
            Err(format!("{reason} Your quota slot is reserved to prevent duplicates; check GitHub Issues before retrying."))
        }
    }
}

#[cfg(test)]
mod github_report_tests {
    use super::{github_curl_config_quote, github_parse_create_issue_reply,
        github_report_issue_title, github_report_label, github_label_names_present,
        github_issue_payload, github_parse_labels,
        github_report_reserve, github_report_record_result};

    #[test]
    fn title_prefixes_are_exact() {
        assert_eq!(github_report_issue_title("Bug", "  Playback freezes  ").unwrap(),
                   "BUG: Playback freezes");
        assert_eq!(github_report_issue_title("Feature request", "Add subtitles").unwrap(),
                   "FEATURE REQUEST: Add subtitles");
        assert!(github_report_issue_title("Invalid", "test").is_err());
    }

    #[test]
    fn escaping_keeps_curl_config_single_line() {
        let payload = r#"{"title":"Test \"quoted\"","body":"\nhello"}"#;
        let escaped = github_curl_config_quote(payload);
        assert!(!escaped.contains('\n'));
        assert!(escaped.contains("\\\""));
    }

    #[test]
    fn dropdown_choices_map_to_existing_repository_labels() {
        assert_eq!(github_report_label("Bug").unwrap(), "bug");
        assert_eq!(github_report_label("Feature request").unwrap(), "enhancement");
        assert!(github_report_label("Unknown label").is_err());
    }

    #[test]
    fn issue_post_payload_has_title_body_and_only_chosen_label() {
        let payload = github_issue_payload("FEATURE REQUEST: New export mode", "Description here",
            &["enhancement".to_owned(), "accessibility".to_owned()]);
        assert_eq!(payload["title"], "FEATURE REQUEST: New export mode");
        assert_eq!(payload["body"], "Description here");
        assert_eq!(payload["labels"], serde_json::json!(["enhancement", "accessibility"]));
        assert_eq!(payload.as_object().unwrap().len(), 3);
    }

    #[test]
    fn create_issue_receipt_checks_repository_and_labels() {
        let reply = r#"{"html_url":"https://github.com/nexyra-builds/content-creator-pro/issues/123","labels":[{"name":"bug"}]}"#;
        let created = github_parse_create_issue_reply(reply, "201", &["bug".to_owned()]).unwrap();
        assert_eq!(created.url, "https://github.com/nexyra-builds/content-creator-pro/issues/123");
        assert_eq!(created.issue_number, 123);
        assert!(created.labels_applied);
        assert!(!github_parse_create_issue_reply(reply, "201", &["enhancement".to_owned()]).unwrap().labels_applied);
        assert!(github_parse_create_issue_reply(
            r#"{"html_url":"https://github.com/other/repo/issues/123"}"#, "201", &["bug".to_owned()]).is_err());
        assert!(github_parse_create_issue_reply(
            r#"{"html_url":"https://github.com/nexyra-builds/content-creator-pro/issues/123/edit"}"#, "201", &["bug".to_owned()]).is_err());
    }

    #[test]
    fn label_fallback_response_must_confirm_all_requested_labels() {
        let choices = ["enhancement".to_owned(), "accessibility".to_owned()];
        assert!(github_label_names_present(r#"[{"name":"enhancement"},{"name":"accessibility"}]"#, "200", &choices));
        assert!(!github_label_names_present(r#"[{"name":"enhancement"}]"#, "200", &choices));
        assert!(!github_label_names_present(r#"[{"name":"bug"}]"#, "403", &["bug".to_owned()]));
    }

    #[test]
    fn live_label_response_keeps_color_and_description() {
        let labels = github_parse_labels(r##"[
            {"name":"bug","color":"d73a4a","description":"Something isn't working"},
            {"name":"enhancement","color":"a2eeef","description":"New feature"}
        ]"##).unwrap();
        assert_eq!(labels.len(), 2);
        assert_eq!(labels[0].name, "bug");
        assert_eq!(labels[0].color, "d73a4a");
        assert_eq!(labels[0].description.as_deref(), Some("Something isn't working"));
    }

    #[test]
    fn sqlite_counts_only_two_submissions_in_rolling_hour() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("rate.sqlite3");
        let first = github_report_reserve(&path, "Bug", 1_000).unwrap();
        github_report_record_result(&path, first, "posted", Some("https://github.com/nexyra-builds/content-creator-pro/issues/1"), 1_005).unwrap();
        let second = github_report_reserve(&path, "Feature request", 1_100).unwrap();
        github_report_record_result(&path, second, "posted", Some("https://github.com/nexyra-builds/content-creator-pro/issues/2"), 1_102).unwrap();
        assert!(github_report_reserve(&path, "Bug", 1_200).is_err());
        // A new database connection still sees the previous app sessions.
        assert!(github_report_reserve(&path, "Bug", 1_400).is_err());
        assert!(github_report_reserve(&path, "Bug", 4_606).is_ok());
    }

    #[test]
    fn sqlite_rejections_refund_slot_and_unknowns_reserve_slot() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("rate.sqlite3");
        let first = github_report_reserve(&path, "Bug", 1_000).unwrap();
        github_report_record_result(&path, first, "rejected", None, 1_001).unwrap();
        let second = github_report_reserve(&path, "Bug", 1_002).unwrap();
        github_report_record_result(&path, second, "unknown", None, 1_003).unwrap();
        let third = github_report_reserve(&path, "Bug", 1_004).unwrap();
        assert!(github_report_reserve(&path, "Bug", 1_005).is_err());
        github_report_record_result(&path, third, "rejected", None, 1_006).unwrap();
        assert!(github_report_reserve(&path, "Feature request", 1_007).is_ok());
    }

    #[test]
    fn concurrent_reservations_never_exceed_two() {
        use std::sync::{Arc, Barrier};
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("rate.sqlite3");
        let barrier = Arc::new(Barrier::new(4));
        let handles: Vec<_> = (0..3).map(|_| {
            let path = path.clone();
            let barrier = Arc::clone(&barrier);
            std::thread::spawn(move || {
                barrier.wait();
                github_report_reserve(&path, "Bug", 2_000).is_ok()
            })
        }).collect();
        barrier.wait();
        let accepted = handles.into_iter().filter(|handle| handle.join().unwrap()).count();
        assert_eq!(accepted, 2);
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
                    Worker::Render => "metadata only · MP4 MOV M4A WAV",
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
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mode = args.first().and_then(|a| a.to_str());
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
                "{PRODUCT}\n--reduced-motion | --self-check | --probe PATH\n--performance [--save] | --analyze PATH [--also PATH ...]\nPolicy options   --cpu | --prefer-device | --auto   --cpu-percent N   --ram-percent N\nSoftware frames   --startup-frames [ms] | --performance-frame | --media-frame PATH\nRaw BGRA 1440x900 on stdout. Startup sequence runs at 30 fps."
            );
            return Ok(());
        }
        Some("--reduced-motion") | None => (),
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
    if !matches!(mode, None | Some("--reduced-motion")) {
        return preview::frames();
    }
    let settings = window::Settings {
        // CC-08 / CC-47. Let the OS choose the display. Opened reveals the
        // window in fullscreen without first presenting a centered frame.
        visible: false,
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
    iced::application(PRODUCT, Editor::update, Editor::view)
        .subscription(Editor::subscription)
        .theme(Editor::theme)
        .scale_factor(Editor::ui_scale)
        .default_font(UI_FONT)
        .window(settings)
        .antialiasing(true)
        .run_with(|| {
            let mut e = Editor::default();
            let load = e.perf.configure(None, false);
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
            (e, Task::batch([load, accessibility::State::load(), shortcuts]))
        })?;
    Ok(())
}
