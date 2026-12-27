//! CC-39 · Compile an immutable scene plan for preview and export
//! Assignment: planning/tickets/CC-39.md
//! Prerequisites: CC-38

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-39 · Compile an immutable scene plan for preview and export
///
/// Retire divergent webview and file-rendering decisions by using one evaluator for geometry, effects and typography.
///
/// Preview and exported files agree on composition, layer order and timing without editor guides or a watermark.
///
/// # Implementation checklist
/// - [ ] `CC-39.01` Freeze source decisions, time maps, transforms, effect versions, audio envelopes and layout per revision.
/// - [ ] `CC-39.02` Resolve fonts and shape text consistently.
/// - [ ] `CC-39.03` Declare alpha conventions and convert primaries, range and transfer at boundaries.
/// - [ ] `CC-39.04` Apply protection and source-attached graphics before the shared screen transform.
/// - [ ] `CC-39.05` Composite independent camera, frame overlays and captions afterward.
/// - [ ] `CC-39.06` Exclude handles, selection, empty-state logo and all app marks.
/// - [ ] `CC-39.07` Require original media for final render.
///
/// # Required behavior and failure handling
/// Compare a cropped, transparent multi-layer captioned scene at identical times in preview and render. Delete an original and verify export stops with a relink option even if a proxy exists.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// CC-39.01, .04–05. The second result travels with the plan for
/// composition. It pins the original inventory and required versions, plus
/// a stack per occurrence of source graphics and opaque protection regions.
/// Coordinate-space bindings (graphic, occurrence) are explicit. A timing
/// link alone must never move a screen-fixed caption into the recording.
/// Protection uses source-pixel bounds and half-open sequence times.
///
/// CC-39.01, .04–06. The two stacks keep authored order at equal depth.
/// A later edit cannot change a compiled plan, including its motion keys.
/// ```rust
/// use creator_contracts::{Failure, TaskContext, domain::*};
/// use creator_media::cc_039::compile_shared_scene;
/// let nz = |v| NonZeroU32::new(v).unwrap();
/// let rate = Rate { numerator: nz(30), denominator: nz(1) };
/// let range = TimeSpan { start: Timestamp { ticks: 0, rate },
///     end_exclusive: Timestamp { ticks: 30, rate } };
/// let bounds = Rect { origin: Point { x: -2., y: 5. }, width: 640., height: 360. };
/// let title = |id, layer| Overlay { id: ClipId(id), layer, text: Some("Nexyra".into()),
///     source: None, placement: Region { range, bounds: bounds.clone() },
///     motion: vec![MotionCurve { keys: vec![(Duration::ZERO, MotionSample {
///         offset: Point { x: 0., y: 2. }, scale: 1., opacity: 0.5 })] }] };
/// let mut layout = LayoutVariant {
///     aspect: Rate { numerator: nz(16), denominator: nz(9) }, crop: bounds.clone(),
///     style: FrameStyle { background: Background::Solid([0,0,0,0]),
///         padding: 4., radius: 5., blur: 0., shadow: 0. },
///     layers: vec![title(1, 4), title(2, -1)] };
/// let mut doc = ProjectSnapshot { project_id: "17".into(), revision: Revision(2),
///     settings: ProjectSettings { intent:Default::default(), timeline_rate: rate, audio_rate: nz(48000), layouts: vec![] },
///     media: vec![], clips: vec![], maps: vec![], attachments: vec![], audio: vec![],
///     graphics: vec![title(5, 3), title(4, 3), title(3, -1)],
///     dependencies: vec![], dependency_versions: vec![] };
/// let mut ctx = TaskContext { project: Some(17), revision: Some(2), ..Default::default() };
/// let (scene, _) = compile_shared_scene(&ctx, &doc, &layout, &[], &[]).unwrap();
/// assert!(scene.editor_guides.is_empty());
/// assert!(scene.content.graphics == [title(3, -1), title(5, 3), title(4, 3)]);
/// assert!(scene.content.layout.layers == [title(2, -1), title(1, 4)]);
/// assert!(doc.graphics[0] == title(5, 3) && layout.layers[0] == title(1, 4));
/// doc.graphics[0].motion[0].keys[0].1.opacity = f32::NAN;
/// assert!(scene.content.graphics[1] == title(5, 3));
/// assert!(matches!(compile_shared_scene(&ctx, &doc, &layout, &[], &[]), Err(Failure::Invalid("CC-39"))));
/// doc.graphics[0].motion[0].keys[0].1.opacity = 0.5;
/// doc.graphics[0].motion[0].keys[0].1.scale = -1.;
/// assert!(compile_shared_scene(&ctx, &doc, &layout, &[], &[]).is_err());
/// doc.graphics.clear();
/// layout.crop.width = 0.;
/// assert!(compile_shared_scene(&ctx, &doc, &layout, &[], &[]).is_err());
/// layout.crop = bounds.clone();
/// layout.style.padding = -1.;
/// assert!(compile_shared_scene(&ctx, &doc, &layout, &[], &[]).is_err());
/// layout.style.padding = 0.;
/// layout.style.background = Background::Image(SourceId([2;32]));
/// assert!(compile_shared_scene(&ctx, &doc, &layout, &[], &[]).is_err());
/// layout.style.background = Background::None;
/// ctx.project = Some(18);
/// assert!(compile_shared_scene(&ctx, &doc, &layout, &[], &[]).is_err());
/// ctx.project = Some(17);
/// ctx.revision = Some(3);
/// assert!(compile_shared_scene(&ctx, &doc, &layout, &[], &[]).is_err());
/// ctx.cancelled.store(true, std::sync::atomic::Ordering::Release);
/// assert!(matches!(compile_shared_scene(&ctx, &doc, &layout, &[], &[]), Err(Failure::Cancelled("CC-39"))));
/// ```
pub fn compile_shared_scene(
    ctx: &TaskContext,
    snapshot: &ProjectSnapshot,
    variant: &LayoutVariant,
    source_graphics: &[(ClipId, ClipId)],
    protection: &[(ClipId, Region, [u8; 3])],
) -> Result<
    (
        ScenePlan,
        (
            String,
            Revision,
            Vec<MediaSource>,
            Vec<DependencyVersion>,
            std::collections::BTreeMap<u128, (Vec<Overlay>, Vec<(Region, [u8; 3])>)>,
        ),
    ),
    Failure,
> {
    use std::sync::atomic::Ordering;

    const INVALID: Failure = Failure::Invalid("CC-39");
    const CANCELLED: Failure = Failure::Cancelled("CC-39");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(CANCELLED)
        } else {
            Ok(())
        }
    };
    check()?;
    if ctx
        .project
        .is_some_and(|id| id.to_string() != snapshot.project_id)
        || ctx.revision.is_some_and(|n| n != snapshot.revision.0)
    {
        return Err(INVALID);
    }

    // CC-39.01. Keep pixel crops and off-canvas placements in their authored
    // coordinate system. Reject non-finite extents before rasterization.
    let valid_rect = |r: &Rect| {
        r.width > 0.0
            && r.height > 0.0
            && (r.origin.x + r.width).is_finite()
            && (r.origin.y + r.height).is_finite()
    };
    let style = &variant.style;
    if !valid_rect(&variant.crop)
        || style.padding < 0.0
        || ![style.padding, style.radius, style.blur, style.shadow]
            .into_iter()
            .all(f32::is_finite)
    {
        return Err(INVALID);
    }

    // CC-39.01, .07. CC-30 checks asset and stream references, attachments,
    // and the exact CC-28 time maps. Freeze only the requested output layout.
    // A new document need not have saved layouts. No media paths are opened
    // here. The decoder verifies original bytes against its live grant.
    let selected;
    let settings = match snapshot.settings.layouts.as_slice() {
        [only] if std::ptr::eq(only, variant) => &snapshot.settings,
        _ => {
            selected = ProjectSettings {
                intent: snapshot.settings.intent.clone(),
                timeline_rate: snapshot.settings.timeline_rate,
                audio_rate: snapshot.settings.audio_rate,
                layouts: vec![variant.clone()],
            };
            &selected
        }
    };
    let mut frozen =
        creator_core::cc_030::snapshot_project_v2(ctx, snapshot, settings).map_err(|error| {
            match error {
                Failure::Cancelled(_) => CANCELLED,
                Failure::Invalid(_) => INVALID,
                Failure::Unavailable(_) => Failure::Unavailable("CC-39"),
                other => other,
            }
        })?;
    let mut layout = frozen.settings.layouts.pop().ok_or(INVALID)?;

    // CC-27.02–05 / CC-39.01. Index the frozen copy by source and
    // native stream, then by exact sequence position. Edits can arrive
    // out of order. Do not rearrange the persisted document, reassign an
    // occurrence or sort its source handles. A shared edge belongs to
    // the following span. Different streams remain independent.
    let compare = |a: Timestamp, b: Timestamp| {
        let left = i128::from(a.ticks)
            * i128::from(a.rate.denominator.get())
            * i128::from(b.rate.numerator.get());
        let right = i128::from(b.ticks)
            * i128::from(b.rate.denominator.get())
            * i128::from(a.rate.numerator.get());
        left.cmp(&right)
    };
    frozen.clips.sort_unstable_by(|a, b| {
        a.source
            .0
            .cmp(&b.source.0)
            .then_with(|| a.stream.cmp(&b.stream))
            .then_with(|| compare(a.sequence.start, b.sequence.start))
    });
    for adjacent in frozen.clips.windows(2) {
        check()?;
        let (a, b) = (&adjacent[0], &adjacent[1]);
        if a.source == b.source
            && a.stream == b.stream
            && compare(a.sequence.end_exclusive, b.sequence.start).is_gt()
        {
            return Err(INVALID);
        }
    }
    frozen.maps.sort_unstable_by_key(|map| map.clip.0);

    // CC-39.04–06. Keep project graphics separate from destination layers.
    // A stable sort preserves authored order for ties without using IDs or
    // filtering user-authored captions by their text.
    for layers in [&mut frozen.graphics, &mut layout.layers] {
        for graphic in layers.iter() {
            check()?;
            if !valid_rect(&graphic.placement.bounds) {
                return Err(INVALID);
            }
            for curve in &graphic.motion {
                let mut previous = None;
                for (at, sample) in &curve.keys {
                    check()?;
                    if previous.is_some_and(|time| time > *at)
                        || !sample.offset.x.is_finite()
                        || !sample.offset.y.is_finite()
                        || !sample.scale.is_finite()
                        || sample.scale < 0.0
                        || !(0.0..=1.0).contains(&sample.opacity)
                    {
                        return Err(INVALID);
                    }
                    previous = Some(*at);
                }
            }
        }
        layers.sort_by_key(|item| item.layer);
    }
    // CC-39.01, .04. Resolve by occurrence, never by media digest.
    // A replay of the same asset may have a different mask or annotation.
    // Keep the frame stack intact when the source needs no extra passes.
    let mut local =
        std::collections::BTreeMap::<u128, (Vec<Overlay>, Vec<(Region, [u8; 3])>)>::new();
    if !source_graphics.is_empty() || !protection.is_empty() {
        let mut clips = std::collections::BTreeMap::new();
        for clip in &frozen.clips {
            check()?;
            clips.insert(clip.id.0, clip.sequence);
        }
        let mut by_graphic = std::collections::BTreeMap::new();
        for (graphic, parent) in source_graphics {
            check()?;
            if !clips.contains_key(&parent.0) || by_graphic.insert(graphic.0, parent.0).is_some() {
                return Err(INVALID);
            }
        }
        // Both source and destination retain stable order for equal depths.
        if !by_graphic.is_empty() {
            let mut frame = Vec::new();
            frame
                .try_reserve_exact(frozen.graphics.len())
                .map_err(|_| Failure::Unavailable("CC-39"))?;
            for graphic in frozen.graphics {
                check()?;
                if let Some(parent) = by_graphic.remove(&graphic.id.0) {
                    local.entry(parent).or_default().0.push(graphic);
                } else {
                    frame.push(graphic);
                }
            }
            if !by_graphic.is_empty() {
                return Err(INVALID);
            }
            frozen.graphics = frame;
        }
        for (clip, region, rgb) in protection {
            check()?;
            let span = clips.get(&clip.0).ok_or(INVALID)?;
            let t = region.range;
            if !valid_rect(&region.bounds)
                || !compare(t.start, t.end_exclusive).is_lt()
                || compare(t.start, span.start).is_lt()
                || compare(t.end_exclusive, span.end_exclusive).is_gt()
            {
                return Err(INVALID);
            }
            local
                .entry(clip.0)
                .or_default()
                .1
                .push((region.clone(), *rgb));
        }
    }
    frozen.media.sort_unstable_by_key(|m| m.id.0);
    frozen
        .dependency_versions
        .sort_unstable_by(|a, b| a.name.cmp(&b.name));
    // CC-39.01 / CC-41.01–05. Freeze the exact same bus order and
    // sample automation for preview and delivery. Preserve the caller's
    // domain error and drop the intermediate snapshot's audio promptly.
    let mut mix = crate::cc_041::compile_audio_mix(ctx, &frozen.audio, frozen.settings.audio_rate)
        .map_err(|e| match e {
            Failure::Cancelled(_) => CANCELLED,
            Failure::Invalid(_) => INVALID,
            Failure::Unavailable(_) => Failure::Unavailable("CC-39"),
            other => other,
        })?;
    mix.trade_show = frozen.settings.intent.trade_show;
    drop(frozen.audio);
    check()?;
    Ok((
        ScenePlan {
            content: RenderPlan {
                revision: frozen.revision,
                layout,
                clips: frozen.clips,
                graphics: frozen.graphics,
                maps: frozen.maps,
                mix,
            },
            editor_guides: Vec::new(),
        },
        (
            frozen.project_id,
            frozen.revision,
            frozen.media,
            frozen.dependency_versions,
            local,
        ),
    ))
}
