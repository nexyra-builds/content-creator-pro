//! CC-228 · Run the installed offline creator acceptance suite
//! Assignment: planning/tickets/CC-228.md
//! Prerequisites: CC-06, CC-07, CC-25, CC-80, CC-135, CC-192, CC-213, CC-214, CC-215, CC-218, CC-221, CC-227

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-228 · Run the installed offline creator acceptance suite
///
/// Define the common test each final package must run before its operating system can be declared supported.
///
/// Comparable signed evidence follows one complete novice recording from clean installation through removal.
///
/// # Implementation checklist
/// - [ ] `CC-228.01` Start with an empty profile, verify package identity and native architecture, keep harness tools outside the installed environment.
/// - [ ] `CC-228.02` Launch without a model, record real screen, narration and optional live PiP and test permission denial.
/// - [ ] `CC-228.03` Install a verified pack with consent, disconnect networking and exercise polish, a manual correction, sidebar focus, pointer pulse, music and clip insertion.
/// - [ ] `CC-228.04` Move the camera, save, reopen and undo, then run the two timing exercises plus real-motion 1080p60 and UHD60 CPU exports.
/// - [ ] `CC-228.05` Inspect subtitles, original and edited transcripts, audio, overlays and destinations on independent players.
/// - [ ] `CC-228.06` Upgrade from the previous supported version and remove the app while retaining projects.
/// - [ ] `CC-228.07` Record hashes, requested versus actual backends and privacy-safe evidence per artifact.
///
/// # Required behavior and failure handling
/// Run on a physical test desktop and verify both the model-free and offline model workflows. A mocked UI, installed developer FFmpeg, lost edit, duplicate cursor or exposed protected frame cannot satisfy the gate.
///
/// # Evidence to close
/// Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.
#[allow(unused_variables)]
pub fn review_offline_installations(
    ctx: &TaskContext,
    packages: &[Package],
    offline_sessions: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-228")
}
