//! CC-99 · Ship editable broadcast groups and callout templates
//! Assignment: planning/tickets/CC-99.md
//! Prerequisites: CC-96, CC-97

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-99 · Ship editable broadcast groups and callout templates
///
/// The reference graphics should be usable offline with the user's own wording and media.
///
/// A single click adds an editable group that can be dragged, restyled and saved for reuse.
///
/// # Implementation checklist
/// - [ ] `CC-99.01` Use Templates, Create and My graphics in the existing asset panel with a route to custom animation.
/// - [ ] `CC-99.02` Provide original lower third, headline, topic ribbon, Up next card, corner mark and split comparison.
/// - [ ] `CC-99.03` Expose headline accent strip, logo slot, padding, thumbnail, divider, crop, border, title and reveal properties as applicable.
/// - [ ] `CC-99.04` Support editable arrows, rings, steps, connectors, labels, shapes, highlighters, underlines and metric/result cards.
/// - [ ] `CC-99.05` Group native text, shapes and media under one timeline object with editable children.
/// - [ ] `CC-99.06` Wrap long text and warn about unresolved overflow without silent truncation.
///
/// # Required behavior and failure handling
/// Add a headline with a long name and emoji, reposition and animate it, then switch to portrait. Verify editable children, reversible reflow and no cropped text or missing media disguised as ready.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn instantiate_graphic_group(
    ctx: &TaskContext,
    template: &FileRecord,
    selection: &Selection,
    label: &str,
) -> Result<EditPlan, Failure> {
    ctx.pending("CC-99")
}
