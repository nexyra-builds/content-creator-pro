//! CC-07 · Keep publisher branding out of every export
//! Assignment: planning/tickets/CC-07.md
//! Prerequisites: CC-01, CC-02

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-07 · Keep publisher branding out of every export
///
/// Prevent empty-viewer assets, editor handles and promotional content from leaking into user media.
///
/// Every output contains only the user's approved composition and sound, with required third-party credits available separately.
///
/// # Implementation checklist
/// - [ ] `CC-07.01` Keep the Nexyra empty state and guides outside the render scene.
/// - [ ] `CC-07.02` Exclude forced intro, outro, resolution labels, watermarks, spoken marks and trial badges.
/// - [ ] `CC-07.03` Preserve user-inserted brand assets and explicitly chosen titles.
/// - [ ] `CC-07.04` Check clean, burned-caption, animated and audio-only outputs.
/// - [ ] `CC-07.05` Make asset credits available as a separate file.
/// - [ ] `CC-07.06` Model editor chrome outside the scene tree.
/// - [ ] `CC-07.07` Block automatic intro or outro insertion.
/// - [ ] `CC-07.08` Exercise software and accelerated exports across supported containers.
/// - [ ] `CC-07.09` Retain intentional user logos.
/// - [ ] `CC-07.10` Emit asset credits separately when applicable.
///
/// # Required behavior and failure handling
/// Render a plain synthetic clip at each supported quality and inspect its edges, first and last frame and audio. Insert a deliberate user logo and verify only that logo appears. Compare clean pure-color source frames with exports under all presets. Add a user logo, verify it survives and verify the application logo never appears.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn isolate_delivery_layers(
    ctx: &TaskContext,
    snapshot: &ProjectSnapshot,
    view: Option<ScenePlan>,
) -> Result<(Option<RenderPlan>, Vec<u8>), Failure> {
    use std::{collections::BTreeSet, fmt::Write, sync::atomic::Ordering};

    // CC-07.01–03, .06–09. The content branch is the approved composition.
    // Never traverse editor_guides or infer authorship from a title, logo,
    // filename or matching image digest. A user can add that same artwork.
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-07"));
    }
    if ctx
        .project
        .is_some_and(|id| id.to_string() != snapshot.project_id)
        || ctx
            .revision
            .is_some_and(|revision| revision != snapshot.revision.0)
        || view.is_none() != snapshot.settings.intent.splices.is_some()
        || view
            .as_ref()
            .is_some_and(|scene| scene.content.revision != snapshot.revision)
    {
        return Err(Failure::Invalid("CC-07"));
    }

    // CC-07.05, .10. Export only explicit attribution metadata. A work can
    // carry more than one notice. Repeated instances need each notice once.
    let mut entries = BTreeSet::new();
    for dependency in &snapshot.dependencies {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-07"));
        }
        let Credit {
            work,
            author,
            license,
            notice,
            source,
        } = &dependency.credit;
        if work != &dependency.file.sha256
            || [author, license, source]
                .iter()
                .any(|s| s.trim().is_empty() || s.contains(['\r', '\n', '\0']))
            || notice.contains('\0')
        {
            return Err(Failure::Invalid("CC-07 credits"));
        }
        entries.insert((work, author, license, source, notice));
    }
    let mut credits = String::new();
    for (work, author, license, source, notice) in entries {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-07"));
        }
        credits.push_str("Asset SHA-256  ");
        for byte in work {
            write!(credits, "{byte:02x}").unwrap();
        }
        writeln!(
            credits,
            "\nAuthor  {author}\nLicense  {license}\nSource  {source}\n{notice}\n"
        )
        .unwrap();
    }
    // The validated splice graph contains only authored timeline pieces.
    // Never synthesize a viewer scene or append a credit roll to it.
    let Some(ScenePlan { mut content, .. }) = view else {
        return Ok((None, credits.into_bytes()));
    };

    // CC-39 sorts clips and maps, and stably orders graphics by layer.
    // Compare the actual edit, including time handles, without duplicating
    // strings, envelopes, or animated keyframes to discard the guide stack.
    let invalid = Failure::Invalid("CC-07 composition");
    if content.clips.len() != snapshot.clips.len()
        || content.maps.len() != snapshot.maps.len()
        || content.mix.sample_rate != snapshot.settings.audio_rate
        || content.mix.delay_samples != 0
        || content.mix.trade_show != snapshot.settings.intent.trade_show
        || content.mix.tracks.len() != snapshot.audio.len()
    {
        return Err(invalid);
    }
    let mut clips: std::collections::BTreeMap<_, _> =
        snapshot.clips.iter().map(|c| (c.id.0, c)).collect();
    for clip in &content.clips {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-07"));
        }
        if clips.remove(&clip.id.0) != Some(clip) {
            return Err(invalid);
        }
    }
    let mut maps: std::collections::BTreeMap<_, _> =
        snapshot.maps.iter().map(|m| (m.clip.0, m)).collect();
    for map in &content.maps {
        if maps.remove(&map.clip.0) != Some(map) {
            return Err(invalid);
        }
    }
    for (route, track) in content.mix.tracks.iter().zip(&snapshot.audio) {
        // CC-41 normalizes subrole whitespace and envelope key order.
        let same_role = match (&route.role, &track.role) {
            (AudioRole::Subrole(a), AudioRole::Subrole(b)) => a == b.trim(),
            (a, b) => a == b,
        };
        if route.source != track.source
            || route.stream != track.stream
            || route.scope != track.scope
            || route.muted != track.muted
            || !same_role
        {
            return Err(invalid);
        }
    }
    let matches_layers = |layers: &[Overlay], authored: &[Overlay]| {
        if layers == authored {
            return true;
        }
        if layers.len() != authored.len() {
            return false;
        }
        let mut ordered: Vec<_> = authored.iter().collect();
        ordered.sort_by_key(|layer| layer.layer);
        layers.iter().eq(ordered)
    };
    if !matches_layers(&content.graphics, &snapshot.graphics) {
        return Err(invalid);
    }
    // Output dimensions and the destination crop may differ. Artwork may not.
    if let Some(layout) = snapshot.settings.layouts.first() {
        if content.layout.style != layout.style
            || !matches_layers(&content.layout.layers, &layout.layers)
        {
            return Err(invalid);
        }
    } else if !content.layout.layers.is_empty()
        || !matches!(
            content.layout.style.background,
            Background::None | Background::Solid([0, 0, 0, 255])
        )
    {
        return Err(invalid);
    }
    // CC-07.04. Only a requested burn can add a caption to the clean
    // composition. Use the same timed text renderer as authored titles.
    // No transcript, automatic credit roll or translated copy is inferred.
    let intent = &snapshot.settings.intent;
    if intent.burn_in {
        let unsupported = Failure::Invalid("CC-07 captions");
        let [track] = intent.captions.as_slice() else {
            return Err(unsupported);
        };
        if intent.caption_style.is_some() || track.cues.is_empty() {
            return Err(unsupported);
        }
        let mut ids = content
            .clips
            .iter()
            .map(|c| c.id.0)
            .chain(
                content
                    .graphics
                    .iter()
                    .chain(&content.layout.layers)
                    .map(|o| o.id.0),
            )
            .collect::<BTreeSet<_>>();
        let mut id = u128::MAX;
        // The shared compositor positions text in source-surface pixels
        // inside the destination aspect. Use a consistent canvas.
        let aspect = content.layout.aspect.numerator.get() as f32
            / content.layout.aspect.denominator.get() as f32;
        let mut canvas = None;
        let streams = snapshot
            .media
            .iter()
            .flat_map(|m| {
                m.streams
                    .iter()
                    .filter_map(move |s| s.geometry.as_ref().map(|g| ((m.id.0, s.index), g)))
            })
            .collect::<std::collections::BTreeMap<_, _>>();
        for clip in &content.clips {
            let Some(g) = streams.get(&(clip.source.0, clip.stream)) else {
                return Err(unsupported);
            };
            let size = (
                g.width.min(g.height * aspect),
                g.height.min(g.width / aspect),
            );
            if canvas.replace(size).is_some_and(|prior| prior != size) {
                return Err(unsupported);
            }
        }
        let Some((w, h)) = canvas else {
            return Err(unsupported);
        };
        let [x, y] = match intent.layouts_v1.caption {
            [0, 0] => [50, 88],
            position => position,
        };
        for cue in &track.cues {
            if ctx.cancelled.load(Ordering::Acquire) {
                return Err(Failure::Cancelled("CC-07"));
            }
            let Some(range) = cue.scope else {
                return Err(unsupported);
            };
            if cue.needs_alignment || cue.text.trim().is_empty() {
                return Err(unsupported);
            }
            while !ids.insert(id) {
                id -= 1;
            }
            let height = (0.06 * cue.text.lines().count() as f32).min(0.3);
            content.layout.layers.push(Overlay {
                id: ClipId(id),
                placement: Region {
                    range,
                    bounds: Rect {
                        origin: Point {
                            x: (f32::from(x) / 100. - 0.45).clamp(0., 0.1) * w,
                            y: (f32::from(y) / 100. - height / 2.).clamp(0., 1. - height) * h,
                        },
                        width: 0.9 * w,
                        height: height * h,
                    },
                },
                layer: i32::MAX,
                text: Some(cue.text.clone()),
                source: None,
                motion: Vec::new(),
            });
        }
    }
    Ok((Some(content), credits.into_bytes()))
}
