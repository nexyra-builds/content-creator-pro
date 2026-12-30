//! CC-54 · Surface asynchronous jobs and recoverable UI errors
//! Assignment: planning/tickets/CC-54.md
//! Prerequisites: CC-34, CC-49

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-54 · Surface asynchronous jobs and recoverable UI errors
///
/// Long jobs and missing prerequisites must remain visible without blocking editing or misreporting success.
///
/// Users can inspect, cancel and recover work while editing elsewhere.
///
/// # Implementation checklist
/// - [ ] `CC-54.01` Model idle, hover, pressed, focus, selected, busy and unavailable control states.
/// - [ ] `CC-54.02` Explain unavailable actions and preserve readable labels during work.
/// - [ ] `CC-54.03` Show a compact tray for capture finalization, proxy, transcription and export jobs with progress and cancellation.
/// - [ ] `CC-54.04` Bind each result to the originating project and revision.
/// - [ ] `CC-54.05` Keep save errors persistent with retry and recovery while successful saves remain quiet.
/// - [ ] `CC-54.06` Mark pending suggestions with dashed boundaries and selected, locked or muted tracks with non-color indicators.
///
/// # Required behavior and failure handling
/// Cancel an in-progress export and open another project while analysis finishes. Ensure no stale result or false completion enters the new project.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn summarize_background_jobs(
    ctx: &TaskContext,
    jobs: &[JobProgress],
) -> Result<Vec<UiNotice>, Failure> {
    use std::sync::atomic::Ordering;
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-54"));
        }
        Ok(())
    };
    check()?;
    // The feed can contain several updates per worker. Keep the last one
    // in its original tray slot. Never read a file to estimate progress.
    let project = ctx.project.map(|id| id.to_string());
    let job = ctx.job.map(|id| id.to_string());
    let mut slots = std::collections::BTreeMap::new();
    let mut notices: Vec<UiNotice> = Vec::new();
    for progress in jobs {
        check()?;
        let handle = match progress {
            JobProgress::Queued(h)
            | JobProgress::Running(h, ..)
            | JobProgress::Failed(h, _)
            | JobProgress::Cancelled(h)
            | JobProgress::Finished(h, _) => h,
        };
        if project.as_ref().is_some_and(|id| id != &handle.project_id)
            || ctx.revision.is_some_and(|r| r != handle.revision.0)
            || job.as_ref().is_some_and(|id| id != &handle.job_id)
        {
            continue;
        }
        if handle.job_id.trim().is_empty() || handle.project_id.trim().is_empty() {
            return Err(Failure::Invalid("CC-54"));
        }
        let key = (&handle.project_id, handle.revision.0, &handle.job_id);
        let slot = *slots.entry(key).or_insert(notices.len());
        // Reaching the last byte is not a commit. Only the worker's
        // terminal event can report completion. A retry is a request to
        // revalidate the inputs, never an instruction to publish output.
        if let Some(last) = notices.get(slot) {
            // Terminal decisions belong to this job identity. A late
            // progress or success message cannot undo cancellation.
            if matches!(
                last.message_key.as_str(),
                "job.finished" | "job.failed" | "job.cancelled"
            ) || matches!(progress, JobProgress::Queued(_))
                || (last.message_key == "job.finalizing"
                    && matches!(progress, JobProgress::Running(..)))
            {
                continue;
            }
        }
        let message_key = match progress {
            JobProgress::Queued(_) => "job.queued",
            JobProgress::Running(_, done, Some(total)) if *total > 0 && done >= total => {
                "job.finalizing"
            }
            JobProgress::Running(_, _, Some(1..)) => "job.progress",
            JobProgress::Running(..) => "job.running",
            JobProgress::Failed(..) => "job.failed",
            JobProgress::Cancelled(_) => "job.cancelled",
            JobProgress::Finished(..) => "job.finished",
        };
        let retry_command = matches!(
            progress,
            JobProgress::Failed(..) | JobProgress::Cancelled(_)
        )
        .then(|| handle.job_id.clone());
        let notice = UiNotice {
            message_key: message_key.into(),
            retry_command,
        };
        if slot == notices.len() {
            notices.push(notice);
        } else {
            notices[slot] = notice;
        }
    }
    check()?;
    Ok(notices)
}
