//! CC-86 · Expose connected groups and nested demo steps
//! Assignment: planning/tickets/CC-86.md
//! Prerequisites: CC-82, CC-85

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-86 · Expose connected groups and nested demo steps
///
/// Users need to move a whole demonstration step while retaining deliberately fixed cues.
///
/// A grouped scene moves, opens for child edits and returns to its parent with attachments intact.
///
/// # Implementation checklist
/// - [x] `CC-86.01` Provide Follow this moment and Stay at this time choices separate from visual anchoring.
/// - [x] `CC-86.02` Link narration, camera, graphics, music, markers and pointer cues by clip instance.
/// - [x] `CC-86.03` Group and ungroup compound scenes and secondary storylines with visible local time.
/// - [x] `CC-86.04` Explain deleted anchors and allow reassignment of manual items.
/// - [x] `CC-86.05` Preserve locked and fixed events on reorder and retime.
/// - [x] `CC-86.06` Refuse ancestor cycles before changing the graph.
///
/// # Required behavior and failure handling
/// Move and retime a nested step, then undo and reopen it. Verify connected items follow, a fixed chapter stays put and a self-reference is rejected.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn group_connected_clips(
    ctx: &TaskContext,
    snapshot: &ProjectSnapshot,
    clips: &[ClipId],
    links: &[Attachment],
) -> Result<EditPlan, Failure> {
    use std::collections::BTreeSet;
    let bad = Failure::Invalid("CC-86");
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-86"));
    }
    // For the compact splice timeline return the parent-first order. The
    // child offset is recomputed from original ticks, never rounded UI time.
    if let Some(cuts)=&snapshot.settings.intent.splices {
        let edges=&snapshot.settings.intent.connections;
        let by_id=cuts.iter().map(|p|(p.id,p)).collect::<std::collections::BTreeMap<_,_>>();
        let rate=Rate{numerator:48000.try_into().unwrap(),denominator:1.try_into().unwrap()};
        let mut ordered=Vec::with_capacity(edges.len());
        let mut visited=BTreeSet::new();
        for &child in edges.keys() {
            if ctx.cancelled.load(std::sync::atomic::Ordering::Relaxed){return Err(Failure::Cancelled("CC-86"));}
            let mut path=Vec::new();
            let mut cursor=child;
            while let Some(&parent)=edges.get(&cursor) {
                if visited.contains(&cursor){break}
                if path.len()>=edges.len(){return Err(bad)}
                let start=by_id.get(&cursor).ok_or(bad.clone())?.start;
                let base=if parent==0 {0}else{by_id.get(&parent).ok_or_else(||Failure::Reassign(vec![cursor as u128]))?.start};
                path.push(Attachment{child:ClipId(cursor.into()),parent:(parent!=0).then_some(ClipId(parent.into())),
                    offset:Timestamp{ticks:start-base,rate},policy:AttachmentPolicy{role:AttachmentRole::Scene,..Default::default()}});
                cursor=parent;
            }
            for edge in path.into_iter().rev(){visited.insert(edge.child.0 as u64); ordered.push(edge);}
        }
        return Ok(EditPlan{expected:snapshot.revision,media:vec![],removed:vec![],upsert:vec![],maps:vec![],links:ordered,overlays:vec![],audio:vec![],warnings:vec![]});
    }
    let selected: BTreeSet<_> = clips.iter().map(|id| id.0).collect();
    let intent = &snapshot.settings.intent;
    // In an ordered group the first selected occurrence is the local
    // clock. Explicit links also support pinning and reassigning a child.
    let mut group = Vec::new();
    if links.is_empty() && clips.len() > 1 {
        let starts: std::collections::BTreeMap<_, _> = snapshot
            .clips
            .iter()
            .map(|c| (c.id.0, c.sequence.start))
            .chain(
                snapshot
                    .graphics
                    .iter()
                    .map(|g| (g.id.0, g.placement.range.start)),
            )
            .collect();
        let existing: std::collections::BTreeMap<_, _> = snapshot
            .attachments
            .iter()
            .map(|a| (a.child.0, a))
            .collect();
        let parent = clips[0];
        let base = *starts.get(&parent.0).ok_or(bad.clone())?;
        for &child in &clips[1..] {
            if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
                return Err(Failure::Cancelled("CC-86"));
            }
            if let Some(edge) = existing.get(&child.0)
                && (edge.parent.is_none() || edge.parent.is_some_and(|id| selected.contains(&id.0)))
            {
                // Preserve fixed pins and the interior of nested groups.
                continue;
            }
            let at = *starts.get(&child.0).ok_or(bad.clone())?;
            let from =
                creator_core::cc_026::rescale_media_ticks(ctx, base, at.rate, Rounding::ExactOnly)?;
            let offset = Timestamp {
                ticks: at.ticks.checked_sub(from.ticks).ok_or(bad.clone())?,
                rate: at.rate,
            };
            let policy = existing.get(&child.0).map_or(
                AttachmentPolicy {
                    role: AttachmentRole::Scene,
                    ..Default::default()
                },
                |e| e.policy,
            );
            group.push(Attachment {
                policy,
                child,
                parent: Some(parent),
                offset,
            });
        }
    }
    let links = if links.is_empty() {
        group.as_slice()
    } else {
        links
    };
    if selected.is_empty()
        || selected.len() != clips.len()
        || links.is_empty()
        || ctx
            .project
            .is_some_and(|id| id.to_string() != snapshot.project_id)
        || links.iter().any(|a| {
            !selected.contains(&a.child.0)
                || intent.locked.contains(&a.child)
                || (a.policy.mix_lane.is_some() && intent.audio_locked)
        })
    {
        return Err(bad);
    }
    // A parentless link is an explicit fixed-time pin, including on
    // ungroup. Leaving out a child preserves its existing relationship.
    let live: BTreeSet<_> = snapshot
        .clips
        .iter()
        .map(|c| c.id.0)
        .chain(snapshot.graphics.iter().map(|g| g.id.0))
        .chain(
            snapshot
                .attachments
                .iter()
                .chain(links)
                .filter(|l| l.policy.mix_lane.is_some())
                .map(|l| l.child.0),
        )
        .collect();
    if !selected.is_subset(&live) {
        return Err(bad);
    }
    let orphaned = links
        .iter()
        .filter(|a| a.parent.is_some_and(|p| !live.contains(&p.0)))
        .map(|a| a.child.0)
        .collect::<Vec<_>>();
    if !orphaned.is_empty() {
        return Err(Failure::Reassign(orphaned));
    }
    let ordered = creator_core::cc_029::resolve_attachment_graph(ctx, snapshot, &links)?;
    let changed: BTreeSet<_> = links.iter().map(|a| a.child.0).collect();
    Ok(EditPlan {
        expected: snapshot.revision,
        media: vec![],
        removed: vec![],
        upsert: vec![],
        maps: vec![],
        links: ordered
            .into_iter()
            .filter(|a| changed.contains(&a.child.0))
            .collect(),
        overlays: vec![],
        audio: vec![],
        warnings: vec![],
    })
}
