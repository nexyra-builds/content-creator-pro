//! CC-147 · Build animation authoring in the existing Graphics panel
//! Assignment: planning/tickets/CC-147.md
//! Prerequisites: CC-53, CC-146

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-147 · Build animation authoring in the existing Graphics panel
///
/// A creator must be able to draw custom scenes through source or an optional assistant without leaving the reference layout.
///
/// A user can select a range, type a prompt or edit files manually and see an editable result in the viewer.
///
/// # Implementation checklist
/// - [ ] `CC-147.01` Provide Templates, Create and My graphics.
/// - [ ] `CC-147.02` Expose Describe, Preview, Add to timeline and expandable Code.
/// - [ ] `CC-147.03` Implement file tree, import, scene selection, diagnostics and history.
/// - [ ] `CC-147.04` Keep the last good preview and Stop visible while writing, rendering or checking.
/// - [ ] `CC-147.05` Never import Python during source inspection.
/// - [ ] `CC-147.06` Allow native whole-clip positioning separately from internal edits.
///
/// # Required behavior and failure handling
/// Start with no provider or keys. Import a custom tree, change a file and cancel. Confirm history remains and import caused no execution.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn open_animation_authoring(
    ctx: &TaskContext,
    selection: &Selection,
    source: Option<&AnimationManifest>,
    prompt: Option<&str>,
) -> Result<AnimationDraft, Failure> {
    ctx.pending("CC-147")
}
