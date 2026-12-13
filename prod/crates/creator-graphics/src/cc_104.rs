//! CC-104 · Layer multiple imported video insets with explicit sound
//! Assignment: planning/tickets/CC-104.md
//! Prerequisites: CC-85, CC-103

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-104 · Layer multiple imported video insets with explicit sound
///
/// An inserted demonstration video rarely shares the original recording clock.
///
/// Users can place and time additional comparisons without affecting main narration.
///
/// # Implementation checklist
/// - [ ] `CC-104.01` Choose actual imported video sources from the PiP action.
/// - [ ] `CC-104.02` Specify independent offset, source trim, visible duration and shape.
/// - [ ] `CC-104.03` Retain primary narration by default with opt-in inset sound.
/// - [ ] `CC-104.04` Support multiple insets and side-by-side demonstrations with explicit layer order.
/// - [ ] `CC-104.05` Explain real resource limitations and use proxies without an application count quota.
///
/// # Required behavior and failure handling
/// Add two clips of different lengths with speech. Verify only selected audio plays, and a missing inset offers relink without shifting the other clip or the voice.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn add_video_insets(
    ctx: &TaskContext,
    selection: &Selection,
    layers: &[Inset],
) -> Result<EditPlan, Failure> {
    ctx.pending("CC-104")
}
