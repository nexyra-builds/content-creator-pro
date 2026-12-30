//! CC-51/63/64/75/78. The editor owns setup and consent. Only the sibling
//! worker opens capture devices. No capture or filesystem I/O in the update loop.
use super::{Editor, Job, Message, Panel};
use creator_ipc::capture::{
    Backdrop, Check, Control, Corner, MIC_SAMPLES, Report, Request, Sources, Tuning, Update,
};
use iced::{Task, widget::image::Handle};
use std::{path::PathBuf, process::Stdio, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    process::Command,
    sync::mpsc,
};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Defaults {
    pub tuning: Tuning,
    pub preferred: [Option<String>; 4],
    pub volume: u8,
    pub brand: Option<String>,
}
impl Default for Defaults {
    fn default() -> Self {
        Self {
            tuning: Tuning {
                noise_reduction: 70,
                low_cut: true,
                level_voice: true,
                limit: true,
                ..Default::default()
            },
            preferred: Default::default(),
            volume: 45,
            brand: None,
        }
    }
}
#[derive(Default)]
pub struct State {
    pub devices: bool,
    pub check: Option<Check>,
    pub defaults: Defaults,
    pub saved: Option<Defaults>,
    // CC-193. Only small previews belong in the UI. Full pictures live
    // beside the user's device preferences, independent of project saves.
    pub backgrounds: Vec<(String, String, Handle)>,
    pub background_name: String,
    pub loading_backgrounds: bool,
    pub mic_test: Option<std::sync::Arc<std::sync::OnceLock<Vec<u8>>>>,
    pub scan_screen: bool,
    pub saving: bool,
    // CC-63/64. Process-local consent only. Never serialize it with a take,
    // preferences, session recovery or a shared project.
    pub allowed: [bool; 4],
    pub access_configured: bool,
    pub security: bool,
    pub proposed: [bool; 4],
    recording_inputs: [bool; 3],
    // At most one challenge, bound to the exact rights shown in the dialog.
    // Keep neither the code nor an accepted token after dismissal.
    pub challenge: Option<(String, [bool; 4])>,
    pub entered: String,
    pub sources: Sources,
    pub selected: [usize; 5],
    pub enabled: [bool; 3],
    pub corner: Corner,
    pub fps60: bool,
    pub pointer_metadata: bool,
    pub countdown: Option<u32>,
    pub folder: Option<PathBuf>,
    pub note: String,
    pub planned_time:String,
    pub minutes:String,
    pub scheduled:Option<std::time::SystemTime>,
    pub schedule_note:String,
    pub previous_schedule:Option<String>,
    pub blocked_start: Option<&'static str>,
    pub notes: iced::widget::text_editor::Content,
    pub prepared:[bool;3],
    controller_xid:Option<u32>,
    pub scanning: bool,
    polling_audio: bool,
    pub commands: Option<mpsc::Sender<Control>>,
    pub pending: Option<Control>,
    pub narration_at: Option<i64>,
    pub pending_take: Option<(Option<(u128, u64)>, PathBuf, Option<i64>)>,
    preview_tuning: Option<Tuning>,
    start_when_ready: bool,
    pub status: Option<Update>,
    pub image: Option<Handle>,
    pub peaks: [f32; 2],
    pub mic_silent_since: Option<std::time::Instant>,
    generation: u64,
    pub(super) project: Option<(u128, u64)>,
}

#[derive(Debug, Clone)]
pub enum Action {
    Devices,
    Load,
    Loaded(Result<Defaults, String>),
    PreviousSchedule(Option<String>),
    Save,
    Saved(Result<Defaults, String>),
    Brand,
    BrandLoaded(Result<Option<(String, String, Handle)>, String>),
    Backgrounds(Result<Vec<(String, String, Handle)>, String>),
    SelectBackground(String),
    BackgroundName(String),
    RenameBackground,
    Test(Check),
    Tune(Tuning),
    Volume(u8),
    Pin(String),
    Allow,
    Dismiss,
    Security,
    Access(usize, bool),
    ApplyAccess,
    Refresh,
    PollAudio,
    Found(u64, bool, Result<Sources, String>),
    Select(usize, usize),
    Enable(usize, bool),
    Position(Corner),
    PlannedTime(String),
    Minutes(String),
    Schedule,
    #[cfg(target_os="linux")]
    Controller(Option<u32>),
    Notes(iced::widget::text_editor::Action),
    Prepared(usize,bool),
    Fps(bool),
    PointerMetadata(bool),
    Delay(u32),
    Folder,
    Destination(Option<PathBuf>),
    Preview,
    Start,
    Command(Control),
    End,
    Progress(u64, Update, [f32; 2], Option<Handle>),
    Finished(u64, Result<Option<PathBuf>, String>),
}

impl Editor {
    pub fn record_action(&mut self, action: Action) -> Task<Message> {
        let narrating = self.panel == Panel::Action("Record narration", "CC-119") && !self.perf.open;
        let s = &mut self.recorder;
        let active = s.commands.is_some();
        let narration_active = active && s.check == Some(Check::Narration);
        let worker = || creator_probe::tool("creator-capture");
        match action {
            Action::Progress(id, update, peaks, picture) if id == s.generation && active => {
                if matches!(
                    (&s.pending, &update),
                    (Some(Control::Start), Update::Preview { .. })
                        | (Some(Control::Pause), Update::Live { paused: false, .. })
                        | (Some(Control::Resume), Update::Live { paused: true, .. })
                        | (
                            Some(Control::Stop | Control::Cancel),
                            Update::Live { .. }
                                | Update::Preview { .. }
                                | Update::Countdown(_)
                                | Update::Waiting(_)
                                | Update::Checking { .. }
                        )
                ) {
                    return Task::none();
                }
                s.pending = None;
                // At most one slider update per preview frame. Reserve one
                // command slot so revocation never waits behind a slider drag.
                if let Some(tuning) = s.preview_tuning
                    && let Some(tx) = &s.commands
                    && tx.capacity() > 1
                    && tx.try_send(Control::Tune(tuning)).is_ok()
                {
                    s.preview_tuning = None;
                }
                // CC-64.04. Debounce quiet intervals. Missing streams have
                // their own worker error and must not be reported as mute.
                if s.recording_inputs[0] && (peaks[0] == 0.0 || (narration_active && peaks[0] <= 0.0001))
                    && matches!(update, Update::Preview { .. } | Update::Live { paused: false, .. }) {
                    s.mic_silent_since.get_or_insert_with(std::time::Instant::now);
                } else {
                    s.mic_silent_since = None;
                }
                if let Some(start)=s.scheduled && matches!(update,Update::Preview{..})
                    && std::time::SystemTime::now()>=start {
                    s.scheduled=None;
                    s.status=Some(update);
                    if self.panel!=Panel::Record || self.perf.open || self.closing || !s.allowed[3]
                        || s.project!=self.session.project || s.pending_take.is_some()
                        || s.recording_inputs.iter().zip(s.allowed).any(|(used,ok)|*used && !ok) {
                        s.blocked_start=Some("Scheduled start blocked. Check the project and recording permissions.");
                        return self.record_action(Action::Command(Control::Cancel));
                    }
                    return self.record_action(Action::Command(Control::Start));
                }
                if s.start_when_ready && matches!(update, Update::Preview { .. }) {
                    s.start_when_ready = false;
                    s.image = picture;
                    s.status = Some(update);
                    return self.record_action(Action::Command(Control::Start));
                }
                // Start exactly once on the first captured block. Device setup
                // and permission waits must never advance the picture.
                let origin = match &update {
                    Update::Live { millis, paused: false, .. }
                        if narration_active && !matches!(s.status, Some(Update::Live { .. })) =>
                    {
                        std::time::Instant::now().checked_sub(Duration::from_millis(*millis))
                    }
                    _ => None,
                };
                // CC-79. Signal a new warning even when the title bar is
                // minimized. Do not request focus or flash on every frame.
                let warnings=|status:Option<&Update>| match status {
                    Some(Update::Live {free_mb, camera_gap, missed_frames, overloaded,..}) =>
                        u8::from(*free_mb<1024) | (u8::from(*camera_gap)<<1)
                        | (u8::from(*missed_frames>0)<<2) | (u8::from(*overloaded)<<3),
                    _=>0,
                };
                let alert=s.check.is_none() && warnings(Some(&update)) & !warnings(s.status.as_ref()) != 0;
                s.status = Some(update);
                s.image = picture;
                s.peaks = peaks;
                if let Some(origin) = origin {
                    return self.dispatch(Message::NarrationPlayback(origin));
                }
                if alert && let Some(id)=self.appearance.primary {
                    return iced::window::request_user_attention(id,Some(iced::window::UserAttention::Informational));
                }
            }
            Action::Finished(id, result) if id == s.generation && active => {
                s.scheduled=None;
                s.schedule_note.clear();
                let outcome=s.blocked_start.take();
                s.commands = None;
                s.preview_tuning = None;
                s.image = None;
                s.status = None;
                s.pending = None;
                s.peaks = [0.; 2];
                s.mic_silent_since = None;
                let check = s.check.take();
                match result {
                    Ok(Some(path)) => {
                        s.note = format!("Recording finished. Local source in {}", path.display());
                        if check == Some(Check::Narration) {
                            s.pending_take = Some((s.project, path, s.narration_at));
                        } else if self.busy && s.project == self.session.project {
                            s.pending_take = Some((s.project, path, None));
                            s.note = "Recording saved locally. Adding it after the project update…".into();
                        } else if s.project == self.session.project {
                            s.note = "HD recording finished. Share the saved .ccpro project.".into();
                            self.media_drawer = false;
                            self.library = false;
                            self.rail = 0;
                            self.search.clear();
                            return self.begin(Job::Take(path, self.session.clone()));
                        }
                    }
                    Ok(None) => {
                        s.note = if let Some(reason) = outcome {
                            reason
                        } else if matches!(check, Some(Check::Mic | Check::Replay))
                            && s.mic_test.as_ref().is_some_and(|v| v.get().is_some())
                        {
                            "Mic test ready. Replay it with your current settings."
                        } else if check == Some(Check::Narration) {
                            "Narration discarded."
                        } else if check.is_some() {
                            "Device check ended."
                        } else {
                            "Preview closed. Nothing recorded."
                        }
                        .into()
                    }
                    Err(e) => s.note = e,
                }
            }
            Action::End if active => {
                let control = if matches!(s.status, Some(Update::Live { .. })) {
                    Control::Stop
                } else {
                    Control::Cancel
                };
                return self.record_action(Action::Command(control));
            }
            Action::PlannedTime(value) if value.len()<=32 => s.planned_time=value,
            Action::Minutes(value) if value.len()<=20 && value.bytes().all(|ch|ch.is_ascii_digit()) => s.minutes=value,
            Action::Schedule if active && s.scheduled.is_none() && s.pending.is_none()
                && matches!(s.status,Some(Update::Preview{..})) && self.panel==Panel::Record => {
                use chrono::{Datelike,Local,LocalResult,NaiveDateTime,TimeZone};
                let Ok(local)=NaiveDateTime::parse_from_str(s.planned_time.trim(),"%Y-%m-%d %H:%M") else{
                    s.schedule_note="Enter a local date and time as YYYY-MM-DD HH:MM.".into();return Task::none()
                };
                if !(1970..=9999).contains(&local.year()) {
                    s.schedule_note="Choose a future start time.".into();return Task::none()
                }
                let at=match Local.from_local_datetime(&local){
                    LocalResult::Single(at)=>at,
                    LocalResult::Ambiguous(..)=>{s.schedule_note="This time occurs twice. Choose an unambiguous time.".into();return Task::none()},
                    LocalResult::None=>{s.schedule_note="This local time does not exist. Choose another time.".into();return Task::none()}
                };
                let start:std::time::SystemTime=at.into();
                let Some(minutes)=s.minutes.parse::<u64>().ok().filter(|m|*m>0) else{
                    s.schedule_note="Enter a duration in whole minutes.".into();return Task::none()
                };
                if start<=std::time::SystemTime::now() {
                    s.schedule_note="Choose a future start time.".into();return Task::none()
                }
                let Some(stop)=minutes.checked_mul(60).and_then(|seconds|start.checked_add(Duration::from_secs(seconds))) else{
                    s.schedule_note="This duration exceeds the clock range.".into();
                    return Task::none()
                };
                let schedule=Control::Schedule{start,stop,offset:at.offset().local_minus_utc()};
                if s.commands.as_ref().is_some_and(|tx|tx.try_send(schedule).is_ok()){
                    s.scheduled=Some(start);
                    s.previous_schedule=None;
                    s.schedule_note=format!("Scheduled for {} · {minutes} min. Keep preview open and this window focused.",at.format("%Y-%m-%d %H:%M %:z"));
                }else{s.schedule_note="Recorder busy. Schedule again.".into()}
            }
            Action::Command(Control::Start) if s.scheduled.is_some()=>(),
            Action::Command(control) if active && s.pending.is_none() => {
                if matches!(control, Control::Start) && s.pending_take.is_some() {
                    s.note = "The previous take is still being added to the project.".into();
                    return Task::none();
                }
                if (matches!(
                    (&s.status, control),
                    (Some(Update::Preview { .. }), Control::Start)
                        | (Some(Update::Live { paused: false, .. }), Control::Pause)
                        | (Some(Update::Live { paused: true, .. }), Control::Resume)
                        | (Some(Update::Live { .. }), Control::Stop)
                        | (
                            Some(
                                Update::Waiting(_)
                                    | Update::Checking { .. }
                                    | Update::Preview { .. }
                                    | Update::Countdown(_)
                            ),
                            Control::Cancel
                        )
                ) || (s.check == Some(Check::Narration) && matches!(s.status, Some(Update::Live { .. }))
                    && matches!(control, Control::Cancel))) && s.commands.as_ref().unwrap().try_send(control).is_ok()
                {
                    s.pending = Some(control);
                    if matches!(control, Control::Cancel | Control::Stop) {
                        s.image = None;
                    }
                }
            }
            Action::PreviousSchedule(note) => s.previous_schedule=note,
            Action::Load => {
                // A recovered plan is information only. Never restore a timer
                // or replay a picker grant from disk.
                let recovery = Task::perform(async {
                    tokio::task::spawn_blocking(|| -> Option<String> {
                        use std::io::Read;
                        let path=creator_resources::Settings::path().ok()?.with_file_name("last-schedule-v1.json");
                        if !path.symlink_metadata().ok()?.is_file(){return None;}
                        let mut bytes=Vec::new();
                        std::fs::File::open(&path).ok()?.take(4097).read_to_end(&mut bytes).ok()?;
                        if bytes.len()>4096{return None;}
                        let (start,state):(std::time::SystemTime,String)=serde_json::from_slice(&bytes).ok()?;
                        let at=chrono::DateTime::<chrono::Local>::from(start);
                        let reason=match state.as_str() {
                            "waiting"|"started" => {
                                let lock=std::fs::OpenOptions::new().read(true).write(true).open(path.with_extension("lock")).ok()?;
                                if lock.try_lock().is_err(){return None;}
                                if state=="started" {"Recording interrupted. Check the local take folder for recoverable media."}
                                else if start<=std::time::SystemTime::now() {"Missed while the editor was unavailable. Start a new preview."}
                                else {"Cancelled on restart. Reopen preview to grant access and reschedule."}
                            }
                            "saved"=>"Recording saved.",
                            "cancelled"=>"Cancelled before recording.",
                            "blocked"=>"Missed or blocked. Check sharing permissions, devices and disk space.",
                            "interrupted"=>"Recording interrupted. Check the local take folder.",
                            _=>return None,
                        };
                        Some(format!("Last schedule · {} · {reason}",at.format("%Y-%m-%d %H:%M %:z")))
                    }).await.ok().flatten()
                },|note|Message::Record(Action::PreviousSchedule(note)));
                return Task::batch([recovery,Task::perform(
                    async {
                        tokio::task::spawn_blocking(|| -> Result<Defaults, String> {
                            use std::io::Read;
                            let path = creator_resources::Settings::path()?
                                .with_file_name("recording-v1.json");
                            if !path.exists() {
                                return Ok(Defaults::default());
                            }
                            let invalid =
                                "Invalid recording defaults. Review Devices and save again.";
                            let mut bytes = Vec::new();
                            if !path
                                .symlink_metadata()
                                .is_ok_and(|m| m.is_file() && m.len() <= 16384)
                            {
                                return Err(invalid.into());
                            }
                            std::fs::File::open(path)
                                .map_err(|_| invalid)?
                                .take(16385)
                                .read_to_end(&mut bytes)
                                .map_err(|_| invalid)?;
                            let mut defaults: Defaults =
                                serde_json::from_slice(&bytes).map_err(|_| invalid)?;
                            if defaults.brand.as_ref().is_some_and(|v| {
                                v.len() != 64 || !v.bytes().all(|c| c.is_ascii_hexdigit())
                            }) {
                                return Err(invalid.into());
                            }
                            let t = &mut defaults.tuning;
                            t.brightness = t.brightness.clamp(-40, 40);
                            t.contrast = t.contrast.clamp(-40, 40);
                            t.gain_db = t.gain_db.clamp(-18, 12);
                            t.noise_reduction = t.noise_reduction.min(100);
                            defaults.volume = defaults.volume.min(100);
                            Ok(defaults)
                        })
                        .await
                        .map_err(|_| "Recording settings unavailable.")?
                    },
                    |r| Message::Record(Action::Loaded(r)),
                )]);
            }
            Action::Loaded(result) => match result {
                Ok(v) => s.defaults = v,
                Err(e) => s.note = e,
            },
            Action::Saved(result) => {
                s.saving = false;
                match result {
                    Ok(prefs) => {
                        s.saved = Some(prefs);
                        s.note = if s.saved.as_ref() == Some(&s.defaults) {
                            "Defaults saved for all projects."
                        } else {
                            "New changes have not been saved."
                        }
                        .into();
                    }
                    Err(e) => s.note = e,
                }
            }
            Action::Backgrounds(result) => {
                s.loading_backgrounds = false;
                match result {
                    Ok(images) => {
                        s.backgrounds = images;
                        if let Some(key) = &s.defaults.brand {
                            if let Some((_, name, _)) = s.backgrounds.iter().find(|v| &v.0 == key) {
                                s.background_name.clone_from(name);
                            } else if s.defaults.tuning.backdrop == Backdrop::Image {
                                s.note = "Saved image unavailable. Add it again or choose another background.".into();
                            }
                        }
                    }
                    Err(e) => s.note = e,
                }
            }
            Action::SelectBackground(key) if self.perf.open && s.devices && !s.saving && !active => {
                if let Some((_, name, _)) = s.backgrounds.iter().find(|v| v.0 == key) {
                    s.background_name.clone_from(name);
                    s.defaults.brand = Some(key);
                    s.defaults.tuning.backdrop = Backdrop::Image;
                    s.note = "Background selected. Save defaults to use it on startup.".into();
                }
            }
            Action::BackgroundName(name) if s.devices && !s.saving && !active => {
                s.background_name = name.chars().filter(|c| !c.is_control()).take(48).collect();
            }
            Action::RenameBackground if self.perf.open && s.devices && !s.saving && !active => {
                let Some((key, _, tile)) = s.backgrounds.iter()
                    .find(|v| Some(&v.0) == s.defaults.brand.as_ref()).cloned() else {
                    return Task::none();
                };
                let name = s.background_name.trim().to_owned();
                if name.is_empty() || s.defaults.tuning.backdrop != Backdrop::Image {
                    return Task::none();
                }
                s.saving = true;
                return Task::perform(async move {
                    tokio::task::spawn_blocking(move || {
                        use std::io::Write;
                        let path = creator_resources::Settings::path()?.with_file_name(format!("camera-{key}.name"));
                        let error = "Cannot save the background name.";
                        let mut label = tempfile::NamedTempFile::new_in(path.parent().ok_or(error)?).map_err(|_| error)?;
                        label.write_all(name.as_bytes()).map_err(|_| error)?;
                        label.as_file().sync_all().map_err(|_| error)?;
                        label.persist(path).map_err(|_| error)?;
                        Ok(Some((key, name, tile)))
                    }).await.map_err(|_| "Background naming interrupted.")?
                }, |r| Message::Record(Action::BrandLoaded(r)));
            }
            Action::BrandLoaded(result) => {
                s.saving = false;
                match result {
                    Ok(Some((id, name, tile))) => {
                        s.backgrounds.retain(|v| v.0 != id);
                        s.backgrounds.push((id.clone(), name.clone(), tile));
                        s.backgrounds.sort_by_cached_key(|v| v.1.to_lowercase());
                        s.background_name = name;
                        s.defaults.brand = Some(id);
                        s.defaults.tuning.backdrop = Backdrop::Image;
                        s.note = "Image saved locally. Save defaults to use it on startup.".into();
                    }
                    Ok(None) => (),
                    Err(e) => s.note = e,
                }
            }
            Action::Devices
                if self.perf.open
                    && !self.perf.saving
                    && !self.appearance.saving
                    && (!active || s.check.is_some()) =>
            {
                s.security = false;
                s.devices = true;
                self.appearance.editing = false;
                // CC-193. Discover existing digest-named images too. Never
                // use a user-supplied display name as a path.
                let library = if s.loading_backgrounds || s.saving || active {
                    Task::none()
                } else {
                    s.loading_backgrounds = true;
                    Task::perform(async {
                        tokio::task::spawn_blocking(|| -> Result<_, String> {
                            use sha2::{Digest, Sha256};
                            use std::io::Read;
                            let settings = creator_resources::Settings::path()?;
                            let error = "Cannot read your saved backgrounds.";
                            let mut images = Vec::new();
                            let files = match std::fs::read_dir(settings.parent().ok_or(error)?) {
                                Ok(files) => files,
                                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(images),
                                Err(_) => return Err(error.into()),
                            };
                            for entry in files.flatten() {
                                let path = entry.path();
                                let Some(key) = path.file_name().and_then(|v| v.to_str())
                                    .and_then(|v| v.strip_prefix("camera-"))
                                    .and_then(|v| v.strip_suffix(".png"))
                                    .filter(|v| v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit()))
                                    else { continue };
                                if !entry.metadata().is_ok_and(|m| m.is_file() && m.len() <= 16 << 20) {
                                    continue;
                                }
                                let Ok(file) = std::fs::File::open(&path) else { continue };
                                let mut bytes = Vec::new();
                                if file.take(16 << 20).read_to_end(&mut bytes).is_err()
                                    || format!("{:x}", Sha256::digest(&bytes)) != key {
                                    continue;
                                }
                                let mut reader = image::io::Reader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
                                let mut bounds = image::io::Limits::default();
                                bounds.max_image_width = Some(1920);
                                bounds.max_image_height = Some(1080);
                                bounds.max_alloc = Some(48 << 20);
                                reader.limits(bounds);
                                let Ok(img) = reader.decode() else { continue };
                                let tile = img.thumbnail(160, 90).into_rgba8();
                                let label = path.with_extension("name");
                                let mut name = String::new();
                                if !label.symlink_metadata().is_ok_and(|m| m.is_file() && m.len() <= 192)
                                    || std::fs::File::open(&label).and_then(|f| f.take(192).read_to_string(&mut name)).is_err()
                                    || name.trim().is_empty() || name.chars().any(char::is_control)
                                    || name.chars().count() > 48 {
                                    name = format!("Image {}", &key[..6]);
                                }
                                images.push((key.to_owned(), name, Handle::from_rgba(tile.width(), tile.height(), tile.into_raw())));
                            }
                            images.sort_by_cached_key(|v| v.1.to_lowercase());
                            Ok(images)
                        }).await.map_err(|_| "Loading backgrounds interrupted.")?
                    }, |r| Message::Record(Action::Backgrounds(r)))
                };
                let refresh = if active {
                    Task::none()
                } else {
                    self.record_action(Action::Refresh)
                };
                return Task::batch([
                    library,
                    refresh,
                    iced::widget::scrollable::snap_to(
                        iced::widget::scrollable::Id::new("settings-content"),
                        iced::widget::scrollable::RelativeOffset::START,
                    ),
                ]);
            }
            Action::Tune(v)
                if self.perf.open && s.devices && (!active || s.check == Some(Check::Camera)) =>
            {
                s.defaults.tuning = v;
                s.note.clear();
                if s.check == Some(Check::Camera) {
                    s.preview_tuning = Some(v);
                }
            }
            Action::Save if self.perf.open && s.devices && !s.saving => {
                let prefs = s.defaults.clone();
                s.saving = true;
                return Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || -> Result<Defaults, String> {
                            use std::io::Write;
                            let path = creator_resources::Settings::path()?
                                .with_file_name("recording-v1.json");
                            let error = "Cannot save recording defaults.";
                            let parent = path.parent().ok_or(error)?;
                            std::fs::create_dir_all(parent).map_err(|_| error)?;
                            let mut f =
                                tempfile::NamedTempFile::new_in(parent).map_err(|_| error)?;
                            f.write_all(&serde_json::to_vec(&prefs).map_err(|_| error)?)
                                .map_err(|_| error)?;
                            f.as_file().sync_all().map_err(|_| error)?;
                            f.persist(path).map_err(|_| error)?;
                            Ok(prefs)
                        })
                        .await
                        .map_err(|_| "Recording settings interrupted.")?
                    },
                    |r| Message::Record(Action::Saved(r)),
                );
            }
            Action::Brand if self.perf.open && s.devices && !s.saving && !s.loading_backgrounds && !active => {
                s.saving = true;
                return iced::window::get_oldest()
                    .and_then(|id| {
                        iced::window::run_with_handles(id, |h| {
                            rfd::AsyncFileDialog::new().set_parent(&h)
                        })
                    })
                    .then(|d| {
                        Task::perform(
                            async move {
                                let Some(file) = d
                                    .set_title("Choose a webcam background")
                                    .add_filter("Image", &["png", "jpg", "jpeg", "webp", "bmp", "tif", "tiff", "svg", "avif", "heic", "heif", "gif"])
                                    .add_filter("All files", &["*"])
                                    .pick_file()
                                    .await
                                else {
                                    return Ok(None);
                                };
                                tokio::task::spawn_blocking(
                                    move || -> Result<Option<(String, String, Handle)>, String> {
                                        use sha2::{Digest, Sha256};
                                        use std::io::Write;
                                        let error = "Choose a supported still image up to 4096 × 4096.";
                                        if !file.path().is_file() { return Err(error.into()); }
                                        let mut reader = image::io::Reader::open(file.path())
                                            .map_err(|_| error)?
                                            .with_guessed_format()
                                            .map_err(|_| error)?;
                                        let mut bounds = image::io::Limits::default();
                                        bounds.max_image_width = Some(4096);
                                        bounds.max_image_height = Some(4096);
                                        bounds.max_alloc = Some(96 << 20);
                                        reader.limits(bounds);
                                        let img = if matches!(reader.format(), Some(image::ImageFormat::Png | image::ImageFormat::Jpeg)) {
                                            reader.decode().map_err(|_| error)?
                                        } else {
                                            let info = creator_probe::inspect(file.path())?;
                                            if !creator_probe::is_still(&info.format) || info.width > 4096 || info.height > 4096 {
                                                return Err(error.into());
                                            }
                                            let mut source = std::fs::File::open(file.path()).map_err(|_| error)?;
                                            let rgba = creator_probe::decode_still(&mut source, &info, &Default::default())?;
                                            image::DynamicImage::ImageRgba8(image::RgbaImage::from_raw(info.width,info.height,rgba).ok_or(error)?)
                                        };
                                        let img = if img.width() > 1920 || img.height() > 1080 {
                                            img.resize(
                                                1920,
                                                1080,
                                                image::imageops::FilterType::Lanczos3,
                                            )
                                        } else {
                                            img
                                        };
                                        let mut bytes = std::io::Cursor::new(Vec::new());
                                        img.write_to(&mut bytes, image::ImageFormat::Png)
                                            .map_err(|_| error)?;
                                        let key = format!("{:x}", Sha256::digest(bytes.get_ref()));
                                        let path = creator_resources::Settings::path()?
                                            .with_file_name(format!("camera-{key}.png"));
                                        let error = "Cannot save the background.";
                                        let parent = path.parent().ok_or(error)?;
                                        std::fs::create_dir_all(parent).map_err(|_| error)?;
                                        let mut f = tempfile::NamedTempFile::new_in(parent).map_err(|_| error)?;
                                        f.write_all(bytes.get_ref()).map_err(|_| error)?;
                                        f.as_file().sync_all().map_err(|_| error)?;
                                        f.persist(&path).map_err(|_| error)?;
                                        let tile = img.thumbnail(160, 90).into_rgba8();
                                        let tile = Handle::from_rgba(tile.width(), tile.height(), tile.into_raw());
                                        // Use the original filename as a suggestion. Keep a
                                        // previously saved name on duplicate imports.
                                        let label = path.with_extension("name");
                                        let existing = label.symlink_metadata().ok()
                                            .filter(|m| m.is_file() && m.len() <= 192)
                                            .and_then(|_| std::fs::read_to_string(&label).ok())
                                            .filter(|v| !v.trim().is_empty() && !v.chars().any(char::is_control) && v.chars().count() <= 48);
                                        let name = if let Some(existing) = existing { existing } else {
                                            let name: String = file.path().file_stem().unwrap_or_default().to_string_lossy()
                                                .trim().chars().filter(|c| !c.is_control()).take(48).collect();
                                            let name = if name.is_empty() { format!("Image {}", &key[..6]) } else { name };
                                            let mut f = tempfile::NamedTempFile::new_in(parent).map_err(|_| error)?;
                                            f.write_all(name.as_bytes()).map_err(|_| error)?;
                                            f.as_file().sync_all().map_err(|_| error)?;
                                            f.persist(&label).map_err(|_| error)?;
                                            name
                                        };
                                        Ok(Some((key, name, tile)))
                                    },
                                )
                                .await
                                .map_err(|_| "Image processing interrupted.")?
                            },
                            |r| Message::Record(Action::BrandLoaded(r)),
                        )
                    });
            }
            Action::Security
                if self.perf.open
                    && !self.perf.saving
                    && !self.appearance.saving
                    && !s.security
                    && s.challenge.is_none() =>
            {
                s.proposed = s.allowed;
                s.devices = false;
                s.security = true;
                self.appearance.editing = false;
                return iced::widget::scrollable::snap_to(
                    iced::widget::scrollable::Id::new("settings-content"),
                    iced::widget::scrollable::RelativeOffset::START,
                );
            }
            Action::Access(i, on)
                if i < 4 && self.perf.open && s.security && s.challenge.is_none() =>
            {
                s.proposed[i] = on;
            }
            Action::ApplyAccess | Action::Access(_, true) if s.challenge.is_none() => {
                let mut target = s.allowed;
                match action {
                    Action::ApplyAccess if self.perf.open && s.security => target = s.proposed,
                    Action::Access(i, true) if !active && i < 4 && !s.allowed[i] => {
                        if (self.perf.open && s.devices) || (narrating && i == 0) {
                            target[i] = true;
                        } else if i == 3 && !self.perf.open {
                            if s.allowed.iter().any(|&v| v) {
                                target[3] = true;
                            } else {
                                target.fill(true);
                            }
                        } else {
                            return Task::none();
                        }
                    }
                    _ => return Task::none(),
                }
                if target == s.allowed {
                    return Task::none();
                }
                s.entered.clear();
                s.note.clear();
                let Ok(random) = getrandom::u32() else {
                    self.info = "Couldn’t generate a PIN. Recording access unchanged.".into();
                    return Task::none();
                };
                s.challenge = Some((format!("{:04}", random % 10_000), target));
            }
            Action::Pin(value) if s.challenge.is_some() => {
                s.entered = if value.len() <= 4 && value.bytes().all(|c| c.is_ascii_digit()) {
                    value
                } else {
                    String::new()
                };
                s.note.clear();
                if s.entered.len() == 4 {
                    return self.record_action(Action::Allow);
                }
            }
            Action::Dismiss | Action::Allow if s.challenge.is_some() => {
                let allow = matches!(action, Action::Allow);
                let (pin, target) = s.challenge.as_ref().unwrap();
                if allow && pin != &s.entered {
                    s.entered.clear();
                    s.note = "That PIN didn’t match. Try again.".into();
                    return Task::none();
                }
                let target = *target;
                s.challenge = None;
                s.entered.clear();
                s.note.clear();
                if !allow {
                    return Task::none();
                }
                // Publish the confirmed set together. Invalidate any in-flight
                // scan and remove identities only for inputs that lost access.
                if s.scanning {
                    s.generation = s.generation.wrapping_add(1);
                    s.scanning = false;
                }
                s.polling_audio = false;
                s.allowed = target;
                if !target[3] { s.pointer_metadata = false; }
                s.access_configured = true;
                s.proposed = target;
                for (enabled, allowed) in s.enabled.iter_mut().zip(target) {
                    *enabled &= allowed;
                }
                if !target[0] {
                    s.sources.microphones.clear();
                    s.mic_test = None;
                }
                if !target[1] {
                    s.sources.outputs.clear();
                }
                if !target[2] {
                    s.sources.cameras.clear();
                }
                if !target[3] {
                    s.sources.screens.clear();
                }
                let stop = (!target[3] && s.check.is_none())
                    || (!target[0] && s.check == Some(Check::Replay))
                    || s.recording_inputs
                        .iter()
                        .zip(target)
                        .any(|(&used, allowed)| used && !allowed);
                if active
                    && stop
                    && !matches!(s.status, Some(Update::Finalizing))
                    && !matches!(s.pending, Some(Control::Stop | Control::Cancel))
                {
                    s.image = None;
                    s.pending = Some(Control::Cancel);
                    // The worker finalizes a live take and cancels a test or preview.
                    if let Some(tx) = &s.commands {
                        let _ = tx.try_send(Control::Cancel);
                    }
                }
                if narrating && !active && target[0] {
                    return self.record_action(Action::Refresh);
                }
                if !self.perf.open && !active && target[3] {
                    return self.dispatch(Message::Show(Panel::Record));
                }
                if s.devices && !active {
                    return self.record_action(Action::Refresh);
                }
            }
            Action::Found(id, poll, result)
                if id == s.generation && (if poll { s.polling_audio } else { s.scanning }) =>
            {
                if poll {
                    s.polling_audio = false;
                    if s.challenge.is_some() || (active && s.check != Some(Check::Camera)) {
                        return Task::none();
                    }
                } else {
                    s.scanning = false;
                }
                match result {
                    Ok(mut list) => {
                        if poll {
                            if list.microphones == s.sources.microphones
                                && list.outputs == s.sources.outputs
                                && list.speakers == s.sources.speakers
                            {
                                return Task::none();
                            }
                            list.screens = std::mem::take(&mut s.sources.screens);
                            list.cameras = std::mem::take(&mut s.sources.cameras);
                        }
                        if !s.allowed[0] {
                            list.microphones.clear();
                        }
                        if !s.allowed[1] {
                            list.outputs.clear();
                        }
                        if !s.allowed[2] {
                            list.cameras.clear();
                        }
                        for (index, (old, new)) in [
                            &s.sources.screens,
                            &s.sources.microphones,
                            &s.sources.outputs,
                            &s.sources.cameras,
                            &s.sources.speakers,
                        ]
                        .into_iter()
                        .zip([
                            &list.screens,
                            &list.microphones,
                            &list.outputs,
                            &list.cameras,
                            &list.speakers,
                        ])
                        .enumerate()
                        {
                            if poll && matches!(index, 0 | 3) {
                                continue;
                            }
                            // AVFoundation slots can move when a USB mic connects.
                            let same = |a: &(String, String), b: &(String, String)| {
                                if cfg!(target_os = "macos") && matches!(index, 1 | 3) {
                                    a.1 == b.1
                                } else {
                                    a.0 == b.0
                                }
                            };
                            let current = old
                                .get(s.selected[index])
                                .and_then(|x| new.iter().position(|p| same(x, p)));
                            let preferred = index
                                .checked_sub(1)
                                .and_then(|i| s.defaults.preferred[i].as_ref())
                                .and_then(|id| new.iter().position(|p| p.0 == *id));
                            // A new mic/output or a jack route change takes priority.
                            // Preserve the enable switches and system-wide defaults.
                            let initial = !poll && old.is_empty();
                            let mut found = current.or(preferred);
                            if matches!(index, 1 | 4) && !(initial && preferred.is_some()) {
                                let plugged = new
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(i, item)| {
                                        if item.0.is_empty() || old.contains(item) {
                                            return None;
                                        }
                                        let label = format!("{} {}", item.0, item.1).to_lowercase();
                                        let headset = [
                                            "headset",
                                            "headphone",
                                            "earbud",
                                            "external mic",
                                            "airpods",
                                        ]
                                        .iter()
                                        .any(|name| label.contains(name));
                                        let added = !old.iter().any(|p| same(p, item));
                                        if headset || (added && (!initial || label.contains("usb")))
                                        {
                                            Some((headset, i))
                                        } else {
                                            None
                                        }
                                    })
                                    .max();
                                if let Some((_, i)) = plugged {
                                    s.defaults.preferred[index - 1] = Some(new[i].0.clone());
                                    found = Some(i);
                                }
                            }
                            if index > 0 && index < 4 && found.is_none() {
                                s.enabled[index - 1] = false;
                            }
                            s.selected[index] = found.unwrap_or(0);
                        }
                        s.sources = list;
                    }
                    Err(_) if poll => (),
                    Err(e) => {
                        s.sources = Sources::default();
                        s.enabled = [false; 3];
                        s.note = e;
                    }
                }
            }
            _ if active
                && !(matches!(action, Action::PollAudio) && s.check == Some(Check::Camera)) =>
            {
                ()
            }
            Action::Destination(path) => {
                if path.is_some() {
                    s.folder = path;
                }
            }
            _ if (if self.perf.open {
                !s.devices
            } else {
                self.panel != Panel::Record && !narrating
            }) || self.report_open
                || self.confirm.is_some()
                || self.splash.is_some() =>
            {
                ()
            }
            _ if !s.allowed[3] && !self.perf.open && !narrating => (),
            Action::Refresh | Action::PollAudio => {
                let poll = matches!(action, Action::PollAudio);
                if poll {
                    if s.polling_audio
                        || s.scanning
                        || s.challenge.is_some()
                        || !(s.allowed[0] || s.allowed[1])
                    {
                        return Task::none();
                    }
                    s.polling_audio = true;
                } else {
                    if s.scanning && s.scan_screen == (s.allowed[3] && !self.perf.open && !narrating) {
                        return Task::none();
                    }
                    s.scan_screen = s.allowed[3] && !self.perf.open && !narrating;
                    s.generation = s.generation.wrapping_add(1);
                    s.polling_audio = false;
                    s.scanning = true;
                    s.note.clear();
                }
                let id = s.generation;
                let flags: String = ['m', 'o', 'c', 's']
                    .into_iter()
                    .enumerate()
                    .filter_map(|(i, c)| {
                        (s.allowed[i] && (!narrating || i == 0) && (!poll || i < 2) && (i != 3 || !self.perf.open))
                            .then_some(c)
                    })
                    .collect();
                return Task::perform(
                    async move {
                        let mut cmd = Command::new(worker()?);
                        #[cfg(windows)]
                        cmd.creation_flags(0x08000000);
                        let result = tokio::time::timeout(
                            Duration::from_secs(if poll { 4 } else { 20 }),
                            cmd.arg("--sources-v1")
                                .arg(flags)
                                .stdin(Stdio::null())
                                .kill_on_drop(true)
                                .output(),
                        )
                        .await
                        .map_err(|_| "Device listing timed out. Check permissions and refresh.")?
                        .map_err(|_| "Cannot start creator-capture. Build the entire workspace.")?;
                        if !result.status.success() {
                            return Err(String::from_utf8_lossy(&result.stderr)
                                .trim()
                                .chars()
                                .take(240)
                                .collect());
                        }
                        serde_json::from_slice(&result.stdout)
                            .map_err(|_| "Incompatible recording worker.".into())
                    },
                    move |result| Message::Record(Action::Found(id, poll, result)),
                );
            }
            Action::Select(index, value) if index < 5 => {
                if index==0 && s.selected[0]!=value { s.pointer_metadata=false; }
                s.selected[index] = value;
                s.note.clear();
                if index > 0 {
                    s.defaults.preferred[index - 1] = [
                        &s.sources.microphones,
                        &s.sources.outputs,
                        &s.sources.cameras,
                        &s.sources.speakers,
                    ][index - 1]
                        .get(value)
                        .map(|x| x.0.clone());
                }
            }
            Action::Volume(v) => {
                s.defaults.volume = v;
                s.note.clear();
            }
            Action::Enable(index, value) if index < 3 && s.allowed[index] => {
                s.enabled[index] = value
            }
            Action::Position(pos) => s.corner = pos,
            Action::PointerMetadata(on) => s.pointer_metadata=on,
            #[cfg(target_os="linux")]
            Action::Controller(id) => s.controller_xid=id,
            Action::Notes(action) if !active => s.notes.perform(action),
            Action::Prepared(i,on) if i<s.prepared.len() => s.prepared[i]=on,
            Action::Fps(fast) => s.fps60 = fast,
            Action::Delay(delay) => s.countdown = Some(delay),
            Action::Folder => {
                return iced::window::get_oldest()
                    .and_then(|id| {
                        iced::window::run_with_handles(id, |h| {
                            rfd::AsyncFileDialog::new().set_parent(&h)
                        })
                    })
                    .then(|d| {
                        Task::perform(
                            async move {
                                d.set_title("Recording folder")
                                    .pick_folder()
                                    .await
                                    .map(|p| p.path().to_owned())
                            },
                            |p| Message::Record(Action::Destination(p)),
                        )
                    });
            }
            Action::Start | Action::Preview | Action::Test(_) if !s.scanning && !s.saving => {
                s.start_when_ready = matches!(action, Action::Start);
                let check = if let Action::Test(kind) = action {
                    Some(kind)
                } else {
                    None
                };
                if check == Some(Check::Narration) {
                    if !narrating || s.narration_at.is_none() || self.busy || s.pending_take.is_some() {
                        return Task::none();
                    }
                } else if narrating || check.is_some() != self.perf.open {
                    return Task::none();
                }
                let enabled = match check {
                    Some(Check::Camera) => [false, false, true],
                    Some(Check::Mic | Check::Narration) => [true, false, false],
                    Some(Check::Replay)
                        if !s.allowed[0]
                            || s.mic_test.as_ref().is_none_or(|v| v.get().is_none()) =>
                    {
                        return Task::none();
                    }
                    Some(Check::Speaker | Check::Replay) => [false; 3],
                    None => s.enabled,
                };
                if (check.is_none() && !s.allowed[3]) || (0..3).any(|i| enabled[i] && !s.allowed[i])
                {
                    s.note = "Allow access in Settings → Security first.".into();
                    return Task::none();
                }
                // CC-63/64. The active worker guard owns devices independently
                // of playback, analysis, export and project I/O.
                if self.closing {
                    return Task::none();
                }
                if s.start_when_ready && s.pending_take.is_some() {
                    s.note = "The previous take is still being added to the project.".into();
                    return Task::none();
                }
                let screen = if check.is_some() {
                    "display:unused".into()
                } else if let Some((id, _)) = s.sources.screens.get(s.selected[0]) {
                    id.clone()
                } else {
                    return Task::none();
                };
                let mut inputs = [None, None, None];
                for (index, devices) in [
                    &s.sources.microphones,
                    &s.sources.outputs,
                    &s.sources.cameras,
                ]
                .into_iter()
                .enumerate()
                {
                    if enabled[index] && s.allowed[index] {
                        let Some(device) = devices.get(s.selected[index + 1]) else {
                            s.note = "Refresh and choose an available input.".into();
                            return Task::none();
                        };
                        inputs[index] = Some(device.0.clone());
                    }
                }
                s.polling_audio = false;
                let [microphone, output, camera] = inputs;
                let settings = self
                    .perf
                    .config
                    .as_ref()
                    .map(|c| c.settings)
                    .unwrap_or_default();
                s.generation = s.generation.wrapping_add(1);
                let id = s.generation;
                // Keep originals in the local profile unless a working folder
                // was explicitly chosen. Project publication owns the .ccpro path.
                let Some(root) = s.folder.clone().or_else(|| {
                    creator_resources::Settings::path().ok().map(|p| p.with_file_name("takes"))
                }) else {
                    s.note = "Choose a working folder for recording.".into();
                    return Task::none();
                };
                let mut request = Request {
                    generation: id,
                    screen,
                    pointer_metadata: check.is_none() && s.pointer_metadata,
                    check,
                    tuning: s.defaults.tuning,
                    background: None,
                    speaker: s
                        .sources
                        .speakers
                        .get(s.selected[4])
                        .map(|v| v.0.clone())
                        .filter(|id| !id.is_empty()),
                    volume: s.defaults.volume,
                    microphone,
                    output,
                    camera,
                    corner: s.corner,
                    fps: if s.fps60 { 60 } else { 30 },
                    countdown: s.countdown.unwrap_or(3),
                    folder: root,
                    editor_pid: std::process::id(),
                    controller_xid:s.controller_xid,
                    cpu_percent: settings.cpu_percent,
                    ram_percent: settings.ram_percent,
                };
                let (tx, mut controls) = mpsc::channel::<Control>(2);
                let brand = s.defaults.brand.clone();
                if check == Some(Check::Mic) {
                    s.mic_test = Some(Default::default());
                }
                let mic_test = s.mic_test.clone();
                s.check = check;
                s.recording_inputs = enabled;
                s.mic_silent_since = None;
                if check == Some(Check::Narration) {
                    // The user may have scrubbed since opening the recorder.
                    s.narration_at = Some(self.viewer.position);
                    if let Some(owner) = self.viewer.owner.take() {
                        owner.cancelled.store(true, std::sync::atomic::Ordering::Release);
                    }
                    self.viewer.playing = false;
                    self.viewer.status = None;
                }
                if check.is_none() { s.pointer_metadata=false; }
                s.commands = Some(tx);
                s.project = self.session.project;
                s.note.clear();
                s.status = Some(Update::Waiting("Connecting to recording worker…".into()));
                self.file = false;
                self.menu = None;
                return Task::stream(iced::stream::channel(3, move |mut output| async move {
                    use iced::futures::SinkExt;
                    let result=async{
                        let root=request.folder.clone();
                        let brand=if request.camera.is_some(){brand}else{None};
                        request.background=tokio::task::spawn_blocking(move||->Result<_,String>{
                            if let Some(key)=brand{Ok(Some(creator_resources::Settings::path()?.with_file_name(format!("camera-{key}.png"))))}else{Ok(None)}
                        }).await.map_err(|_|"Background lookup interrupted.")??;
                        let folder=tokio::task::spawn_blocking(move||{
                            if check.is_some() && check!=Some(Check::Narration){return tempfile::tempdir();}
                            std::fs::create_dir_all(&root)?;
                            tempfile::Builder::new().prefix(&chrono::Local::now().format("Take %Y-%m-%d %H-%M-%S ").to_string()).tempdir_in(root)
                        }).await.map_err(|_|"Recording folder check interrupted.")?.map_err(|_|"Cannot write here. Choose another recording folder.")?;
                        // Only remove an empty folder on cancellation. A failure
                        // after recording starts must preserve all original media.
                        request.folder=folder.keep();
                        // Serialize scheduled starts per local profile. Keep
                        // the lock until the terminal outcome has been replaced.
                        let mut schedule=None;
                        let mut live=false;
                        let mut cancelled=false;
                        let persist=|path:PathBuf,start:std::time::SystemTime,state:&'static str|async move {
                            tokio::task::spawn_blocking(move||->std::io::Result<()>{
                                let mut tmp=tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
                                serde_json::to_writer(&mut tmp,&(start,state))?;
                                tmp.as_file().sync_all()?;
                                tmp.persist(path)?;
                                Ok(())
                            }).await.is_ok_and(|v|v.is_ok())
                        };
                        let run=async{
                            let mut child=Command::new(worker()?).arg("--record-v1").env("RTEN_NUM_THREADS","2").kill_on_drop(true)
                                .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn().map_err(|_|"Cannot launch creator-capture.")?;
                            let mut writer=child.stdin.take().unwrap();
                            let mut reader=BufReader::new(child.stdout.take().unwrap());
                            let ended="The recording worker stopped unexpectedly.";
                            let mut data=serde_json::to_vec(&request).map_err(|_|"Invalid recording destination.")?;
                            data.push(b'\n');
                            writer.write_all(&data).await.map_err(|_|ended)?;
                            if check==Some(Check::Replay) {
                                let bytes=mic_test.as_ref().and_then(|v|v.get()).ok_or(ended)?;
                                tokio::time::timeout(Duration::from_secs(5),writer.write_all(bytes)).await.map_err(|_|ended)?.map_err(|_|ended)?;
                            }
                            let mut timeout=Duration::from_secs(15);
                            loop {
                                let read=async{
                                    let mut line=String::new();
                                    if (&mut reader).take(8192).read_line(&mut line).await.map_err(|_|ended)?==0{return Err(ended);}
                                    let report:Report=serde_json::from_str(&line).map_err(|_|"Invalid recording worker response.")?;
                                    if report.generation!=id{return Err("Stale recording response.");}
                                    if matches!(report.update,Update::MicSample{..}) {
                                        if check!=Some(Check::Mic)||report.size.is_some(){return Err(ended);}
                                        let mut bytes=vec![0;MIC_SAMPLES*size_of::<f32>()];
                                        reader.read_exact(&mut bytes).await.map_err(|_|ended)?;
                                        mic_test.as_ref().ok_or(ended)?.set(bytes).map_err(|_|ended)?;
                                    }
                                    let picture=if let Some([w,h])=report.size{
                                        if !(1..=640).contains(&w)||!(1..=360).contains(&h){return Err("Invalid preview dimensions.");}
                                        let mut pixels=vec![0;(w*h*4)as usize];
                                        reader.read_exact(&mut pixels).await.map_err(|_|ended)?;
                                        Some(Handle::from_rgba(w,h,pixels))
                                    }else{None};
                                    Ok((report,picture))
                                };
                                tokio::pin!(read);
                                let (report,picture)=loop{
                                    tokio::select!{
                                        result=tokio::time::timeout(timeout,&mut read)=>break result.map_err(|_|"Recording worker timed out.")??,
                                        command=controls.recv()=>{
                                            let cmd=command.ok_or(ended)?;
                                            if let Control::Schedule{start,..}=cmd {
                                                let path=creator_resources::Settings::path()?.with_file_name("last-schedule-v1.json");
                                                let lock_path=path.with_extension("lock");
                                                let guard=tokio::task::spawn_blocking(move||->Option<std::fs::File>{
                                                    std::fs::create_dir_all(lock_path.parent()?).ok()?;
                                                    let lock=std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(lock_path).ok()?;
                                                    lock.try_lock().ok()?;
                                                    Some(lock)
                                                }).await.ok().flatten().ok_or("Another schedule is active or the local schedule folder is unavailable.")?;
                                                if !persist(path.clone(),start,"waiting").await {return Err("Cannot save scheduled recording status.".into());}
                                                schedule=Some((guard,path,start));
                                            }
                                            if schedule.is_some() && matches!(cmd,Control::Start) {
                                                #[cfg(target_os="linux")]
                                                let available=tokio::time::timeout(Duration::from_secs(1), async {
                                                    // CC-76. Query logind on the system bus. Desktop-launched
                                                    // apps may belong to a user service outside a session scope.
                                                    let bus=zbus::Connection::system().await.ok()?;
                                                    let service="org.freedesktop.login1";
                                                    let manager=zbus::Proxy::new(&bus,service,"/org/freedesktop/login1",
                                                        "org.freedesktop.login1.Manager").await.ok()?;
                                                    let path:zbus::zvariant::OwnedObjectPath=match manager.call("GetSessionByPID",&(0u32,)).await {
                                                        Ok(path)=>path,
                                                        Err(_)=>match std::env::var("XDG_SESSION_ID") {
                                                            Ok(id) if !id.is_empty()=>manager.call("GetSession",&(id.as_str(),)).await.ok()?,
                                                            _=>zbus::zvariant::OwnedObjectPath::try_from("/org/freedesktop/login1/session/auto").ok()?,
                                                        }
                                                    };
                                                    let session=zbus::Proxy::new(&bus,service,path,"org.freedesktop.login1.Session").await.ok()?;
                                                    let active:bool=session.get_property("Active").await.ok()?;
                                                    let locked:bool=session.get_property("LockedHint").await.ok()?;
                                                    Some(active && !locked)
                                                }).await.ok().flatten();
                                                #[cfg(target_os="linux")]
                                                let Some(available)=available else {
                                                    return Err("Scheduled start blocked. Cannot verify that the desktop session is unlocked. Check system session access.".into());
                                                };
                                                #[cfg(windows)]
                                                let available=tokio::task::spawn_blocking(||{
                                                    use windows_sys::Win32::System::RemoteDesktop::*;
                                                    let mut buffer=std::ptr::null_mut();
                                                    let mut size=0;
                                                    // SAFETY: WTS owns the structure until WTSFreeMemory.
                                                    // Check the length and level before reading the union.
                                                    #[allow(unsafe_code)]
                                                    unsafe {
                                                        if WTSQuerySessionInformationW(std::ptr::null_mut(),WTS_CURRENT_SESSION,WTSSessionInfoEx,&mut buffer,&mut size)==0 || buffer.is_null(){return false;}
                                                        let active=if size as usize>=size_of::<WTSINFOEXW>(){
                                                            let info=buffer.cast::<WTSINFOEXW>().read_unaligned();
                                                            info.Level==1 && info.Data.WTSInfoExLevel1.SessionState==WTSActive
                                                                && info.Data.WTSInfoExLevel1.SessionFlags==WTS_SESSIONSTATE_UNLOCK as i32
                                                        }else{false};
                                                        WTSFreeMemory(buffer.cast());
                                                        active
                                                    }
                                                }).await.unwrap_or(false);
                                                #[cfg(target_os="macos")]
                                                let available=objc2_app_kit::NSRunningApplication::currentApplication().isActive();
                                                if !available {return Err("Scheduled start missed. Unlock and focus the desktop, then check sharing permissions.".into());}
                                            }
                                            cancelled |= matches!(cmd,Control::Cancel);
                                            let line=serde_json::to_string(&cmd).map_err(|_|ended)?+"\n";
                                            writer.write_all(line.as_bytes()).await.map_err(|_|ended)?;
                                            timeout=Duration::from_secs(15);
                                        }
                                    }
                                };
                                if let Some((_,path,start))=&schedule && !live && matches!(report.update,Update::Live{..}) {
                                    live=true;
                                    // Never interrupt a live capture over an outcome log failure.
                                    let _=persist(path.clone(),*start,"started").await;
                                }
                                timeout=Duration::from_secs(match report.update{Update::Waiting(_)=>130,Update::Finalizing=>300,_=>15});
                                match report.update{
                                    Update::Saved|Update::Cancelled=>{
                                        let status=tokio::time::timeout(Duration::from_secs(5),child.wait()).await.map_err(|_|ended)?.map_err(|_|ended)?;
                                        if !status.success(){return Err(ended.to_owned());}
                                        return Ok(matches!(report.update,Update::Saved).then(||request.folder.join(if check==Some(Check::Narration) {"Narration.flac"} else {"Recording.mp4"})));
                                    }
                                    Update::MicSample{..}=>continue,
                                    Update::Error(e)=>return Err(e),
                                    update=>output.send(Message::Record(Action::Progress(id,update,report.peaks,picture))).await.map_err(|_|ended)?,
                                }
                            }
                        }.await;
                        if !matches!(run,Ok(Some(_))){
                            let path=request.folder.clone();
                            let discard=check==Some(Check::Narration) && matches!(run,Ok(None));
                            let _=tokio::task::spawn_blocking(move||{
                                if discard {let _=std::fs::remove_file(path.join("Narration.flac"));}
                                std::fs::remove_dir(path)
                            }).await;
                        }
                        if let Some((_guard,path,start))=schedule {
                            let state=match &run {
                                Ok(Some(_))=>"saved",
                                _ if live=>"interrupted",
                                _ if cancelled && start>std::time::SystemTime::now()=>"cancelled",
                                _=>"blocked",
                            };
                            let _=persist(path,start,state).await;
                        }
                        run.map_err(|e| if check.is_some() && check!=Some(Check::Narration) { e } else {format!("{e} Recording folder: {}",request.folder.display())})
                    }.await;
                    let _ = output
                        .send(Message::Record(Action::Finished(id, result)))
                        .await;
                }));
            }
            _ => (),
        }
        if narration_active
            && (s.commands.is_none() || matches!(s.pending, Some(Control::Stop | Control::Cancel))
                || matches!(s.status, Some(Update::Finalizing)))
            && self.viewer.playing
        {
            if let Some(owner) = self.viewer.owner.take() {
                owner.cancelled.store(true, std::sync::atomic::Ordering::Release);
            }
            self.viewer.playing = false;
            self.viewer.status = None;
        }
        if narration_active && s.commands.is_none() && s.pending_take.is_none()
            && s.project == self.session.project && let Some(at) = s.narration_at
        {
            return self.dispatch(Message::Scrub(at));
        }
        Task::none()
    }
}
