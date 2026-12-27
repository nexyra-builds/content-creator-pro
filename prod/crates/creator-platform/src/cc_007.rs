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
pub fn isolate_delivery_layers(ctx: &TaskContext, view: &ScenePlan) -> Result<RenderPlan, Failure> {
    use std::sync::atomic::Ordering;

    // CC-07.01–03, .06–09. The content branch is the approved composition.
    // Never traverse editor_guides or infer authorship from a title, logo,
    // filename or matching image digest. A user can add that same artwork.
    let content = &view.content;
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-07"));
    }
    if ctx
        .revision
        .is_some_and(|revision| revision != content.revision.0)
    {
        return Err(Failure::Invalid("CC-07"));
    }

    let copy_rect = |rect: &Rect| Rect {
        origin: Point {
            x: rect.origin.x,
            y: rect.origin.y,
        },
        width: rect.width,
        height: rect.height,
    };
    let copy_layers = |layers: &[Overlay]| -> Result<Vec<Overlay>, Failure> {
        let mut result = Vec::with_capacity(layers.len());
        for layer in layers {
            if ctx.cancelled.load(Ordering::Acquire) {
                return Err(Failure::Cancelled("CC-07"));
            }
            let mut motion = Vec::with_capacity(layer.motion.len());
            for curve in &layer.motion {
                let mut keys = Vec::with_capacity(curve.keys.len());
                for (at, value) in &curve.keys {
                    if ctx.cancelled.load(Ordering::Acquire) {
                        return Err(Failure::Cancelled("CC-07"));
                    }
                    keys.push((
                        *at,
                        MotionSample {
                            offset: Point {
                                x: value.offset.x,
                                y: value.offset.y,
                            },
                            scale: value.scale,
                            opacity: value.opacity,
                        },
                    ));
                }
                motion.push(MotionCurve { keys });
            }
            result.push(Overlay {
                id: layer.id,
                placement: Region {
                    range: layer.placement.range,
                    bounds: copy_rect(&layer.placement.bounds),
                },
                layer: layer.layer,
                text: layer.text.clone(),
                source: layer.source,
                motion,
            });
        }
        Ok(result)
    };

    // CC-07.03–04. Keep the two authored layer stacks distinct and in their
    // existing order, including any selected captions and animated titles.
    let style = &content.layout.style;
    let layout = LayoutVariant {
        aspect: content.layout.aspect,
        crop: copy_rect(&content.layout.crop),
        style: FrameStyle {
            background: match &style.background {
                Background::None => Background::None,
                Background::Solid(color) => Background::Solid(*color),
                Background::Gradient(colors) => Background::Gradient(colors.clone()),
                Background::Image(source) => Background::Image(*source),
                Background::Wallpaper(name) => Background::Wallpaper(name.clone()),
            },
            padding: style.padding,
            radius: style.radius,
            blur: style.blur,
            shadow: style.shadow,
        },
        layers: copy_layers(&content.layout.layers)?,
    };
    let graphics = copy_layers(&content.graphics)?;
    let mut clips = Vec::with_capacity(content.clips.len());
    for clip in &content.clips {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-07"));
        }
        clips.push(Occurrence {
            id: clip.id,
            source: clip.source,
            stream: clip.stream,
            original: clip.original,
            sequence: clip.sequence,
        });
    }
    let mut maps = Vec::with_capacity(content.maps.len());
    for map in &content.maps {
        let mut segments = Vec::with_capacity(map.segments.len());
        for segment in &map.segments {
            if ctx.cancelled.load(Ordering::Acquire) {
                return Err(Failure::Cancelled("CC-07"));
            }
            segments.push(TimeSegment {
                sequence: segment.sequence,
                from: segment.from,
                to: segment.to,
                knots: segment.knots.clone(),
            });
        }
        maps.push(TimeMap {
            clip: map.clip,
            segments,
        });
    }

    // CC-07.02, .04–05, .10. Audio-only work has no video prerequisite.
    // Preserve the mix without a spoken mark. Credits are separate delivery
    // data (CC-218), never an extra sound, graphic or leading/trailing clip.
    let mut tracks = Vec::with_capacity(content.mix.tracks.len());
    for track in &content.mix.tracks {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-07"));
        }
        tracks.push(AudioTrack {
            source: track.source,
            stream: track.stream,
            scope: track.scope,
            role: match &track.role {
                AudioRole::Voice => AudioRole::Voice,
                AudioRole::System => AudioRole::System,
                AudioRole::Music => AudioRole::Music,
                AudioRole::Effect => AudioRole::Effect,
                AudioRole::Subrole(name) => AudioRole::Subrole(name.clone()),
            },
            gain: GainEnvelope {
                points: track.gain.points.clone(),
            },
            muted: track.muted,
        });
    }
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-07"));
    }
    Ok(RenderPlan {
        revision: content.revision,
        layout,
        clips,
        graphics,
        mix: MixPlan {
            trade_show: content.mix.trade_show.clone(),
            sample_rate: content.mix.sample_rate,
            delay_samples: content.mix.delay_samples,
            tracks,
        },
        maps,
    })
}
