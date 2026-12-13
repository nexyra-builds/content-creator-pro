//! CC-29 · Connect timeline elements and nested scenes to their anchors
//! Assignment: planning/tickets/CC-29.md
//! Prerequisites: CC-27, CC-28

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-29.03–06. Read-only checks take a slice as before. CC-33 supplies a
/// private scratch document and the retained IDs of already-resolved splits.
/// No draft is ever published by this function.
type Changes<'a> = (
    &'a EditPlan,
    &'a mut ProjectSnapshot,
    &'a std::collections::BTreeSet<u128>,
);
pub trait GraphInput: Sized {
    const PARTS: fn(&mut Self) -> (&[Attachment], Option<Changes<'_>>);
}
impl<T: ?Sized + AsRef<[Attachment]>> GraphInput for &T {
    const PARTS: fn(&mut Self) -> (&[Attachment], Option<Changes<'_>>) =
        |links| ((*links).as_ref(), None);
}
impl GraphInput for Changes<'_> {
    const PARTS: fn(&mut Self) -> (&[Attachment], Option<Changes<'_>>) =
        |(edit, draft, splits)| (&edit.links, Some((edit, draft, splits)));
}

/// CC-29 · Connect timeline elements and nested scenes to their anchors
///
/// Represent linked clips, secondary storylines, reusable scenes and deliberate fixed-time placements as an editable attachment graph.
///
/// Moving a demo step carries its linked layers while a fixed chapter stays in place.
///
/// # Implementation checklist
/// - [ ] `CC-29.01` Attach camera, narration, masks, cursor, words, labels, focus and sound to clip-instance anchors.
/// - [ ] `CC-29.02` Support nested compound scenes, independent sequence pins and intentional gaps.
/// - [ ] `CC-29.03` Propagate move, trim, ripple and retime through linked children.
/// - [ ] `CC-29.04` Remove generated children with deleted anchors and offer reassignment of manual children.
/// - [ ] `CC-29.05` Check cycles before mutation.
/// - [ ] `CC-29.06` Retain group structure and edited children after save.
///
/// # Required behavior and failure handling
/// Move a nested scene then remove its anchor. Verify the fixed cue, reassignment prompt and one-step restoration. Reject a cycle without changing any item.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn resolve_attachment_graph(
    ctx: &TaskContext,
    project: &ProjectSnapshot,
    mut input: impl GraphInput,
) -> Result<Vec<Attachment>, Failure> {
    use std::{
        collections::{BTreeSet, HashMap, HashSet},
        sync::atomic::Ordering,
    };
    const INVALID: Failure = Failure::Invalid("CC-29");
    const CANCELLED: Failure = Failure::Cancelled("CC-29");
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(CANCELLED);
    }
    if ctx
        .revision
        .is_some_and(|revision| revision != project.revision.0)
    {
        return Err(INVALID);
    }

    let (links, changes) = (<_ as GraphInput>::PARTS)(&mut input);
    let model = changes.as_ref().map_or(project, |(_, draft, _)| &**draft);
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(CANCELLED)
        } else {
            Ok(())
        }
    };
    let removed: BTreeSet<_> = changes
        .as_ref()
        .into_iter()
        .flat_map(|(edit, _, _)| edit.removed.iter().map(|id| id.0))
        .collect();
    // CC-29.01. A lane is bound by ordinal and occurrence, never by digest
    // alone. Audio-only items can own a graph identity without a video clip.
    let mut instances = HashMap::with_capacity(model.clips.len() + model.graphics.len());
    for (i, clip) in model.clips.iter().enumerate() {
        check()?;
        if instances.insert(clip.id.0, (Some(i), None)).is_some() {
            return Err(INVALID);
        }
    }
    for (i, g) in model.graphics.iter().enumerate() {
        check()?;
        if instances.insert(g.id.0, (None, Some(i))).is_some() {
            return Err(INVALID);
        }
    }

    // CC-29.02, .04. New edges replace the same direct relationships.
    // A pin is explicit. An unknown parent is never interpreted as one.
    let mut by_child = HashMap::with_capacity(model.attachments.len() + links.len());
    let mut ordered = Vec::with_capacity(model.attachments.len() + links.len());
    for link in &model.attachments {
        check()?;
        let id = link.child.0;
        if by_child.insert(id, ordered.len()).is_some() || removed.contains(&id) {
            return Err(INVALID);
        }
        ordered.push(link);
    }
    let mut explicit = HashSet::with_capacity(links.len());
    for link in links {
        check()?;
        let id = link.child.0;
        if !explicit.insert(id) || removed.contains(&id) {
            return Err(INVALID);
        }
        if let Some(&index) = by_child.get(&id) {
            ordered[index] = link;
        } else {
            by_child.insert(id, ordered.len());
            ordered.push(link);
        }
    }
    let mut lanes = BTreeSet::new();
    for edge in &ordered {
        check()?;
        if let Some(index) = edge.policy.mix_lane {
            if !matches!(
                edge.policy.role,
                AttachmentRole::Narration | AttachmentRole::Sound
            ) || !lanes.insert(index)
            {
                return Err(INVALID);
            }
            let lane = model.audio.get(index as usize).ok_or(INVALID)?;
            let (clip, layer) = *instances.entry(edge.child.0).or_insert((None, None));
            if layer.is_some() {
                return Err(INVALID);
            }
            if let Some(i) = clip {
                let c = &model.clips[i];
                if lane.source != c.source
                    || lane.stream != c.stream
                    || (changes.is_none() && lane.scope != c.sequence)
                {
                    return Err(INVALID);
                }
            }
        }
    }

    // CC-29.05. Validate the entire candidate before propagating a single
    // change. Walk iterative parent chains, even for deeply nested scenes.
    let mut state = vec![0u8; ordered.len()];
    let mut path = Vec::new();
    let mut result = Vec::with_capacity(ordered.len());
    for first in 0..ordered.len() {
        let mut current = first;
        while state[current] != 2 {
            check()?;
            let link = ordered[current];
            if state[current] == 1 || !instances.contains_key(&link.child.0) {
                return Err(INVALID);
            }
            state[current] = 1;
            path.push(current);
            let Some(parent) = link.parent else { break };
            if !instances.contains_key(&parent.0) {
                if removed.contains(&parent.0) && !explicit.contains(&link.child.0) {
                    break;
                }
                return Err(INVALID);
            }
            let Some(&ancestor) = by_child.get(&parent.0) else {
                break;
            };
            current = ancestor;
        }
        while let Some(index) = path.pop() {
            check()?;
            result.push(ordered[index].clone());
            state[index] = 2;
        }
    }
    let Some((edit, draft, splits)) = changes else {
        return Ok(result);
    };
    if edit.expected != project.revision
        || draft.revision != project.revision
        || project.project_id != draft.project_id
    {
        return Err(INVALID);
    }
    if edit.removed.is_empty()
        && edit.upsert.is_empty()
        && edit.overlays.is_empty()
        && edit.audio.is_empty()
    {
        return Ok(result);
    }

    // CC-29.03 / CC-26. Work in reduced seconds, without making a frame
    // clock authoritative for samples. Preserve the original grid whenever
    // possible. Finer exact grids are allowed for sequence time only.
    type Q = (i128, i128);
    let gcd = |mut a: i128, mut b: i128| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    let reduce = |n: i128, d: i128| -> Result<Q, Failure> {
        if d <= 0 || n == i128::MIN {
            return Err(INVALID);
        }
        let g = gcd(n.abs(), d);
        Ok((n / g, d / g))
    };
    let mul = |(a, b): Q, (c, d): Q| {
        let (a, d) = reduce(a, d)?;
        let (c, b) = reduce(c, b)?;
        reduce(
            a.checked_mul(c).ok_or(INVALID)?,
            b.checked_mul(d).ok_or(INVALID)?,
        )
    };
    let add = |(a, b): Q, (c, d): Q| {
        let g = gcd(b, d);
        let n = a
            .checked_mul(d / g)
            .and_then(|v| v.checked_add(c.checked_mul(b / g)?))
            .ok_or(INVALID)?;
        reduce(n, b.checked_mul(d / g).ok_or(INVALID)?)
    };
    let sub = |a: Q, b: Q| add(a, (-b.0, b.1));
    let seconds = |t: Timestamp| {
        reduce(
            i128::from(t.ticks) * i128::from(t.rate.denominator.get()),
            i128::from(t.rate.numerator.get()),
        )
    };
    let length = |s: TimeSpan| -> Result<Q, Failure> {
        let d = sub(seconds(s.end_exclusive)?, seconds(s.start)?)?;
        if d.0 <= 0 {
            return Err(INVALID);
        }
        Ok(d)
    };
    let ratio = |a: Q, b: Q| mul(a, (b.1, b.0));
    let at_rate = |a: Q, r: Rate| {
        mul(
            a,
            (
                i128::from(r.numerator.get()),
                i128::from(r.denominator.get()),
            ),
        )
    };
    let hz = |n: i128| -> Result<Rate, Failure> {
        Ok(Rate {
            numerator: NonZeroU32::new(u32::try_from(n).map_err(|_| INVALID)?).ok_or(INVALID)?,
            denominator: NonZeroU32::MIN,
        })
    };
    let stamp = |a: Q, r: Rate| -> Result<Timestamp, Failure> {
        let (v, d) = at_rate(a, r)?;
        let (ticks, rate) = if d == 1 { (v, r) } else { (a.0, hz(a.1)?) };
        Ok(Timestamp {
            ticks: i64::try_from(ticks).map_err(|_| INVALID)?,
            rate,
        })
    };
    let span = |a: Q, b: Q, r: Rate| -> Result<TimeSpan, Failure> {
        if sub(b, a)?.0 <= 0 {
            return Err(INVALID);
        }
        let rate = if at_rate(a, r)?.1 == 1 && at_rate(b, r)?.1 == 1 {
            r
        } else {
            hz((a.1 / gcd(a.1, b.1)).checked_mul(b.1).ok_or(INVALID)?)?
        };
        Ok(TimeSpan {
            start: stamp(a, rate)?,
            end_exclusive: stamp(b, rate)?,
        })
    };

    // CC-29.03. A transform maps the retained portion of the old interval
    // to the new one. Trim boundaries are in the *old* sequence. A ripple
    // is the same operation independently on each displaced root.
    #[derive(Clone, Copy)]
    struct Transform {
        start: Q,
        origin: Q,
        dest: Q,
        scale: Q,
        head: Option<Q>,
        tail: Option<Q>,
    }
    let project_time = |t: Transform, x: Q| add(t.dest, mul(sub(x, t.origin)?, t.scale)?);
    let transform = |old: TimeSpan,
                     new: TimeSpan,
                     handles: Option<(TimeSpan, TimeSpan)>|
     -> Result<Transform, Failure> {
        let start = seconds(old.start)?;
        let end = seconds(old.end_exclusive)?;
        let (mut origin, mut finish) = (start, end);
        if let Some((a, b)) = handles {
            let speed = ratio(length(old)?, length(a)?)?;
            origin = add(
                start,
                mul(sub(seconds(b.start)?, seconds(a.start)?)?, speed)?,
            )?;
            finish = add(
                start,
                mul(sub(seconds(b.end_exclusive)?, seconds(a.start)?)?, speed)?,
            )?;
        }
        Ok(Transform {
            start,
            origin,
            dest: seconds(new.start)?,
            scale: ratio(length(new)?, sub(finish, origin)?)?,
            head: (sub(origin, start)?.0 > 0).then_some(origin),
            tail: (sub(finish, end)?.0 < 0).then_some(finish),
        })
    };
    let maps: HashMap<_, _> = project
        .maps
        .iter()
        .enumerate()
        .map(|(i, m)| (m.clip.0, i))
        .collect();
    let mut cropped = HashMap::new();
    let mut warps = HashMap::new();
    let mut authored = BTreeSet::new();
    // CC-29.03 / CC-33.04. Only real child edits take ownership. Do not
    // convert regenerated or unchanged values on a no-op gesture.
    let requested: HashSet<_> = edit
        .upsert
        .iter()
        .map(|c| c.id.0)
        .chain(edit.overlays.iter().map(|g| g.id.0))
        .collect();
    let mut old_ranges = HashMap::with_capacity(requested.len());
    for c in &project.clips {
        check()?;
        if requested.contains(&c.id.0) {
            old_ranges.insert(c.id.0, (c.sequence, Some(c), None));
        }
    }
    if !edit.overlays.is_empty() {
        for g in &project.graphics {
            check()?;
            if requested.contains(&g.id.0) {
                old_ranges.insert(g.id.0, (g.placement.range, None, Some(g)));
            }
        }
    }
    let mut dead_lanes = BTreeSet::new();
    for link in &project.attachments {
        if let Some(index) = link.policy.mix_lane {
            let lane = project.audio.get(index as usize).ok_or(INVALID)?;
            old_ranges
                .entry(link.child.0)
                .or_insert((lane.scope, None, None));
            if removed.contains(&link.child.0) {
                dead_lanes.insert(index);
            }
        }
    }
    for c in &edit.upsert {
        check()?;
        if let Some(&(seq, Some(old), _)) = old_ranges.get(&c.id.0) {
            if old == c {
                continue;
            }
            authored.insert(c.id.0);
            if seq != c.sequence || old.original != c.original {
                let handles = (old.source == c.source && old.stream == c.stream)
                    .then_some((old.original, c.original));
                let mut t = transform(seq, c.sequence, handles)?;
                // CC-29.03 / CC-28.02–04. A source trim of a ramp or
                // reverse pass is not proportional to the output duration.
                // Ask the same inverse map used for markers. Never pick a
                // replay arbitrarily or guess a cut inside a silent hold.
                if let Some((a, b)) = handles
                    && a != b
                    && let Some(&index) = maps.get(&c.id.0)
                    && !matches!(project.maps[index].segments.as_slice(), [s]
                        if s.knots.is_empty() && s.from==a.start && s.to==a.end_exclusive && s.sequence==seq)
                {
                    use crate::cc_028::{MapQuery, Projections, compile_time_map};
                    let segments = &project.maps[index].segments;
                    let first = segments.first().ok_or(INVALID)?;
                    let last = segments.last().ok_or(INVALID)?;
                    let reverse = first.from.ticks > first.to.ticks;
                    let (low, high) = if reverse {
                        (last.to, first.from)
                    } else {
                        (first.from, last.to)
                    };
                    if low != a.start
                        || high != a.end_exclusive
                        || segments.iter().any(|s| {
                            s.from.ticks == s.to.ticks || (s.from.ticks > s.to.ticks) != reverse
                        })
                        || segments.windows(2).any(|p| p[0].to != p[1].from)
                    {
                        return Err(INVALID);
                    }
                    let mut queries = Vec::with_capacity(2);
                    let (mut origin, mut finish) =
                        (seconds(seq.start)?, seconds(seq.end_exclusive)?);
                    if b.start != a.start {
                        queries.push(MapQuery::Marker(b.start));
                    }
                    if b.end_exclusive != a.end_exclusive {
                        queries.push(MapQuery::Marker(b.end_exclusive));
                    }
                    let mut positions = Vec::new();
                    compile_time_map(
                        ctx,
                        old,
                        (
                            segments,
                            Projections {
                                pts: &[],
                                sink: seq.start.rate,
                                queries: &queries,
                                results: &mut positions,
                            },
                        ),
                    )
                    .map_err(|e| {
                        if matches!(e, Failure::Cancelled(_)) {
                            CANCELLED
                        } else {
                            INVALID
                        }
                    })?;
                    if positions.len() != queries.len() {
                        return Err(INVALID);
                    }
                    for (idx, hit) in positions.into_iter().enumerate() {
                        if hit.query != idx {
                            return Err(INVALID);
                        }
                        let is_low = idx == 0 && b.start != a.start;
                        if is_low != reverse {
                            origin = seconds(hit.sequence)?;
                        } else {
                            finish = seconds(hit.sequence)?;
                        }
                    }
                    t.origin = origin;
                    t.head = (origin != t.start).then_some(origin);
                    t.tail = (finish != seconds(seq.end_exclusive)?).then_some(finish);
                    t.scale = ratio(length(c.sequence)?, sub(finish, origin)?)?;
                }
                warps.insert(c.id.0, t);
            }
        }
    }
    for g in &edit.overlays {
        check()?;
        if let Some(&(seq, _, Some(old))) = old_ranges.get(&g.id.0) {
            if old == g {
                continue;
            }
            authored.insert(g.id.0);
            if seq != g.placement.range {
                warps.insert(g.id.0, transform(seq, g.placement.range, None)?);
            }
        }
    }
    // CC-29.03. A drag with unchanged handles, clock and duration is
    // a checked integer translation. Pass that delta down pure graphics
    // subtrees without materializing rational transforms for every leaf.
    let mut shifts = HashMap::new();
    for c in &edit.upsert {
        if let Some(&(seq, Some(old), _)) = old_ranges.get(&c.id.0)
            && authored.contains(&c.id.0)
            && old.original == c.original
            && seq.start.rate == c.sequence.start.rate
            && let Some(dx) = c.sequence.start.ticks.checked_sub(seq.start.ticks)
            && seq.end_exclusive.ticks.checked_add(dx) == Some(c.sequence.end_exclusive.ticks)
        {
            shifts.insert(c.id.0, (seq.start.rate, dx));
        }
    }
    let mut deleted = removed;
    let mut decisions = Vec::new();
    // CC-29.03–04. Resolve each edge once in ancestor order. Explicit
    // reparenting keeps the child's authored placement. A separate upsert
    // may also move it. Never infer a trigger from its visual leading edge.
    for link in &mut result {
        check()?;
        let id = link.child.0;
        let &(clip, layer) = instances.get(&id).ok_or(INVALID)?;
        let lane = link.policy.mix_lane;
        let explicit_link = explicit.contains(&id);
        let old = old_ranges.get(&id).map(|&(range, ..)| range);
        let current = if let Some(i) = clip {
            draft.clips[i].sequence
        } else if let Some(i) = layer {
            draft.graphics[i].placement.range
        } else {
            draft.audio[lane.ok_or(INVALID)? as usize].scope
        };
        // CC-29.04. A gain, role or mute edit is a correction even if
        // the user never moved the lane. Protect it on anchor deletion.
        if !edit.audio.is_empty()
            && let Some(index) = lane
            && let Some(before) = project.audio.get(index as usize)
            && before != &draft.audio[index as usize]
        {
            authored.insert(id);
            if clip.is_none() && before.scope != current {
                warps.insert(id, transform(before.scope, current, None)?);
            }
        }
        if authored.contains(&id) && !explicit_link {
            link.policy.generated = false;
        }
        let mut lost = false;
        if let Some(parent) = link.parent.map(|p| p.0) {
            if deleted.contains(&parent) {
                if explicit_link {
                    return Err(INVALID);
                }
                lost = true;
            } else if !explicit_link && !splits.contains(&parent) {
                let mut parent_warp = warps.get(&parent).copied();
                if let Some(&(rate, dx)) = shifts.get(&parent) {
                    if let Some(i) = layer
                        && !authored.contains(&id)
                        && rate == current.start.rate
                    {
                        let range = &mut draft.graphics[i].placement.range;
                        range.start.ticks = range.start.ticks.checked_add(dx).ok_or(INVALID)?;
                        range.end_exclusive.ticks =
                            range.end_exclusive.ticks.checked_add(dx).ok_or(INVALID)?;
                        shifts.insert(id, (rate, dx));
                        continue;
                    }
                    if parent_warp.is_none() {
                        let dest = seconds(Timestamp { ticks: dx, rate })?;
                        parent_warp = Some(Transform {
                            start: (0, 1),
                            origin: (0, 1),
                            dest,
                            scale: (1, 1),
                            head: None,
                            tail: None,
                        });
                    }
                }
                if let Some(prev) = old
                    && authored.contains(&id)
                    && prev != current
                {
                    // A directly moved child also moves its attachment point.
                    let mut offset = add(
                        seconds(link.offset)?,
                        sub(seconds(current.start)?, seconds(prev.start)?)?,
                    )?;
                    if let Some(t) = parent_warp {
                        offset = sub(offset, sub(t.dest, t.start)?)?;
                    }
                    link.offset = stamp(offset, link.offset.rate)?;
                } else if let Some(t) = parent_warp {
                    let trigger = add(t.start, seconds(link.offset)?)?;
                    let left = seconds(current.start)?;
                    let right = seconds(current.end_exclusive)?;
                    let (mut a, mut b) = (left, right);
                    let output = link.policy.timing == AttachmentTiming::Output;
                    let mut anchor = trigger;
                    if let Some(head) = t.head {
                        if sub(trigger, head)?.0 < 0 {
                            if output || sub(right, head)?.0 <= 0 || trigger != left {
                                lost = true;
                            } else {
                                anchor = head;
                            }
                        }
                        if !output && sub(a, head)?.0 < 0 {
                            a = head;
                        }
                    }
                    if let Some(tail) = t.tail {
                        if sub(trigger, tail)?.0 >= 0 {
                            lost = true;
                        }
                        if !output && sub(b, tail)?.0 > 0 {
                            b = tail;
                        }
                    }
                    lost |= sub(b, a)?.0 <= 0;
                    if !lost {
                        let target = project_time(t, anchor)?;
                        link.offset = stamp(sub(target, t.dest)?, link.offset.rate)?;
                        let (start, end) = if output {
                            let shift = sub(target, trigger)?;
                            (add(left, shift)?, add(right, shift)?)
                        } else {
                            (project_time(t, a)?, project_time(t, b)?)
                        };
                        let next = span(start, end, current.start.rate)?;
                        let child = Transform {
                            start: left,
                            origin: a,
                            dest: start,
                            scale: if output { (1, 1) } else { t.scale },
                            head: (a != left).then_some(a),
                            tail: (b != right).then_some(b),
                        };
                        if let Some(i) = clip {
                            let c = &mut draft.clips[i];
                            c.sequence = next;
                            if (a != left || b != right) && maps.contains_key(&id) {
                                // Read the retained native handles from the
                                // clipped map, including reverse and ramps.
                                cropped.insert(id, c.original);
                            } else if a != left || b != right {
                                let slope = ratio(length(c.original)?, length(current)?)?;
                                let src = seconds(c.original.start)?;
                                let native = c.original.start.rate;
                                c.original = span(
                                    add(src, mul(sub(a, left)?, slope)?)?,
                                    add(src, mul(sub(b, left)?, slope)?)?,
                                    native,
                                )?;
                                if c.original.start.rate != native {
                                    return Err(INVALID);
                                }
                            }
                        } else if let Some(i) = layer {
                            let g = &mut draft.graphics[i];
                            g.placement.range = next;
                            // Motion keys are relative, unlike absolute audio
                            // automation points. Pure translations cost no work.
                            if child.scale != (1, 1) || child.head.is_some() {
                                for curve in &mut g.motion {
                                    for (dt, _) in &mut curve.keys {
                                        check()?;
                                        let local = reduce(
                                            i128::try_from(dt.as_nanos()).map_err(|_| INVALID)?,
                                            1_000_000_000,
                                        )?;
                                        let rel = mul(sub(local, sub(a, left)?)?, child.scale)?;
                                        let (n, d) = mul(rel, (1_000_000_000, 1))?;
                                        let ns = n.max(0).checked_add(d / 2).ok_or(INVALID)? / d;
                                        *dt = Duration::new(
                                            u64::try_from(ns / 1_000_000_000)
                                                .map_err(|_| INVALID)?,
                                            (ns % 1_000_000_000) as u32,
                                        );
                                    }
                                }
                            }
                        }
                        warps.insert(id, child);
                    }
                }
            }
        } else if !explicit_link
            && let Some(prev) = old
            && prev != current
        {
            link.offset = stamp(
                add(
                    seconds(link.offset)?,
                    sub(seconds(current.start)?, seconds(prev.start)?)?,
                )?,
                link.offset.rate,
            )?;
        }
        if lost {
            if link.policy.generated {
                deleted.insert(id);
                if let Some(index) = lane {
                    dead_lanes.insert(index);
                }
            } else {
                decisions.push(id);
            }
            continue;
        }
        if let Some(index) = lane
            && let Some(&t) = warps.get(&id)
        {
            let track = &mut draft.audio[index as usize];
            // An ordered mix proposal also carries unchanged tracks.
            // Apply the inherited move unless this lane was moved explicitly.
            if edit.audio.is_empty()
                || project
                    .audio
                    .get(index as usize)
                    .is_some_and(|before| before.scope == track.scope)
            {
                let range = track.scope;
                let end = match t.tail {
                    Some(end) => end,
                    None => seconds(range.end_exclusive)?,
                };
                track.scope = span(t.dest, project_time(t, end)?, range.start.rate)?;
                for (at, _) in &mut track.gain.points {
                    check()?;
                    *at = stamp(project_time(t, seconds(*at)?)?, at.rate)?;
                }
            }
        }
    }
    if !decisions.is_empty() {
        return Err(Failure::Reassign(decisions));
    }
    if !deleted.is_empty() {
        result.retain(|link| !deleted.contains(&link.child.0));
    }
    if !dead_lanes.is_empty() {
        // CC-29.04. Compact the mix once and keep surviving ordinal bindings.
        let mut remap = Vec::with_capacity(draft.audio.len());
        let mut next = 0u32;
        draft.audio.retain(|_| {
            let keep = !dead_lanes.contains(&(remap.len() as u32));
            remap.push(keep.then_some(next));
            if keep {
                next += 1;
            }
            keep
        });
        for link in &mut result {
            if let Some(index) = &mut link.policy.mix_lane {
                *index = remap[*index as usize].ok_or(INVALID)?;
            }
        }
    }

    // CC-29.03 / CC-28.01–04. Sequence positions and ramp keys move in
    // the same exact transform. Preserve source PTS, reverse direction,
    // holds and gaps. Speed is source time per sequence second.
    for map in &mut draft.maps {
        if deleted.contains(&map.clip.0) {
            continue;
        }
        let Some(&t) = warps.get(&map.clip.0) else {
            continue;
        };
        let mut kept = 0;
        for i in 0..map.segments.len() {
            let segment = &mut map.segments[i];
            check()?;
            let left = seconds(segment.sequence.start)?;
            let right = seconds(segment.sequence.end_exclusive)?;
            let (mut a, mut b) = (left, right);
            if let Some(head) = t.head
                && sub(a, head)?.0 < 0
            {
                a = head;
            }
            if let Some(tail) = t.tail
                && sub(b, tail)?.0 > 0
            {
                b = tail;
            }
            if sub(b, a)?.0 <= 0 {
                continue;
            }
            if a != left || b != right {
                let from = seconds(segment.from)?;
                let to = seconds(segment.to)?;
                let slope = ratio(sub(to, from)?, sub(right, left)?)?;
                if !segment.knots.is_empty() {
                    // A cut through a curve needs its velocity and integral
                    // at both new boundaries, never a straight-line estimate.
                    let mut knots = Vec::new();
                    let mut area = (0, 1);
                    let mut pos = from;
                    for pair in segment.knots.windows(2) {
                        check()?;
                        let (x, y) = (seconds(pair[0].0)?, seconds(pair[1].0)?);
                        let (v, w) = (seconds(pair[0].1)?, seconds(pair[1].1)?);
                        let accel = ratio(sub(w, v)?, sub(y, x)?)?;
                        let mut start = x;
                        let mut stop = y;
                        if sub(a, x)?.0 > 0 {
                            start = a;
                        }
                        if sub(b, y)?.0 < 0 {
                            stop = b;
                        }
                        let integrate = |dx: Q| mul(dx, add(v, mul(mul(dx, accel)?, (1, 2))?)?);
                        let directed = |q: Q| if slope.0 < 0 { (-q.0, q.1) } else { q };
                        if sub(stop, start)?.0 > 0 {
                            let dx = sub(start, x)?;
                            let dy = sub(stop, x)?;
                            if knots.is_empty() {
                                pos = add(from, directed(add(area, integrate(dx)?)?))?;
                                segment.from = stamp(pos, segment.from.rate)?;
                                knots.push((
                                    stamp(start, pair[0].0.rate)?,
                                    stamp(add(v, mul(dx, accel)?)?, pair[0].1.rate)?,
                                ));
                            }
                            pos = add(pos, directed(sub(integrate(dy)?, integrate(dx)?)?))?;
                            knots.push((
                                stamp(stop, pair[1].0.rate)?,
                                stamp(add(v, mul(dy, accel)?)?, pair[1].1.rate)?,
                            ));
                        }
                        area = add(area, integrate(sub(y, x)?)?)?;
                    }
                    segment.to = stamp(pos, segment.to.rate)?;
                    segment.knots = knots;
                } else {
                    segment.from =
                        stamp(add(from, mul(sub(a, left)?, slope)?)?, segment.from.rate)?;
                    segment.to = stamp(add(from, mul(sub(b, left)?, slope)?)?, segment.to.rate)?;
                }
            }
            segment.sequence = span(
                project_time(t, a)?,
                project_time(t, b)?,
                segment.sequence.start.rate,
            )?;
            for (at, speed) in &mut segment.knots {
                check()?;
                *at = stamp(project_time(t, seconds(*at)?)?, segment.sequence.start.rate)?;
                *speed = stamp(ratio(seconds(*speed)?, t.scale)?, speed.rate)?;
            }
            map.segments.swap(kept, i);
            kept += 1;
        }
        map.segments.truncate(kept);
        if let Some(old) = cropped.get(&map.clip.0) {
            let index = instances
                .get(&map.clip.0)
                .and_then(|i| i.0)
                .ok_or(INVALID)?;
            let mut low = seconds(old.end_exclusive)?;
            let mut high = seconds(old.start)?;
            for segment in &map.segments {
                for time in [segment.from, segment.to] {
                    let value = seconds(time)?;
                    if sub(value, low)?.0 < 0 {
                        low = value;
                    }
                    if sub(value, high)?.0 > 0 {
                        high = value;
                    }
                }
            }
            // A pure hold retains its original source handles. It still
            // needs the picture interval containing the held timestamp.
            if low != high
                && !map
                    .segments
                    .iter()
                    .any(|s| s.from == s.to && seconds(s.from) == Ok(high))
            {
                draft.clips[index].original = span(low, high, old.start.rate)?;
            }
        }
    }
    if !deleted.is_empty() {
        draft.clips.retain(|c| !deleted.contains(&c.id.0));
        draft.graphics.retain(|g| !deleted.contains(&g.id.0));
        draft.maps.retain(|m| !deleted.contains(&m.clip.0));
    }
    check()?;
    Ok(result)
}
