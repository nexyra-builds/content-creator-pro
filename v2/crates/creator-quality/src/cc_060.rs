//! CC-60 · Create deterministic upright visual regression checks
//! Assignment: planning/tickets/CC-60.md
//! Prerequisites: CC-49, CC-50, CC-51, CC-53, CC-58

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-60 · Create deterministic upright visual regression checks
///
/// Tilted screenshots require aligned reference regions and explicit comparison conditions.
///
/// A new native build can be compared consistently at both approved desktop sizes.
///
/// # Implementation checklist
/// - [ ] `CC-60.01` Capture 1440×900 and 1920×1080 with fixed scale, Tools tab, settled motion, no hover and deterministic playhead.
/// - [ ] `CC-60.02` Exercise both logo-only and explicitly loaded owned test footage.
/// - [ ] `CC-60.03` Compare header, rail, asset cards, viewer rim, inspector, timeline, gradients and borders separately.
/// - [ ] `CC-60.04` Record deviations and approve upright baselines before applying proposed 2 logical px edge tolerance.
/// - [ ] `CC-60.05` Repeat at 1024 px, compact drawers, 200% scaling and forced software rendering.
///
/// # Required behavior and failure handling
/// Shift a major panel beyond the proposed tolerance and confirm the review reports it. Exclude surrounding chat chrome and never substitute sample art into the default viewer.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn review_visual_baselines(
    ctx: &TaskContext,
    layout: &WorkspaceLayout,
    captures: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-60")
}
