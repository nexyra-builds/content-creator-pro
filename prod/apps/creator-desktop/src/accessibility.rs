//! CC-49 / CC-56. Per-user display preferences. Call load and save from the blocking pool.
//! They never change a project's media, captions or performance profile.
use iced::Color;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{ErrorKind, Read, Write},
    path::Path,
};
use tempfile::NamedTempFile;

pub(crate) const MIN_FONT_PERCENT: u16 = 70;
pub(crate) const MAX_FONT_PERCENT: u16 = 200;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ink {
    #[serde(rename = "#FFFFFF")]
    White,
    #[default]
    #[serde(rename = "#EDEDED")]
    Snow,
    #[serde(rename = "#CCCCCC")]
    Silver,
    #[serde(rename = "#ADADAD")]
    Gray,
}

impl Ink {
    pub const ALL: [Self; 4] = [Self::White, Self::Snow, Self::Silver, Self::Gray];

    pub fn color(self) -> Color {
        let level = match self {
            Self::White => 0xff,
            Self::Snow => 0xed,
            Self::Silver => 0xcc,
            Self::Gray => 0xad,
        };
        Color::from_rgb8(level, level, level)
    }

    pub fn hex(self) -> &'static str {
        match self {
            Self::White => "#FFFFFF",
            Self::Snow => "#EDEDED",
            Self::Silver => "#CCCCCC",
            Self::Gray => "#ADADAD",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Layout {
    display: u64,
    detailed: [bool; 3],
    dividers: [Option<u16>; 3],
    #[serde(default)]
    media_widths: [Option<u16>; 3],
    divider: Option<u16>,
    secondary: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preferences {
    // CC-62. Keep the working profile together with the 12 most recent
    // arrangements. A zero key is a legacy, unassigned workspace.
    #[serde(default)]
    pub display: u64,
    #[serde(default)]
    pub secondary: bool,
    #[serde(default)]
    layouts: [Option<Layout>; 12],
    // CC-49. A logical Y position, independent of document and monitor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub divider: Option<u16>,
    #[serde(default)]
    pub language: u8,
    // CC-62. Compact, standard and wide windows each retain a tools
    // layout. The old divider remains the fallback for older profiles.
    #[serde(default)]
    pub detailed: [bool; 3],
    #[serde(default)]
    pub dividers: [Option<u16>; 3],
    #[serde(default)]
    pub media_widths: [Option<u16>; 3],
    // New window sizes and display setups inherit the last manual resize.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_media_width: Option<u16>,
    pub font_percent: u16,
    pub ultra_dark: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub red_light: bool,
    pub ink: Ink,
    // CC-58.06. Only persist the user's opt-in, never the host's preference.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reduce_motion: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            // CC-49 / CC-56.04. Only new profiles and explicit resets use this scale.
            display: 0,
            secondary: false,
            layouts: [None; 12],
            divider: None,
            language: 0,
            detailed: [false; 3],
            dividers: [None; 3],
            media_widths: [None; 3],
            default_media_width: None,
            font_percent: 80,
            ultra_dark: false,
            red_light: false,
            ink: Ink::default(),
            reduce_motion: false,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u16,
    settings: Preferences,
}

fn regular(file: &fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if file.nlink() != 1 {
            return false;
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        if file.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return false;
        }
    }
    file.is_file()
}

fn exists(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(meta) if regular(&meta) => Ok(true),
        Ok(_) => Err("Accessibility preferences require a regular, unlinked file.".into()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("Cannot inspect accessibility preferences ({e}).")),
    }
}

// Refuse a substituted symlink or named pipe between inspection and open.
fn open(path: &Path) -> std::io::Result<fs::File> {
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
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = options.open(path)?;
    if !regular(&file.metadata()?) {
        return Err(std::io::Error::other(
            "Expected a regular preferences file.",
        ));
    }
    Ok(file)
}

impl Preferences {
    fn validate(self) -> Result<Self, String> {
        if self.language as usize >= creator_ui::cc_057::LANGUAGES.len() {
            return Err("Choose a supported interface language.".into());
        }
        if self.red_light && self.ultra_dark {
            return Err("Choose one appearance at a time.".into());
        }
        if !(MIN_FONT_PERCENT..=MAX_FONT_PERCENT).contains(&self.font_percent) {
            return Err(format!("Choose a font size between {MIN_FONT_PERCENT}% and {MAX_FONT_PERCENT}%."));
        }
        Ok(self)
    }

    pub fn load() -> Result<Self, String> {
        const MAX: u64 = 16 * 1024;
        let path = creator_resources::Settings::path()?.with_file_name("accessibility.json");
        if !exists(&path)? {
            return Ok(Self::default());
        }
        let mut bytes = Vec::new();
        open(&path)
            .and_then(|file| file.take(MAX + 1).read_to_end(&mut bytes))
            .map_err(|e| format!("Cannot read accessibility preferences ({e})."))?;
        if bytes.len() > MAX as usize {
            return Err("Accessibility preferences exceed the document size limit.".into());
        }
        let doc: Document = serde_json::from_slice(&bytes)
            .map_err(|_| "Invalid accessibility preferences.".to_owned())?;
        if doc.version != 1 {
            return Err("Unsupported accessibility preferences version.".into());
        }
        doc.settings.validate()
    }

    pub fn save(self) -> Result<(), String> {
        let path = creator_resources::Settings::path()?.with_file_name("accessibility.json");
        let directory = path.parent().ok_or("Missing settings directory.")?;
        let data = serde_json::to_vec_pretty(&Document {
            version: 1,
            settings: self.validate()?,
        })
        .map_err(|_| "Cannot serialize accessibility preferences.")?;
        fs::create_dir_all(directory)
            .map_err(|e| format!("Cannot create the settings directory ({e})."))?;
        let mut temp = NamedTempFile::new_in(directory)
            .map_err(|e| format!("Cannot create an accessibility preferences file ({e})."))?;
        temp.write_all(&data)
            .and_then(|_| temp.as_file().sync_all())
            .map_err(|e| format!("Cannot write accessibility preferences ({e})."))?;
        if exists(&path)? {
            temp.persist(&path)
        } else {
            temp.persist_noclobber(&path)
        }
        .map_err(|e| format!("Cannot save accessibility preferences ({}).", e.error))?;
        #[cfg(unix)]
        fs::File::open(directory)
            .and_then(|dir| dir.sync_all())
            .map_err(|e| {
                format!("Accessibility preferences were saved but directory sync failed ({e}).")
            })?;
        Ok(())
    }
}

use crate::{Editor, Message, performance};
use iced::{Task, widget::scrollable};

#[derive(Debug, Clone)]
pub enum Action {
    Loaded(Result<Preferences, String>),
    Tab(bool),
    Language(u8),
    Detailed(bool),
    ProbeDisplays,
    Displays(u64, Option<u64>),
    SecondViewer(bool),
    CloseViewer,
    ResetWorkspace,
    Size(u16),
    Theme { ultra_dark: bool, red_light: bool },
    Text(Ink),
    ReduceMotion(bool),
    RefreshMotion,
    HostMotion(Option<bool>),
    Defaults,
    Apply,
    Saved(Result<Preferences, String>),
    LayoutSaved(Result<Preferences, String>),
    Cancel,
}

#[derive(Default)]
pub struct State {
    pub primary: Option<iced::window::Id>,
    pub viewer: Option<(iced::window::Id, u64)>,
    pub output: Option<u64>,
    pub catalog: Option<creator_contracts::domain::LocaleCatalog>,
    pub active: Preferences,
    pub force_reduced: bool,
    pub host_reduced: bool,
    motion_pending: bool,
    pub draft: Preferences,
    pub editing: bool,
    pub saving: bool,
    pub ready: bool,
    pub note: String,
}

impl State {
    pub fn load() -> Task<Message> {
        Task::perform(
            async {
                tokio::task::spawn_blocking(Preferences::load)
                    .await
                    .unwrap_or_else(|_| Err("Could not load display settings.".into()))
            },
            |r| Message::Appearance(Action::Loaded(r)),
        )
    }
}

impl Editor {
    // Accessibility owns a separate draft. Applying it cannot acknowledge
    // first-run calibration or replace a pending hardware budget.
    fn leave_accessibility(&mut self) -> Task<Message> {
        self.appearance.editing = false;
        self.appearance.draft = self.appearance.active;
        if self
            .perf
            .config
            .as_ref()
            .is_some_and(|cfg| cfg.setup_pending || cfg.settings != self.perf.draft)
        {
            scrollable::snap_to(
                scrollable::Id::new("settings-content"),
                scrollable::RelativeOffset::START,
            )
        } else {
            self.performance(performance::Msg::Close)
        }
    }

    pub fn appearance_action(&mut self, action: Action) -> Task<Message> {
        let state = &mut self.appearance;
        match action {
            // CC-62. Resolve native output changes separately from project state.
            Action::ProbeDisplays => {
                if let Some(id)=state.primary && state.ready && !state.saving {
                    return iced::window::run_with_handles(id, |handles|
                        Message::Appearance(Action::Displays(handles.profile, handles.secondary)));
                }
            }
            Action::Displays(profile, output) if state.ready && !state.saving => {
                use iced::window;
                state.output=output;
                if profile != 0 && profile != state.active.display {
                    let old = state.active;
                    let mut layouts = old.layouts;
                    let restored = layouts.iter_mut().find_map(|slot| {
                        if slot.is_some_and(|layout|layout.display==profile) { slot.take() } else { None }
                    });
                    if old.display != 0 {
                        let index = layouts.iter().position(Option::is_none).unwrap_or(layouts.len()-1);
                        layouts[..=index].rotate_right(1);
                        layouts[0]=Some(Layout {
                            display:old.display, detailed:old.detailed, dividers:old.dividers, media_widths:old.media_widths,
                            divider:old.divider, secondary:old.secondary,
                        });
                    }
                    for prefs in [&mut state.active,&mut state.draft] {
                        if old.display != 0 {
                            prefs.detailed=restored.map_or([false;3],|p|p.detailed);
                            prefs.dividers=restored.map_or([None;3],|p|p.dividers);
                            prefs.media_widths=restored.map_or([None;3],|p|p.media_widths);
                            prefs.divider=restored.and_then(|p|p.divider);
                            prefs.secondary=restored.is_some_and(|p|p.secondary);
                        }
                        prefs.display=profile;
                        prefs.layouts=layouts;
                    }
                    self.divider_drag=None;
                }
                // The editor always owns playback. A disconnected output retires
                // only its mirror, never the selection, history or inspector.
                let wanted=output.filter(|_|state.active.secondary && self.splash.is_none()
                    && self.recorder.commands.is_none() && !self.closing);
                if wanted != state.viewer.map(|(_,target)|target) {
                    if let Some((id,_))=state.viewer.take() {
                        return window::close(id);
                    }
                    if let Some(target)=wanted {
                        let (id, open)=window::open(window::Settings {
                            size:iced::Size::new(960.,540.),
                            icon:crate::launch::icon(),
                            exit_on_close_request:false,
                            ..Default::default()
                        });
                        state.viewer=Some((id,target));
                        return open.then(move |id| window::run_with_handles(id, move |handles| {
                            handles.present_on.store(target, std::sync::atomic::Ordering::Relaxed);
                            Message::Appearance(Action::ProbeDisplays)
                        }));
                    }
                }
            }
            Action::Displays(..) => (),
            Action::CloseViewer => {
                if let Some((id,_))=state.viewer.take() {
                    state.draft.secondary=false;
                    state.active.secondary=false;
                    let close=iced::window::close(id);
                    if state.saving {return close;}
                    state.saving=true;
                    let settings=state.active;
                    return Task::batch([close,Task::perform(async move {
                        tokio::task::spawn_blocking(move ||settings.save().map(|_|settings)).await
                            .unwrap_or_else(|_|Err("Could not save viewer preference.".into()))
                    },|r|Message::Appearance(Action::LayoutSaved(r)))]);
                }
            }
            // CC-58.06. A missing portal retains the last known state.
            Action::RefreshMotion if state.motion_pending => (),
            Action::RefreshMotion => {
                state.motion_pending = true;
                #[cfg(target_os = "linux")]
                return Task::perform(async {
                    tokio::time::timeout(std::time::Duration::from_millis(500), async {
                        let portal = ashpd::desktop::settings::Settings::new().await.ok()?;
                        portal.read::<bool>("org.gnome.desktop.interface", "enable-animations")
                            .await.ok().map(|enabled| !enabled)
                    }).await.ok().flatten()
                }, |value| Message::Appearance(Action::HostMotion(value)));
                #[cfg(target_os = "macos")]
                let reduced = Some(objc2_app_kit::NSWorkspace::sharedWorkspace()
                    .accessibilityDisplayShouldReduceMotion());
                #[cfg(target_os = "windows")]
                let reduced = {
                    use windows_sys::Win32::UI::WindowsAndMessaging::{
                        SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
                    };
                    let mut enabled: windows_sys::core::BOOL = 1;
                    // SAFETY: SPI_GETCLIENTAREAANIMATION synchronously writes
                    // a BOOL into the supplied live, aligned local variable.
                    #[allow(unsafe_code)]
                    let ok = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION,
                        0, std::ptr::addr_of_mut!(enabled).cast(), 0) };
                    (ok != 0).then_some(enabled == 0)
                };
                #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
                let reduced = None;
                #[cfg(not(target_os = "linux"))]
                return Task::done(Message::Appearance(Action::HostMotion(reduced)));
            }
            Action::HostMotion(value) => {
                state.motion_pending = false;
                if let Some(reduced) = value { state.host_reduced = reduced; }
            }
            Action::Loaded(result) => {
                state.ready = true;
                match result {
                    Ok(settings) => {
                        let locale=creator_ui::cc_057::LANGUAGES.get(settings.language as usize).copied().unwrap_or("en");
                        state.catalog=creator_ui::cc_057::resolve_locale_catalog(&Default::default(),locale,"en").ok();
                        state.active = settings;
                        state.draft = settings;
                        return Task::done(Message::Appearance(Action::ProbeDisplays));
                    }
                    Err(message) => state.note = message,
                }
            }
            Action::LayoutSaved(result) => {
                state.saving = false;
                match result {
                    Ok(settings) => {
                        state.active.dividers = settings.dividers;
                        state.active.media_widths = settings.media_widths;
                        state.draft.dividers = settings.dividers;
                        state.draft.media_widths = settings.media_widths;
                        state.active.divider = settings.divider;
                        state.draft.divider = settings.divider;
                    }
                    Err(error) => self.info = error,
                }
            }
            Action::Saved(result) => {
                state.saving = false;
                match result {
                    Ok(settings) => {
                        let locale=creator_ui::cc_057::LANGUAGES.get(settings.language as usize).copied().unwrap_or("en");
                        state.catalog=creator_ui::cc_057::resolve_locale_catalog(&Default::default(),locale,"en").ok();
                        state.active = settings;
                        state.note.clear();
                        return Task::batch([self.leave_accessibility(),
                            Task::done(Message::Appearance(Action::ProbeDisplays))]);
                    }
                    Err(message) => state.note = message,
                }
            }
            _ if !self.perf.open || state.saving || self.perf.saving => (),
            Action::Tab(editing) => {
                if editing != state.editing || self.recorder.security || self.recorder.devices {
                    self.recorder.devices=false;
                    self.recorder.security = false;
                    state.editing = editing;
                    return scrollable::snap_to(
                        scrollable::Id::new("settings-content"),
                        scrollable::RelativeOffset::START,
                    );
                }
            }
            Action::Cancel => return self.leave_accessibility(),
            _ if !state.editing || !state.ready => (),
            Action::Language(language) => state.draft.language = language,
            Action::Detailed(on) => {
                let profile = [1024., 1600.].partition_point(|w| *w <= self.window_size.width);
                state.draft.detailed[profile] = on;
            }
            Action::SecondViewer(on) => state.draft.secondary=on && state.output.is_some(),
            Action::ResetWorkspace => {
                state.draft.secondary = false;
                state.draft.divider = None;
                state.draft.dividers = [None; 3];
                state.draft.media_widths = [None; 3];
                state.draft.default_media_width = None;
                state.draft.detailed = [false; 3];
            }
            Action::Size(percent) => {
                state.draft.font_percent = percent.clamp(MIN_FONT_PERCENT, MAX_FONT_PERCENT);
            }
            Action::Theme { ultra_dark, red_light } => {
                state.draft.ultra_dark = ultra_dark;
                state.draft.red_light = red_light;
            }
            Action::Text(ink) => state.draft.ink = ink,
            Action::ReduceMotion(value) => state.draft.reduce_motion = value,
            Action::Defaults => state.draft = Preferences {
                display:state.active.display, layouts:state.active.layouts, ..Preferences::default()
            },
            Action::Apply if state.draft == state.active && state.note.is_empty() => {
                return self.leave_accessibility();
            }
            Action::Apply => {
                state.saving = true;
                let settings = state.draft;
                return Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || settings.save().map(|_| settings))
                            .await
                            .unwrap_or_else(|_| Err("Could not save display settings.".into()))
                    },
                    |r| Message::Appearance(Action::Saved(r)),
                );
            }
        }
        Task::none()
    }
}
