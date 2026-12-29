//! CC-51 · Wire header, rail and searchable two-column assets
//! Assignment: planning/tickets/CC-51.md
//! Prerequisites: CC-49, CC-50

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-51 · Wire header, rail and searchable two-column assets
///
/// Existing reference slots must launch real editing actions rather than unrelated dashboards.
///
/// Users reach project commands and browse local assets without leaving the workspace.
///
/// # Implementation checklist
/// - [ ] `CC-51.01` Wire identity, project chooser, save state, Select, Pan, Undo, Redo, Record and Export in the header.
/// - [ ] `CC-51.02` Implement Media, Text, Captions, Focus, Background, Video, Audio and Clean up in the narrow rail.
/// - [ ] `CC-51.03` Provide accessible tooltips, selected states and optional label expansion.
/// - [ ] `CC-51.04` Search Project and Library separately and show thumbnail titles and durations.
/// - [ ] `CC-51.05` Bind context buttons including Add graphic, Add sound, Import and Record.
/// - [ ] `CC-51.06` Distinguish importing, ready, missing and unsupported assets and offer Relink.
///
/// # Required behavior and failure handling
/// Search identically named project and library assets. Remove a source and confirm the edit survives with Relink instead of a false ready state.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn search_asset_browser<'a>(
    ctx: &TaskContext,
    owner: Option<(u128, u64)>,
    library: AssetLibrary,
    query: &str,
    project: impl Iterator<Item = (std::borrow::Cow<'a, str>, &'a str)>,
    local: impl Iterator<Item = (std::borrow::Cow<'a, str>, &'a str)>,
) -> Result<Vec<usize>, Failure> {
    // CC-51.04. Only the authorized projection of the requested inventory
    // is enumerated. A displayed name is never an identifier or file grant.
    if ctx.project != owner.map(|v| v.0) || ctx.revision != owner.map(|v| v.1) {
        return Err(Failure::Invalid("CC-51"));
    }
    let cancelled = || ctx.cancelled.load(std::sync::atomic::Ordering::Acquire);
    let needle = query.trim().to_lowercase();
    let mut hits = Vec::new();
    let mut visit = |index, (title, format): (std::borrow::Cow<'a, str>, &'a str)| {
        if cancelled() { return Err(Failure::Cancelled("CC-51")); }
        if needle.is_empty() || title.to_lowercase().contains(&needle)
            || format.to_lowercase().contains(&needle) {
            hits.try_reserve(1).map_err(|_| Failure::Unavailable("CC-51"))?;
            hits.push(index);
        }
        Ok(())
    };
    match library {
        AssetLibrary::Project => for (i, row) in project.enumerate() { visit(i, row)?; },
        AssetLibrary::Local => for (i, row) in local.enumerate() { visit(i, row)?; },
    }
    if cancelled() { return Err(Failure::Cancelled("CC-51")); }
    Ok(hits)
}
