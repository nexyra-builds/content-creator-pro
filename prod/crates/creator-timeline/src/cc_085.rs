//! CC-85 · Distinguish insert, replacement and picture-over-voice
//! Assignment: planning/tickets/CC-85.md
//! Prerequisites: CC-82, CC-84

use creator_contracts::domain::Splice;

/// CC-85 · Distinguish insert, replacement and picture-over-voice
///
/// Three commonly confused assembly operations must state their duration and audio consequences in advance.
///
/// A user can insert time, overwrite an exact interval or layer footage over uninterrupted narration.
///
/// # Implementation checklist
/// - [x] `CC-85.01` Insert and continue shifts downstream objects according to attachment policy.
/// - [x] `CC-85.02` Replace this part preserves the span and offers trim, fit or explicit gap on duration mismatch.
/// - [x] `CC-85.03` Show over my narration adds independent picture and keeps voice selected.
/// - [x] `CC-85.04` Make secondary clip sound an explicit choice.
/// - [x] `CC-85.05` Support layered video, stills and logos with previewable crop, alpha, ordering and blend.
/// - [x] `CC-85.06` Revert all affected lanes together.
///
/// # Required behavior and failure handling
/// Use one three-second clip in all modes. Only insert extends the sequence by three seconds. Cancel a short-source replacement and verify no gap was created.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn plan_media_placement(
    pieces: &[Splice],
    at: i64,
    incoming: &[Splice],
    insert: bool,
    descendants: &mut Vec<(u64,u64)>,
) -> Vec<Splice> {
    // CC-85.01–04. Insert linked cuts in both rows. A one-row paste
    // replaces only the chosen interval, preserving the other row.
    // Validate the entire source batch before emitting any split lineage.
    if at<0 || incoming.is_empty() || incoming.iter().any(|p| {
        let source=p.source_len.unwrap_or(p.len);
        p.start<0 || p.len<=0 || source<=0 || p.offset<0 ||
        p.offset.checked_add(source).is_none() ||
        at.checked_add(p.start).and_then(|n|n.checked_add(p.len)).is_none()
    }) {
        return pieces.to_vec();
    }
    // A compound edit can remove the largest ID on an earlier pass.
    // Its descendants still own that ID until the entire edit commits.
    let mut next = pieces.iter().map(|p| p.id)
        .chain(descendants.iter().map(|&(parent, child)| parent.max(child)))
        .max().unwrap_or(0);
    let duration = incoming.iter().map(|p| p.start + p.len).max().unwrap_or(0);
    if insert && pieces.iter().any(|p|p.start.checked_add(p.len)
        .is_none_or(|e|e>at && e.checked_add(duration).is_none())) {
        return pieces.to_vec();
    }
    let mut result = if insert {
        crate::cc_082::plan_magnetic_trim(pieces, at, at, 7, duration, 0, descendants)
    } else {
        // Only replace rows represented in this paste. The value 7 means
        // every row to the trim planner, so keep graphics separate.
        let mut rows = std::collections::BTreeMap::new();
        for p in incoming {
            let key = (p.track.unwrap_or_default(), p.lanes == 4);
            let entry = rows.entry(key).or_insert((0u8, p.start, p.start + p.len));
            entry.0 |= p.lanes;
            entry.1 = entry.1.min(p.start);
            entry.2 = entry.2.max(p.start + p.len);
        }
        let mut edited = None;
        for ((track, _), (mask, begin, end)) in rows {
            edited = Some(crate::cc_082::plan_magnetic_trim(
                edited.as_deref().unwrap_or(pieces), at + begin, at + end, mask, 0, track, descendants,
            ));
        }
        edited.unwrap_or_else(|| pieces.to_vec())
    };
    next = next.max(result.iter().map(|p| p.id)
        .chain(descendants.iter().map(|&(parent, child)| parent.max(child)))
        .max().unwrap_or(0));
    // CC-82.03. Rebind each duplicated picture to the new occurrence
    // of its own sound. A lane-only paste cannot own the old partner.
    let ids: std::collections::BTreeMap<_,_> = incoming.iter().enumerate()
        .map(|(i,p)| (p.id, next.saturating_add(i as u64 + 1))).collect();
    for p in incoming {
        let start = at + p.start;
        next = next.saturating_add(1);
        if p.id != 0 { descendants.push((p.id, next)); }
        result.push(Splice {
            id: next,
            // A new import (id zero) may already have placed its soundtrack.
            paired_audio: if p.id == 0 { p.paired_audio }
                else { p.paired_audio.and_then(|old| ids.get(&old).copied()) },
            start,
            ..*p
        });
    }
    result.sort_by_key(|p| (p.start, p.id));
    result
}
