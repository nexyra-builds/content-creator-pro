//! CC-83 · Implement roll, slip, slide and split-audio edits
//! Assignment: planning/tickets/CC-83.md
//! Prerequisites: CC-82

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-83 · Implement roll, slip, slide and split-audio edits
///
/// Expert trims need exact handle constraints while simple controls keep speech continuous.
///
/// Users can refine a cut or move picture relative to a voice without accidental duration changes.
///
/// # Implementation checklist
/// - [ ] `CC-83.01` Roll a shared boundary while retaining combined duration.
/// - [ ] `CC-83.02` Slip source in/out without moving the sequence span.
/// - [ ] `CC-83.03` Slide a clip by adjusting neighboring handles.
/// - [ ] `CC-83.04` Expose deliberate link/unlink and independent J/L sound boundaries.
/// - [ ] `CC-83.05` Resolve the fourth endpoint for three-point overwrite and display the affected tracks.
/// - [ ] `CC-83.06` Reject insufficient handles or illegal locked edits atomically.
///
/// # Required behavior and failure handling
/// Apply each trim to a known three-clip project and compare frame and sample positions. Reject a slip past source end with no history entry.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn plan_precision_trim(
    ctx: &TaskContext,
    pieces: &[Splice],
    target: u64,
    operation: TrimKind,
    delta: i64,
    descendants: &mut Vec<(u64,u64)>,
    durations: &std::collections::BTreeMap<Digest, i64>,
) -> Result<Vec<Splice>, Failure> {
    use TrimKind::*;
    const BAD: Failure = Failure::Invalid("Insufficient source handles or overlapping tracks");
    let check = || if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        Err(Failure::Cancelled("CC-83"))
    } else { Ok(()) };
    check()?;
    // CC-83. Work in the desktop's 48 kHz occurrence map. The storage
    // transaction checks locks and expected revision again before publication.
    let mut cuts = pieces.to_vec();
    let index = cuts.iter().position(|p| p.id == target).ok_or(BAD)?;
    let clip = cuts[index];
    let partner = clip.paired_audio.or_else(|| pieces.iter().find(|q| q.paired_audio == Some(target)).map(|q| q.id));
    let next = pieces.iter().map(|q| q.id).max().unwrap_or(0).checked_add(1).ok_or(BAD)?;
    let duration = |p: &Splice| p.source_len.unwrap_or(p.len);
    let source_delta = |p: &Splice, d: i64| -> Result<i64, Failure> {
        let n = i128::from(d) * i128::from(duration(p));
        i64::try_from(n.checked_div(i128::from(p.len)).ok_or(BAD)?).map_err(|_| BAD)
    };
    let resize = |p: &mut Splice, head: bool, d: i64| -> Result<(), Failure> {
        let amount = source_delta(p, d)?;
        let span = if head {
            p.start = p.start.checked_add(d).ok_or(BAD)?;
            if p.lanes != 4 { p.offset = p.offset.checked_add(amount).ok_or(BAD)?; }
            duration(p).checked_sub(amount)
        } else { duration(p).checked_add(amount) }.ok_or(BAD)?;
        p.len = if head { p.len.checked_sub(d) } else { p.len.checked_add(d) }.ok_or(BAD)?;
        p.source_len = (span != p.len).then_some(span);
        Ok(())
    };
    match operation {
        SplitAudio | Link if clip.lanes == 3 => {
            cuts[index].lanes = 1;
            cuts[index].gain = None;
            cuts[index].mix = None;
            descendants.push((clip.id,next));
            cuts.push(Splice { lanes: 2, id: next, paired_audio: None, ..clip });
        }
        Link | SplitAudio if partner.is_some() => {
            for p in &mut cuts {
                if p.id == target || Some(p.id) == partner { p.paired_audio = None; }
            }
        }
        Link if matches!(clip.lanes, 1 | 2) => {
            let mut candidates = pieces.iter().filter(|p| p.lanes == 3 ^ clip.lanes
                && p.source == clip.source && p.start == clip.start && p.len == clip.len
                && p.offset == clip.offset && duration(p) == duration(&clip)
                && p.paired_audio.is_none() && !pieces.iter().any(|q| q.paired_audio == Some(p.id)));
            let other = candidates.next().ok_or(BAD)?;
            if candidates.next().is_some() { return Err(BAD); }
            let (video, audio) = if clip.lanes == 1 { (clip, *other) } else { (*other, clip) };
            cuts.iter_mut().find(|p| p.id == video.id).ok_or(BAD)?.paired_audio = Some(audio.id);
        }
        Duplicate => {
            let mut incoming = vec![Splice { start: 0, ..clip }];
            if let Some(id) = partner {
                let p = pieces.iter().find(|p| p.id == id).ok_or(BAD)?;
                incoming.push(Splice { start: 0, ..*p });
            }
            cuts = crate::cc_085::plan_media_placement(pieces, clip.start + clip.len, &incoming, true, descendants);
        }
        Overwrite { from, to } if from >= 0 && to > from && delta >= 0 && clip.lanes != 4 => {
            // Three points: source in, sequence in/out. Source out follows
            // the selected clip's speed, without changing sequence duration.
            if to > pieces.iter().map(|p| p.start + p.len).max().unwrap_or(0) { return Err(BAD); }
            let len = to - from;
            let span = source_delta(&clip, len)?;
            let mut incoming = Vec::new();
            for p in pieces.iter().filter(|p| p.id == target || Some(p.id) == partner) {
                incoming.push(Splice { start: 0, offset: delta, len, source_len: (span != len).then_some(span), ..*p });
            }
            if incoming.iter().all(|p| p.track.unwrap_or_default() == clip.track.unwrap_or_default()) {
                let lanes = incoming.iter().fold(0, |mask,p| mask | p.lanes);
                cuts = crate::cc_082::plan_magnetic_trim(pieces,from,to,lanes,0,clip.track.unwrap_or_default(), descendants);
            } else {
                for p in &incoming {
                    cuts = crate::cc_082::plan_magnetic_trim(&cuts, from, to, p.lanes, 0, p.track.unwrap_or_default(), descendants);
                }
            }
            let first = cuts.iter().map(|p| p.id).max().unwrap_or(0).max(next) + 1;
            for (i, p) in incoming.iter().enumerate() {
                descendants.push((p.id,first + i as u64));
                cuts.push(Splice { id: first + i as u64, start: from,
                    paired_audio: p.paired_audio.map(|_| first + (1-i) as u64), ..*p });
            }
        }
        Head | Tail | Roll | Slide | Slip | Join => {
            let mut removed = Vec::new();
            for (i, p) in pieces.iter().enumerate().filter(|(_,p)| p.id == target || Some(p.id) == partner) {
                check()?;
                let neighbor = |before: bool| pieces.iter().position(|q| {
                    q.track.unwrap_or_default() == p.track.unwrap_or_default() && p.lanes == q.lanes
                        && if before { q.start + q.len == p.start } else { p.start + p.len == q.start }
                }).ok_or(BAD);
                match operation {
                    Head | Tail => resize(&mut cuts[i], operation == Head, delta)?,
                    Slip if p.lanes != 4 => cuts[i].offset = p.offset.checked_add(delta).ok_or(BAD)?,
                    Roll | Slide => {
                        let right = neighbor(false)?;
                        resize(&mut cuts[right], true, delta)?;
                        if operation == Slide {
                            let left = neighbor(true)?;
                            resize(&mut cuts[left], false, delta)?;
                            cuts[i].start = p.start.checked_add(delta).ok_or(BAD)?;
                        } else { resize(&mut cuts[i], false, delta)?; }
                    }
                    Join => {
                        let right = pieces[neighbor(false)?];
                        if p.source != right.source || p.gain != right.gain || p.mix != right.mix
                            || p.offset + duration(p) != right.offset
                            || (source_delta(p, right.len)? - duration(&right)).abs() > 1 { return Err(BAD); }
                        let span = duration(p) + duration(&right);
                        cuts[i].len += right.len;
                        cuts[i].source_len = (span != cuts[i].len).then_some(span);
                        descendants.push((right.id,p.id));
                        removed.push(right.id);
                    }
                    _ => return Err(BAD),
                }
            }
            cuts.retain(|p| !removed.contains(&p.id));
        }
        _ => return Err(BAD),
    }
    cuts.sort_by_key(|p| (p.start, p.id));
    let mut ends = std::collections::BTreeMap::new();
    let by_id: std::collections::BTreeMap<_,_> = cuts.iter().map(|p| (p.id,p)).collect();
    if by_id.len() != cuts.len() { return Err(BAD); }
    for p in &cuts {
        check()?;
        let end = p.start.checked_add(p.len).ok_or(BAD)?;
        if p.start < 0 || p.len <= 0 || p.offset < 0 || duration(p) <= 0
            || (p.lanes != 4 && p.offset.checked_add(duration(p)).ok_or(BAD)? > *durations.get(&p.source).ok_or(BAD)?)
        { return Err(BAD); }
        for lane in [1,2,4] {
            if p.lanes & lane != 0 && ends.insert((p.track.unwrap_or_default(), lane), end)
                .is_some_and(|prev| prev > p.start) { return Err(BAD); }
        }
        if let Some(id) = p.paired_audio {
            let q = by_id.get(&id).ok_or(BAD)?;
            if p.lanes != 1 || q.lanes != 2 || p.source != q.source
                || p.start != q.start || p.len != q.len || p.offset != q.offset || duration(p) != duration(q) {
                return Err(Failure::Invalid("Unlink the soundtrack before moving just one boundary"));
            }
        }
    }
    Ok(cuts)
}
