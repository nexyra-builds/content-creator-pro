//! CC-250 · Verify PROD-16 — Offline speech recognition and model lifecycle
//! Assignment: planning/tickets/CC-250.md
//! Prerequisites: CC-106, CC-107, CC-108, CC-139, CC-141, CC-145, CC-184, CC-222, CC-228

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-250 · Verify PROD-16 — Offline speech recognition and model lifecycle
///
/// Baseline (Missing). No speech worker or model inference is connected.  Gap to close. Whisper CPU/CUDA/Metal/MLX execution, language detection/selection, narration-source selection, word alignment and model download/hash/license/cache/offline-import/delete workflows are missing.
///
/// Install or import a model, disconnect the network, transcribe the intended source and produce usable timed words. Cancel/resume safely, handle model errors and keep CPU operation available without requiring a cloud account.
///
/// # Implementation checklist
/// - [ ] `CC-250.01` Verify a local model pack and run transcription offline after removal and reinstallation.
/// - [ ] `CC-250.02` Install or import a model, disconnect the network, transcribe the intended source and produce usable timed words.
/// - [ ] `CC-250.03` Cancel/resume safely, handle model errors and keep CPU operation available without requiring a cloud account.
/// - [ ] `CC-250.04` Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
/// - [ ] `CC-250.05` Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.
///
/// # Required behavior and failure handling
/// Exercise the linked implementation tests on the same installed candidate. Verify a local model pack and run transcription offline after removal and reinstallation. Repeat after a restart. Omit a required proof and verify that release qualification fails.
///
/// # Evidence to close
/// Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.
#[allow(unused_variables)]
pub fn review_offline_asr(
    ctx: &TaskContext,
    models: &[ModelPack],
    evidence: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-250")
}
