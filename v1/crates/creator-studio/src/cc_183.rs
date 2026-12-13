//! CC-183 · Find spoken phrases and visible controls offline
//! Assignment: planning/tickets/CC-183.md
//! Prerequisites: CC-28, CC-34, CC-108, CC-182

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-183 · Find spoken phrases and visible controls offline
///
/// Attach searchable speech, OCR and optional visual features to source presentation times and resolve matches through the edit map.
///
/// A search result lands at the correct source or sequence occurrence after trims, retiming or relocation.
///
/// # Implementation checklist
/// - [ ] `CC-183.01` Build local source-ID and PTS indexes for transcript words and visible text.
/// - [ ] `CC-183.02` Provide optional local scene embedding search with versioned model identity.
/// - [ ] `CC-183.03` Map each hit to all surviving sequence occurrences.
/// - [ ] `CC-183.04` Show original-source matches separately when their sequence range was removed.
/// - [ ] `CC-183.05` Reindex changed inputs incrementally without changing edits.
/// - [ ] `CC-183.06` Keep text search usable without optional models or network.
///
/// # Required behavior and failure handling
/// Search a known phrase and dashboard label in a reused, retimed clip. Relink it, delete the derived index and regenerate offline. Verify the same target frames and no phantom removed occurrence.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn find_spoken_and_visible_terms(
    ctx: &TaskContext,
    snapshot: &ProjectSnapshot,
    query: &str,
    locale: &str,
) -> Result<Vec<SearchHit>, Failure> {
    ctx.pending("CC-183")
}
