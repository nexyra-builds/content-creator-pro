// CC-54 / CC-55. Local, user-directed diagnostics shared by Settings and Help.
use super::{Editor, Message};
use chrono::Utc;
use iced::Task;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    sync::{Arc, LazyLock, mpsc},
    time::Duration,
};

pub const GROUPS: [&str; 12] = [
    "Application",
    "GPU / CUDA",
    "Apple MLX / Metal",
    "CPU / HPC",
    "Memory management",
    "Model loading",
    "Model inference",
    "File operations",
    "Networking",
    "Security",
    "Installer / updates",
    "Crash reports",
];
pub const LEVELS: [&str; 4] = ["Debug", "Info", "Warning", "Error"];
pub const PAGE: usize = 20;
pub const DEFAULT_REPO: &str = "nexyra-builds/content-creator-pro";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: i64,
    pub time: i64,
    pub group: usize,
    pub level: usize,
    pub component: String,
    pub source: String,
    pub function: String,
    pub code: String,
    pub message: String,
    pub operation: i64,
}
impl Entry {
    pub fn stamp(&self) -> String {
        chrono::DateTime::from_timestamp_millis(self.time)
            .unwrap_or_default()
            .format("%Y-%m-%d %H:%M:%S%.3f")
            .to_string()
    }
    fn line(&self) -> String {
        format!(
            "[{} UTC] {} · {} · {} · {} · {} · {} · operation {} · {}",
            self.stamp(),
            LEVELS[self.level],
            GROUPS[self.group],
            self.component,
            self.source,
            self.function,
            self.code,
            self.operation,
            self.message
        )
    }
}

// Capture location at the call site. Only allow reviewed descriptions and counters,
// never Debug output of jobs, file paths, native error payloads or user input.
macro_rules! diagnostic {
    ($state:expr,$group:expr,$level:expr,$component:expr,$function:expr,$code:expr,$op:expr,$message:expr) => {{
        let state = &mut $state;
        if let Some(sender) = &state.sender {
            let now = chrono::Utc::now();
            let entry = crate::diagnostics::Entry {
                id: 0,
                time: now.timestamp_millis(),
                group: $group,
                level: $level,
                component: $component.into(),
                source: format!(
                    "{}:{}",
                    file!().rsplit(['/', '\\']).next().unwrap_or(file!()),
                    line!()
                ),
                function: $function.into(),
                code: $code.into(),
                operation: $op,
                message: $message.into(),
            };
            if sender
                .try_send(crate::diagnostics::Command::Event(entry))
                .is_err()
            {
                state.dropped += 1;
            }
        }
    }};
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub level: usize,
    pub days: usize,
    pub mib: usize,
    pub rotate: bool,
    pub hardware: bool,
    pub performance: bool,
    pub crash: bool,
    pub repo: String,
    pub default_feature: bool,
    pub default_labels: String,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            level: 1,
            days: 7,
            mib: 4,
            rotate: true,
            hardware: true,
            performance: true,
            crash: false,
            repo: DEFAULT_REPO.into(),
            default_feature: false,
            default_labels: String::new(),
        }
    }
}
impl Preferences {
    pub fn valid(&self) -> bool {
        let parts: Vec<_> = self.repo.split('/').collect();
        parts.len() == 2
            && parts.iter().all(|p| {
                !matches!(*p, "" | "." | "..")
                    && p.len() <= 100
                    && p.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            })
    }
}
#[derive(Default, Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Draft {
    pub feature: bool,
    pub title: String,
    pub description: String,
    pub expected: String,
    pub steps: String,
    pub severity: String,
    pub selected: BTreeSet<i64>,
    pub system: bool,
    pub labels: BTreeSet<String>,
}
#[derive(Default, Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub prefs: Preferences,
    pub draft: Draft,
    pub submitted: String,
    pub issue_state: String,
}

#[derive(Debug, Clone)]
pub enum Action {
    Lookup(bool),
    LookedUp(u64, bool, Result<Vec<(u64, String)>, String>),
    Attach(u64),
    Unavailable,
    Open,
    Ready(Arc<Profile>, Arc<String>, String),
    Rows(Arc<Vec<Entry>>, u64, usize),
    Status(String),
    Refresh,
    Options,
    Clear,
    ConfirmClear,
    Folder,
    Field(&'static str, String),
    Toggle(&'static str),
    Set(&'static str, usize),
    Section(usize),
    Page(usize),
    Collapse(usize),
    Select(i64),
    Related(i64),
    Visible,
    Matching,
    None,
    Preview,
    Copy,
    Export(&'static str),
    Problem(i64),
}
pub enum Command {
    Event(Entry),
    Refresh,
    Clear,
    Save(Arc<Profile>),
    Stop,
}
#[derive(Default)]
pub struct State {
    pub sender: Option<mpsc::SyncSender<Command>>,
    pub profile: Profile,
    pub snapshot: Arc<String>,
    pub cores: String,
    pub ready: bool,
    pub rows: Arc<Vec<Entry>>,
    pub matched: Vec<usize>,
    pub page: usize,
    pub collapsed: BTreeSet<usize>,
    pub search: String,
    pub from: String,
    pub until: String,
    pub group: usize,
    pub level: usize,
    pub sort: usize,
    pub reverse: bool,
    pub options: bool,
    pub clear: bool,
    pub preview: bool,
    pub status: String,
    pub usage: u64,
    pub dropped: usize,
    pub expanded: Vec<usize>,
    pub counts: [[usize; 4]; 12],
    pub related: std::collections::BTreeMap<i64, (usize, usize)>,
    pub review: Arc<(String, String)>,
    pub section: usize,
    pub similar: Vec<(u64, String)>,
    pub attach: Option<u64>,
    pub lookup: u64,
    pub job: i64,
    pub operation: &'static str,
    pub backend: String,
    pub hpc: String,
    pub last_failure: Option<i64>,
    pub pending_problem: Option<i64>,
    pub last_scrub: Option<&'static str>,
}

// Fail closed on a sensitive line, including paths with spaces and quoted values.
pub fn redact(input: &str) -> String {
    static PRIVATE: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(
        r"(?ix)(?:password|passwd|secret|credential|authorization|bearer|api[ _-]?key|access[ _-]?key|token|private[ _-]?key|github_pat_|gh[pousr]_|sk-[a-z0-9_-]{8}|AKIA[A-Z0-9]{16}|[a-z]+://[^/\s]+@|[a-z]:[\\/]|\\\\|(?:^|[\s=':])(?:~?/|\.{1,2}/)\S|/(?:users|home|private|var|mnt|volumes|media|tmp)/)").unwrap()
    });
    let mut key = false;
    input
        .lines()
        .map(|line| {
            if line.contains("-----BEGIN") {
                key = true;
            }
            let hide = key || PRIVATE.is_match(line);
            if line.contains("-----END") {
                key = false;
            }
            if hide { "[redacted]" } else { line }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// The only hardware inventory call in diagnostics runs once on the store thread.
// This is historical startup information. Live routing stays owned by Performance.
fn inventory() -> (String, String) {
    use sysinfo::System;
    let mut sys = System::new().ok();
    if let Some(s) = sys.as_mut() {
        s.refresh_memory();
        s.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());
    }
    let cpus = sys.as_ref().map(|s| s.cpus()).unwrap_or_default();
    let unknown = || "unknown".to_string();
    let value = |s: Option<String>| s.filter(|s| !s.trim().is_empty()).unwrap_or_else(unknown);
    let mem = |v: Option<u64>| {
        v.filter(|&b| b > 0)
            .map(|b| format!("{:.2} GiB", b as f64 / 1073741824.))
            .unwrap_or_else(unknown)
    };
    let cores = System::physical_core_count()
        .ok()
        .filter(|&n| n > 0)
        .map(|n| n.to_string())
        .unwrap_or_else(unknown);
    let threads = if cpus.is_empty() {
        unknown()
    } else {
        cpus.len().to_string()
    };
    let cpu = value(cpus.first().map(|c| c.brand().trim().to_owned()));
    let gpus = sysinfo::Gpus::new_with_refreshed_list().ok();
    let gpu = value(gpus.as_ref().map(|devices| {
        devices
            .iter()
            .map(|d| {
                format!(
                    "{} {} (reported memory {}, may be shared)",
                    d.vendor().unwrap_or(""),
                    d.model().unwrap_or("unknown"),
                    mem(d.total_memory())
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    }));
    let mut runtime: Vec<String> = Vec::new();
    #[cfg(target_os = "linux")]
    {
        if let Ok(v) = std::fs::read_to_string("/proc/driver/nvidia/version") {
            if let Some(version) = v
                .split_whitespace()
                .find(|s| s.contains('.') && s.bytes().all(|b| b == b'.' || b.is_ascii_digit()))
            {
                runtime.push(format!("NVIDIA driver {version}"));
            }
        }
        if let Ok(v) = std::fs::read_to_string("/opt/rocm/.info/version") {
            runtime.push(format!("ROCm installation {}", v.trim()));
        }
        if let Ok(v) = std::fs::read("/usr/local/cuda/version.json")
            && let Ok(v) = serde_json::from_slice::<serde_json::Value>(&v)
            && let Some(version) = v.pointer("/cuda_cudart/version").and_then(|v| v.as_str())
        {
            runtime.push(format!("CUDA runtime installation {version}"));
        }
    }
    if cfg!(target_os = "macos") {
        runtime.push("Metal / MLX runtime status unknown".to_owned());
    }
    let info = format!(
        "Application {} · startup {} UTC\nOS {} · {} · {} · {}\nCPU {} · {} physical cores · {} threads\n{} {} · available {}\nGPU {}\nRuntime and driver {}",
        env!("CARGO_PKG_VERSION"),
        Utc::now().format("%F %T"),
        std::env::consts::OS,
        value(System::long_os_version().ok()),
        value(System::os_version().ok()),
        System::cpu_arch(),
        cpu,
        cores,
        threads,
        if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
            "Unified memory"
        } else {
            "RAM"
        },
        mem(sys.as_ref().map(|s| s.total_memory())),
        mem(sys.as_ref().map(|s| s.available_memory())),
        gpu,
        value(Some(runtime.join(" · ")))
    );
    (redact(&info), cores)
}

type Replies = iced::futures::channel::mpsc::UnboundedSender<Message>;
pub fn store(rx: mpsc::Receiver<Command>, out: &Replies) -> Result<(), Box<dyn std::error::Error>> {
    use rusqlite::{Connection, OptionalExtension};
    let dir = creator_resources::Settings::path()?.with_file_name("diagnostics");
    std::fs::create_dir_all(&dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))?;
    }
    let mut db = Connection::open(dir.join("local-v1.sqlite3"))?;
    db.execute_batch("PRAGMA auto_vacuum=FULL; PRAGMA secure_delete=ON;
        CREATE TABLE IF NOT EXISTS failures(id INTEGER PRIMARY KEY AUTOINCREMENT,at INTEGER NOT NULL,data TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS attachments(id INTEGER PRIMARY KEY,at INTEGER NOT NULL,data TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS profile(id INTEGER PRIMARY KEY,data TEXT NOT NULL);")?;
    let json: Option<String> = db
        .query_row("SELECT data FROM profile WHERE id=1", [], |r| r.get(0))
        .optional()?;
    let mut profile: Arc<Profile> = Arc::new(match json {
        Some(s) => serde_json::from_str(&s)?,
        None => Profile::default(),
    });
    let reply = |a| {
        let _ = out.unbounded_send(Message::Diagnostics(a));
    };
    let (snapshot, cores) = inventory();
    reply(Action::Ready(profile.clone(), Arc::new(snapshot), cores));
    // A report freezes the preceding minute. Persist only explicitly selected
    // context, subject to the same expiration as failures.
    let mut offered = Vec::<Entry>::new();
    let mut context = std::collections::VecDeque::<Entry>::new();
    // Export can take longer than the rolling troubleshooting window.
    // Keep only bounded phase changes in memory, never per-frame samples.
    let mut exports = std::collections::VecDeque::<Entry>::new();
    let mut used: i64 = db.query_row(
        "SELECT coalesce(sum(length(CAST(data AS BLOB))),0) FROM failures",
        [],
        |r| r.get(0),
    )?;
    let mut skipped = 0;
    let mut next_cleanup = 0;
    let mut last_write = std::time::Instant::now();
    let mut saved = profile.draft.selected.clone();
    let mut dirty = false;
    let mut next_id = -Utc::now().timestamp_micros();
    loop {
        let command = rx.recv_timeout(if dirty {
            Duration::from_millis(125)
        } else {
            Duration::from_secs(60)
        });
        let flush = command.is_err();
        let now = Utc::now().timestamp_millis();
        let mut refresh = false;
        let mut stop = false;
        context.retain(|e| e.time > now - 60_000);
        match command {
            Ok(Command::Save(p)) => {
                if profile.prefs.days != p.prefs.days
                    || profile.prefs.mib != p.prefs.mib
                    || profile.prefs.rotate != p.prefs.rotate
                {
                    next_cleanup = 0;
                    refresh = true;
                }
                profile = p;
                dirty = true;
            }
            Ok(Command::Clear) => {
                let transaction = db.transaction()?;
                transaction.execute("DELETE FROM failures", [])?;
                transaction.execute("DELETE FROM attachments", [])?;
                transaction.commit()?;
                used = 0;
                skipped = 0;
                context.clear();
                exports.clear();
                offered.clear();
                saved.clear();
                refresh = true;
            }
            Ok(Command::Event(mut entry)) => {
                let prefs = &profile.prefs;
                if entry.level >= prefs.level
                    && (entry.group != 11 || prefs.crash)
                    && (!matches!(entry.group, 1..=4) || prefs.performance || entry.level == 3)
                {
                    entry.message = redact(&entry.message);
                    entry.source = redact(&entry.source);
                    entry.component = redact(&entry.component);
                    if entry.level == 3 {
                        let data = serde_json::to_string(&entry)?;
                        if prefs.rotate
                            || used + data.len() as i64 <= prefs.mib.clamp(1, 16) as i64 * 1048576
                        {
                            db.execute(
                                "INSERT INTO failures(at,data) VALUES(?1,?2)",
                                rusqlite::params![entry.time, data],
                            )?;
                            used += data.len() as i64;
                        } else {
                            skipped += 1;
                        }
                    } else {
                        entry.id = next_id;
                        next_id -= 1;
                        let (queue, limit) = if entry.component == "Export" && entry.code.starts_with("EXPORT_") {
                            (&mut exports, 128)
                        } else {
                            (&mut context, 512)
                        };
                        if queue.len() >= limit {
                            queue.pop_front();
                        }
                        queue.push_back(entry);
                    }
                }
            }
            Ok(Command::Refresh) => {
                refresh = true;
                next_cleanup = 0;
            }
            Ok(Command::Stop) | Err(mpsc::RecvTimeoutError::Disconnected) => stop = true,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if dirty && (stop || flush || refresh || last_write.elapsed() >= Duration::from_secs(1)) {
            let transaction = db.transaction()?;
            if saved != profile.draft.selected {
                for id in saved
                    .difference(&profile.draft.selected)
                    .filter(|&&id| id < 0)
                {
                    transaction.execute("DELETE FROM attachments WHERE id=?1", [id])?;
                }
                for entry in &offered {
                    if profile.draft.selected.contains(&entry.id) && !saved.contains(&entry.id) {
                        transaction.execute(
                            "INSERT OR IGNORE INTO attachments VALUES(?1,?2,?3)",
                            rusqlite::params![entry.id, entry.time, serde_json::to_string(entry)?],
                        )?;
                    }
                }
                saved = profile.draft.selected.clone();
            }
            transaction.execute(
                "INSERT OR REPLACE INTO profile VALUES(1,?1)",
                [serde_json::to_string(&profile)?],
            )?;
            transaction.commit()?;
            dirty = false;
            last_write = std::time::Instant::now();
        }
        let limit = profile.prefs.mib.clamp(1, 16) as i64 * 1048576;
        if now >= next_cleanup || used > limit {
            db.execute(
                "DELETE FROM attachments WHERE at<=?1",
                [now - profile.prefs.days.clamp(1, 7) as i64 * 86400000],
            )?;
            if db.execute(
                "DELETE FROM failures WHERE at<=?1",
                [now - profile.prefs.days.clamp(1, 7) as i64 * 86400000],
            )? > 0
            {
                used = db.query_row(
                    "SELECT coalesce(sum(length(CAST(data AS BLOB))),0) FROM failures",
                    [],
                    |r| r.get(0),
                )?;
            }
            if used > limit {
                db.execute("DELETE FROM failures WHERE id IN (SELECT id FROM (SELECT id,sum(length(CAST(data AS BLOB))) OVER(ORDER BY id DESC) AS total FROM failures) WHERE total>?1)",[limit])?;
                used = db.query_row(
                    "SELECT coalesce(sum(length(CAST(data AS BLOB))),0) FROM failures",
                    [],
                    |r| r.get(0),
                )?;
            }
            next_cleanup = now + 60_000;
        }
        if stop {
            break;
        }
        if refresh {
            let mut rows = Vec::new();
            let mut stmt=db.prepare("SELECT id,data FROM failures UNION ALL SELECT id,data FROM attachments ORDER BY id DESC")?;
            let mut cursor = stmt.query([])?;
            while let Some(row) = cursor.next()? {
                let mut e: Entry = serde_json::from_str(&row.get::<_, String>(1)?)?;
                if e.group >= GROUPS.len() || e.level >= LEVELS.len() {
                    continue;
                }
                e.id = row.get(0)?;
                rows.push(e);
            }
            offered = context.iter().chain(&exports).cloned().collect();
            let attached: BTreeSet<_> = rows.iter().filter(|r| r.id < 0).map(|r| r.id).collect();
            rows.extend(
                offered
                    .iter()
                    .filter(|e| !attached.contains(&e.id))
                    .cloned(),
            );
            let storage = std::fs::metadata(dir.join("local-v1.sqlite3"))?.len();
            reply(Action::Rows(Arc::new(rows), storage, skipped));
        }
    }
    Ok(())
}
impl State {
    pub fn visible(&self) -> impl Iterator<Item = &Entry> {
        self.expanded
            .iter()
            .skip(self.page * PAGE)
            .take(PAGE)
            .map(|&i| &self.rows[i])
    }
    pub fn system(&self) -> String {
        let basic = self.snapshot.lines().take(5).collect::<Vec<_>>().join("\n");
        let snapshot = if self.profile.prefs.hardware {
            self.snapshot.as_str()
        } else {
            basic.as_str()
        };
        format!(
            "{}\nScene analysis {}\nCPU scheduling {}\nLast scrub frame {}",
            snapshot,
            self.backend,
            self.hpc,
            self.last_scrub.unwrap_or("unknown")
        )
    }
    pub fn markdown(&self) -> (String, String) {
        let d = &self.profile.draft;
        let mut body = format!("## Description\n\n{}", redact(d.description.trim()));
        for (heading, text) in [
            (
                if d.feature {
                    "Problem to solve"
                } else {
                    "Expected behavior"
                },
                &d.expected,
            ),
            (
                if d.feature {
                    "Proposed behavior"
                } else {
                    "Steps to reproduce"
                },
                &d.steps,
            ),
            ("Severity", &d.severity),
        ] {
            if !text.trim().is_empty() && !(d.feature && heading == "Severity") {
                body.push_str(&format!("\n\n## {heading}\n\n{}", redact(text.trim())));
            }
        }
        if d.system {
            body.push_str(&format!("\n\n## System information\n\n{}", self.system()));
        }
        if !d.selected.is_empty() {
            body.push_str("\n\n## Diagnostic logs");
            for (g, name) in GROUPS.iter().enumerate() {
                let mut first = true;
                for e in self
                    .rows
                    .iter()
                    .filter(|e| e.group == g && d.selected.contains(&e.id))
                {
                    if first {
                        body.push_str(&format!("\n\n### {name}\n"));
                        first = false;
                    }
                    body.push_str(&format!("\n    {}", e.line()));
                }
            }
        }
        (redact(d.title.trim()), body)
    }
    pub fn send(&mut self, c: Command) {
        if self.sender.as_ref().is_none_or(|s| s.try_send(c).is_err()) {
            self.status = "Diagnostics busy or unavailable. Changes could not be queued.".into();
        }
    }
}

impl Editor {
    pub fn save_draft(&mut self) {
        let s = &mut self.diagnostics;
        if !s.ready {
            return;
        }
        let d = &mut s.profile.draft;
        d.title = self.report_title.clone();
        d.feature = self.report_kind != "Bug";
        d.description = self.report_details.text();
        d.labels = self.report_selected_extra_labels.clone();
        if s.sender.is_some() {
            s.send(Command::Save(Arc::new(s.profile.clone())));
        }
    }
    pub fn diagnostics_action(&mut self, action: Action) -> Task<Message> {
        use Action::*;
        let s = &mut self.diagnostics;
        let mut save = false;
        let preview_changed = matches!(
            &action,
            Action::Preview
                | Action::Toggle("system" | "hardware")
                | Action::Select(_)
                | Action::Related(_)
                | Action::Visible
                | Action::Matching
                | Action::None
        );
        let mut filter = false;
        let mut reset = true;
        let p = &mut s.profile.prefs;
        let d = &mut s.profile.draft;
        match action {
            Unavailable => {
                s.ready = true;
                s.status = "Local diagnostics unavailable. Drafts cannot be saved.".into();
                s.sender = Option::None;
            }
            Ready(profile, snapshot, cores) => {
                s.ready = true;
                s.snapshot = snapshot;
                s.cores = cores;
                s.profile = (*profile).clone();
                if s.profile.draft.title.is_empty()
                    && s.profile.draft.description.is_empty()
                    && s.profile.draft.selected.is_empty()
                {
                    s.profile.draft.feature = s.profile.prefs.default_feature;
                }
                if self.help_draft.is_none() { return Task::none(); }
                let d = &s.profile.draft;
                self.report_kind = if d.feature { "Feature request" } else { "Bug" };
                self.report_title = d.title.clone();
                self.report_details = iced::widget::text_editor::Content::with_text(&d.description);
                self.report_selected_extra_labels = d.labels.clone();
                if self.report_open {
                    s.send(Command::Refresh);
                }
            }
            Rows(..) if self.help_draft.is_none() => return Task::none(),
            Rows(rows, usage, skipped) => {
                s.rows = rows;
                s.usage = usage;
                filter = true;
                reset = false;
                if s.preview {
                    s.preview = false;
                }
                if skipped + s.dropped > 0 {
                    s.status = format!(
                        "{} events omitted at storage or queue limits.",
                        skipped + s.dropped
                    );
                }
                let ids: BTreeSet<_> = s.rows.iter().map(|e| e.id).collect();
                let before = d.selected.len();
                d.selected.retain(|id| ids.contains(id));
                if before != d.selected.len() {
                    s.status = "Expired entries removed from selection.".into();
                    save = true;
                }
                if self.help_draft.is_some() && let Some(op) = s.pending_problem.take() {
                    d.selected
                        .extend(s.rows.iter().filter(|e| e.operation == op).map(|e| e.id));
                    if self.report_title.is_empty()
                        && self.report_details.text().trim().is_empty()
                        && let Some(e) = s.rows.iter().find(|e| e.operation == op && e.level == 3)
                    {
                        self.report_kind = "Bug";
                        self.report_title = format!("{} failed", e.component);
                        self.report_details =
                            iced::widget::text_editor::Content::with_text(&e.message);
                    }
                    save = true;
                }
            }
            Status(message) => s.status = message,
            Open | Problem(_) if !self.report_open => {
                if let Problem(op) = action {
                    s.pending_problem = Some(op);
                }
                return self.dispatch(Message::ReportOpen(true));
            }
            _ if self.help_draft.is_none() || self.report_busy || !s.ready => return Task::none(),
            Attach(n) if s.preview && s.similar.iter().any(|(id, _)| *id == n) => {
                s.attach = if s.attach == Some(n) {
                    Option::None
                } else {
                    Some(n)
                }
            }
            Lookup(status) if p.valid() && (status || s.preview) => {
                s.lookup += 1;
                let generation = s.lookup;
                let repo = p.repo.clone();
                let last = s.profile.submitted.clone();
                let title = redact(&d.title);
                let description = redact(&d.description);
                s.status = "Checking GitHub…".into();
                return Task::perform(
                    async move {
                        tokio::task::spawn_blocking(
                            move || -> Result<Vec<(u64, String)>, String> {
                                let token = super::github_report_token(&repo)?;
                                let base = format!("https://api.github.com/repos/{repo}/issues");
                                let url = if status {
                                    let id = last
                                        .strip_prefix(&format!("https://github.com/{repo}/issues/"))
                                        .and_then(|v| v.split_whitespace().next())
                                        .and_then(|v| v.parse::<u64>().ok())
                                        .ok_or(
                                            "The last submission belongs to another repository.",
                                        )?;
                                    format!("{base}/{id}")
                                } else {
                                    format!("{base}?state=open&sort=updated&per_page=100")
                                };
                                let (body, code) = super::github_http_get(&url, &token)?;
                                if code != "200" {
                                    return Err(format!("GitHub lookup failed (HTTP {code})."));
                                }
                                let json: serde_json::Value = serde_json::from_str(&body)
                                    .map_err(|_| "Invalid response from GitHub.")?;
                                if status {
                                    let progress = json["labels"].as_array().is_some_and(|list| {
                                        list.iter().any(|l| {
                                            l["name"].as_str().is_some_and(|n| {
                                                n.eq_ignore_ascii_case("in progress")
                                            })
                                        })
                                    });
                                    let state = match json["state"].as_str() {
                                        Some("closed") if json["state_reason"] == "completed" => {
                                            "Resolved"
                                        }
                                        Some("closed") => "Closed",
                                        Some("open") if progress => "In progress",
                                        Some("open") => "Open",
                                        _ => return Err("Unknown issue status.".into()),
                                    };
                                    return Ok(vec![(0, state.into())]);
                                }
                                // The query stays local. Only the repository URL is sent.
                                let words = |v: &str| {
                                    v.to_lowercase()
                                        .split(|c: char| !c.is_alphanumeric())
                                        .filter(|w| w.len() > 3)
                                        .take(64)
                                        .map(str::to_owned)
                                        .collect::<BTreeSet<_>>()
                                };
                                let subject = words(&title);
                                let details = words(&description);
                                let mut matches = Vec::new();
                                for issue in
                                    json.as_array().ok_or("GitHub did not return issues.")?
                                {
                                    if issue.get("pull_request").is_some() {
                                        continue;
                                    }
                                    let (Some(id), Some(name)) =
                                        (issue["number"].as_u64(), issue["title"].as_str())
                                    else {
                                        continue;
                                    };
                                    let common = words(name).intersection(&subject).count();
                                    let extra = words(issue["body"].as_str().unwrap_or_default())
                                        .intersection(&details)
                                        .count();
                                    if common > 0 || extra >= 3 {
                                        matches.push((common * 4 + extra, id, name.to_owned()));
                                    }
                                }
                                matches.sort_by(|a, b| b.cmp(a));
                                Ok(matches
                                    .into_iter()
                                    .take(4)
                                    .map(|(_, n, t)| (n, t))
                                    .collect())
                            },
                        )
                        .await
                        .unwrap_or_else(|_| Err("GitHub lookup interrupted.".into()))
                    },
                    move |r| Message::Diagnostics(LookedUp(generation, status, r)),
                );
            }
            LookedUp(g, status, result) if g == s.lookup && (status || s.preview) => match result {
                Ok(rows) if status => {
                    s.profile.issue_state = rows[0].1.clone();
                    s.status = format!("GitHub · {}", s.profile.issue_state);
                    save = true;
                }
                Ok(rows) => {
                    s.similar = rows;
                    s.attach = Option::None;
                    s.status = "Compared recent open GitHub issues locally.".into();
                }
                Err(message) => s.status = message,
            },
            Refresh => {
                s.preview = false;
                s.send(Command::Refresh);
            }
            Options => s.options = !s.options,
            Clear => s.clear = !s.clear,
            ConfirmClear => {
                d.selected.clear();
                s.clear = false;
                s.preview = false;
                s.last_failure = Option::None;
                s.send(Command::Clear);
                save = true;
            }
            Section(n) => s.section = n,
            Page(n) => s.page = n,
            Collapse(n) => {
                if !s.collapsed.remove(&n) {
                    s.collapsed.insert(n);
                }
                filter = true;
            }
            Field(key, v) => {
                match key {
                    "search" => {
                        s.search = v;
                        filter = true;
                    }
                    "from" => {
                        s.from = v;
                        filter = true;
                    }
                    "until" => {
                        s.until = v;
                        filter = true;
                    }
                    "expected" => d.expected = v,
                    "steps" => d.steps = v,
                    "severity" => d.severity = v,
                    "repo" => {
                        s.lookup += 1;
                        s.similar.clear();
                        s.attach = Option::None;
                        p.repo = v;
                        s.preview = false;
                        self.report_labels.clear();
                        self.report_labels_loaded = Option::None;
                        self.report_labels_generation += 1;
                        self.report_labels_loading = false;
                        self.report_selected_extra_labels.clear();
                    }
                    "labels" => p.default_labels = v,
                    _ => {}
                }
                save = !filter;
            }
            Toggle(k) => {
                match k {
                    "system" => d.system = !d.system,
                    "rotate" => p.rotate = !p.rotate,
                    "hardware" => p.hardware = !p.hardware,
                    "performance" => p.performance = !p.performance,
                    "crash" => p.crash = !p.crash,
                    "default" => {
                        p.default_feature = !p.default_feature;
                        if d.title.is_empty()
                            && d.description.is_empty()
                            && d.selected.is_empty()
                            && !s.preview
                        {
                            self.report_kind = if p.default_feature {
                                "Feature request"
                            } else {
                                "Bug"
                            };
                        }
                    }
                    "order" => {
                        s.reverse = !s.reverse;
                        filter = true;
                    }
                    _ => {}
                }
                save = !filter;
            }
            Set(k, v) => {
                match k {
                    "group" => {
                        s.group = v;
                        filter = true;
                    }
                    "level" => {
                        s.level = v;
                        filter = true;
                    }
                    "sort" => {
                        s.sort = v;
                        filter = true;
                    }
                    "minimum" => p.level = v,
                    "days" => p.days = v,
                    "mib" => p.mib = v,
                    _ => {}
                }
                save = !filter;
            }
            Select(id) => {
                if !d.selected.remove(&id) {
                    d.selected.insert(id);
                }
                save = true;
            }
            Related(op) => {
                let ids = s.rows.iter().filter(|e| e.operation == op).map(|e| e.id);
                if ids.clone().all(|id| d.selected.contains(&id)) {
                    for id in ids {
                        d.selected.remove(&id);
                    }
                } else {
                    d.selected.extend(ids);
                }
                save = true;
            }
            Visible => {
                let ids = s.visible().map(|e| e.id).collect::<Vec<_>>();
                s.profile.draft.selected.extend(ids);
                save = true;
            }
            Matching => {
                d.selected.extend(s.matched.iter().map(|&i| s.rows[i].id));
                save = true;
            }
            None => {
                d.selected.clear();
                save = true;
            }
            Preview => {
                s.lookup += 1;
                s.preview = !s.preview;
                self.report_status.clear();
            }
            Folder => {
                return Task::perform(
                    async {
                        tokio::task::spawn_blocking(|| {
                            let opener = if cfg!(target_os = "windows") {
                                "explorer"
                            } else if cfg!(target_os = "macos") {
                                "open"
                            } else {
                                "xdg-open"
                            };
                            if let Ok(path) = creator_resources::Settings::path()
                                && std::process::Command::new(opener)
                                    .arg(path.with_file_name("diagnostics"))
                                    .status()
                                    .is_ok_and(|r| r.success())
                            {
                                String::new()
                            } else {
                                "Could not open the local log folder.".into()
                            }
                        })
                        .await
                        .unwrap_or_default()
                    },
                    |msg| Message::Diagnostics(Status(msg)),
                );
            }
            Copy | Export(_) => {
                let kind = if let Export(k) = action { k } else { "report" };
                let markdown = if kind == "report" {
                    if d.title.trim().is_empty() || d.description.trim().is_empty() {
                        self.report_status = "Enter a title and description.".into();
                        return Task::none();
                    }
                    if !s.preview {
                        return Task::none();
                    }
                    let (title, body) = s.review.as_ref();
                    format!(
                        "# {}\n\n{body}",
                        super::github_report_issue_title(self.report_kind, title)
                            .unwrap_or_else(|_| title.clone())
                    )
                } else {
                    String::new()
                };
                if matches!(action, Copy) {
                    s.status = "Markdown copied.".into();
                    return iced::clipboard::write(markdown);
                }
                let rows = s.rows.clone();
                let selected = s.profile.draft.selected.clone();
                let system = s.system();
                return Task::perform(
                    async move {
                        let Some(file) = rfd::AsyncFileDialog::new()
                            .set_file_name(if kind == "report" {
                                "report.md"
                            } else {
                                "diagnostics.txt"
                            })
                            .save_file()
                            .await
                        else {
                            return String::new();
                        };
                        tokio::task::spawn_blocking(move || -> std::io::Result<()> {
                            use std::io::Write;
                            let mut f = tempfile::NamedTempFile::new_in(
                                file.path().parent().unwrap_or(std::path::Path::new(".")),
                            )?;
                            if kind == "report" {
                                f.write_all(markdown.as_bytes())?;
                            } else {
                                for e in rows
                                    .iter()
                                    .filter(|e| kind == "all" || selected.contains(&e.id))
                                {
                                    writeln!(f, "{}", e.line())?;
                                }
                                writeln!(f, "\nSystem information\n{system}")?;
                            }
                            f.persist(file.path())?;
                            Ok(())
                        })
                        .await
                        .map_or_else(
                            |_| "Export interrupted.".into(),
                            |result| {
                                if result.is_ok() {
                                    "Export complete.".into()
                                } else {
                                    "Could not write the export.".into()
                                }
                            },
                        )
                    },
                    |msg| Message::Diagnostics(Status(msg)),
                );
            }
            _ => {}
        }
        if filter {
            if reset {
                s.page = 0;
            }
            let q = s.search.trim().to_lowercase();
            let date = |v: &str| chrono::NaiveDate::parse_from_str(v.trim(), "%Y-%m-%d").ok();
            let from = date(&s.from);
            let until = date(&s.until);
            s.matched = s
                .rows
                .iter()
                .enumerate()
                .filter(|(_, e)| {
                    let day = chrono::DateTime::from_timestamp_millis(e.time)
                        .unwrap_or_default()
                        .date_naive();
                    (s.group == 0 || s.group == e.group + 1)
                        && (s.level == 0 || s.level == e.level + 1)
                        && (s.from.is_empty() || from.is_some_and(|d| d <= day))
                        && (s.until.is_empty() || until.is_some_and(|d| d >= day))
                        && (q.is_empty() || e.line().to_lowercase().contains(&q))
                })
                .map(|(i, _)| i)
                .collect();
            s.matched.sort_by(|&a, &b| {
                let (a, b) = (&s.rows[a], &s.rows[b]);
                let order = match s.sort {
                    1 => b.level.cmp(&a.level),
                    2 => a.component.cmp(&b.component),
                    _ => b.time.cmp(&a.time),
                }
                .then(b.time.cmp(&a.time))
                .then(b.id.cmp(&a.id));
                a.group
                    .cmp(&b.group)
                    .then(if s.reverse { order.reverse() } else { order })
            });
            s.counts = Default::default();
            s.expanded.clear();
            for &i in &s.matched {
                let e = &s.rows[i];
                s.counts[e.group][e.level] += 1;
                if !s.collapsed.contains(&e.group) {
                    s.expanded.push(i);
                }
            }
            s.page = s.page.min(s.expanded.len().saturating_sub(1) / PAGE);
        }
        if filter || save {
            s.related.clear();
            for entry in s.rows.iter() {
                let counts = s.related.entry(entry.operation).or_default();
                counts.0 += 1;
                if s.profile.draft.selected.contains(&entry.id) {
                    counts.1 += 1;
                }
            }
        }
        // Only a reviewed draft may target an existing issue. Leaving
        // review, including via a log refresh, retires any pending match.
        if !s.preview {
            s.attach = Option::None;
            s.similar.clear();
        }
        if s.preview && preview_changed {
            s.section = 0;
            s.review = Arc::new(s.markdown());
        }
        if save && self.help_draft.is_some() {
            self.save_draft();
        }
        Task::none()
    }
}
