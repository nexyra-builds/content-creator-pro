//! CC-25 · Install the first native shell on all targets
//! Assignment: planning/tickets/CC-25.md
//! Prerequisites: CC-11, CC-12

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-25 · Install the first native shell on all targets
///
/// Run the local development packaging recipes on the staged shell first. Production signature and installer qualification remain separate release gates.
///
/// Nine development containers from one revision have independent installation and offline launch records.
///
/// # Implementation checklist
/// - [ ] `CC-25.01` Collect DEB, RPM, AppImage, EXE, MSI and both DMG and PKG for each Mac architecture in a separate development location. Never promote these shell builds.
/// - [ ] `CC-25.02` Open the native logo window from each installed location without webview or development prerequisites.
/// - [ ] `CC-25.03` Probe a real local file and exercise picker cancellation, self-check and clean shutdown.
/// - [ ] `CC-25.04` Record architecture, revision and screenshots and repeat on refreshed editing builds.
/// - [ ] `CC-25.05` Keep development smoke results distinct from release trust and full acceptance.
///
/// # Required behavior and failure handling
/// Omit one target or substitute the legacy Tauri application and verify checkpoint A stays open. Confirm that a freshly installed native shell probes a file offline on every target.
///
/// # Evidence to close
/// Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.
#[allow(unused_variables)]
pub fn review_first_installations(
    ctx: &TaskContext,
    installers: &[Package],
    installations: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-25")
}
