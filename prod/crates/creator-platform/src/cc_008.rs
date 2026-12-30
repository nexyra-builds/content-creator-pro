//! CC-08 · Create native desktop and worker entry points
//! Assignment: planning/tickets/CC-08.md
//! Prerequisites: CC-01, CC-04

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-08 · Create native desktop and worker entry points
///
/// Introduce a Rust workspace that can package a real editor independently of the legacy Tauri webview.
///
/// An installed native window can show the Nexyra logo, cancel a picker, probe media offline and run self-check.
///
/// # Implementation checklist
/// - [ ] `CC-08.01` Add apps/creator-desktop and workers/creator-render as explicit Cargo packages and register the capture and analysis worker boundaries.
/// - [ ] `CC-08.02` Keep creator-core independent of the UI and platform SDKs.
/// - [ ] `CC-08.03` Use the Iced experiment for native File and chooser actions, leaving the old shell as a comparison harness.
/// - [ ] `CC-08.04` Implement --self-check and report worker availability without a startup library scan.
/// - [ ] `CC-08.05` Review workspace membership and dependencies, commit the lockfile and use explicit package names for release builds.
/// - [ ] `CC-08.06` Use Content Creator Pro by Nexyra in the title, help, publisher attribution, project metadata and packaging. Remove obsolete working names from new artifacts while retaining legacy import support.
///
/// # Required behavior and failure handling
/// Build the native packages on a clean target and open a real clip. Cancel the picker or supply an unreadable path and verify the previous viewer and project survive.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn launch_native_session(
    ctx: &TaskContext,
    project: Option<&Path>,
    workers: &[WorkerKind],
) -> Result<DesktopSession, Failure> {
    use std::sync::atomic::Ordering;

    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-08"));
    }
    // CC-08.03, .06. Stage a verified CC-32 head before publishing a session.
    // Legacy media lists use the desktop importer. Never treat a failed Open
    // as New or send the document path to a media worker.
    let project = project
        .map(|path| {
            creator_storage::cc_032::save_transactional_snapshot(ctx, ProjectCommand::Open, path)
                .map(|update| update.project)
                .map_err(|error| match error {
                    Failure::Cancelled(_) => Failure::Cancelled("CC-08"),
                    Failure::Invalid(_) => Failure::Invalid("CC-08"),
                    Failure::Unavailable(_) => Failure::Unavailable("CC-08"),
                    other => other,
                })
        })
        .transpose()?;

    // CC-08.01, .04. This synchronous diagnostic belongs on the desktop's
    // blocking executor. Resolve only the requested siblings via CC-04.
    // Do not scan a media library, open devices or infer processing support
    // from a file's presence. No diagnostic receives a media grant.
    let mut reports = Vec::with_capacity(workers.len());
    for &worker in workers {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-08"));
        }
        let stage = match worker {
            WorkerKind::Capture => Stage::Capture,
            WorkerKind::Render => Stage::Compose,
            WorkerKind::Analysis | WorkerKind::Mlx => Stage::SceneAnalysis,
            WorkerKind::Animation => Stage::Animate,
        };
        // A cold Snap render check must decompress and hash both bundled
        // media executables before probing them. Only that diagnostic gets
        // a larger shared deadline. All integrity and codec gates still apply.
        let cold_snap = cfg!(target_os = "linux")
            && matches!(worker, WorkerKind::Render)
            && std::env::var_os("SNAP_NAME").is_some_and(|name| name == "nexyra");
        let deadline = SystemTime::now()
            .checked_add(Duration::from_secs(if cold_snap { 45 } else { 8 }))
            .ok_or(Failure::Unavailable("CC-08"))?;
        let request = WorkerRequest {
            class: WorkClass::Visible,
            demand: ResourceBudget {
                threads: 1,
                ..ResourceBudget::default()
            },
            generation: 1,
            version: creator_ipc::PROTOCOL_VERSION,
            worker,
            job: JobHandle {
                project_id: project.as_ref().map_or_else(
                    || {
                        ctx.project.map_or_else(
                            || format!("desktop-{}", std::process::id()),
                            |id| id.to_string(),
                        )
                    },
                    |document| document.project_id.clone(),
                ),
                revision: project.as_ref().map_or_else(
                    || Revision(ctx.revision.unwrap_or_default()),
                    |document| document.revision,
                ),
                job_id: ctx
                    .job
                    .map_or_else(|| format!("self-check-{worker:?}"), |id| id.to_string()),
            },
            deadline,
            stage,
        };
        let lease = Lease {
            job: request.job.clone(),
            owner: format!("{worker:?}"),
            generation: request.generation,
            expires: deadline,
        };
        match super::cc_004::supervise_worker(ctx, &request, &lease) {
            Ok(report) => reports.push(report),
            Err(Failure::Cancelled(_)) => return Err(Failure::Cancelled("CC-08")),
            // MLX is outside the required payload. An absent helper has no
            // binary fingerprint or readiness report to publish.
            Err(Failure::Unavailable(_)) if matches!(worker, WorkerKind::Mlx) => continue,
            Err(Failure::Unavailable(_)) => return Err(Failure::Unavailable("CC-08")),
            Err(Failure::Invalid(_)) => return Err(Failure::Invalid("CC-08")),
            Err(error) => return Err(error),
        }
    }
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-08"));
    }

    // CC-08.02–03. The headless viewport is a fallback. Native window events
    // supply the monitor's logical dimensions outside the project.
    Ok(DesktopSession {
        project,
        dirty: false,
        workers: reports,
        view: ViewState {
            viewport: Rect {
                origin: Point { x: 0.0, y: 0.0 },
                width: 1440.0,
                height: 900.0,
            },
            pan: Point { x: 0.0, y: 0.0 },
            zoom: 1.0,
            transport: None,
            presenter_notes: None,
        },
    })
}
