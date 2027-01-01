//! CC-89 · Make cut transitions and jump-cut smoothing reviewable
//! Assignment: planning/tickets/CC-89.md
//! Prerequisites: CC-82, CC-88

use creator_contracts::domain::{Splice, Transition, TransitionStyle};

/// CC-89 · Make cut transitions and jump-cut smoothing reviewable
///
/// Smooth edits can otherwise duplicate source frames, cover UI text or reveal a masked area.
///
/// Users choose and shorten a transition while checking its actual effect on picture and sound.
///
/// # Implementation checklist
/// - [ ] `CC-89.01` Inspect outgoing and incoming handles before offering a transition.
/// - [ ] `CC-89.02` Show overlap, timing and affected audio.
/// - [ ] `CC-89.03` Offer a shorter blend or hard cut if handles are insufficient.
/// - [ ] `CC-89.04` Preview and bypass jump-cut smoothing with small text and moving objects.
/// - [ ] `CC-89.05` Retain source masks and linked events through overlap.
/// - [ ] `CC-89.06` Make the approved choice reversible.
///
/// # Required behavior and failure handling
/// Try a long blend at the source boundary, then shorten and export. Check for duplicate frames, audio pops and leaked masked pixels and block unsafe output.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
///
/// Resolve the actual visible cut and both decoder windows. The two windows
/// retain their authored speed. Missing handles use the boundary picture.
pub fn plan_cut_transition(
    pieces: &[Splice],
    (start, end): (i64, i64),
    row: Option<(u8, u32)>,
    saved: Option<&Transition>,
    style: TransitionStyle,
    duration: impl Fn(&Splice) -> Option<i64>,
) -> Result<(Transition, [Splice; 2], Option<(i64, i64)>), &'static str> {
    use TransitionStyle::*;
    if start < 0 || end <= start || end - start < 1600 {
        return Err("Select at least two video frames.");
    }
    if pieces.iter().any(|p| p.lanes & 5 != 0 && (p.start < 0 || p.len <= 0
        || p.offset < 0 || p.source_len.unwrap_or(p.len) <= 0
        || p.start.checked_add(p.len).is_none()
        || p.offset.checked_add(p.source_len.unwrap_or(p.len)).is_none()))
    {
        return Err("Check the source intervals before previewing a transition.");
    }
    // Graphics and Video both have a track zero. A row selection owns its
    // endpoints. Saved cuts follow the original IDs even under another overlay.
    let visible = |at, id: Option<u64>| {
        pieces
            .iter()
            .filter(|p| p.lanes & 5 != 0 && p.start <= at && at < p.start + p.len)
            .filter(|p| id.map_or_else(|| row.is_none_or(|(lane,track)|
                p.lanes & lane != 0 && p.track.unwrap_or_default() == track), |id| p.id == id))
            .max_by_key(|p| (p.lanes == 4, p.track.unwrap_or_default()))
            .ok_or("Start and end on pictures. Use the ruler for a cut across rows.")
    };
    let a = visible(start, saved.map(|t|t.left))?;
    let b = visible(end - 1, saved.map(|t|t.right))?;
    let graphic = a.lanes == 4 || b.lanes == 4;
    let outgoing_end = a.start + a.len;
    let gap = a.id != b.id && outgoing_end < b.start;
    let cut = if a.id == b.id {
        start + (end - start) / 2
    } else {
        // A small space between adjacent clips can be less than one pixel
        // on the timeline. Fit the selected pictures across empty time only.
        // Never erase an intervening shot, even on a lower video layer.
        if outgoing_end > b.start || gap && pieces.iter().any(|p| {
            (if a.lanes == 4 && b.lanes == 4 {
                p.lanes == 4 && [a,b].iter().any(|side| side.track == p.track)
            } else { p.lanes & 1 != 0 || graphic && p.lanes == 4 })
                && p.start < b.start && p.start + p.len > outgoing_end
        }) {
            return Err("Highlight one clip or a single change of shot.");
        }
        if gap && matches!(style, JCut | LCut | SmashCut) {
            return Err("This cut needs touching clips. Close the gap or choose a blend.");
        }
        outgoing_end + (b.start - outgoing_end) / 2
    };
    for (side, lo, hi) in [(a, start, cut), (b, cut, end)] {
        if side.lanes == 4 { continue; }
        if pieces.iter().any(|p| {
            p.lanes & 1 != 0
                && p.start < hi
                && p.start + p.len > lo
                && p.track.unwrap_or_default() > side.track.unwrap_or_default()
        }) {
            return Err("Another video covers part of this range. Select one visible cut.");
        }
    }
    if (cut.min(outgoing_end) - start).min(end - cut.max(b.start)) < 800 {
        return Err("Include a frame on each side of the cut.");
    }
    if style == SmashCut && a.id == b.id {
        return Err("Select across two touching shots for a hard cut.");
    }
    if matches!(style, JCut | LCut) {
        if graphic || a.id == b.id {
            return Err("Select across a cut with linked sound.");
        }
        let sound = if style == JCut { b } else { a };
        if sound.lanes & 2 == 0
            && !pieces.iter().any(|p| {
                Some(p.id) == sound.paired_audio
                    && p.lanes == 2
                    && p.source == sound.source
                    && p.offset == sound.offset
                    && p.source_len.unwrap_or(p.len) == sound.source_len.unwrap_or(sound.len)
                    && p.start == sound.start
                    && p.len == sound.len
            })
        {
            return Err("This side of the cut has no synchronized soundtrack.");
        }
    }
    let mut left =
        crate::cc_081::resolve_selection_drag(std::slice::from_ref(a), start, cut, 7, 0)[0];
    let mut right =
        crate::cc_081::resolve_selection_drag(std::slice::from_ref(b), cut, end, 7, 0)[0];
    let span = end - start;
    let mut plan = Transition {
        style,
        start,
        cut,
        end,
        left: a.id,
        right: b.id,
        fit: false,
        bypass: false,
    };
    let mut shorter = None;
    let source = |p: &Splice| p.source_len.unwrap_or(p.len);
    let scale = |n: i64, len: i64, base: i64| {
        i64::try_from(i128::from(n) * i128::from(len) / i128::from(base)).unwrap_or(i64::MAX)
    };
    // Stills have no media duration. Their authored hold is the source
    // window, including any extension or trim of that occurrence.
    let available = |p: &Splice| duration(p).map(|n| {
        if n == 0 && p.lanes == 4 { p.offset + source(p) } else { n }
    });
    let tail = available(a).ok_or("Reconnect the outgoing original.")?
        .checked_sub(a.offset + source(a))
        .filter(|x| *x >= 0)
        .ok_or("Check the outgoing clip length.")?;
    if available(b).is_none_or(|n| n < b.offset + source(b)) {
        return Err("Reconnect the incoming original.");
    }
    let continuous = a.id == b.id || (a.source == b.source && a.offset + source(a) == b.offset);
    let before = scale(b.offset, b.len, source(b));
    let after = scale(tail, a.len, source(a));
    // A fitted blend holds the boundary pictures outside their actual spans.
    // Keep each original time map intact, including a user speed adjustment.
    if !matches!(style, FadeIn | FadeOut | Fade | SmashCut) {
        plan.fit = gap || continuous || before < cut - start || after < end - cut;
        if plan.fit && !gap && !continuous && before >= 800 && after >= 800 {
            shorter = Some((
                cut - (cut - start).min(before),
                cut + (end - cut).min(after),
            ));
        }
    }
    let mut l = source(&left);
    let mut r = source(&right);
    if !plan.fit && !matches!(style, FadeIn | FadeOut | Fade | SmashCut) {
        let extra = scale(cut - start, source(b), b.len);
        let invalid = "Shorten the transition to stay inside the original footage.";
        right.offset = right.offset.checked_sub(extra).filter(|n| *n >= 0).ok_or(invalid)?;
        r = r.checked_add(extra).ok_or(invalid)?;
        l = l.checked_add(scale(end - cut, source(a), a.len)).ok_or(invalid)?;
        if left.offset.checked_add(l).is_none_or(|n| n > a.offset + source(a) + tail)
            || right.offset.checked_add(r).is_none_or(|n| n > b.offset + source(b)) {
            return Err(invalid);
        }
    }
    for (p, size, at) in [(&mut left, l, start), (&mut right, r, cut.max(b.start))] {
        if plan.fit {
            p.start = at;
        } else {
            p.start = start;
            p.len = span;
            p.source_len = (size != span).then_some(size);
        }
        p.lanes &= 5;
        if p.lanes == 1 { p.track = None; }
        p.paired_audio = None;
    }
    Ok((plan, [left, right], shorter))
}
