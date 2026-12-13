//! CC-107 · Transcribe selected narration with whisper.cpp on CPU
//! Assignment: planning/tickets/CC-107.md
//! Prerequisites: CC-106

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-107 · Transcribe selected narration with whisper.cpp on CPU
///
/// Local recognition must operate on the intended voice and never silently upload audio.
///
/// The user can run, cancel and retry local transcription on CPU with a selected or detected language.
///
/// # Implementation checklist
/// - [ ] `CC-107.01` Package the CPU worker independently of CUDA, Metal and MLX.
/// - [ ] `CC-107.02` Expose a narration source selector and identify mixed-only imports.
/// - [ ] `CC-107.03` Convert a copy to mono 16 kHz and retain sample offsets to original media.
/// - [ ] `CC-107.04` Support chosen language and automatic detection independently of UI locale.
/// - [ ] `CC-107.05` Use cancellable revisioned jobs and preserve prior transcript until verified completion.
/// - [ ] `CC-107.06` Return silence and model-load failures as explicit states.
///
/// # Required behavior and failure handling
/// With networking disabled, select mic over system dialogue and transcribe it. Cancel mid-run and confirm no mixed or partial replacement of existing text.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn transcribe_cpu_narration(
    ctx: &TaskContext,
    audio: &AudioTrack,
    model: &ModelPack,
    language: Option<&str>,
) -> Result<Transcript, Failure> {
    ctx.pending("CC-107")
}
