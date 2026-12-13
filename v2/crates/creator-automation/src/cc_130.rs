//! CC-130 · Finish approved layouts for LinkedIn and YouTube
//! Assignment: planning/tickets/CC-130.md
//! Prerequisites: CC-102, CC-105, CC-111, CC-113, CC-125

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-130 · Finish approved layouts for LinkedIn and YouTube
///
/// A novice needs complete output settings without understanding codecs or modifying the master edit.
///
/// The chosen variants produce verified local files and optional subtitles and transcript.
///
/// # Implementation checklist
/// - [ ] `CC-130.01` Offer LinkedIn, YouTube landscape, vertical Shorts/Reels, square, chat and custom choices in Export.
/// - [ ] `CC-130.02` Show destination, dimensions, quality, rational rate, duration, audio roles, caption mode and current processing estimates.
/// - [ ] `CC-130.03` Validate crop, graphics, camera, caption legibility and missing sources for each independent layout.
/// - [ ] `CC-130.04` Explain upscale or rate changes and preserve requested quality independent of proxies.
/// - [ ] `CC-130.05` Stage variant jobs against the approved revision and expose retry and reveal-on-success.
/// - [ ] `CC-130.06` Never upload automatically or report success before verified finalization.
///
/// # Required behavior and failure handling
/// Finish two layouts with different caption choices. Make one destination unwritable and ensure the other succeeds, previous files remain intact and no network publication occurs.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn deliver_social_variants(
    ctx: &TaskContext,
    snapshot: &ProjectSnapshot,
    approved: &[DeliveryProfile],
    directory: &Path,
) -> Result<Vec<PublishedOutput>, Failure> {
    ctx.pending("CC-130")
}
