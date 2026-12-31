//! CC-61 · Teach first-time users one reversible edit
//! Assignment: planning/tickets/CC-61.md
//! Prerequisites: CC-04, CC-50, CC-53, CC-56, CC-58

use creator_contracts::{Failure, TaskContext, domain::*};

/// The editor has already resolved the selection and owns no project snapshot
/// on its draw path. Pass just the current state without reading the project.
pub enum GuideContext<'a> {
    Snapshot(&'a DesktopSession),
    Editor {
        has_media: bool,
        ready: bool,
        video: bool,
        range_mask: Option<u8>,
        whole: bool,
        first_edit: bool,
    },
}

/// CC-61 · Teach first-time users one reversible edit
///
/// Novices need contextual help without a mandatory tutorial or front-loaded device jargon.
///
/// A beginner can select a range, apply an effect, preview it and undo it unaided.
///
/// # Implementation checklist
/// - [x] `CC-61.01` Offer Record a demo and Import a video plus a deliberately selected sample only, never implicit media.
/// - [x] `CC-61.02` Explain select a moment, choose a contextual action and Preview selection.
/// - [x] `CC-61.03` After the first successful edit point out Undo once without obscuring the timeline or stealing keyboard focus.
/// - [x] `CC-61.04` Use editing vocabulary and move model or codec details into contextual setup.
/// - [ ] `CC-61.05` Observe novice tasks for sidebar focus, name protection, false-start removal, quiet snap, PiP positioning and vertical export with transcript.
/// - [ ] `CC-61.06` Record completion, time to first correct file, wrong scope and recovery using keyboard and reduced motion too.
/// - [x] `CC-61.07` Use the actual Nexyra asset on cold start and File → New.
/// - [x] `CC-61.08` Open a separate example only after Try the sample.
/// - [x] `CC-61.09` Wait until a destination choice affects the edit before offering LinkedIn or YouTube defaults.
/// - [x] `CC-61.10` Keep the onboarding dismissal in user preferences across sessions and use an explicit help command to replay it.
/// - [x] `CC-61.11` Explain model size and purpose before any optional download. Let a user decline and complete manual edits.
/// - [x] `CC-61.12` Preserve the prior document if sample import is cancelled.
///
/// CC-61.05–06 require observed user sessions. A successful command alone
/// cannot establish that a first-time user achieved their intended result.
/// CC-61.11 is conditional. There are no optional local model downloads.
///
/// # Required behavior and failure handling
/// Dismiss guidance and restart, then run an uncoached task session. A failed task remains a documented issue even when the underlying command ran successfully. Test a fresh profile. Skip guidance, choose an example explicitly, return to New and restart. Assert empty tracks and no automatic webcam or sample opening.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn suggest_next_edit(
    ctx: &TaskContext,
    state: GuideContext<'_>,
    selection: Option<&Selection>,
) -> Result<UiNotice, Failure> {
    use std::sync::atomic::Ordering;
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-61"))
        } else {
            Ok(())
        }
    };
    check()?;
    let invalid = Failure::Invalid("CC-61");
    let notice = |message: &str| {
        Ok(UiNotice {
            message_key: message.into(),
            retry_command: None,
        })
    };
    let session = match state {
        GuideContext::Snapshot(session) => session,
        GuideContext::Editor { has_media, ready, video, range_mask, whole, first_edit } => {
            return notice(if first_edit {
                if range_mask.is_some() {
                    "Preview selection to check the change. Use Undo in the top bar to reverse it."
                } else {
                    "Use Undo in the top bar to reverse your edit."
                }
            } else if !has_media {
                "Record a demo, import a video or open the sample in a separate project."
            } else if !ready {
                "Choose a video in Media to start editing."
            } else if whole {
                "The whole video is selected. Drag a shorter range to change just one part."
            } else if range_mask == Some(2) {
                "You selected sound. Use Preview selection to listen, or select a video row to try a transition."
            } else if range_mask.is_some_and(|mask| mask & 1 == 0) {
                "You selected a layer. Preview selection to check it, or drag a range on a video row."
            } else if !video {
                "Select a video in Media to try a transition. You can also drag a range to preview the sound."
            } else if range_mask.is_some() {
                "Open Transitions and choose a card to preview it. Choose Apply to timeline, then Preview selection."
            } else {
                "Drag across a moment on a video row, or pause and press F6 to enter a range."
            });
        }
    };
    let Some(project) = session.project.as_ref() else {
        if ctx.project.is_some() || ctx.revision.is_some() || selection.is_some() {
            return Err(invalid);
        }
        return notice("Record a demo or import a video to begin.");
    };
    if ctx
        .project
        .is_some_and(|id| id.to_string() != project.project_id)
        || ctx.revision.is_some_and(|v| v != project.revision.0)
    {
        return Err(invalid);
    }
    let intent = &project.settings.intent;
    if intent.splices.as_ref().map_or(
        project.clips.is_empty() && project.graphics.is_empty() && project.audio.is_empty(),
        Vec::is_empty,
    ) {
        return notice(if project.media.is_empty() {
            "Record a demo or import a video to begin."
        } else {
            "Choose a clip in Media and add it to the timeline."
        });
    }
    // A selection is always explicit. Never expand an invalid selection
    // to the whole video or suggest editing a locked occurrence.
    match selection {
        Some(Selection::Range(r)) => {
            let (a, b) = (r.start, r.end_exclusive);
            if a.ticks < 0
                || i128::from(a.ticks)
                    * i128::from(a.rate.denominator.get())
                    * i128::from(b.rate.numerator.get())
                    >= i128::from(b.ticks)
                        * i128::from(b.rate.denominator.get())
                        * i128::from(a.rate.numerator.get())
            {
                return Err(invalid);
            }
        }
        Some(Selection::Moment(t)) if t.ticks < 0 => return Err(invalid),
        Some(Selection::Clips(ids)) => {
            if ids.is_empty() {
                return Err(invalid);
            }
            let mut selected = std::collections::BTreeSet::new();
            for id in ids {
                check()?;
                if !selected.insert(id.0) {
                    return Err(invalid);
                }
            }
            let mut locked = intent.locked.iter().any(|id| selected.contains(&id.0));
            if let Some(pieces) = &intent.splices {
                for piece in pieces {
                    check()?;
                    if selected.remove(&u128::from(piece.id))
                        && intent.audio_locked
                        && piece.lanes & 2 != 0
                    {
                        locked = true;
                    }
                }
            } else {
                for id in project
                    .clips
                    .iter()
                    .map(|c| c.id)
                    .chain(project.graphics.iter().map(|g| g.id))
                {
                    check()?;
                    selected.remove(&id.0);
                }
            }
            if !selected.is_empty() {
                return Err(invalid);
            }
            if locked {
                return notice("This selection is locked. Choose an unlocked clip to try an edit.");
            }
        }
        _ => {}
    }
    check()?;
    if session.dirty && intent.timeline_inverse.is_some() {
        return notice("Preview the change. Choose Undo to restore your previous edit.");
    }
    notice(match selection {
        None => "Select a moment on the timeline or drag across a range to edit.",
        Some(Selection::Moment(_)) => {
            "Choose Split to divide the clip at this moment. You can undo the split."
        }
        Some(Selection::Range(_)) => {
            "Choose an effect for this range, then use Preview selection to check it."
        }
        Some(Selection::Clips(_)) => {
            "Choose an action for the selected clips, then preview the change."
        }
        Some(Selection::WholeVideo) => {
            "This change affects the whole video. Select a range to edit just one part."
        }
    })
}
