//! CC-108 · Align words across chunk boundaries and retain uncertainty
//! Assignment: planning/tickets/CC-108.md
//! Prerequisites: CC-107

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-108 · Align words across chunk boundaries and retain uncertainty
///
/// Analysis chunks can duplicate words or lose the timing needed for edits.
///
/// Each source word carries an immutable identity and a traceable location in original audio.
///
/// # Implementation checklist
/// - [ ] `CC-108.01` Chunk long speech with overlapping context.
/// - [ ] `CC-108.02` Resolve duplicate overlaps by word and time alignment while preserving deliberate repetitions.
/// - [ ] `CC-108.03` Store source and word IDs, estimated bounds, language and confidence with speakers only where known.
/// - [ ] `CC-108.04` Express alignment in original sample time and map it to clip instances.
/// - [ ] `CC-108.05` Surface low confidence and offer manual repair.
/// - [ ] `CC-108.06` Qualify proper names, accents, acronyms and technical terms.
///
/// # Required behavior and failure handling
/// Place a repeated name at a chunk boundary and a code term after silence. Verify real repetitions persist, spurious overlaps disappear and uncertain times stay reviewable.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn stitch_recognition_chunks(
    ctx: &TaskContext,
    source: &MediaSource,
    chunks: &[Transcript],
) -> Result<Transcript, Failure> {
    ctx.pending("CC-108")
}
