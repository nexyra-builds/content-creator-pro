//! CC-141 · Integrate local Metal transcription independently of MLX
//! Assignment: planning/tickets/CC-141.md
//! Prerequisites: CC-107, CC-133, CC-134, CC-135

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-141 · Integrate local Metal transcription independently of MLX
///
/// Add a qualified whisper.cpp Metal worker while retaining standalone CPU speech recognition.
///
/// Speech recognition works on supported Apple hardware even if the optional MLX runtime is absent.
///
/// # Implementation checklist
/// - [ ] `CC-141.01` Probe the actual Metal inference worker with locally verified model files.
/// - [ ] `CC-141.02` Align returned words to original timestamps and preserve source language.
/// - [ ] `CC-141.03` Measure warm-up, memory and end-to-end throughput.
/// - [ ] `CC-141.04` Release compute resources on cancel and report fallback accurately.
/// - [ ] `CC-141.05` Keep the Intel and unsupported-device path free of mandatory GPU dependencies.
///
/// # Required behavior and failure handling
/// Transcribe an offline labeled narration on Apple silicon with MLX removed. Force an unavailable Metal device and verify one CPU fallback with no online request.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
#[allow(unused_variables)]
pub fn transcribe_metal_speech(
    ctx: &TaskContext,
    model: &ModelPack,
    audio: &AudioTrack,
    language: Option<&str>,
) -> Result<Transcript, Failure> {
    ctx.pending("CC-141")
}
