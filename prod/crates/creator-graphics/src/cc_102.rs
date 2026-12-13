//! CC-102 · Preserve independent aspect-ratio variants
//! Assignment: planning/tickets/CC-102.md
//! Prerequisites: CC-101

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-102 · Preserve independent aspect-ratio variants
///
/// One landscape recording needs multiple destination-specific layouts without overwriting earlier choices.
///
/// The user switches between source, landscape, portrait and square layouts with editable framing per version.
///
/// # Implementation checklist
/// - [ ] `CC-102.01` Support source, 16:9, 9:16, 1:1, 4:5, 4:3 and supported custom shapes.
/// - [ ] `CC-102.02` Duplicate a layout without duplicating source footage.
/// - [ ] `CC-102.03` Retain each variant's crop, framing, camera, graphics and caption positions.
/// - [ ] `CC-102.04` Recompute safe areas and offer reversible reflow while preserving manual pins.
/// - [ ] `CC-102.05` Keep proxy quality and viewport size independent of final dimensions.
///
/// # Required behavior and failure handling
/// Create portrait and square copies, change a crop in one and reopen all versions. Confirm the original is intact and ambiguous cropping prompts review.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn derive_aspect_variant(
    ctx: &TaskContext,
    snapshot: &ProjectSnapshot,
    aspect: Rate,
    crop: Rect,
) -> Result<LayoutVariant, Failure> {
    ctx.pending("CC-102")
}
