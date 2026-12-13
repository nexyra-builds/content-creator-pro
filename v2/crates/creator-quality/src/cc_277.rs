//! CC-277 · Verify PROD-43 — FCPXML/OTIO editorial interchange
//! Assignment: planning/tickets/CC-277.md
//! Prerequisites: CC-201, CC-202, CC-203

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-277 · Verify PROD-43 — FCPXML/OTIO editorial interchange
///
/// Baseline (Missing). Current project exchange is the app’s own JSON.  Gap to close. Versioned FCPXML/OTIO adapters, a qualified FCPXML 1.15 subset, round-trip tests and loss/bake reports are absent.
///
/// Exchange a declared supported edit subset, verify source/timing/layout metadata and expose unsupported effects or fonts explicitly. Arbitrary lossless native-project interchange must not be inferred from XML parsing.
///
/// # Implementation checklist
/// - [ ] `CC-277.01` Run FCPXML and OTIO through independent consumers, compare the edit and review the loss report.
/// - [ ] `CC-277.02` Exchange a declared supported edit subset, verify source/timing/layout metadata and expose unsupported effects or fonts explicitly.
/// - [ ] `CC-277.03` Arbitrary lossless native-project interchange must not be inferred from XML parsing.
/// - [ ] `CC-277.04` Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
/// - [ ] `CC-277.05` Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.
///
/// # Required behavior and failure handling
/// Exercise the linked implementation tests on the same installed candidate. Run FCPXML and OTIO through independent consumers, compare the edit and review the loss report. Repeat after a restart. Omit a required proof and verify that release qualification fails.
///
/// # Evidence to close
/// Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.
#[allow(unused_variables)]
pub fn review_interchange_losses(
    ctx: &TaskContext,
    roundtrips: &[InterchangeReport],
    evidence: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-277")
}
