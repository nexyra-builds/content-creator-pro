//! CC-62 · Support searchable commands and workspace layouts
//! Assignment: planning/tickets/CC-62.md
//! Prerequisites: CC-04, CC-55

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-62 · Support searchable commands and workspace layouts
///
/// The default panel proportions must survive changes to advanced and multi-display layouts.
///
/// A novice can restore the reference workspace from any custom view without altering the edit.
///
/// # Implementation checklist
/// - [ ] `CC-62.01` Keep Simple as the reference layout.
/// - [ ] `CC-62.02` Expose Detailed with nested tools and searchable editing labels.
/// - [ ] `CC-62.03` Save layout and secondary viewer per display profile.
/// - [ ] `CC-62.04` Rehome windows when unplugged.
/// - [ ] `CC-62.05` Reset workspace independently of project data.
///
/// # Required behavior and failure handling
/// Detach a secondary display while editing a nested inspector and restore Simple. Verify selection, undo state and primary commands remain reachable at 200% scale.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn search_workspace_commands(
    ctx: &TaskContext,
    layout: &WorkspaceLayout,
    query: &str,
    bindings: &[Shortcut],
) -> Result<Vec<Shortcut>, Failure> {
    // Collapsed drawers never remove their commands from keyboard search.
    for area in [
        &layout.header,
        &layout.rail,
        &layout.viewer,
        &layout.timeline,
    ]
    .into_iter()
    .chain(layout.assets.iter())
    .chain(layout.inspector.iter())
    {
        if ![area.width, area.height, area.origin.x, area.origin.y]
            .into_iter()
            .all(f32::is_finite)
            || area.width < 0.
            || area.height < 0.
        {
            return Err(Failure::Invalid("CC-62"));
        }
    }
    let query = query.to_lowercase();
    let words: Vec<_> = query.split_whitespace().collect();
    let mut matches = Vec::new();
    for item in bindings {
        if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-62"));
        }
        let label = item.command.to_lowercase();
        let keys = item.keys.join("+").to_lowercase();
        let alias = |modifier: &str| {
            keys.replace("primary", modifier)
                .replace("mod+", &format!("{modifier}+"))
        };
        let haystack = format!(
            "{} {} {} {} {}",
            label,
            item.scope.to_lowercase(),
            keys,
            alias("ctrl"),
            alias("cmd")
        );
        if words.iter().all(|word| haystack.contains(word)) {
            matches.push((
                !label.starts_with(query.trim()),
                Shortcut {
                    command: item.command.clone(),
                    scope: item.scope.clone(),
                    keys: item.keys.clone(),
                },
            ));
        }
    }
    matches.sort_by_key(|m| m.0);
    Ok(matches.into_iter().map(|(_, s)| s).collect())
}
