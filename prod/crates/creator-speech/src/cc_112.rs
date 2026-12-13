//! CC-112 · Provide eight editable offline caption styles
//! Assignment: planning/tickets/CC-112.md
//! Prerequisites: CC-105, CC-109

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-112 · Provide eight editable offline caption styles
///
/// The same source words must support plain subtitles and word-aware visual treatment.
///
/// Users can change the visual style and placement for one caption or the full track without changing the words.
///
/// # Implementation checklist
/// - [ ] `CC-112.01` Ship Plain, Dark plate, High contrast, Minimal, Large social, Phrase emphasis, Word highlight and Karaoke.
/// - [ ] `CC-112.02` Expose editable fonts, size, contrast, placement and emphasis timing.
/// - [ ] `CC-112.03` Resolve karaoke from aligned words and flag cues that require alignment.
/// - [ ] `CC-112.04` Wrap and reflow by aspect while respecting safe areas, focus and camera.
/// - [ ] `CC-112.05` Offer This caption and All captions with reversible positioning.
/// - [ ] `CC-112.06` Use the shared shaped-text renderer in preview and burned-in video.
///
/// # Required behavior and failure handling
/// Render every preset offline on portrait and landscape copies. Verify accent marks and word changes survive retiming, and an unaligned cue never receives fictitious karaoke timing.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn apply_caption_style(
    ctx: &TaskContext,
    cues: &[CaptionCue],
    style: &CaptionStyle,
    safe_area: Rect,
) -> Result<Vec<Overlay>, Failure> {
    ctx.pending("CC-112")
}
