//! CC-82 · Implement precise trims and magnetic assembly
//! Assignment: planning/tickets/CC-82.md
//! Prerequisites: CC-29, CC-81

use creator_contracts::domain::Splice;

/// CC-82 · Implement precise trims and magnetic assembly
///
/// Basic shortening and assembly must move attached narration and effects consistently.
///
/// Users can rearrange material without manually repairing timeline gaps or losing linked cues.
///
/// # Implementation checklist
/// - [ ] `CC-82.01` Perform trim, split, range delete and one-command cuts before or after playhead.
/// - [ ] `CC-82.02` Offer ripple closure with a visible preview of shifted items.
/// - [ ] `CC-82.03` Duplicate, join and reorder with distinct occurrence IDs.
/// - [ ] `CC-82.04` Recalculate linked captions, camera, audio, masks, pointer and cues through the shared time map.
/// - [ ] `CC-82.05` Validate source handles and locked tracks before committing once.
/// - [ ] `CC-82.06` Keep the edit reversible across save and reopen.
///
/// # Required behavior and failure handling
/// Cut through a linked group and compare voice and pointer timing after reopening. A locked dependent track must prevent partial edits.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn plan_magnetic_trim(
    pieces: &[Splice],
    from: i64,
    to: i64,
    lanes: u8,
    shift: i64,
    track: u32,
    // CC-82.04. Original occurrence -> descendant, never guessed by media name.
    descendants: &mut Vec<(u64,u64)>,
) -> Vec<Splice> {
    // CC-82.01–03. Split only the targeted lanes. Split linked sound
    // from picture when an edit affects just one side of the pair.
    // CC-82.04. A split on paired rows produces two different audio IDs.
    // Keep their lineage until both rows have been partitioned.
    // Never emit part of a magnetic edit when its translated right
    // boundary or a source handle would wrap on the 48 kHz clock.
    if from<0 || to<from || pieces.iter().any(|p|
        p.start<0 || p.len<=0 || p.start.checked_add(p.len).is_none_or(|end|
        end>to && end.checked_add(shift).is_none()) ||
        p.offset<0 || p.offset.checked_add(p.source_len.unwrap_or(p.len)).is_none()) {
        return pieces.to_vec();
    }
    let paired = pieces.iter().any(|p| p.paired_audio.is_some());
    let mut lineage = std::collections::BTreeMap::new();
    let mut kept = Vec::new();
    // A compound edit can remove the largest ID on an earlier pass.
    // Its descendants still own that ID until the entire edit commits.
    let mut next = pieces.iter().map(|p| p.id)
        .chain(descendants.iter().map(|&(parent, child)| parent.max(child)))
        .max().unwrap_or(0);
    for p in pieces {
        let end = p.start + p.len;
        // An all-layer ripple reaches every audio row. A paired range
        // targets only picture and primary audio, never Music or Narration.
        if (lanes != 7 && p.track.unwrap_or_default() != track)
            || p.lanes & lanes == 0 || end <= from || (p.start >= to && shift == 0) {
            kept.push(*p);
            continue;
        }
        if p.start >= to && p.lanes & lanes == p.lanes {
            kept.push(Splice {
                start: p.start + shift,
                ..*p
            });
            continue;
        }
        let mut id = p.id;
        for (lo, hi, mask, delta) in [
            (p.start, end, p.lanes & !lanes, 0),
            (p.start, from.min(end), p.lanes & lanes, 0),
            (to.max(p.start), end, p.lanes & lanes, shift),
        ] {
            if lo < hi && mask != 0 {
                let mut part = *p;
                if p.source_len.is_some() {
                    part = crate::cc_081::resolve_selection_drag(
                        std::slice::from_ref(p), lo, hi, 7, 0,
                    )[0];
                } else {
                    part.offset += lo - p.start;
                }
                if id != p.id { descendants.push((p.id,id)); }
                if paired && mask == 2 { lineage.insert(id, p.id); }
                kept.push(Splice {
                    id,
                    start: lo + delta,
                    len: hi - lo,
                    lanes: mask,
                    mix: if mask & 2 != 0 { p.mix } else { None },
                    gain: if mask & 2 != 0 { p.gain } else { None },
                    paired_audio: p.paired_audio,
                    ..part
                });
                next = next.saturating_add(1);
                id = next;
            }
        }
    }
    if paired && pieces.len() > 1 {
        let audio: std::collections::BTreeMap<_,_> = kept.iter().filter(|p| p.lanes == 2)
            .map(|p| ((lineage.get(&p.id).copied().unwrap_or(p.id),p.source,p.start,p.len,p.offset,p.source_len.unwrap_or(p.len)),p.id))
            .collect();
        for p in &mut kept {
            if let Some(old) = p.paired_audio {
                p.paired_audio = audio.get(&(old,p.source,p.start,p.len,p.offset,p.source_len.unwrap_or(p.len))).copied();
            }
        }
    }
    kept.sort_by_key(|p| (p.start, p.id));
    kept
}
