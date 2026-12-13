//! CC-50 · Restore the brand-only viewer and safe New Video flow
//! Assignment: planning/tickets/CC-50.md
//! Prerequisites: CC-33, CC-49

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-50 · Restore the brand-only viewer and safe New Video flow
///
/// Opening or clearing a project must never fabricate footage or discard unsaved changes silently.
///
/// # Intended outcome
/// An empty project displays the approved Nexyra logo, clean timeline and usable Record and Import actions.
///
/// # Implementation checklist
/// - [ ] `CC-50.01` Show the approved logo outside the composition only when no video is loaded.
/// - [ ] `CC-50.02` Remove sample artwork, dummy clips and simulated camera frames.
/// - [ ] `CC-50.03` Bind File actions for New Video, Open, Save and Import.
/// - [ ] `CC-50.04` Prompt Save, Discard or Cancel before abandoning dirty edits.
/// - [ ] `CC-50.05` Stage replacements until import or required save succeeds.
/// - [ ] `CC-50.06` Reset playback, selection and transient project state only after success.
///
/// # Required behavior and failure handling
/// Test fresh launch, dirty New Video, cancelled picker, save failure and invalid import. Confirm the previous project survives failures and a real export contains no automatic branding.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn stage_new_video(
    ctx: &TaskContext,
    session: &DesktopSession,
    choice: UnsavedChoice,
) -> Result<DesktopSession, Failure> {
    use std::sync::atomic::Ordering;

    // CC-50.04–05. Keep the borrowed session intact until the caller can
    // install a replacement. A save request alone never authorizes a reset.
    if ctx.cancelled.load(Ordering::Acquire) || matches!(choice, UnsavedChoice::Cancel) {
        return Err(Failure::Cancelled("CC-50"));
    }
    // CC-50.04. A delayed decision for another project or revision must
    // never authorize discarding the current session, even on Discard.
    if ctx.project.is_some_and(|id| {
        session
            .project
            .as_ref()
            .is_none_or(|p| p.project_id != id.to_string())
    }) || ctx.revision.is_some_and(|revision| {
        session
            .project
            .as_ref()
            .is_none_or(|p| p.revision.0 != revision)
    }) {
        return Err(Failure::Invalid("CC-50"));
    }
    if session.dirty
        && let UnsavedChoice::Save(path) = choice
    {
        let project = session.project.as_ref().ok_or(Failure::Invalid("CC-50"))?;
        let saved = creator_storage::cc_032::save_transactional_snapshot(
            ctx,
            ProjectCommand::Save(project),
            &path,
        )?;
        if saved.maintenance_pending {
            return Err(Failure::Unavailable("CC-50"));
        }
    }

    // CC-50.06. Preserve window geometry and worker availability. Neither
    // belongs to the project being cleared.
    let mut workers = Vec::with_capacity(session.workers.len());
    for worker in &session.workers {
        let mut capabilities = Vec::with_capacity(worker.capabilities.len());
        for capability in &worker.capabilities {
            capabilities.push(Capability {
                median_ns: capability.median_ns,
                headroom_ok: capability.headroom_ok,
                adapter: capability.adapter.clone(),
                stage: capability.stage,
                backend: capability.backend.clone(),
                profile: capability.profile.clone(),
                status: match &capability.status {
                    ProbeStatus::Untested => ProbeStatus::Untested,
                    ProbeStatus::Verified(digest) => ProbeStatus::Verified(*digest),
                    ProbeStatus::Measured => ProbeStatus::Measured,
                    ProbeStatus::Busy => ProbeStatus::Busy,
                    ProbeStatus::Unavailable(reason) => ProbeStatus::Unavailable(reason.clone()),
                    ProbeStatus::Failed(reason) => ProbeStatus::Failed(reason.clone()),
                },
            });
        }
        workers.push(WorkerReport {
            version: worker.version,
            worker: worker.worker,
            binary: worker.binary,
            ready: worker.ready,
            capabilities,
        });
    }
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-50"));
    }
    // CC-50.01–02. No placeholder project, clip, frame or graphic. Only
    // the desktop viewer draws the horizontal Nexyra product SVG.
    let viewport = &session.view.viewport;
    Ok(DesktopSession {
        project: None,
        dirty: false,
        workers,
        view: ViewState {
            viewport: Rect {
                origin: Point {
                    x: viewport.origin.x,
                    y: viewport.origin.y,
                },
                width: viewport.width,
                height: viewport.height,
            },
            pan: Point { x: 0.0, y: 0.0 },
            zoom: 1.0,
            transport: None,
            presenter_notes: None,
        },
    })
}
