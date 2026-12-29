//! CC-32 / CC-36 / CC-50 / CC-51. User-directed five-minute version history.
//! One sleeping deadline owns the launch cadence; pending work is coalesced.

use crate::{Editor, Message, session::Job};
use iced::{Subscription, Task};
use std::time::{Duration, Instant};

const PERIOD: Duration = Duration::from_secs(5 * 60);

#[derive(Debug, Clone)]
pub enum Msg {
    Due(Instant),
    Refresh,
    Restore(u64),
}

pub struct State {
    pub epoch: Instant,
    pub next: Instant,
    pub pending: bool,
    pub snapshot_in_flight: bool,
    pub loading: bool,
    pub restoring: bool,
    pub last_operation: &'static str,
    pub status: String,
}

impl Default for State {
    fn default() -> Self {
        let epoch = Instant::now();
        Self {
            epoch, next: epoch + PERIOD, pending: false,
            snapshot_in_flight: false, loading: false, restoring: false,
            last_operation: "project-created", status: String::new(),
        }
    }
}

impl State {
    /// CC-32.04. No interval, polling task or dedicated background thread.
    /// Replacing this subscription drops its old one-shot sleep future.
    pub fn subscription(&self) -> Subscription<Message> {
        let deadline = self.next;
        Subscription::run_with_id(("project-history-deadline", deadline),
            iced::futures::stream::once(async move {
                tokio::time::sleep_until(tokio::time::Instant::from_std(deadline)).await;
                Message::History(Msg::Due(deadline))
            }))
    }
}

impl Editor {
    /// CC-32 / CC-36 / CC-55. One processing gate owns background save and
    /// restore availability, including the separate still-preview worker.
    pub(crate) fn project_processing(&self) -> bool {
        self.recorder.commands.is_some() || self.viewer.playing || self.perf.active.is_some() || self.perf.saving
            || self.perf.measuring.is_some() || self.export.busy
            || (self.library_writing && self.library_owner.is_some())
            || (self.viewer.owner.is_some() && self.session.selected
                .and_then(|index| self.session.items.get(index))
                .is_some_and(|asset| creator_probe::is_still(&asset.format)))
    }

    /// CC-32 / CC-50. Reconcile once per actual UI/worker event. These checks
    /// perform no disk I/O and never poll the clock while waiting for safe work.
    pub(crate) fn background_saves(&mut self) -> Task<Message> {
        if self.closing || self.splash.is_some() { return Task::none(); }
        if !self.auto_save || self.auto_save_failed || self.auto_save_pending
            || (!self.session.dirty && !self.session.maintenance_pending)
        {
            self.auto_save_deadline = None;
            self.auto_save_due = false;
        } else if !self.auto_save_in_flight && !self.auto_save_due
            && self.auto_save_deadline.is_none()
        {
            // CC-32. One deadline per dirty batch. Neither every drop
            // nor an unrelated UI event can reset it or create a backlog.
            self.auto_save_deadline = Some(Instant::now() + Duration::from_secs(60));
        }
        if self.auto_save_in_flight { return Task::none(); }
        let safe = !self.busy && self.piece_press.is_none() && self.confirm.is_none() && self.after_save.is_none()
            && self.relink.is_none() && !self.portable && self.portable_review.is_none()
            && self.dependency_issues.is_none();
        if !safe { return Task::none(); }
        if self.auto_save_due && self.auto_save && !self.auto_save_pending && !self.auto_save_failed
            && self.recorder.commands.is_none() && !self.export.busy
        {
            self.auto_save_due = false;
            self.auto_save_deadline = None;
            self.auto_save_in_flight = true;
            let generation = self.media_revision;
            let owner = self.session.project;
            let context = std::sync::Arc::new(creator_contracts::TaskContext {
                project: owner.map(|p| p.0), revision: owner.map(|p| p.1),
                ..Default::default()
            });
            // session::handle runs SQLite, packing, hashing and syncing on
            // blocking worker threads. Do not claim Editor::begin's busy
            // flag, native picker, foreground task context or progress UI.
            return Task::perform(crate::session::handle(Job::AutoSave(self.session.clone()),
                context, rfd::AsyncFileDialog::new(), None),
                move |reply| Message::AutoSaveFinished(generation, reply));
        }
        if self.project_processing() { return Task::none(); }
        if self.history.pending && !self.history.snapshot_in_flight {
            self.history.pending = false;
            if self.session.project.is_some() || !self.session.items.is_empty() {
                self.history.status = "Saving a historical version…".into();
                return self.begin(Job::Snapshot(self.session.clone(), self.history.last_operation.into()));
            }
        }
        Task::none()
    }

    /// CC-32 / CC-36 / CC-51 / CC-55. Menu, deadline and worker completions
    /// share the same serialized snapshot/restore jobs and failure boundary.
    pub(crate) fn history_action(&mut self, message: Msg) -> Task<Message> {
        match message {
            Msg::Due(deadline) if deadline == self.history.next => {
                // Anchor the next wake to launch, even after sleep or long work.
                // At most one pending snapshot represents all elapsed intervals.
                let now = Instant::now();
                let elapsed = now.saturating_duration_since(self.history.epoch).as_secs();
                let interval = elapsed / PERIOD.as_secs() + 1;
                self.history.next = self.history.epoch + Duration::from_secs(interval * PERIOD.as_secs());
                self.history.pending = true;
            }
            Msg::Due(_) => (),
            Msg::Refresh => {
                if !self.busy && self.session.project.is_some()
                    && self.session.versions_loaded.is_none_or(|at| at.elapsed() >= Duration::from_secs(15))
                {
                    self.history.status.clear();
                    return self.begin(Job::History(self.session.clone()));
                }
            }
            Msg::Restore(sequence) => {
                if self.busy || self.project_processing() {
                    self.history.status = "Finish the active operation before restoring a version.".into();
                    return Task::none();
                }
                if let Some(version) = self.session.versions.iter()
                    .find(|version| version.sequence == sequence).cloned()
                {
                    self.menu = None;
                    self.file = false;
                    self.history.status = "Preserving the current state and restoring the selected version…".into();
                    return self.begin(Job::Restore(self.session.clone(), version));
                }
                self.history.status = "This version is no longer available. Reopen the history menu.".into();
            }
        }
        Task::none()
    }
}
