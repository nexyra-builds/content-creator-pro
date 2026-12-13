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
#[allow(unused_variables)]
pub fn search_asset_browser(
    ctx: &TaskContext,
    session: &DesktopSession,
    library: AssetLibrary,
    query: &str,
) -> Result<Vec<MediaSource>, Failure> {
    use std::sync::atomic::Ordering;
    const INVALID: Failure = Failure::Invalid("CC-51");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-51"))
        } else {
            Ok(())
        }
    };
    check()?;

    // CC-51.04. The session owns only the active project's source inventory.
    // Local-library search requires a separate authorized catalog (CC-182).
    // A project path must never be treated as a grant to inspect the local
    // filesystem; doing so would block the UI and mislabel missing media.
    let project = match library {
        AssetLibrary::Local => return Err(Failure::Unavailable("CC-51")),
        AssetLibrary::Project => match session.project.as_ref() {
            Some(p) => p,
            None if ctx.project.is_none() && ctx.revision.is_none() => return Ok(Vec::new()),
            None => return Err(INVALID),
        },
    };
    if ctx
        .project
        .is_some_and(|id| project.project_id != id.to_string())
        || ctx.revision.is_some_and(|id| project.revision.0 != id)
    {
        return Err(INVALID);
    }
    let needle = query.trim().to_lowercase();
    let mut result = Vec::new();
    for source in &project.media {
        check()?;
        let name = source
            .display_name
            .as_deref()
            .or_else(|| {
                source
                    .original
                    .path
                    .file_name()
                    .and_then(|name| name.to_str())
            })
            .unwrap_or_default();
        let matches = needle.is_empty()
            || name.to_lowercase().contains(&needle)
            || source
                .metadata
                .as_ref()
                .is_some_and(|metadata| metadata.format.to_lowercase().contains(&needle));
        if matches {
            result
                .try_reserve(1)
                .map_err(|_| Failure::Unavailable("CC-51"))?;
            // CC-51.06 / CC-35. Do not infer that a stored pathname is still
            // accessible. Return the source identity intact so the separate
            // asynchronous relinker can report Ready/Missing/Changed safely.
            result.push(source.clone());
        }
    }
    check()?;
    Ok(result)
}
