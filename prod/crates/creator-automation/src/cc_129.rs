//! CC-129 · Create a reviewable short without altering the original
//! Assignment: planning/tickets/CC-129.md
//! Prerequisites: CC-29, CC-102, CC-105, CC-110, CC-125

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-129 · Create a reviewable short without altering the original
///
/// Extracting a social clip must preserve the speaker's point and avoid unapproved publishing.
///
/// A user receives a portrait or square draft with visible source selections and readable subjects.
///
/// # Implementation checklist
/// - [ ] `CC-129.01` Propose intervals from an explicit purpose, key result and supporting explanation.
/// - [ ] `CC-129.02` Show editable source ranges in context before acceptance.
/// - [ ] `CC-129.03` Retain original media and layout and create an independent draft.
/// - [ ] `CC-129.04` Reposition captions, graphics and camera around the demonstrated control.
/// - [ ] `CC-129.05` Flag ambiguous crops or meaning and forbid fabricated claims.
/// - [ ] `CC-129.06` Regenerate without duplicating an approved draft or automatically posting.
///
/// # Required behavior and failure handling
/// Create a portrait short from a landscape explanation containing a qualification. Preserve the qualification or request review, then reject the draft and verify the original project is unchanged.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn draft_social_short(
    ctx: &TaskContext,
    input: &RecipeInput,
    aspect: Rate,
    candidates: &[TimeSpan],
) -> Result<RecipeDraft, Failure> {
    ctx.pending("CC-129")
}
