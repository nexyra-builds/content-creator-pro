//! CC-124 · Build stable recipe identities and immutable analysis inputs
//! Assignment: planning/tickets/CC-124.md
//! Prerequisites: CC-34, CC-81, CC-86

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-124 · Build stable recipe identities and immutable analysis inputs
///
/// A change to parameters or project revision must not create another copy of an existing automation.
///
/// Each user action targets a known range and can update its own managed objects safely.
///
/// # Implementation checklist
/// - [ ] `CC-124.01` Resolve the selected moment, clip, playhead duration or explicitly authorized whole video.
/// - [ ] `CC-124.02` Capture immutable media, source anchors, target occurrence, layout variant and revision.
/// - [ ] `CC-124.03` Derive stable identity from recipe kind, target instance, anchors and variant independent of mutable revisions.
/// - [ ] `CC-124.04` Store input revision, model version and parameter digest separately.
/// - [ ] `CC-124.05` Return candidates with reason, evidence, affected tracks and source bounds.
/// - [ ] `CC-124.06` Ask only for missing required targets in the viewer.
///
/// # Required behavior and failure handling
/// Vary strength on the same selection and verify stable identity. Duplicate a source occurrence and ensure the two instances do not overwrite each other. Reject empty scope.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn freeze_recipe_inputs(
    ctx: &TaskContext,
    snapshot: &ProjectSnapshot,
    selection: &Selection,
    recipe: &str,
) -> Result<RecipeInput, Failure> {
    ctx.pending("CC-124")
}
