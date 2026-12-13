//! CC-100 · Create title cards, endings and exportable chapters
//! Assignment: planning/tickets/CC-100.md
//! Prerequisites: CC-86, CC-99

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-100 · Create title cards, endings and exportable chapters
///
/// Creators need reusable openings, results and endings with chapter navigation tied to the actual edit.
///
/// Reordered or retimed presentations produce the intended cards and chapter timestamps.
///
/// # Implementation checklist
/// - [ ] `CC-100.01` Create editable intro, end, chapter and before/after result groups.
/// - [ ] `CC-100.02` Distinguish duration-changing cards from graphics placed above existing picture.
/// - [ ] `CC-100.03` Store chapter names and source-linked or fixed positions.
/// - [ ] `CC-100.04` Recompute and order chapter markers after cuts, insertion and layout changes.
/// - [ ] `CC-100.05` Export a readable chapter list and supported metadata without forced branding.
///
/// # Required behavior and failure handling
/// Insert a title before chapter two, remove its neighboring clip and reopen. Verify expected chapter time updates and flag any missing anchor rather than writing a false timestamp.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn plan_cards_and_chapters(
    ctx: &TaskContext,
    snapshot: &ProjectSnapshot,
    chapters: &[Chapter],
    opening: Option<&Overlay>,
    ending: Option<&Overlay>,
) -> Result<EditPlan, Failure> {
    ctx.pending("CC-100")
}
