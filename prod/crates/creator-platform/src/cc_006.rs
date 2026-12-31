//! CC-06 · Enforce free local operation without artificial quotas
//! Assignment: planning/tickets/CC-06.md
//! Prerequisites: CC-01, CC-02

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-06. Reuse measurements from the worker that owns the resource.
/// No synthetic hardware probes for local or storage-only operations.
pub enum LocalRequirement<'a> {
    Local,
    Routes(&'a mut dyn Iterator<Item = &'a Capability>),
    Storage { available: std::io::Result<u64>, required: u64 },
}

/// CC-06 · Enforce free local operation without artificial quotas
///
/// Maintain the existing free application policy as a regression contract across every included tool and package.
///
/// A user can install, record, edit and export at all supported settings without a seat, trial or online entitlement.
///
/// # Implementation checklist
/// - [ ] `CC-06.01` Keep login, billing, credits and activation out of ordinary workflows.
/// - [ ] `CC-06.02` Verify access to every included effect, background, pointer and caption style.
/// - [ ] `CC-06.03` Remove arbitrary count, quality, history and duration guards across media, projects, tracks, layers, camera insets, jobs and installations.
/// - [ ] `CC-06.04` Expose genuine device, memory, storage and codec failures with recovery options.
/// - [ ] `CC-06.05` Keep telemetry disabled by default and diagnostics separate from media upload.
/// - [ ] `CC-06.06` Check recording, project, asset, layer, track, history, model run and export counts for hard stops.
/// - [ ] `CC-06.07` Test custom values beyond beginner controls.
/// - [ ] `CC-06.08` Queue work within measured device and disk limits without discarding pending operations.
/// - [ ] `CC-06.09` Distinguish actual capacity or format errors from license decisions.
/// - [ ] `CC-06.10` Keep source, build recipes and third-party notices accessible.
///
/// # Required behavior and failure handling
/// Run offline above starter presets with many layers and queued jobs. Simulate disk exhaustion and confirm a recoverable warning preserves data instead of opening a payment or activation prompt. Run offline past every old demonstration count and 40 undo operations. Inject disk pressure and prove recoverable warning with no paywall.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn evaluate_local_access(
    ctx: &TaskContext,
    operation: &str,
    requirement: LocalRequirement<'_>,
) -> Result<AccessDecision, Failure> {
    use std::sync::atomic::Ordering;

    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-06"));
    }
    if operation.trim().is_empty() {
        return Err(Failure::Invalid("CC-06"));
    }

    // CC-06.01–03, .05–07, .10. The operation names a local action, never
    // an entitlement. A local action without hardware requirements (such as
    // reading notices or choosing a title style) needs no device probe.
    let capabilities = match requirement {
        LocalRequirement::Local => return Ok(AccessDecision::Available),
        LocalRequirement::Routes(routes) => routes,
        LocalRequirement::Storage { available, required } => {
            use std::io::ErrorKind;
            return Ok(match available {
                Ok(bytes) if bytes >= required => AccessDecision::Available,
                Ok(bytes) => AccessDecision::Deferred(format!(
                    "{operation} needs {} more MiB. Free space or choose another folder.",
                    (required - bytes).div_ceil(1 << 20)
                )),
                Err(error) => match error.kind() {
                    ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem =>
                        AccessDecision::NeedsPermission(format!(
                            "{operation} needs write access. Choose a writable folder or grant access and retry."
                        )),
                    ErrorKind::StorageFull | ErrorKind::QuotaExceeded =>
                        AccessDecision::Deferred(format!(
                            "{operation} needs more disk space. Free space or choose another folder."
                        )),
                    _ => AccessDecision::Unavailable(format!(
                        "{operation} cannot access storage. Reconnect the drive or choose another folder."
                    )),
                },
            });
        }
    };

    // CC-06.04, .08–09. Inspect the alternatives supplied for this operation.
    // A failed optional accelerator must not hide an available CPU path.
    // No access decision consumes a queued job or changes its requested quality.
    // Validate the complete list before returning the first available
    // route. A successful probe for another stage or format cannot grant
    // this operation, even when it appears before the applicable failure.
    let Some(scope) = capabilities.next() else {
        return Err(Failure::Invalid("CC-06"));
    };
    let mut available = false;
    let mut pressure = false;
    let mut busy = false;
    let mut untested = false;
    let mut cpu_present = false;
    let mut failure = None;
    let mut unavailable = None;
    for candidate in std::iter::once(scope).chain(capabilities) {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-06"));
        }
        if candidate.stage != scope.stage
            || candidate.profile != scope.profile
            || (matches!(candidate.status, ProbeStatus::Verified(_) | ProbeStatus::Measured)
                && (candidate.adapter.trim().is_empty() || candidate.median_ns == Some(0)))
            || (matches!(candidate.status, ProbeStatus::Measured) && candidate.median_ns.is_none())
        {
            return Err(Failure::Invalid("CC-06"));
        }
        cpu_present |= candidate.backend == Backend::Cpu;
        match &candidate.status {
            ProbeStatus::Verified(_) | ProbeStatus::Measured if candidate.headroom_ok => {
                available = true;
            }
            ProbeStatus::Verified(_) | ProbeStatus::Measured => pressure = true,
            ProbeStatus::Busy => busy = true,
            ProbeStatus::Untested => untested = true,
            ProbeStatus::Failed(reason) => {
                failure.get_or_insert((candidate, reason));
            }
            ProbeStatus::Unavailable(reason) => {
                unavailable.get_or_insert((candidate, reason));
            }
        }
    }

    if available {
        return Ok(AccessDecision::Available);
    }
    // Prefer recovery on an existing route to a permanent device warning.
    if pressure {
        return Ok(AccessDecision::Deferred(
            "Insufficient resources. Free memory or storage and retry when capacity returns."
                .into(),
        ));
    }
    if busy {
        return Ok(AccessDecision::Deferred(
            "Processing resources are busy. Retry when the current work finishes.".into(),
        ));
    }
    if untested && failure.is_none() && unavailable.is_none() {
        return Ok(AccessDecision::Unavailable(
            "Processing support is unconfirmed. Detect available devices and retry.".into(),
        ));
    }
    let (candidate, reason) = failure.or(unavailable).ok_or(Failure::Invalid("CC-06"))?;
    let detail = format!(
        "{:?} on {} ({}) — {}",
        candidate.stage, candidate.adapter, candidate.profile.codec, reason
    );
    if failure.is_none() && !cpu_present && !untested {
        return Ok(AccessDecision::NeedsDevice(format!(
            "{detail}. Select an available device or a supported CPU path."
        )));
    }
    Ok(AccessDecision::Unavailable(format!(
        "{detail}. Check the device and media format, then retry."
    )))
}
