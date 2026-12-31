//! CC-33 · Commit edits through one reversible Rust command path
//! Assignment: planning/tickets/CC-33.md
//! Prerequisites: CC-32

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-33 · Commit edits through one reversible Rust command path
///
/// Centralize timeline and automation writes behind a revision-checked transaction that records inverse operations and invalidations.
///
/// Undo and redo survive restart, and a completed drag or automation pass appears as one logical edit.
///
/// # Implementation checklist
/// - [ ] `CC-33.01` Validate expected revision, locks, scope and graph invariants.
/// - [ ] `CC-33.02` Apply model change, inverse, affected ranges and journal entry atomically.
/// - [ ] `CC-33.03` Preview continuous gestures transiently and commit once at release.
/// - [ ] `CC-33.04` Discard cancelled gestures and skip no-op revisions.
/// - [ ] `CC-33.05` Persist undo and redo with explicit retention and no fixed action quota.
/// - [ ] `CC-33.06` Invalidate only dependent preview and analysis regions.
///
/// # Required behavior and failure handling
/// Perform more than 40 edits, restart, undo and redo. Force a failed write and a stale automation completion. Neither may partly update the project or its history.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn commit_reversible_edit(
    ctx: &TaskContext,
    project: &ProjectSnapshot,
    request: &EditRequest<'_>,
    restored: Option<ProjectSnapshot>,
) -> Result<ProjectUpdate, Failure> {
    use std::{
        collections::{BTreeMap, BTreeSet},
        sync::atomic::Ordering,
    };
    const INVALID: Failure = Failure::Invalid("CC-33");
    const CANCELLED: Failure = Failure::Cancelled("CC-33");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(CANCELLED)
        } else {
            Ok(())
        }
    };
    let domain_error = |error: Failure| match error {
        Failure::Cancelled(_) => CANCELLED,
        Failure::Invalid(_) => INVALID,
        Failure::Reassign(ids) => Failure::Reassign(ids),
        _ => Failure::Unavailable("CC-33"),
    };

    // CC-33.01, .04. Even a no-op must target the right project and head.
    check()?;
    if matches!(request.action, EditAction::Cancel) {
        return Err(CANCELLED);
    }
    if ctx
        .project
        .is_some_and(|id| id.to_string() != project.project_id)
        || request.expected != project.revision
        || ctx.revision.is_some_and(|r| r != request.expected.0)
        || matches!(request.retention, HistoryRetention::Since(r) if r.0 > request.expected.0)
    {
        return Err(INVALID);
    }
    // CC-30.04. A caller can add temporary locks, never bypass saved ones.
    let saved = &project.settings.intent;
    let locked: BTreeSet<_> = request
        .locked
        .iter()
        .chain(&saved.locked)
        .map(|id| id.0)
        .collect();
    let audio_locked = request.audio_locked || saved.audio_locked;
    let mut selected = BTreeSet::new();
    match request.scope {
        Selection::Range(span) => {
            let rate = |r: Rate| {
                crate::time::Rate::new(r.numerator.get(), r.denominator.get()).map_err(|_| INVALID)
            };
            if rate(span.start.rate)? != rate(span.end_exclusive.rate)?
                || span.start.ticks >= span.end_exclusive.ticks
            {
                return Err(INVALID);
            }
        }
        Selection::Clips(ids) => {
            if ids.is_empty() || ids.iter().any(|id| !selected.insert(id.0)) {
                return Err(INVALID);
            }
        }
        Selection::Moment(_) | Selection::WholeVideo => {}
    }

    // Compare half-open positions across clocks without rounding. Each
    // product is bounded by 2^63 × (2^32 - 1)^2, which fits in i128.
    let compare = |a: Timestamp, b: Timestamp| {
        let left = i128::from(a.ticks)
            * i128::from(a.rate.denominator.get())
            * i128::from(b.rate.numerator.get());
        let right = i128::from(b.ticks)
            * i128::from(b.rate.denominator.get())
            * i128::from(a.rate.numerator.get());
        left.cmp(&right)
    };
    // CC-33.02–05. Only the storage owner can supply a historical document.
    // Replay takes its contents, never its revision number. A gesture is
    // always evaluated against the committed base, including on release.
    // CC-29.03 / CC-33.01. A selected scene authorizes inherited edits
    // to its descendants only. Explicit edits still require their own scope.
    let mut inherited = BTreeSet::new();
    let draft = match (request.action, restored) {
        // CC-35.06. Relinking is a location-only edit. The old source identity,
        // track inventory, metadata, and every timing/edit object survive it.
        // The caller supplies freshly verified CC-35 replacements; the writer
        // commits this result and its inverse under the same revision lock.
        (EditAction::Relink(replacements), None) => {
            if !matches!(request.scope, Selection::WholeVideo) {
                return Err(INVALID);
            }
            let mut draft = crate::cc_030::snapshot_project_v2(ctx, project, &project.settings)
                .map_err(domain_error)?;
            let mut seen = BTreeSet::new();
            for replacement in replacements {
                check()?;
                if !seen.insert(replacement.id.0)
                    || replacement.original.path.as_os_str().is_empty()
                {
                    return Err(INVALID);
                }
                let current = draft
                    .media
                    .iter_mut()
                    .find(|source| source.id == replacement.id)
                    .ok_or(INVALID)?;
                if current.original.sha256 != replacement.original.sha256
                    || current.original.bytes != replacement.original.bytes
                    || current.streams != replacement.streams
                    || current.metadata != replacement.metadata
                    || current
                        .sampled_sha256
                        .is_some_and(|sample| Some(sample) != replacement.sampled_sha256)
                {
                    return Err(INVALID);
                }
                current.original.path.clone_from(&replacement.original.path);
                current.sampled_sha256 = replacement.sampled_sha256;
            }
            draft
        }
        // CC-30 / CC-33. Settings are a single reversible document edit,
        // subject to the same revision check as a timeline operation.
        (EditAction::PlaceMedia(settings, _) | EditAction::PlaceBatch(settings, _) | EditAction::ImportBatch(settings, _), None) => {
            let inventory = matches!(request.action, EditAction::ImportBatch(..));
            if inventory && project.settings.intent.splices.is_some()
                && settings.intent.splices != project.settings.intent.splices {
                return Err(INVALID);
            }
            let sources = match request.action {
                EditAction::PlaceMedia(_, source) => std::slice::from_ref(source),
                EditAction::PlaceBatch(_, sources) | EditAction::ImportBatch(_, sources) => sources,
                _ => unreachable!(),
            };
            if !matches!(request.scope, Selection::WholeVideo) || sources.is_empty() {
                return Err(INVALID);
            }
            let mut ids: BTreeSet<_> = project.media.iter().map(|m| m.id.0).collect();
            let placed: BTreeSet<_> = settings.intent.splices.iter().flatten().map(|p| p.source).collect();
            for source in sources {
                check()?;
                if source.id.0 != source.original.sha256 || source.original.path.as_os_str().is_empty()
                    || source.streams.is_empty() || placed.contains(&source.id.0) == inventory || !ids.insert(source.id.0)
                {
                    return Err(INVALID);
                }
            }
            let mut draft = crate::cc_030::snapshot_project_v2(ctx,project,&project.settings).map_err(domain_error)?;
            draft.media.extend_from_slice(sources);
            draft.settings = settings.clone();
            draft
        }
        (EditAction::RemoveMedia(id), None) => {
            // CC-51 / CC-33. Never unlink the original or walk paths from
            // the document. Validate all remaining references before commit.
            if !matches!(request.scope, Selection::WholeVideo) || !locked.is_empty() || audio_locked {
                return Err(INVALID);
            }
            let mut draft = crate::cc_030::snapshot_project_v2(ctx,project,&project.settings).map_err(domain_error)?;
            let index = draft.media.iter().position(|m| m.id == id).ok_or(INVALID)?;
            draft.media.remove(index);
            draft.settings.intent.stream_info.remove(&id.0);
            draft.settings.intent.trade_show.remove(&id.0);
            if let Some(cuts) = &mut draft.settings.intent.splices {
                cuts.retain(|p| p.source != id.0);
                draft.settings.intent.acoustic.retain(|e|cuts.iter().any(|p|p.id==e.clip));
                draft.settings.intent.transitions.retain(|t| [t.left,t.right].iter().all(|id|cuts.iter().any(|p|p.id==*id)));
            }
            draft
        }
        (EditAction::Settings(settings), None) => {
            if !matches!(request.scope, Selection::WholeVideo) {
                return Err(INVALID);
            }
            crate::cc_030::snapshot_project_v2(ctx, project, settings).map_err(domain_error)?
        }
        (EditAction::Undo | EditAction::Redo, Some(mut prior)) => {
            if prior.project_id != project.project_id || prior.revision.0 >= project.revision.0 {
                return Err(INVALID);
            }
            prior.revision = project.revision;
            prior
        }
        (EditAction::Preview(edit) | EditAction::Apply(edit), None) => {
            if edit.expected != request.expected || (!selected.is_empty() && !edit.audio.is_empty())
            {
                return Err(INVALID);
            }
            // CC-33.01, .03. Reject non-finite presentation data before
            // preview. The storage writer cannot represent it on release.
            let finite_rect = |r: &Rect| {
                r.origin.x.is_finite()
                    && r.origin.y.is_finite()
                    && r.width.is_finite()
                    && r.height.is_finite()
            };
            for lane in &edit.audio {
                for (_, value) in &lane.gain.points {
                    check()?;
                    if !value.is_finite() {
                        return Err(INVALID);
                    }
                }
            }
            let mut removed = BTreeSet::new();
            for id in &edit.removed {
                check()?;
                if !removed.insert(id.0) {
                    return Err(INVALID);
                }
            }
            let mut draft = ProjectSnapshot {
                project_id: project.project_id.clone(),
                revision: project.revision,
                settings: project.settings.clone(),
                media: project.media.clone(),
                dependencies: project.dependencies.clone(),
                dependency_versions: project.dependency_versions.clone(),
                clips: project
                    .clips
                    .iter()
                    .filter(|c| !removed.contains(&c.id.0))
                    .cloned()
                    .collect(),
                graphics: project
                    .graphics
                    .iter()
                    .filter(|g| !removed.contains(&g.id.0))
                    .cloned()
                    .collect(),
                maps: project
                    .maps
                    .iter()
                    .filter(|m| !removed.contains(&m.clip.0))
                    .cloned()
                    .collect(),
                attachments: project
                    .attachments
                    .iter()
                    .filter(|a| !removed.contains(&a.child.0))
                    .cloned()
                    .collect(),
                audio: if edit.audio.is_empty() {
                    project.audio.clone()
                } else {
                    edit.audio.clone()
                },
            };
            if !removed.is_empty() {
                let mut known = removed.clone();
                for c in &project.clips {
                    known.remove(&c.id.0);
                }
                for g in &project.graphics {
                    known.remove(&g.id.0);
                }
                for link in &project.attachments {
                    if link.policy.mix_lane.is_some() {
                        known.remove(&link.child.0);
                    }
                }
                if !known.is_empty() {
                    return Err(INVALID);
                }
            }

            // Media identity survives a repeated import from another path.
            // It must never change the original path of an existing source.
            let mut assets: BTreeMap<_, _> = draft
                .media
                .iter()
                .map(|s| (s.id.0, (s.original.sha256, s.original.bytes)))
                .collect();
            for media in &edit.media {
                check()?;
                let original = &media.original;
                if media.id.0 != original.sha256 || original.path.as_os_str().is_empty() {
                    return Err(INVALID);
                }
                if media
                    .streams
                    .iter()
                    .any(|s| s.geometry.as_ref().is_some_and(|r| !finite_rect(r)))
                {
                    return Err(INVALID);
                }
                let fingerprint = (original.sha256, original.bytes);
                if let Some(old) = assets.insert(media.id.0, fingerprint) {
                    if old != fingerprint {
                        return Err(INVALID);
                    }
                } else {
                    draft.media.push(media.clone());
                }
            }

            // A clip and a graphic cannot claim the same occurrence. Update
            // existing objects in place so other layers keep their ordering.
            let clips: BTreeMap<_, _> = draft
                .clips
                .iter()
                .enumerate()
                .map(|(i, c)| (c.id.0, i))
                .collect();
            // CC-29.03. Dragging a root does not upsert every graphic.
            // The graph already indexes these descendants for propagation.
            let graphics: BTreeMap<_, _> = if edit.overlays.is_empty() {
                BTreeMap::new()
            } else {
                draft
                    .graphics
                    .iter()
                    .enumerate()
                    .map(|(i, g)| (g.id.0, i))
                    .collect()
            };
            let mut proposed = BTreeSet::new();
            for clip in &edit.upsert {
                check()?;
                if removed.contains(&clip.id.0) || !proposed.insert(clip.id.0) {
                    return Err(INVALID);
                }
                if let Some(&at) = clips.get(&clip.id.0) {
                    draft.clips[at] = clip.clone();
                } else {
                    draft.clips.push(clip.clone());
                }
            }
            for layer in &edit.overlays {
                check()?;
                if removed.contains(&layer.id.0)
                    || !proposed.insert(layer.id.0)
                    || !finite_rect(&layer.placement.bounds)
                {
                    return Err(INVALID);
                }
                for curve in &layer.motion {
                    for (_, sample) in &curve.keys {
                        check()?;
                        if !sample.offset.x.is_finite()
                            || !sample.offset.y.is_finite()
                            || !sample.scale.is_finite()
                            || !sample.opacity.is_finite()
                        {
                            return Err(INVALID);
                        }
                    }
                }
                if let Some(&at) = graphics.get(&layer.id.0) {
                    draft.graphics[at] = layer.clone();
                } else {
                    draft.graphics.push(layer.clone());
                }
            }
            // CC-27.02–05 / CC-29.03 / CC-33.01. Validate the proposed
            // lane before publishing either the gesture or its revision.
            // Sort references only. The authored order is part of undo.
            let connected = !project.attachments.is_empty()
                || !edit.links.is_empty()
                || !saved.angles.is_empty();
            let mut split_parents = BTreeSet::new();
            if !edit.upsert.is_empty()
                && (!connected || edit.upsert.iter().any(|c| !clips.contains_key(&c.id.0)))
            {
                let touched: BTreeSet<_> =
                    edit.upsert.iter().map(|c| (c.source.0, c.stream)).collect();
                let mut lane: Vec<_> = draft
                    .clips
                    .iter()
                    .filter(|c| touched.contains(&(c.source.0, c.stream)))
                    .collect();
                lane.sort_unstable_by(|a, b| {
                    a.source
                        .0
                        .cmp(&b.source.0)
                        .then_with(|| a.stream.cmp(&b.stream))
                        .then_with(|| compare(a.sequence.start, b.sequence.start))
                });
                let mut original_clips = BTreeMap::new();
                if !draft.attachments.is_empty()
                    && edit.upsert.iter().any(|c| !clips.contains_key(&c.id.0))
                {
                    for c in &project.clips {
                        check()?;
                        if proposed.contains(&c.id.0) {
                            original_clips.insert(c.id.0, c);
                        }
                    }
                }
                let mut splits = BTreeMap::new();
                for pair in lane.windows(2) {
                    check()?;
                    let (left, right) = (pair[0], pair[1]);
                    if left.source != right.source || left.stream != right.stream {
                        continue;
                    }
                    match compare(left.sequence.end_exclusive, right.sequence.start) {
                        // An overlapping follower may itself be moving.
                        // Check all final connected lanes after propagation.
                        std::cmp::Ordering::Greater if connected => continue,
                        std::cmp::Ordering::Greater => return Err(INVALID),
                        std::cmp::Ordering::Less => continue,
                        std::cmp::Ordering::Equal => {}
                    }
                    // A split retains one old identity and introduces one
                    // new one. Never infer an association from proximity or
                    // a shared asset alone. Both original and sequence
                    // handles must partition exactly the same old instance.
                    if original_clips.is_empty() {
                        continue;
                    }
                    let retained = match (
                        clips.contains_key(&left.id.0),
                        clips.contains_key(&right.id.0),
                    ) {
                        (true, false) => left.id,
                        (false, true) => right.id,
                        _ => continue,
                    };
                    let Some(old) = original_clips.get(&retained.0) else {
                        continue;
                    };
                    if old.source != left.source
                        || old.stream != left.stream
                        || !compare(left.sequence.start, old.sequence.start).is_eq()
                        || !compare(right.sequence.end_exclusive, old.sequence.end_exclusive)
                            .is_eq()
                        || !compare(left.original.start, old.original.start).is_eq()
                        || !compare(left.original.end_exclusive, right.original.start).is_eq()
                        || !compare(right.original.end_exclusive, old.original.end_exclusive)
                            .is_eq()
                    {
                        continue;
                    }
                    let duration = |span: TimeSpan| -> Result<Timestamp, Failure> {
                        Ok(Timestamp {
                            ticks: span
                                .end_exclusive
                                .ticks
                                .checked_sub(span.start.ticks)
                                .filter(|t| *t > 0)
                                .ok_or(INVALID)?,
                            rate: span.start.rate,
                        })
                    };
                    if splits
                        .insert(
                            retained.0,
                            (
                                left.id,
                                right.id,
                                duration(left.sequence)?,
                                duration(old.sequence)?,
                            ),
                        )
                        .is_some()
                    {
                        return Err(INVALID);
                    }
                }
                // Explicit reassignments and fixed-time pins take precedence.
                // Signed attachment offsets are relative to the parent start.
                if !splits.is_empty() {
                    split_parents.extend(splits.keys().copied());
                    let explicit: BTreeSet<_> = edit.links.iter().map(|l| l.child.0).collect();
                    for link in &mut draft.attachments {
                        check()?;
                        let Some(parent) = link.parent else { continue };
                        let Some(&(left, right, cut, end)) = splits.get(&parent.0) else {
                            continue;
                        };
                        if explicit.contains(&link.child.0)
                            || link.offset.ticks < 0
                            || compare(link.offset, end).is_ge()
                        {
                            continue;
                        }
                        if compare(link.offset, cut).is_lt() {
                            link.parent = Some(left);
                            continue;
                        }
                        // The right half owns equality. Subtract the cut in
                        // exact rational time even for mixed sample clocks.
                        let at = link.offset;
                        let n = i128::from(at.rate.numerator.get());
                        let m = i128::from(cut.rate.numerator.get());
                        let mut ticks = i128::from(at.ticks)
                            * i128::from(at.rate.denominator.get())
                            * m
                            - i128::from(cut.ticks) * i128::from(cut.rate.denominator.get()) * n;
                        let unit = m * i128::from(at.rate.denominator.get());
                        let mut rate = at.rate;
                        if ticks % unit == 0 {
                            ticks /= unit;
                        } else {
                            let (mut a, mut b) = (ticks, n * m);
                            while b != 0 {
                                (a, b) = (b, a % b);
                            }
                            ticks /= a;
                            rate = Rate {
                                numerator: NonZeroU32::new(
                                    u32::try_from(n * m / a).map_err(|_| INVALID)?,
                                )
                                .ok_or(INVALID)?,
                                denominator: NonZeroU32::MIN,
                            };
                        }
                        link.offset = Timestamp {
                            ticks: i64::try_from(ticks).map_err(|_| INVALID)?,
                            rate,
                        };
                        link.parent = Some(right);
                    }
                }
            }
            // The same command may repair a deleted anchor. Resolve once all
            // additions, removals and explicit reassignments are available.
            if connected {
                if !selected.is_empty() {
                    if proposed
                        .iter()
                        .chain(&removed)
                        .chain(edit.links.iter().map(|e| &e.child.0))
                        .any(|id| !selected.contains(id))
                    {
                        return Err(INVALID);
                    }
                    let mut children = BTreeMap::new();
                    for edge in &project.attachments {
                        if let Some(parent) = edge.parent {
                            children
                                .entry(parent.0)
                                .or_insert_with(Vec::new)
                                .push(edge.child.0);
                        }
                    }
                    let mut pending = selected.iter().copied().collect::<Vec<_>>();
                    while let Some(parent) = pending.pop() {
                        check()?;
                        for &id in children.get(&parent).into_iter().flatten() {
                            if inherited.insert(id) {
                                pending.push(id);
                            }
                        }
                    }
                }
                draft.attachments = crate::cc_029::resolve_attachment_graph(
                    ctx,
                    project,
                    (edit, &mut draft, &split_parents),
                )
                .map_err(domain_error)?;
                // CC-27.03 / CC-29.03. A linked movement can introduce
                // conflicts in a lane the explicit proposal never touched.
                let mut lanes = draft.clips.iter().collect::<Vec<_>>();
                lanes.sort_unstable_by(|a, b| {
                    (a.source.0, a.stream)
                        .cmp(&(b.source.0, b.stream))
                        .then_with(|| compare(a.sequence.start, b.sequence.start))
                });
                for pair in lanes.windows(2) {
                    check()?;
                    if pair[0].source == pair[1].source
                        && pair[0].stream == pair[1].stream
                        && compare(pair[0].sequence.end_exclusive, pair[1].sequence.start).is_gt()
                    {
                        return Err(INVALID);
                    }
                }
            }
            // CC-88. Apply only after CC-29 has moved the old map. A proposed
            // map is already in final sequence time. Require an explicit upsert
            // so scope, locks and revision checks also cover timing-only edits.
            if !edit.maps.is_empty() {
                let mut replacements = BTreeMap::new();
                for map in &edit.maps {
                    check()?;
                    if !proposed.contains(&map.clip.0)
                        || replacements.insert(map.clip.0, &map.segments).is_some()
                    {
                        return Err(INVALID);
                    }
                }
                draft.maps.retain(|m| !replacements.contains_key(&m.clip.0));
                for clip in &draft.clips {
                    if let Some(curve) = replacements.remove(&clip.id.0) {
                        draft.maps.push(crate::cc_028::compile_time_map(ctx, clip, curve)?);
                    }
                }
                if !replacements.is_empty() { return Err(INVALID); }
            }
            // CC-30 / CC-185.05. CC-29 may also remove generated children.
            // Retire their records with the occurrence in this same inverse.
            // A locked target is never implicitly unlocked.
            if !removed.is_empty()
                && (!saved.effects.is_empty()
                    || !saved.automation.is_empty()
                    || !saved.angles.is_empty())
            {
                let live: BTreeSet<_> = draft
                    .clips
                    .iter()
                    .map(|c| c.id.0)
                    .chain(draft.graphics.iter().map(|g| g.id.0))
                    .chain(draft.attachments.iter().map(|link| link.child.0))
                    .collect();
                let intent = &mut draft.settings.intent;
                intent.effects.retain(|e| live.contains(&e.target.0));
                intent.automation.retain(|a| live.contains(&a.target.0));
                intent.angles.retain(|a| live.contains(&a.clip.0));
            }
            draft
        }
        _ => return Err(INVALID),
    };
    // Revalidate media references, stream clocks, retained time maps and
    // the graph for both live edits and records read from disk.
    let mut candidate = if matches!(request.action, EditAction::Settings(_)) {
        draft
    } else {
        crate::cc_030::snapshot_project_v2(ctx, &draft, &draft.settings).map_err(domain_error)?
    };
    let next = &candidate.settings.intent;
    let settings_changed = project.settings != candidate.settings;
    let audio_changed = project.settings.audio_rate != candidate.settings.audio_rate
        || saved.buses != next.buses
        || saved.ducking != next.ducking
        || saved.trade_show != next.trade_show
        || saved.audio_rows != next.audio_rows
        || saved.track_types != next.track_types
        || saved.splices != next.splices;
    if (audio_changed && audio_locked)
        || (settings_changed
            && matches!(request.action, EditAction::Undo | EditAction::Redo)
            && !matches!(request.scope, Selection::WholeVideo))
    {
        return Err(INVALID);
    }

    // CC-33.01, .06. Index both sides by occurrence, including the old
    // placement of removed or moved nodes. A different instance of the
    // same source does not depend on this edit.
    let mut nodes = BTreeMap::new();
    // CC-29.03 / CC-33.06. Only membership is needed for dependencies.
    // Keep the sorted node index for deterministic invalidation order.
    let mut descendants = std::collections::HashMap::with_capacity(
        project.attachments.len().max(candidate.attachments.len()),
    );
    for (side, model) in [project, &candidate].into_iter().enumerate() {
        for clip in &model.clips {
            check()?;
            nodes.entry(clip.id.0).or_insert([None; 2])[side] =
                Some((clip.sequence, Some(clip), None, None, None));
        }
        for layer in &model.graphics {
            check()?;
            nodes.entry(layer.id.0).or_insert([None; 2])[side] =
                Some((layer.placement.range, None, Some(layer), None, None));
        }
        for link in &model.attachments {
            check()?;
            // CC-29.01. A sound-only child has an occurrence identity
            // and a lane scope without requiring a matching picture.
            if let Some(i) = link.policy.mix_lane {
                let track = model.audio.get(i as usize).ok_or(INVALID)?;
                nodes.entry(link.child.0).or_insert([None; 2])[side].get_or_insert((
                    track.scope,
                    None,
                    None,
                    None,
                    None,
                ));
            }
            let (_, _, _, edge, _) = nodes
                .get_mut(&link.child.0)
                .and_then(|pair| pair[side].as_mut())
                .ok_or(INVALID)?;
            *edge = Some(link);
            if let Some(parent) = link.parent {
                let children = descendants.entry(parent.0).or_insert_with(Vec::new);
                if children.last() != Some(&link.child.0) {
                    children.push(link.child.0);
                }
            }
        }
        for map in &model.maps {
            check()?;
            let (_, _, _, _, mapping) = nodes
                .get_mut(&map.clip.0)
                .and_then(|pair| pair[side].as_mut())
                .ok_or(INVALID)?;
            *mapping = Some(map);
        }
    }
    if selected.iter().any(|id| !nodes.contains_key(id)) {
        return Err(INVALID);
    }
    // CC-35.06 / CC-33.06. A relink changes no clip object, but cached
    // consumers of the old location still need their precise ranges refreshed.
    let before_media: BTreeMap<_, _> = project.media.iter().map(|m| (m.id.0, m)).collect();
    let relocated: BTreeSet<_> = candidate
        .media
        .iter()
        .filter_map(|m| {
            before_media
                .get(&m.id.0)
                .filter(|old| old.original.path != m.original.path)
                .map(|_| m.id.0)
        })
        .collect();
    let mut affected = BTreeSet::new();
    let mut pending = Vec::new();
    // CC-30.02–04 / CC-33.06. Compare ordered stacks per target so a
    // change to one effect cannot evict another scene or skip its lock.
    let mut changed_targets = BTreeSet::new();
    if saved.effects != next.effects
        || saved.automation != next.automation
        || saved.angles != next.angles
    {
        let mut per_target = BTreeMap::new();
        for (side, i) in [saved, next].into_iter().enumerate() {
            for e in &i.effects {
                check()?;
                per_target
                    .entry(e.target.0)
                    .or_insert_with(|| [Vec::new(), Vec::new()])[side]
                    .push((Some(e), None, None));
            }
            for a in &i.automation {
                check()?;
                per_target
                    .entry(a.target.0)
                    .or_insert_with(|| [Vec::new(), Vec::new()])[side]
                    .push((None, Some(a), None));
            }
            for a in &i.angles {
                check()?;
                per_target
                    .entry(a.clip.0)
                    .or_insert_with(|| [Vec::new(), Vec::new()])[side]
                    .push((None, None, Some(a)));
            }
        }
        for (id, [old, new]) in per_target {
            if old != new {
                changed_targets.insert(id);
            }
        }
    }
    for (&id, [before, after]) in &nodes {
        check()?;
        let source_moved = [before, after]
            .into_iter()
            .flatten()
            .any(|(_, clip, layer, _, _)| {
                clip.is_some_and(|c| relocated.contains(&c.source.0))
                    || layer.is_some_and(|g| g.source.is_some_and(|id| relocated.contains(&id.0)))
            });
        if before != after || source_moved || changed_targets.contains(&id) {
            if !selected.is_empty() && !selected.contains(&id) && !inherited.contains(&id) {
                return Err(INVALID);
            }
            affected.insert(id);
            pending.push(id);
        }
    }
    // The two valid graphs can have different parents. Visit each dependent
    // at most once even when their union contains a cycle.
    while let Some(id) = pending.pop() {
        check()?;
        if locked.contains(&id) {
            return Err(INVALID);
        }
        if let Some(children) = descendants.get(&id) {
            for &child in children {
                if affected.insert(child) {
                    pending.push(child);
                }
            }
        }
    }

    let mut ranges = Vec::new();
    let mut include = |span: TimeSpan| -> Result<(), Failure> {
        check()?;
        let allowed = match request.scope {
            Selection::Range(scope) => {
                compare(span.start, scope.start).is_ge()
                    && compare(span.end_exclusive, scope.end_exclusive).is_le()
            }
            Selection::Moment(at) => {
                compare(span.start, *at).is_le() && compare(*at, span.end_exclusive).is_lt()
            }
            Selection::WholeVideo | Selection::Clips(_) => true,
        };
        if !allowed {
            return Err(INVALID);
        }
        ranges.push(span);
        Ok(())
    };
    for id in affected {
        for (span, ..) in nodes.get(&id).ok_or(INVALID)?.iter().flatten() {
            include(*span)?;
        }
    }
    // CC-30.02–03. Delivery-only choices and locks do not repaint frames.
    // Cover both the old and new presentation, including removed captions.
    if settings_changed {
        if saved.buses != next.buses {
            // A narration change affects the music return as well.
            for p in next.splices.iter().flatten().filter(|p|p.lanes&2!=0) {
                check()?;
                let rate=Rate{numerator:48000.try_into().unwrap(),denominator:1.try_into().unwrap()};
                include(TimeSpan{start:Timestamp{ticks:p.start,rate},end_exclusive:Timestamp{ticks:p.start+p.len,rate}})?;
            }
        }
        if saved.acoustic != next.acoustic {
            let rate = Rate { numerator:48000.try_into().unwrap(),denominator:1.try_into().unwrap() };
            for intent in [saved,next] {
                for p in intent.splices.iter().flatten().filter(|p|intent.acoustic.iter().any(|e|e.clip==p.id)) {
                    include(TimeSpan {start:Timestamp{ticks:p.start,rate},end_exclusive:Timestamp{ticks:p.start+p.len,rate}})?;
                }
            }
        }
        if saved.transitions != next.transitions {
            let rate = Rate { numerator:48000.try_into().unwrap(),denominator:1.try_into().unwrap() };
            for effect in saved.transitions.iter().chain(&next.transitions) {
                include(TimeSpan {start:Timestamp{ticks:effect.start,rate},end_exclusive:Timestamp{ticks:effect.end,rate}})?;
            }
        }
        let picture = project.settings.layouts != candidate.settings.layouts
            || saved.working_color != next.working_color
            || project.settings.timeline_rate != candidate.settings.timeline_rate;
        let subtitles = picture
            || saved.captions != next.captions
            || saved.words != next.words
            || saved.caption_style != next.caption_style
            || saved.burn_in != next.burn_in;
        for model in [project, &candidate] {
            if picture {
                for clip in &model.clips {
                    include(clip.sequence)?;
                }
                for layer in model
                    .graphics
                    .iter()
                    .chain(model.settings.layouts.iter().flat_map(|l| &l.layers))
                {
                    include(layer.placement.range)?;
                }
            }
            if audio_changed || picture {
                for lane in &model.audio {
                    include(lane.scope)?;
                }
            }
            if subtitles {
                for cue in model.settings.intent.captions.iter().flat_map(|t| &t.cues) {
                    if let Some(scope) = cue.scope {
                        include(scope)?;
                    }
                }
            }
        }
    }
    // CC-35.06. Layout graphics, backgrounds and audio also reference originals.
    for layout in &candidate.settings.layouts {
        for layer in &layout.layers {
            if layer.source.is_some_and(|id| relocated.contains(&id.0)) {
                include(layer.placement.range)?;
            }
        }
        if matches!(layout.style.background, Background::Image(id) if relocated.contains(&id.0)) {
            for clip in &candidate.clips {
                include(clip.sequence)?;
            }
            // A background also exists behind standalone titles and sound.
            // Those scopes can outlast all video clips or be the entire edit.
            for layer in candidate.graphics.iter().chain(&layout.layers) {
                include(layer.placement.range)?;
            }
            for lane in &candidate.audio {
                include(lane.scope)?;
            }
        }
    }
    for lane in &candidate.audio {
        if relocated.contains(&lane.source.0) {
            if audio_locked {
                return Err(INVALID);
            }
            include(lane.scope)?;
        }
    }
    if project.audio != candidate.audio {
        if audio_locked
            || (!selected.is_empty()
                && !matches!(
                    request.action,
                    EditAction::Preview(_) | EditAction::Apply(_)
                ))
        {
            return Err(INVALID);
        }
        // An insertion or removal may shift an otherwise identical suffix.
        // Skip unchanged lanes and keep both sides of changed lane scopes.
        let mut before = project.audio.as_slice();
        let mut after = candidate.audio.as_slice();
        while !before.is_empty() && before.last() == after.last() {
            check()?;
            before = &before[..before.len() - 1];
            after = &after[..after.len() - 1];
        }
        for i in 0..before.len().max(after.len()) {
            let old = before.get(i);
            let next = after.get(i);
            if old != next {
                for lane in old.into_iter().chain(next) {
                    include(lane.scope)?;
                }
            }
        }
    }
    let media_changed = project.media != candidate.media || project.dependencies != candidate.dependencies;
    if media_changed && ranges.is_empty() && !matches!(request.scope, Selection::WholeVideo) {
        return Err(INVALID);
    }

    // Coalesce only overlapping or touching intervals. Never invalidate
    // the gap between a clip's old and new position or quantize endpoints.
    ranges.sort_unstable_by(|a, b| {
        compare(a.start, b.start).then_with(|| compare(b.end_exclusive, a.end_exclusive))
    });
    let mut invalidated: Vec<TimeSpan> = Vec::new();
    for span in ranges {
        check()?;
        if let Some(last) = invalidated.last_mut()
            && compare(span.start, last.end_exclusive).is_le()
        {
            if compare(span.end_exclusive, last.end_exclusive).is_le() {
                continue;
            }
            if let Ok(end) = crate::cc_026::rescale_media_ticks(
                ctx,
                span.end_exclusive,
                last.start.rate,
                Rounding::ExactOnly,
            ) {
                last.end_exclusive = end;
                continue;
            }
        }
        invalidated.push(span);
    }

    // CC-33.02–05. No inverse ID is issued before SQLite publishes the
    // journal. A preview retains its base token, as does a no-op. Importing
    // a new source changes the project but no rendered timeline interval.
    check()?;
    if (settings_changed || media_changed || !invalidated.is_empty())
        && !matches!(request.action, EditAction::Preview(_))
    {
        // CC-82.06. Carry the last timeline edit across a current-head
        // packet transfer. Local undo/redo still uses the full journal.
        // Inverses are never chained or inherited by an unrelated edit.
        if !matches!(request.action, EditAction::Undo | EditAction::Redo) {
            let intent = &mut candidate.settings.intent;
            let layout_changed=saved.layouts_v1!=intent.layouts_v1 || saved.poses!=intent.poses ||
                saved.focus!=intent.focus || saved.frame_recipe!=intent.frame_recipe ||
                saved.scene_placements!=intent.scene_placements;
            intent.timeline_inverse = (matches!(request.action, EditAction::Settings(_))
                && (layout_changed || saved.captions != intent.captions || saved.automation!=intent.automation || saved.connections!=intent.connections || saved.chapters!=intent.chapters || saved.buses!=intent.buses || saved.shots!=intent.shots || saved.splices != intent.splices || saved.acoustic != intent.acoustic || saved.transitions != intent.transitions) && intent.splices.is_some())
                .then(|| Box::new(TimelineInverse {
                    composition:layout_changed.then(||(saved.layouts_v1.clone(),CompositionLayout { variant:saved.layouts_v1.variant,
                        camera:saved.layouts_v1.camera.clone(),
                        delivery:saved.layouts_v1.delivery.clone(),size:saved.layouts_v1.size,caption:saved.layouts_v1.caption,frame:saved.frame_recipe.clone(),
                        poses:saved.poses.clone(),focus:saved.focus.clone()
                    },saved.caption_style.clone(),saved.scene_placements.clone())),
                    acoustic: saved.acoustic.clone(),
                    transitions: saved.transitions.clone(),
                    connections:saved.connections.clone(),
                    chapters:saved.chapters.clone(),
                    buses:saved.buses.clone(),
                    shots:saved.shots.clone(),
                    splices: saved.splices.clone(),
                    captions: saved.captions.clone(),
                    effects: saved.effects.clone(),
                    automation: saved.automation.clone(),
                    audio_rows: saved.audio_rows,
                    track_types: saved.track_types.clone(),
                    layer_labels: saved.layer_labels.clone(),
                }));
        }
        candidate.revision = Revision(project.revision.0.checked_add(1).ok_or(INVALID)?);
    }
    Ok(ProjectUpdate {
        receipt: CommitReceipt {
            revision: candidate.revision,
            inverse_id: String::new(),
            invalidated,
        },
        project: candidate,
        document_digest: None,
        maintenance_pending: false,
    })
}
