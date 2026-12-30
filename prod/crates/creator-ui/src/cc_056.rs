//! CC-56 · Expose semantic navigation and assistive editing
//! Assignment: planning/tickets/CC-56.md
//! Prerequisites: CC-49, CC-54, CC-55

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-56 · Expose semantic navigation and assistive editing
///
/// Custom-drawn Rust controls need explicit accessible roles, state changes and usable alternatives to precision dragging.
///
/// A keyboard or screen-reader user can record, edit and export independently.
///
/// # Implementation checklist
/// - [ ] `CC-56.01` Publish names, values, roles and states for the canvas, timeline objects, dialogs and virtual rows.
/// - [ ] `CC-56.02` Keep traversal order, panel focus return and visible focus deterministic.
/// - [ ] `CC-56.03` Announce scope, tracking errors, recording state and job outcomes without continuous playback chatter.
/// - [ ] `CC-56.04` Support high contrast, enlarged controls and non-color feedback.
/// - [ ] `CC-56.05` Provide keyboard alternatives for targeting, moving, resizing and recording.
/// - [ ] `CC-56.06` Document actual NVDA, VoiceOver and Orca tests with users.
///
/// # Required behavior and failure handling
/// Complete the same edit in each reader at 200% scale. Close a drawer after an error and verify focus returns to an available control without a keyboard trap.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn build_accessible_workspace(
    ctx: &TaskContext,
    layout: &WorkspaceLayout,
    session: &DesktopSession,
) -> Result<Vec<AccessibleNode>, Failure> {
    use std::{
        collections::{BTreeMap, BTreeSet},
        sync::atomic::Ordering,
    };
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-56"))
        } else {
            Ok(())
        }
    };
    check()?;
    let project = session.project.as_ref();
    if ctx
        .project
        .is_some_and(|id| project.is_none_or(|p| p.project_id != id.to_string()))
        || ctx
            .revision
            .is_some_and(|rev| project.is_none_or(|p| p.revision.0 != rev))
    {
        return Err(Failure::Invalid("CC-56"));
    }
    // Keep the same order at every scale. A collapsed surface owns no
    // traversal stops. Do not publish the transport clock as a live status.
    let node = |role: &str, label: &str, enabled: bool, commands: &[&str]| AccessibleNode {
        role: role.into(),
        label: label.into(),
        enabled,
        commands: if enabled {
            commands.iter().map(|s| (*s).to_owned()).collect()
        } else {
            vec![]
        },
        children: vec![],
    };
    let mut header = node("toolbar", "Project", true, &["new", "open", "settings"]);
    header.children.push(node(
        "button",
        if session.dirty {
            "Save, unsaved changes"
        } else {
            "Save"
        },
        true,
        &["save"],
    ));
    header
        .children
        .push(node("button", "Recording controls", true, &["record"]));
    let has_picture = project.is_some_and(|p| {
        p.settings
            .intent
            .splices
            .as_ref()
            .map_or(!p.clips.is_empty(), |pieces| {
                pieces.iter().any(|piece| piece.lanes & 1 != 0)
            })
    });
    header
        .children
        .push(node("button", "Export controls", has_picture, &["export"]));
    let mut tree = vec![header, node("navigation", "Editing tools", true, &[])];
    let mut media = node("list", "Project media", true, &["import"]);
    let mut timeline = node("tree", "Timeline", true, &[]);
    if let Some(p) = project {
        let mut sources = BTreeMap::new();
        for (index, source) in p.media.iter().enumerate() {
            check()?;
            let name = source
                .display_name
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .or_else(|| source.original.path.file_name()?.to_str())
                .unwrap_or("Media");
            sources.insert(source.id.0, name);
            if layout.assets.is_some() {
                media.children.push(node(
                    "listitem",
                    &format!("{} · {name}", index + 1),
                    true,
                    &[],
                ));
            }
        }
        let intent = &p.settings.intent;
        let locked: BTreeSet<_> = intent.locked.iter().map(|id| id.0).collect();
        let seconds = |stamp: Timestamp| {
            stamp.ticks as f64 * f64::from(stamp.rate.denominator.get())
                / f64::from(stamp.rate.numerator.get())
        };
        let label = |source: &Digest| sources.get(source).copied().unwrap_or("Missing source");
        for clip in &p.clips {
            check()?;
            let frozen = locked.contains(&clip.id.0);
            timeline.children.push(node(
                "treeitem",
                &format!(
                    "Clip {} · {} · {:.3} to {:.3} seconds{}",
                    clip.id.0,
                    label(&clip.source.0),
                    seconds(clip.sequence.start),
                    seconds(clip.sequence.end_exclusive),
                    if frozen { " · Locked" } else { "" }
                ),
                !frozen && sources.contains_key(&clip.source.0),
                &[],
            ));
        }
        // Match the editor's stable row IDs. Index the materialized rows in
        // one pass instead of scanning all placements once for every row.
        let mut rows = BTreeMap::new();
        if let Some(splices) = &intent.splices {
            for piece in splices {
                check()?;
                for (mask, base, role) in [(4, 0, "Graphics"), (1, 1, "Video"), (2, 2, "Audio")] {
                    if piece.lanes & mask == 0 {
                        continue;
                    }
                    let track = piece.track.unwrap_or_default();
                    let id = if track == 0 {
                        base
                    } else {
                        2 + u64::from(track)
                    };
                    let default = if track == 1 { "Music" } else { role };
                    let name = intent
                        .layer_labels
                        .get(&id)
                        .filter(|s| !s.is_empty())
                        .or_else(|| intent.track_types.get(&track))
                        .map_or(default, String::as_str);
                    let row = rows
                        .entry(id)
                        .or_insert_with(|| node("group", name, true, &[]));
                    let frozen = locked.contains(&u128::from(piece.id))
                        || (mask == 2 && intent.audio_locked);
                    let muted = mask == 2
                        && (piece.gain == Some(0) || piece.mix.as_ref().is_some_and(|m| m.muted));
                    let solo = mask == 2 && piece.mix.as_ref().is_some_and(|m| m.solo);
                    let missing = !sources.contains_key(&piece.source);
                    let description = format!(
                        "Clip {} · {} · {:.3} seconds · length {:.3} seconds{}{}{}{}",
                        piece.id,
                        label(&piece.source),
                        piece.start as f64 / 48000.,
                        piece.len as f64 / 48000.,
                        if frozen { " · Locked" } else { "" },
                        if muted { " · Muted" } else { "" },
                        if solo { " · Solo" } else { "" },
                        if missing { " · Missing source" } else { "" }
                    );
                    row.children.push(node(
                        "treeitem",
                        &description,
                        !frozen && sources.contains_key(&piece.source),
                        &["copy", "split"],
                    ));
                }
            }
        }
        timeline.children.extend(rows.into_values());
        for track in &p.audio {
            check()?;
            let role = match &track.role {
                AudioRole::Voice => "Voice",
                AudioRole::System => "System audio",
                AudioRole::Music => "Music",
                AudioRole::Effect => "Effect",
                AudioRole::Subrole(name) => name,
            };
            timeline.children.push(node(
                "treeitem",
                &format!(
                    "{role} · {}{}{}",
                    label(&track.source.0),
                    if track.muted { " · Muted" } else { "" },
                    if intent.audio_locked {
                        " · Locked"
                    } else {
                        ""
                    }
                ),
                !intent.audio_locked && sources.contains_key(&track.source.0),
                &[],
            ));
        }
        for graphic in &p.graphics {
            check()?;
            let name = graphic
                .text
                .as_deref()
                .or_else(|| graphic.source.as_ref().map(|s| label(&s.0)))
                .unwrap_or("Graphic");
            let frozen = locked.contains(&graphic.id.0);
            timeline.children.push(node(
                "treeitem",
                &format!(
                    "{name} · Layer {}{}",
                    graphic.layer,
                    if frozen { " · Locked" } else { "" }
                ),
                !frozen,
                &[],
            ));
        }
    }
    if layout.assets.is_some() {
        tree.push(media);
    }
    let mut canvas = node(
        "group",
        &format!("Canvas · {:.0}% zoom", session.view.zoom * 100.),
        true,
        &[],
    );
    let transport = session.view.transport.as_ref();
    canvas.children.push(node(
        "button",
        if transport.is_some_and(|t| t.playing) {
            "Pause"
        } else {
            "Play"
        },
        transport.is_some(),
        &["play"],
    ));
    canvas
        .children
        .push(node("button", "Stop", transport.is_some(), &["stop"]));
    tree.push(canvas);
    if layout.inspector.is_some() {
        tree.push(node("region", "Inspector", true, &[]));
    }
    tree.push(timeline);
    // CC-56 / CC-61. Keep contextual help out of the keyboard traversal
    // and live status channel. It must not interrupt playback announcements.
    if let Ok(hint) = crate::cc_061::suggest_next_edit(ctx, crate::cc_061::GuideContext::Snapshot(session), None) {
        tree.push(node("note", &hint.message_key, true, &[]));
    }
    check()?;
    Ok(tree)
}
