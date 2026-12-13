//! CC-94 · Suggest useful zooms and resolve a single camera path
//! Assignment: planning/tickets/CC-94.md
//! Prerequisites: CC-92, CC-93

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-94 · Suggest useful zooms and resolve a single camera path
///
/// Generated zooms must avoid click-by-click jumps and conflicting manual moves.
///
/// A presenter can accept, change and rerun focus suggestions without losing approved work.
///
/// # Implementation checklist
/// - [ ] `CC-94.01` Prioritize explicit focus markers and cluster clicks and dwells in space and time.
/// - [ ] `CC-94.02` Suppress incidental scrolling and infer framing strength from target spread.
/// - [ ] `CC-94.03` Merge nearby moves and retain readable holds and wider context.
/// - [ ] `CC-94.04` Apply manual then approved then inferred targets through one camera path.
/// - [ ] `CC-94.05` Preserve rejected suggestions and require explicit consent before replacing manual focus.
/// - [ ] `CC-94.06` Label reviewed visual estimates separately from recorded events.
///
/// # Required behavior and failure handling
/// Run suggestions twice on a recording with several clicks and a manual override. Confirm no multiplied zoom, duplicate path or replaced manual decision after retiming.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn suggest_camera_path(
    ctx: &TaskContext,
    selection: &Selection,
    events: &[PointerSample],
    locked: &[Region],
) -> Result<CameraPath, Failure> {
    ctx.pending("CC-94")
}
