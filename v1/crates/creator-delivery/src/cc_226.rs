//! CC-226 · Restrict optional rendering to trusted workers
//! Assignment: planning/tickets/CC-226.md
//! Prerequisites: CC-224

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-226 · Restrict optional rendering to trusted workers
///
/// Allow opt-in remote execution only where the selected job and its dependencies can be rendered reproducibly.
///
/// Remote output agrees with local output and local-only mode never delegates a job.
///
/// # Implementation checklist
/// - [ ] `CC-226.01` Require explicit authorization, authenticated transport and per-worker capability checks.
/// - [ ] `CC-226.02` Send only granted assets and verify source, engine, effect, font and model digests.
/// - [ ] `CC-226.03` Compare measured transfer and compute costs before scheduling distributed work.
/// - [ ] `CC-226.04` Keep stateful effects local until overlap, warm-up and boundary tests pass.
/// - [ ] `CC-226.05` Verify signed result digests and output equivalence before promotion.
/// - [ ] `CC-226.06` Recover from worker loss locally without duplicate delivery.
///
/// # Required behavior and failure handling
/// Disconnect a worker and submit an expired, unsigned or altered result. Reject it and preserve good files. In local-only mode verify no remote job or asset transfer occurs.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn authorize_render_node(
    ctx: &TaskContext,
    node: &WorkerReport,
    request: &WorkerRequest,
    trusted: &[SignerRef],
) -> Result<Lease, Failure> {
    ctx.pending("CC-226")
}
