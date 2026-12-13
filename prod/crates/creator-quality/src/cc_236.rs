//! CC-236 · Verify PROD-02 — Common preview/export rendering and audio behavior
//! Assignment: planning/tickets/CC-236.md
//! Prerequisites: CC-04, CC-07, CC-37, CC-38, CC-39, CC-40, CC-41, CC-42, CC-43, CC-52, CC-119, CC-121, CC-138, CC-214, CC-215, CC-216, CC-221

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-236 · Verify PROD-02 — Common preview/export rendering and audio behavior
///
/// Baseline (Partial). Browser preview and an FFmpeg exporter exist. Representative CPU export graphs have real integration evidence.  Gap to close. Separate renderers disagree on text/subtitle appearance and audio processing. Preview gain stops at 100%. Ducking/limiting are export-only. Export ducking includes non-music audio rather than an explicit selected-narration-only policy. Some exportable formats cannot play in the system webview. Complete viewer navigation and bounded selection playback are unimplemented.
///
/// Preview and export the same edited ranges with matching timing, framing, typography, captions, alpha and audible mix behavior across supported formats/backends. Use declared visual/audio tolerances rather than claiming every encoder produces identical pixels.
///
/// # Implementation checklist
/// - [ ] `CC-236.01` Capture the same plan at the preview and export boundaries, then compare frames and pre-encode PCM.
/// - [ ] `CC-236.02` Preview and export the same edited ranges with matching timing, framing, typography, captions, alpha and audible mix behavior across supported formats/backends.
/// - [ ] `CC-236.03` Use declared visual/audio tolerances rather than claiming every encoder produces identical pixels.
/// - [ ] `CC-236.04` Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
/// - [ ] `CC-236.05` Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.
///
/// # Required behavior and failure handling
/// Exercise the linked implementation tests on the same installed candidate. Capture the same plan at the preview and export boundaries, then compare frames and pre-encode PCM. Repeat after a restart. Omit a required proof and verify that release qualification fails.
///
/// # Evidence to close
/// Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.
#[allow(unused_variables)]
pub fn review_compositor_evidence(
    ctx: &TaskContext,
    profiles: &[DeliveryProfile],
    evidence: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-236")
}
