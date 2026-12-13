//! CC-145 · Offer offline MLX Whisper using verified local models
//! Assignment: planning/tickets/CC-145.md
//! Prerequisites: CC-107, CC-135, CC-143

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-145 · Offer offline MLX Whisper using verified local models
///
/// Add an Apple silicon transcription path with consented installation and explicit runtime selection.
///
/// A user can choose MLX speech recognition without uploading narration or downloading data silently.
///
/// # Implementation checklist
/// - [ ] `CC-145.01` Resolve an installed model by local path and validated model manifest.
/// - [ ] `CC-145.02` Refuse implicit remote model resolution and prompt when the chosen pack is unavailable.
/// - [ ] `CC-145.03` Return words, timing and language through the existing speech boundary.
/// - [ ] `CC-145.04` Compare aligned output on labeled speech without requiring byte-identical wording.
/// - [ ] `CC-145.05` Handle cancellation, helper failure and CPU recovery using a compatible local model with clear user feedback.
///
/// # Required behavior and failure handling
/// On M1 run with networking blocked, then remove the model and crash the helper in separate tests. Verify no network traffic and a local fallback or explicit model-selection prompt.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
#[allow(unused_variables)]
pub fn transcribe_mlx_speech(
    ctx: &TaskContext,
    worker: &WorkerReport,
    model: &ModelPack,
    audio: &AudioTrack,
    language: Option<&str>,
) -> Result<Transcript, Failure> {
    ctx.pending("CC-145")
}
