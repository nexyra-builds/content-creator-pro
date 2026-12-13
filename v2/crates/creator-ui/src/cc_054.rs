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
    ctx.pending("CC-54")
}
