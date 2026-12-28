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
) -> Vec<Splice> {
    // CC-82.01–03. Split only the targeted lanes. Split linked sound
    // from picture when an edit affects just one side of the pair.
    let mut kept = Vec::new();
    let mut next = pieces.iter().map(|p| p.id).max().unwrap_or(0);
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
                kept.push(Splice {
                    id,
                    start: lo + delta,
                    len: hi - lo,
                    lanes: mask,
                    gain: if mask & 2 != 0 { p.gain } else { None },
                    ..part
                });
                next = next.saturating_add(1);
                id = next;
            }
        }
    }
    kept.sort_by_key(|p| (p.start, p.id));
    kept
}
