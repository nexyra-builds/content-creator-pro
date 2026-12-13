//! CC-47 · Qualify the native Rust UI on every platform
//! Assignment: planning/tickets/CC-47.md
//! Prerequisites: CC-08

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-47 · Qualify the native Rust UI on every platform
///
/// A native window and real media surface must replace the current Tauri webview while preserving the editor interaction model.
///
/// Desktop users launch and edit without a browser runtime on Linux, Windows and both Mac architectures.
///
/// # Implementation checklist
/// - [ ] `CC-47.01` Pin and evaluate a released Iced version with wgpu and tiny-skia.
/// - [ ] `CC-47.02` Mount a live media surface and virtual timeline.
/// - [ ] `CC-47.03` Exercise native file drop, keyboard navigation, IME input and accessibility semantics.
/// - [ ] `CC-47.04` Test an AccessKit bridge if needed and compare alternatives against the same contract if qualification fails.
/// - [ ] `CC-47.05` Keep Rust in charge of application state and worker supervision.
/// - [ ] `CC-47.06` Record toolkit decision and remove browser runtime from the production window.
///
/// # Required behavior and failure handling
/// Launch the installed native shell without web dependencies and force software drawing. Reject the toolkit if input or assistive controls stop working.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn review_native_window_support(
    ctx: &TaskContext,
    platforms: &[Platform],
    observations: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-47")
}
