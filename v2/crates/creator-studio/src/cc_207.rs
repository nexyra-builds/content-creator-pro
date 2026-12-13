//! CC-207 · Build licensed asset discovery and optional local image tools
//! Assignment: planning/tickets/CC-207.md
//! Prerequisites: CC-36, CC-182, CC-203, CC-205

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-207 · Build licensed asset discovery and optional local image tools
///
/// Offer independent desktop equivalents for stock discovery and image generation or editing without relying on another publisher’s library.
///
/// A creator can find or prepare an image for their demo and retain its provenance in a portable project.
///
/// # Implementation checklist
/// - [ ] `CC-207.01` Provide searchable original and openly redistributable assets with source, author, license, hash and credit.
/// - [ ] `CC-207.02` Separate project imports from reusable assets.
/// - [ ] `CC-207.03` Offer reversible image edits and background creation.
/// - [ ] `CC-207.04` Gate optional generation on an installed or consented audited local model.
/// - [ ] `CC-207.05` Retain source, generation settings and reusable result.
/// - [ ] `CC-207.06` Keep ordinary asset editing available offline without weights.
/// - [ ] `CC-207.07` Omit raw distribution of assets lacking permission.
/// - [ ] `CC-207.08` Search bundled and user-selected assets by metadata.
/// - [ ] `CC-207.09` Include the output digest and model revision in the asset lineage, and detect stale previews after a source change.
/// - [ ] `CC-207.10` Expose exactly which images and masks a local generation or repair job may read.
/// - [ ] `CC-207.11` Restore the last valid asset on inference failure or a cancelled edit.
/// - [ ] `CC-207.12` Create a new revision for edits.
/// - [ ] `CC-207.13` During consolidation keep restricted originals as unresolved external links and identify items that need replacement or separate permission.
///
/// # Required behavior and failure handling
/// Create and revise a background offline, move it in a portable bundle and verify credits. Remove model files or supply an asset restricted from redistribution and verify clear handling without losing the project. Create a background, adjust it and relink after moving the project. Block the model and verify browsing and importing still work without uploads.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn find_licensed_assets(
    ctx: &TaskContext,
    search: &str,
    catalog: &[MediaSource],
    credits: &[Credit],
) -> Result<Vec<MediaSource>, Failure> {
    ctx.pending("CC-207")
}
