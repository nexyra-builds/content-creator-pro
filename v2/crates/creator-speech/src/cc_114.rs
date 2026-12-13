//! CC-114 · Qualify iTT and CEA-608 separately by output profile
//! Assignment: planning/tickets/CC-114.md
//! Prerequisites: CC-113

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-114 · Qualify iTT and CEA-608 separately by output profile
///
/// Professional caption formats have container, timing and representation constraints that ordinary text exports cannot prove.
///
/// Users see precisely which caption combinations are supported and what will be lost.
///
/// # Implementation checklist
/// - [ ] `CC-114.01` Document qualified import and output containers for each family.
/// - [ ] `CC-114.02` Validate actual encoding, character repertoire, line structure and presentation rules.
/// - [ ] `CC-114.03` Surface unsupported features and conversion losses before export.
/// - [ ] `CC-114.04` Provide explicit conversion or cancellation where possible.
/// - [ ] `CC-114.05` Test generated outputs with independent validators and players.
///
/// # Required behavior and failure handling
/// Run valid and unrepresentable caption examples against each declared profile. Reject unsupported combinations without overwriting the previous file.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn review_broadcast_captions(
    ctx: &TaskContext,
    track: &SubtitleTrack,
    destination: &DeliveryProfile,
    evidence: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-114")
}
