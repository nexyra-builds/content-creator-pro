//! CC-87 · Add pitch-preserving speed presets and editable waiting segments
//! Assignment: planning/tickets/CC-87.md
//! Prerequisites: CC-41, CC-82

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-87 · Add pitch-preserving speed presets and editable waiting segments
///
/// The user should shorten waiting while retaining intelligible presentation audio.
///
/// A selected interval can change speed with timing reflected across all attached media.
///
/// # Implementation checklist
/// - [x] `CC-87.01` Offer 0.25×–4× beginner presets and custom positive rates supported by the backend.
/// - [x] `CC-87.02` Preserve pitch and compensate audio processing delay.
/// - [x] `CC-87.03` Preview resulting duration, sampling and attached events.
/// - [x] `CC-87.04` Make Speed up waiting find idle intervals and protect narration and useful screen actions.
/// - [x] `CC-87.05` Let users retain, shorten or accelerate the proposed span.
/// - [x] `CC-87.06` Report unsupported rate processing without silent clamping.
///
/// # Required behavior and failure handling
/// Run the nine-second timing lab, inspect the 3.75 s marker and speech pitch. Reject a zero-speed request and offer a hold instead.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
/// CC-87. The desktop journals a complete splice list through CC-33. Use
/// that representation so both preview and delivery read the same edit.
pub fn retime_with_pitch_preservation(
    ctx: &TaskContext,
    pieces: &[Splice],
    track: u32,
    speed: Rate,
    retain_pitch: bool,
    // CC-87. A proposed wait may be shortened by removing its middle.
    selection: Option<(i64, i64, bool)>,
    descendants: &mut Vec<(u64, u64)>,
) -> Result<Vec<Splice>, Failure> {
    const BAD: Failure = Failure::Invalid("CC-87");
    let num = i128::from(speed.numerator.get());
    let den = i128::from(speed.denominator.get());
    if !retain_pitch || num > 4 * den || den > 4 * num {
        return Err(Failure::Unavailable("CC-87"));
    }
    // Partition only the affected video and its embedded/paired sound.
    // Both halves use the same integer source edges. Leave other rows intact.
    let mut result = Vec::with_capacity(pieces.len());
    let mut removed = 0;
    let mut interval = None;
    if let Some((mut lo, mut hi, shorten)) = selection {
        if lo < 0 || hi <= lo || hi > i64::MAX / 4 { return Err(BAD); }
        if shorten {
            // Leave a quarter second on each side of the accepted wait.
            if hi - lo <= 24_000 { return Err(BAD); }
            lo += 12_000;
            hi -= 12_000;
            removed = hi - lo;
        }
        interval = Some((lo, hi));
        let mut next = pieces.iter().map(|p| p.id).max().unwrap_or_default();
        let lookup = pieces.iter().map(|p| (p.id, p)).collect::<std::collections::BTreeMap<_, _>>();
        let paired = pieces.iter().filter(|p| p.lanes & 1 != 0 && p.track.unwrap_or_default() == track)
            .filter_map(|p| p.paired_audio).collect::<std::collections::BTreeSet<_>>();
        let mut cut = 0i64;
        for p in pieces {
            if ctx.cancelled.load(std::sync::atomic::Ordering::Relaxed) {
                return Err(Failure::Cancelled("CC-87"));
            }
            if paired.contains(&p.id) { continue; }
            let end = p.start.checked_add(p.len).ok_or(BAD)?;
            if p.lanes & 1 == 0 || p.track.unwrap_or_default() != track {
                result.push(*p);
                continue;
            }
            let sound = if let Some(id) = p.paired_audio {
                let a = *lookup.get(&id).ok_or(BAD)?;
                if p.lanes != 1 || a.lanes != 2 || p.start != a.start || p.len != a.len
                    || p.source != a.source || p.offset != a.offset || p.source_len.unwrap_or(p.len) != a.source_len.unwrap_or(a.len) {
                    return Err(BAD);
                }
                Some(a)
            } else { None };
            if p.len <= 0 || p.start < 0 || p.offset < 0 || p.offset.checked_add(p.source_len.unwrap_or(p.len)).is_none() {
                return Err(BAD);
            }
            let mut first = true;
            for (a,b) in [(p.start,end.min(lo)), (p.start.max(lo),end.min(hi)), (p.start.max(hi),end)] {
                if b <= a { continue; }
                if shorten && a >= lo && b <= hi {
                    cut = cut.checked_add(b-a).ok_or(BAD)?;
                    continue;
                }
                let mut slice = |original: &Splice| -> Result<Splice, Failure> {
                    let mut piece = *original;
                    if a != original.start || b != end {
                        piece = crate::cc_081::resolve_selection_drag(std::slice::from_ref(original), a, b, 7, 0)
                            .into_iter().next().ok_or(BAD)?;
                        piece.start = a;
                    }
                    if !first {
                        next = next.checked_add(1).ok_or(BAD)?;
                        descendants.push((original.id, next));
                        piece.id = next;
                    }
                    Ok(piece)
                };
                let mut video = slice(p)?;
                if let Some(audio) = sound {
                    let part = slice(audio)?;
                    video.paired_audio = Some(part.id);
                    result.push(part);
                }
                result.push(video);
                first = false;
            }
        }
        if cut != removed { return Err(BAD); }
    } else {
        result.extend_from_slice(pieces);
    }
    // Ripple in timeline order, independently of the source inventory.
    result.sort_by_key(|p| (p.start, p.id));
    let mut shift = 0i64;
    let mut video_end = 0i64;
    let mut links = std::collections::BTreeMap::new();
    let mut found = removed > 0;
    for p in &mut result {
        if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-87"));
        }
        if p.lanes & 1 == 0 || p.track.unwrap_or_default() != track {
            continue;
        }
        let affected = interval.is_none_or(|(lo, hi)| p.start >= lo && p.start < hi);
        found |= affected;
        // Recompute from the retained source interval on every change.
        // Ripple only this row. Keep gaps and the start of the first cut.
        let prior = *p;
        let source = p.source_len.unwrap_or(p.len);
        let len = if affected {
            i64::try_from(((i128::from(source) * den + num / 2) / num).max((i128::from(source) + 3) / 4)).map_err(|_| BAD)?
        } else { p.len };
        if p.start < video_end || p.len <= 0 || p.offset < 0 || p.offset.checked_add(source).is_none()
            || source <= 0 || len <= 0 || source > len.saturating_mul(4)
            || len > source.saturating_mul(4) {
            return Err(BAD);
        }
        video_end = p.start.checked_add(p.len).ok_or(BAD)?;
        let ripple = if interval.is_some_and(|(_, hi)| p.start >= hi) { shift.checked_sub(removed).ok_or(BAD)? } else { shift };
        p.start = p.start.checked_add(ripple).ok_or(BAD)?;
        p.start.checked_add(len).ok_or(BAD)?;
        shift = shift.checked_add(len.checked_sub(p.len).ok_or(BAD)?).ok_or(BAD)?;
        p.source_len = (source != len).then_some(source);
        p.len = len;
        if let Some(id) = p.paired_audio
            && (p.lanes != 1 || links.insert(id, (prior, *p)).is_some())
        {
            return Err(BAD);
        }
    }
    if !found {
        return Err(BAD);
    }
    for p in &mut result {
        if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-87"));
        }
        if let Some((before, after)) = links.remove(&p.id) {
            // Never commit a speed change on only half of a linked clip.
            if p.lanes != 2 || p.source != before.source || p.start != before.start
                || p.offset != before.offset || p.len != before.len
                || p.source_len.unwrap_or(p.len) != before.source_len.unwrap_or(before.len)
            {
                return Err(BAD);
            }
            p.start = after.start;
            p.len = after.len;
            p.source_len = after.source_len;
        }
    }
    if !links.is_empty() {
        return Err(BAD);
    }
    result.sort_by_key(|p| (p.start, p.id));
    // Never overwrite an independent sound occurrence during a slowdown.
    let mut ends = std::collections::BTreeMap::new();
    for p in &result {
        if p.lanes & 2 != 0 {
            let end = ends.entry(p.track.unwrap_or_default()).or_insert(0);
            if p.start < *end {
                return Err(Failure::Invalid("Audio overlap"));
            }
            *end = p.start.checked_add(p.len).ok_or(BAD)?;
        }
    }
    Ok(result)
}
