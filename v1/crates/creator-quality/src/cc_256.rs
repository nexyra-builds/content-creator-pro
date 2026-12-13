//! CC-256 · Verify PROD-22 — Importing, splicing and layering videos, images and graphics
//! Assignment: planning/tickets/CC-256.md
//! Prerequisites: CC-84, CC-85, CC-104, CC-156

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-256 · Verify PROD-22 — Importing, splicing and layering videos, images and graphics
///
/// Baseline (Partial). Video imports append to one nonoverlapping primary sequence. Audio imports become independent layers.  Gap to close. Insert-at-selection, replace-picture-keep-narration, multiple video overlays, alpha/blend handling, still-image/SVG/logo import and full drag/drop assembly are missing. A graphics-importer error message does not correspond to an implemented importer.
///
/// Insert or replace a chosen interval and overlay an image/video while retaining intended narration. Verify duration, crop, alpha, source sound, save/reopen and final compositing.
///
/// # Implementation checklist
/// - [ ] `CC-256.01` Insert, replace and overlay the same three seconds, comparing duration and narration.
/// - [ ] `CC-256.02` Insert or replace a chosen interval and overlay an image/video while retaining intended narration.
/// - [ ] `CC-256.03` Verify duration, crop, alpha, source sound, save/reopen and final compositing.
/// - [ ] `CC-256.04` Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
/// - [ ] `CC-256.05` Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.
///
/// # Required behavior and failure handling
/// Exercise the linked implementation tests on the same installed candidate. Insert, replace and overlay the same three seconds, comparing duration and narration. Repeat after a restart. Omit a required proof and verify that release qualification fails.
///
/// # Evidence to close
/// Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.
#[allow(unused_variables)]
pub fn review_splice_and_import(
    ctx: &TaskContext,
    sources: &[MediaSource],
    evidence: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-256")
}
