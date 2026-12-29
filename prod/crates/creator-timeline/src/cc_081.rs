//! CC-81 · Unify selection, snapping and drag interpretation
//! Assignment: planning/tickets/CC-81.md
//! Prerequisites: CC-28, CC-33, CC-53, CC-55

use creator_contracts::domain::Splice;

/// CC-81 · Unify selection, snapping and drag interpretation
///
/// Each gesture must resolve to a single edit intent against the correct project revision.
///
/// Ruler, numeric, keyboard and transcript selections target the same edited interval and lanes.
///
/// # Implementation checklist
/// - [ ] `CC-81.01` Carry revision, half-open interval, target tracks, active object and attachment policy in one Rust selection.
/// - [ ] `CC-81.02` Resolve ruler and empty-band drags, From/To fields, keyboard In/Out and transcript ranges consistently.
/// - [ ] `CC-81.03` Map toolbar commands to Select range, Snap, Split, Measure duration and Link.
/// - [ ] `CC-81.04` Use hit testing and pointer capture to separate body moves, edge trims and range gestures.
/// - [ ] `CC-81.05` Provide frame nudges, real snapping guides and bypass.
/// - [ ] `CC-81.06` Preview scope and cancel interrupted drags without mutation.
///
/// # Required behavior and failure handling
/// Select seconds 18–25 through all four paths. Drag over a trim edge and release outside the window, then confirm no unintended range or duplicate operation.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn resolve_selection_drag(pieces: &[Splice], from: i64, to: i64, lanes: u8, track: u32) -> Vec<Splice> {
    if from < 0 || to <= from || lanes == 0 || lanes > 7 { return Vec::new(); }
    // CC-81.01–04. Preserve gaps between pieces and trim at both edges.
    let mut selected = Vec::new();
    for p in pieces {
        let start = p.start.max(from);
        let end = p.start.saturating_add(p.len).min(to);
        if start < end && p.lanes & lanes != 0 && (lanes == 7 || p.track.unwrap_or_default() == track) {
            // CC-87. Keep source boundaries in integer ticks, including
            // partial copies, splits and playback starting inside a cut.
            let source = p.source_len.unwrap_or(p.len);
            let map = |tick: i64| {
                (i128::from(tick - p.start) * i128::from(source) / i128::from(p.len)) as i64
            };
            let first = map(start);
            let span = (map(end) - first).max(1);
            selected.push(Splice {
                start: start - from,
                offset: p.offset + first,
                source_len: (span != end - start).then_some(span),
                len: end - start,
                lanes: p.lanes & lanes,
                mix: if lanes & 2 != 0 { p.mix } else { None },
                gain: if lanes & 2 != 0 { p.gain } else { None },
                ..*p
            });
        }
    }
    // CC-81.01. A row-only copy does not carry an off-row attachment.
    if lanes != 7 && selected.iter().any(|p| p.paired_audio.is_some()) {
        let audio: std::collections::BTreeSet<_> = selected.iter()
            .filter(|p| p.lanes == 2).map(|p| p.id).collect();
        for p in &mut selected { p.paired_audio = p.paired_audio.filter(|id| audio.contains(id)); }
    }
    selected
}
