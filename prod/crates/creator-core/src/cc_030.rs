//! CC-30 · Define a project-owned v2 document
//! Assignment: planning/tickets/CC-30.md
//! Prerequisites: CC-04, CC-29

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-30 · Define a project-owned v2 document
///
/// Move editing state from frontend preferences into the serialized Rust model so portable projects carry their intended output.
///
/// Two projects can use different layouts, output and audio settings without contaminating each other.
///
/// # Implementation checklist
/// - [ ] `CC-30.01` Version the document and validate references and time maps.
/// - [ ] `CC-30.02` Persist assets, effects, captions, audio roles, layouts, backgrounds, color and output profiles.
/// - [ ] `CC-30.03` Store ducking, burn-in, target rate and preferred backend separately from detected devices.
/// - [ ] `CC-30.04` Preserve automation provenance, locks, model IDs and pinned choices.
/// - [ ] `CC-30.05` Exclude personal UI scale, shortcuts, credentials and recent-file data.
///
/// # Required behavior and failure handling
/// Alternate two projects with conflicting settings on different hosts. Reopen with a missing GPU and verify the saved intent and local fallback remain distinct. Reject broken references.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn snapshot_project_v2(
    ctx: &TaskContext,
    project: &ProjectSnapshot,
    settings: &ProjectSettings,
) -> Result<ProjectSnapshot, Failure> {
    use std::{
        collections::{BTreeMap, BTreeSet},
        sync::atomic::Ordering,
    };
    const INVALID: Failure = Failure::Invalid("CC-30");
    const CANCELLED: Failure = Failure::Cancelled("CC-30");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(CANCELLED)
        } else {
            Ok(())
        }
    };
    check()?;
    if project.project_id.trim().is_empty()
        || ctx
            .revision
            .is_some_and(|revision| revision != project.revision.0)
    {
        return Err(INVALID);
    }

    // CC-30.01. A revision is an edit identity, not a format version.
    // Validate the referenced source and stream IDs without opening media:
    // an offline original is still a valid project asset.
    let clock = |r: Rate| {
        crate::time::Rate::new(r.numerator.get(), r.denominator.get()).map_err(|_| INVALID)
    };
    let span_clock = |span: TimeSpan| {
        let rate = clock(span.start.rate)?;
        if rate != clock(span.end_exclusive.rate)? || span.start.ticks >= span.end_exclusive.ticks {
            return Err(INVALID);
        }
        Ok(rate)
    };
    let rect = |r: &Rect| Rect {
        origin: Point {
            x: r.origin.x,
            y: r.origin.y,
        },
        width: r.width,
        height: r.height,
    };
    let mut assets = BTreeSet::new();
    let mut tracks = BTreeMap::new();
    let mut cleanup_streams = 0;
    let mut media = Vec::with_capacity(project.media.len());
    for source in &project.media {
        check()?;
        if !assets.insert(source.id.0)
            || source.display_name.as_ref().is_some_and(|name| {
                name.is_empty() || name.len() > 4096 || name.chars().any(char::is_control)
            })
        {
            return Err(INVALID);
        }
        // CC-84.02. A cached profile cannot add tracks, change their clock or
        // substitute a different source. Legacy descriptors remain valid alone.
        if let Some(details) = settings.intent.stream_info.get(&source.id.0)
            && (details.is_empty() || details.len() != source.streams.len()
                || details.iter().zip(&source.streams).any(|(s, d)| {
                    s.index != d.index || s.codec != d.codec
                        || s.time_base_num != d.time_base.denominator.get()
                        || s.time_base_den != d.time_base.numerator.get()
                        || s.frame_rate_den == 0 && s.frame_rate_num != 0
                        || match &d.geometry {
                            Some(rect) => s.kind != "video" || s.width as f32 != rect.width
                                || s.height as f32 != rect.height,
                            None => s.kind != "audio" || s.width != 0 || s.height != 0,
                        }
                }))
        {
            return Err(INVALID);
        }
        let mut streams = Vec::with_capacity(source.streams.len());
        for stream in &source.streams {
            check()?;
            if settings.intent.trade_show.get(&source.id.0) == Some(&stream.index)
                && stream.geometry.is_none()
            {
                cleanup_streams += 1;
            }
            if tracks
                .insert((source.id.0, stream.index), clock(stream.time_base)?)
                .is_some()
            {
                return Err(INVALID);
            }
            // Preserve the historical capture role of the recorded stream.
            // No device probing or local processing choice belongs here.
            let device = stream.device.as_ref().map(|choice| match choice {
                DeviceChoice::Display(id) => DeviceChoice::Display(id.clone()),
                DeviceChoice::Window(id) => DeviceChoice::Window(id.clone()),
                DeviceChoice::Microphone(id) => DeviceChoice::Microphone(id.clone()),
                DeviceChoice::SystemAudio(id) => DeviceChoice::SystemAudio(id.clone()),
                DeviceChoice::Camera(id) => DeviceChoice::Camera(id.clone()),
            });
            streams.push(StreamDescriptor {
                index: stream.index,
                device,
                codec: stream.codec.clone(),
                time_base: stream.time_base,
                geometry: stream.geometry.as_ref().map(rect),
            });
        }
        media.push(MediaSource {
            id: source.id,
            display_name: source.display_name.clone(),
            metadata: source.metadata.clone(),
            sampled_sha256: source.sampled_sha256,
            original: FileRecord {
                path: source.original.path.clone(),
                sha256: source.original.sha256,
                bytes: source.original.bytes,
            },
            streams,
        });
    }

    // CC-30.01–02. A snapshot must retain existing occurrence identities.
    // Re-registering a clip here would detach its map and linked children.
    let mut instances = BTreeMap::new();
    let mut clips = Vec::with_capacity(project.clips.len());
    for clip in &project.clips {
        check()?;
        if tracks.get(&(clip.source.0, clip.stream)) != Some(&span_clock(clip.original)?)
            || instances.insert(clip.id.0, clip).is_some()
        {
            return Err(INVALID);
        }
        span_clock(clip.sequence)?;
        clips.push(Occurrence {
            id: clip.id,
            source: clip.source,
            stream: clip.stream,
            original: clip.original,
            sequence: clip.sequence,
        });
    }
    let mapped_error = |failure: Failure| match failure {
        Failure::Cancelled(_) => CANCELLED,
        Failure::Unavailable(_) => Failure::Unavailable("CC-30"),
        _ => INVALID,
    };
    let mut mapped = BTreeSet::new();
    let mut maps = Vec::with_capacity(project.maps.len());
    for map in &project.maps {
        check()?;
        if !mapped.insert(map.clip.0) {
            return Err(INVALID);
        }
        let clip = instances.get(&map.clip.0).ok_or(INVALID)?;
        maps.push(crate::cc_028::compile_time_map(ctx, clip, &map.segments).map_err(mapped_error)?);
    }
    let attachments =
        crate::cc_029::resolve_attachment_graph(ctx, project, &[]).map_err(mapped_error)?;

    // CC-30.02. Validate image references in both the shared composition
    // and each aspect variant. Keep authored text, layer order and motion.
    let copy_layers = |layers: &[Overlay]| -> Result<Vec<Overlay>, Failure> {
        let mut copied = Vec::with_capacity(layers.len());
        let mut ids = BTreeSet::new();
        for layer in layers {
            check()?;
            if !ids.insert(layer.id.0) || layer.source.is_some_and(|id| !assets.contains(&id.0)) {
                return Err(INVALID);
            }
            span_clock(layer.placement.range)?;
            let mut motion = Vec::with_capacity(layer.motion.len());
            for curve in &layer.motion {
                let mut keys = Vec::with_capacity(curve.keys.len());
                for (at, sample) in &curve.keys {
                    check()?;
                    keys.push((
                        *at,
                        MotionSample {
                            offset: Point {
                                x: sample.offset.x,
                                y: sample.offset.y,
                            },
                            scale: sample.scale,
                            opacity: sample.opacity,
                        },
                    ));
                }
                motion.push(MotionCurve { keys });
            }
            copied.push(Overlay {
                id: layer.id,
                placement: Region {
                    range: layer.placement.range,
                    bounds: rect(&layer.placement.bounds),
                },
                layer: layer.layer,
                text: layer.text.clone(),
                source: layer.source,
                motion,
            });
        }
        Ok(copied)
    };
    let graphics = copy_layers(&project.graphics)?;
    let mut layouts = Vec::with_capacity(settings.layouts.len());
    for layout in &settings.layouts {
        check()?;
        let style = &layout.style;
        let background = match &style.background {
            Background::None => Background::None,
            Background::Solid(color) => Background::Solid(*color),
            Background::Gradient(stops) => Background::Gradient(stops.clone()),
            Background::Image(id) if assets.contains(&id.0) => Background::Image(*id),
            Background::Image(_) => return Err(INVALID),
            Background::Wallpaper(name) => Background::Wallpaper(name.clone()),
        };
        layouts.push(LayoutVariant {
            aspect: layout.aspect,
            crop: rect(&layout.crop),
            style: FrameStyle {
                background,
                padding: style.padding,
                radius: style.radius,
                blur: style.blur,
                shadow: style.shadow,
            },
            layers: copy_layers(&layout.layers)?,
        });
    }
    let mut audio = Vec::with_capacity(project.audio.len());
    for track in &project.audio {
        check()?;
        if !tracks.contains_key(&(track.source.0, track.stream)) {
            return Err(INVALID);
        }
        span_clock(track.scope)?;
        audio.push(AudioTrack {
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

    // CC-36.02, .04–05. Keep authored dependencies in the same revision as
    // their media references. Validate portable logical names independently
    // of local source paths; never open a dependency during snapshotting.
    let mut dependency_paths = BTreeSet::new();
    for dependency in &project.dependencies {
        check()?;
        let name = dependency.logical_path.to_str().ok_or(INVALID)?;
        if name.is_empty()
            || name.contains(['\\', ':', '\0'])
            || name.chars().any(char::is_control)
            || name.split('/').any(|part| {
                part.is_empty()
                    || part == "."
                    || part == ".."
                    || part.ends_with(['.', ' '])
                    || part.contains(['<', '>', '"', '|', '?', '*'])
                    || {
                        let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
                        matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
                            || (stem.len() == 4
                                && (stem.starts_with("COM") || stem.starts_with("LPT"))
                                && matches!(stem.as_bytes()[3], b'1'..=b'9'))
                    }
            })
            || !dependency_paths.insert(name.to_lowercase())
            || dependency.file.path.as_os_str().is_empty()
            || dependency.credit.work != dependency.file.sha256
            || dependency
                .version
                .as_ref()
                .is_some_and(|v| v.trim().is_empty() || v.chars().any(char::is_control))
        {
            return Err(INVALID);
        }
    }
    // A file cannot also be the parent directory of another dependency.
    for name in &dependency_paths {
        let mut parent = name.as_str();
        while let Some((prefix, _)) = parent.rsplit_once('/') {
            if dependency_paths.contains(prefix) {
                return Err(INVALID);
            }
            parent = prefix;
        }
    }
    let mut versions = BTreeSet::new();
    for pin in &project.dependency_versions {
        check()?;
        if pin.name.trim().is_empty()
            || pin.version.trim().is_empty()
            || pin.name.chars().any(char::is_control)
            || pin.version.chars().any(char::is_control)
            || !versions.insert(pin.name.to_lowercase())
        {
            return Err(INVALID);
        }
    }

    // CC-30.02–05. Validate authored preferences against the stage contract,
    // independently of the capabilities measured on the machine opening it.
    let intent = &settings.intent;
    // CC-31.05. Validate the retained v1 title data on every reopen as well
    // as during migration. It cannot be interpreted as a file or script.
    if let Some(import) = &intent.legacy_import {
        if import.assumptions.trim().is_empty() { return Err(INVALID); }
        for (_, scope, _) in &import.unlinked_words {
            check()?;
            span_clock(*scope)?;
            if scope.start.ticks < 0 { return Err(INVALID); }
        }
    }
    for title in intent.legacy_import.iter().flat_map(|import| &import.titles) {
        check()?;
        span_clock(title.scope)?;
        if title.scope.start.ticks < 0 || title.transition_ns < 0
            || !(0.0..=1.0).contains(&title.x) || !(0.0..=1.0).contains(&title.y)
            || !title.font_size.is_finite() || title.font_size <= 0.0
            || title.color.as_ref().is_some_and(|color| color.strip_prefix('#')
                .is_none_or(|hex| hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit())))
            || [title.enter.as_deref(), title.exit.as_deref()].into_iter().flatten()
                .any(|v| !matches!(v, "none" | "fade" | "pop" | "slideLeft" | "slideRight" | "slideUp" | "slideDown"))
        {
            return Err(INVALID);
        }
    }
    // CC-147.03. Never interpret document keys as host paths. Reject ambiguous
    // names on all hosts, including case aliases and Windows device names.
    for (key,binding) in &intent.animation_media {
        if key!=&binding.verification_id || key.len()!=64 || !key.bytes().all(|v|v.is_ascii_hexdigit())
            || binding.output_id.len()!=64 || !(1..=240).contains(&binding.native_fps) || binding.frames==0
            || binding.fps==0 || binding.fps_denominator==0 || binding.timing.len()>50
            || binding.frames.checked_mul(48000).and_then(|v|v.checked_mul(u64::from(binding.fps_denominator))).is_none()
            || binding.width==0 || binding.height==0 {
            return Err(INVALID);
        }
    }
    for tree in intent.animation.as_deref().into_iter().chain(intent.animation_media.values().map(|b|&b.sources)) {
        use unicode_normalization::UnicodeNormalization;
        if !tree.files.contains_key(&tree.active) || tree.files.len()+tree.resources.len() > 1024
            || tree.scene.as_ref().is_some_and(|s| s.is_empty() || s.len() > 512
                || s.chars().any(|c| c.is_control() || c.is_whitespace()))
        { return Err(INVALID); }
        let mut remaining = 8 * 1024 * 1024usize;
        let mut names = BTreeSet::new();
        for (name, text) in tree.files.iter().chain(tree.resources.iter()) {
            check()?;
            remaining = remaining.checked_sub(text.len()).ok_or(INVALID)?;
            let supported = if tree.resources.contains_key(name) {
                use base64::Engine;
                name.rsplit_once('.').is_some_and(|(_,e)|matches!(e.to_ascii_lowercase().as_str(),
                    "png"|"jpg"|"jpeg"|"webp"|"gif"|"svg"|"bmp"|"tif"|"tiff"))
                    && base64::engine::general_purpose::STANDARD.decode(text).is_ok()
            } else { name.ends_with(".py") };
            if name.len() > 1024 || !supported || text.contains('\0')
                || !names.insert(name.nfc().collect::<String>().to_lowercase())
                || name.split('/').any(|part| {
                    let stem = part.split('.').next().unwrap_or_default().trim_end().to_ascii_uppercase();
                    part.is_empty() || part.len() > 255 || part.ends_with(['.', ' '])
                        || part.contains(['\\', ':', '*', '?', '"', '<', '>', '|'])
                        || part.chars().any(char::is_control)
                        || matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
                        || stem.strip_prefix("COM").or_else(|| stem.strip_prefix("LPT"))
                            .is_some_and(|n| n.chars().count() == 1 && "123456789¹²³".contains(n))
                })
            { return Err(INVALID); }
        }
        if names.iter().any(|path| path.match_indices('/').any(|(i, _)| names.contains(&path[..i]))) {
            return Err(INVALID);
        }
    }
    for (&track, kind) in &intent.track_types {
        if track < 2 || track > intent.audio_rows.saturating_add(1)
            || !matches!(kind.as_str(), "Graphics" | "Video" | "Audio" | "Music" | "Narration" | "Effects")
        { return Err(INVALID); }
    }
    // CC-118. Never let a missing audio occurrence silently target a different row.
    let mut last = None;
    for item in &intent.acoustic {
        let p = intent.splices.as_deref().and_then(|s|s.iter().find(|p|p.id==item.clip && p.lanes&2!=0)).ok_or(INVALID)?;
        if item.start < p.offset || item.end <= item.start
            || item.end > p.offset.checked_add(p.source_len.unwrap_or(p.len)).ok_or(INVALID)?
            || last.is_some_and(|key| key > (item.clip,item.start))
            || item.removed_events.is_some_and(|mask| !(1..=7).contains(&mask))
            || item.bands.is_some_and(|b|b.iter().any(|g|*g>200))
            || item.right_speech.is_some_and(|g|g>200)
            || item.gains.iter().any(|g|*g>200) { return Err(INVALID); }
        last=Some((item.clip,item.end));
    }
    // CC-89. Reject dangling, overlapping or out-of-bounds authored ranges.
    let mut previous_end = 0;
    for t in &intent.transitions {
        let pieces = intent.splices.as_deref().ok_or(INVALID)?;
        let picture = |id| pieces.iter().find(|p| p.id == id && p.lanes & 5 != 0).ok_or(INVALID);
        let a = picture(t.left)?;
        let b = picture(t.right)?;
        let graphic = a.lanes == 4 || b.lanes == 4;
        if graphic && matches!(t.style,TransitionStyle::JCut|TransitionStyle::LCut) { return Err(INVALID); }
        if t.start < previous_end || t.cut <= t.start || t.end <= t.cut
            || a.start > t.start || b.start.checked_add(b.len).ok_or(INVALID)? < t.end
        {
            return Err(INVALID);
        }
        if a.id != b.id {
            let left_end = a.start.checked_add(a.len).ok_or(INVALID)?;
            if left_end <= t.start || b.start >= t.end || left_end > b.start
                || t.cut != left_end.midpoint(b.start) {
                return Err(INVALID);
            }
            if left_end < b.start {
                use TransitionStyle::*;
                if matches!(t.style, JCut | LCut | SmashCut)
                    || !t.fit && !matches!(t.style, Fade | FadeIn | FadeOut)
                    || pieces.iter().any(|p| (if a.lanes == 4 && b.lanes == 4 {
                        p.lanes == 4 && [a,b].iter().any(|side|side.track==p.track)
                    } else {p.lanes & 1 != 0 || graphic && p.lanes==4}) && p.start < b.start
                        && p.start.saturating_add(p.len) > left_end) {
                    return Err(INVALID);
                }
            }
        }
        previous_end = t.end;
    }
    if (intent.audio_rows > 0 || !intent.layer_labels.is_empty()) && intent.splices.is_none() {
        return Err(INVALID);
    }
    for (&row, name) in &intent.layer_labels {
        if row > u64::from(intent.audio_rows) + 3 || name.trim() != name
            || name.chars().count() > 64 || name.chars().any(char::is_control)
        { return Err(INVALID); }
    }
    let variants=&intent.layouts_v1;
    let mut planes = std::collections::BTreeSet::new();
    for (&first,order) in &variants.parallax {
        if first < 2 || first > intent.audio_rows.saturating_add(1) || order.is_empty()
            || order.iter().any(|&t| t < first || t > intent.audio_rows.saturating_add(1)
                || !planes.insert(t) || intent.track_types.get(&t).map(String::as_str)!=Some("Graphics")
                || intent.layer_labels.get(&(u64::from(t)+2)).is_some_and(String::is_empty))
        {return Err(INVALID);}
    }
    for moves in std::iter::once(&variants.camera).chain(variants.saved.iter().map(|l|&l.camera)) {
        if moves.is_empty() {continue;}
        let mut seen=0;
        for p in intent.splices.iter().flatten() {
            let Some(paths)=moves.get(&p.id) else {continue};
            seen+=1;
            if p.lanes&5==0 || paths.is_empty() {return Err(INVALID);}
            let mut last=0;
            for m in paths {
                if m.start<last || m.end.saturating_sub(m.start)<3 || m.end<=p.offset ||
                    m.start>=p.offset.saturating_add(p.source_len.unwrap_or(p.len)) ||
                    !(100..=800).contains(&m.zoom) || !(25..=300).contains(&m.speed) ||
                    m.scan_speed.is_some_and(|s|m.mode!=CameraMode::KenBurns || !(1..=1200).contains(&s)) ||
                    m.fit_highlight.is_some() && (m.mode==CameraMode::Parallax
                        || m.mode==CameraMode::KenBurns && m.scan_speed.is_none()) ||
                    m.pause_ticks.is_some_and(|t| !(1..=i64::MAX/256).contains(&t)
                        || m.mode==CameraMode::Parallax || m.mode==CameraMode::KenBurns && m.scan_speed.is_none()) ||
                    m.points.len()>64 || (if m.mode==CameraMode::Focus {m.points.len()!=1}else{m.points.len()<2}) ||
                    m.points.iter().flatten().any(|&x|x>10000) || m.size.iter().any(|x|!(100..=10000).contains(x)) ||
                    !(100..=130).contains(&m.overscan) || m.depth.iter().any(|v|v[0]>400 || !(100..=150).contains(&v[1]) || v[2]>32) ||
                    m.distance.iter().any(|z|*z>5000) || m.travel>400 || m.grain>20 || !(-20..=20).contains(&m.warmth) ||
                    (m.perspective && m.zoom>150) || m.opacity>100 || m.blur>32 {return Err(INVALID);}
                last=m.end;
            }
        }
        if seen!=moves.len(){return Err(INVALID);}
    }
    for (size,caption,frame) in std::iter::once((variants.size,variants.caption,&intent.frame_recipe))
        .chain(variants.saved.iter().map(|l|(l.size,l.caption,&l.frame))) {
        if size!=[0;2] && size.iter().any(|v|!(16..=8192).contains(v)||v%2!=0) ||
            caption.iter().any(|v|*v>100) || frame.as_ref().and_then(|f|f.media).is_some_and(|id|!project.media.iter().any(|m|m.id.0==id)){
            return Err(INVALID);
        }
    }
    if let Some(f)=&intent.frame_recipe && (f.inset>40 || f.radius>50 || f.opacity>100 || f.stroke>10 ||
        f.blur>100 || f.shadow>100 || f.crop.iter().any(|v|*v>45) || f.tint>5 || f.edge>5 || f.kind>3 ||
        f.media.is_some()!=(f.kind==3) || f.media.is_some_and(|source|!project.media.iter().any(|m|m.id.0==source))) {
        return Err(INVALID);
    }
    // CC-142. Each source time has at most one review decision.
    if intent.shots.windows(2).any(|p|(p[0].0,p[0].1)>=(p[1].0,p[1].1)) {
        return Err(INVALID);
    }
    // CC-41. A channel must refer to an actual audio row, never a picture lane.
    for (&row,(role,_)) in &intent.buses {
        if row>intent.audio_rows.saturating_add(1)
            || matches!(intent.track_types.get(&row).map(String::as_str), Some("Graphics"|"Video"))
            || !matches!(role.as_str(),"Audio"|"Narration"|"Music"|"Effects") {
            return Err(INVALID);
        }
    }
    if !intent.poses.is_empty() {
        let mut seen=0;
        for p in intent.splices.iter().flatten() {
            if let Some(pose)=intent.poses.get(&p.id) {
                let [x,y,w,h]=pose.rect;
                if p.lanes!=4 || ![x,y,w,h].into_iter().all(f32::is_finite) ||
                    x.abs()>32. || y.abs()>32. || w<=0. || h<=0. || w>24.001 || h>24.001 {return Err(INVALID);}
                if pose.transparency>100 || pose.blend>2 || pose.degrees.abs_diff(0)>180 || pose.crop.iter().any(|n|*n>45) ||
                    pose.recording.is_some_and(|(id,c)|id==0 || !c.iter().all(|v|v.is_finite() && (0.0..=1.).contains(v)) || c[2]<0.12) {return Err(INVALID);}
                seen+=1;
            }
        }
        if seen!=intent.poses.len(){return Err(INVALID);}
    }
    if !intent.focus.is_empty() {
        let mut seen=0;
        for p in intent.splices.iter().flatten() {
            if let Some(&(lo,hi,[l,t,r,b],zoom,_))=intent.focus.get(&p.id) {
                if p.lanes&1==0 || lo<0 || hi.saturating_sub(lo)<3 || hi<=p.offset ||
                    lo>=p.offset.saturating_add(p.source_len.unwrap_or(p.len)) ||
                    l>=r || t>=b || r>10000 || b>10000 || !(100..=800).contains(&zoom) {return Err(INVALID);}
                seen+=1;
            }
        }
        if seen!=intent.focus.len(){return Err(INVALID);}
    }
    if let Some(pieces) = &intent.splices {
        if !project.clips.is_empty() || !project.audio.is_empty() || !project.graphics.is_empty()
            || !project.maps.is_empty() || !project.attachments.is_empty() || !settings.layouts.is_empty()
        { return Err(INVALID); }
        let sources: BTreeMap<_,_> = project.media.iter().map(|m| (m.id.0, m)).collect();
        let mut ids = BTreeSet::new();
        let mut ends = BTreeMap::new();
        for p in pieces {
            check()?;
            let m = sources.get(&p.source).ok_or(INVALID)?;
            let duration = m.metadata.as_ref().ok_or(INVALID)?.duration_ms;
            let scene=if let Some((id,x,y,scale,target))=intent.scene_placements.get(&p.id) {
                let record=intent.animation_media.get(id).ok_or(INVALID)?;
                if record.output_digest!=m.original.sha256 || !(-100..=100).contains(x)
                    || !(-100..=100).contains(y) || !(10..=200).contains(scale)
                    || p.lanes==1 && (*scale!=100 || target.is_some())
                    || target.is_some_and(|row|row!=0 && !intent.track_types.get(&row).is_some_and(|kind|kind=="Video"))
                    || !matches!(p.lanes,1|4) {return Err(INVALID);}
                Some(record)
            } else {None};
            let end = p.start.checked_add(p.len).ok_or(INVALID)?;
            let source_len = p.source_len.unwrap_or(p.len);
            if source_len <= 0 || p.source_len.is_some() && (p.lanes == 4
                || source_len > p.len.saturating_mul(4) || p.len > source_len.saturating_mul(4))
            {
                return Err(INVALID);
            }
            let source_end = p.offset.checked_add(source_len).ok_or(INVALID)?;
            if !ids.insert(p.id) || p.id == 0 || p.id > u64::MAX / 2 || end > i64::MAX / 4 || !(1..=4).contains(&p.lanes)
                || p.start < 0 || p.offset < 0 || p.len <= 0
                || (p.lanes != 4 && duration == 0)
                || (p.lanes == 4 && duration!=0 && m.metadata.as_ref().is_none_or(|v|v.width==0))
                || (duration!=0 && source_end as u64 > duration.saturating_mul(48)
                    && !scene.is_some_and(|b| source_end as u64 <= duration.saturating_mul(48).saturating_add(48)
                        && source_end as u64 <= (b.frames*48000*u64::from(b.fps_denominator)).div_ceil(u64::from(b.fps))))
            { return Err(INVALID); }
            let track = p.track.unwrap_or_default();
            let row = 2 + u64::from(track);
            let lane = match intent.track_types.get(&track).map(String::as_str) {
                Some("Video") => 1,
                Some("Graphics") => 4,
                _ => 2,
            };
            if track != 0 && intent.layer_labels.get(&row).is_some_and(String::is_empty)
                || track == 0 && p.lanes & 1 != 0 && intent.layer_labels.get(&1).is_some_and(String::is_empty)
                || p.lanes & 2 != 0 && intent.layer_labels.get(&(2 + u64::from(track))).is_some_and(String::is_empty)
                || track == 0 && p.lanes == 4 && intent.layer_labels.get(&0).is_some_and(String::is_empty)
            { return Err(INVALID); }
            if track > intent.audio_rows.saturating_add(1) || track != 0 && p.lanes != lane
                || p.mix.is_some_and(|mix| p.lanes & 2 == 0 || !(-100..=100).contains(&mix.pan)
                    || mix.envelope.is_some_and(|f| f.offset < 0 || f.span <= 0
                        || f.offset.checked_add(f.span).is_none_or(|end| end as u64 > duration.saturating_mul(48))
                        || f.duration <= 0 || f.duration > i64::MAX / 4
                        || !(0..=f.duration).contains(&f.fade_in) || !(0..=f.duration).contains(&f.fade_out)))
                || p.gain.is_some_and(|gain| gain > 200 || p.lanes & 2 == 0)
            { return Err(INVALID); }
            for lane in 0..3 {
                let last = ends.entry((lane, track)).or_insert(0);
                if p.lanes & (1 << lane) != 0 {
                    if p.start < *last || !m.streams.iter().any(|s| s.geometry.is_some() == (lane != 1)) {
                        return Err(INVALID);
                    }
                    *last = end;
                }
            }
        }
    }
    let name = |s: &str| !s.trim().is_empty() && !s.chars().any(char::is_control);
    let probability = |p: f32| (0.0..=1.0).contains(&p);
    if intent.stream_info.keys().any(|key| !assets.contains(key))
        || cleanup_streams != intent.trade_show.len()
        || intent.working_color.as_ref().is_some_and(|v| !name(v))
        || intent
            .ducking
            .as_ref()
            .is_some_and(|d| !d.reduction_db.is_finite() || d.reduction_db < 0.)
        || intent.caption_style.as_ref().is_some_and(|s| {
            !name(&s.preset)
                || !name(&s.font)
                || !s.size.is_finite()
                || s.size <= 0.
                || !s.position.x.is_finite()
                || !s.position.y.is_finite()
        })
    {
        return Err(INVALID);
    }
    if let Some(d) = &intent.delivery {
        if !name(&d.container)
            || d.bitrate == Some(0)
            || d.audio_codec.is_some() != d.audio_rate.is_some()
            || d.audio_codec.as_ref().is_some_and(|codec| !name(codec))
            || (d.video.is_none() && d.audio_codec.is_none())
            || d.video.as_ref().is_some_and(|v| {
                v.width == 0
                    || v.height == 0
                    || !name(&v.codec)
                    || !name(&v.color_space)
                    || !name(&v.alpha_mode)
            })
        {
            return Err(INVALID);
        }
    }
    for (i, (stage, backend)) in intent.preferred.iter().enumerate() {
        use Stage::*;
        if intent.preferred[..i]
            .iter()
            .any(|(prior, _)| prior == stage)
            || !match backend {
                Backend::Cpu => true,
                Backend::Cuda | Backend::Mlx => matches!(stage, Speech | SceneAnalysis),
                Backend::Nvenc => *stage == Encode,
                Backend::Nvdec => *stage == Decode,
                Backend::Metal => matches!(stage, Draw | Compose | Speech),
                Backend::VideoToolbox => matches!(stage, Encode | Decode),
                Backend::Graphics(api) => name(api) && matches!(stage, Draw | Compose),
            }
        {
            return Err(INVALID);
        }
    }
    // Word identifiers are stable even when a user replaces the cue text.
    // Untimed transcript words and manually authored cues are both valid.
    let mut words = std::collections::HashSet::with_capacity(intent.words.len());
    for w in &intent.words {
        check()?;
        if !words.insert(w.id.0)
            || !assets.contains(&w.source.0)
            || w.confidence.is_some_and(|p| !probability(p))
        {
            return Err(INVALID);
        }
        if let Some(t) = w.timing {
            span_clock(t)?;
        }
    }
    for track in &intent.captions {
        if !name(&track.format) || !name(&track.language) {
            return Err(INVALID);
        }
        for cue in &track.cues {
            check()?;
            if let Some(t) = cue.scope {
                span_clock(t)?;
            }
            if cue.words.iter().any(|id| !words.contains(&id.0)) {
                return Err(INVALID);
            }
        }
    }
    let mut other_targets = BTreeSet::new();
    if !intent.locked.is_empty() || !intent.effects.is_empty() || !intent.automation.is_empty() {
        // CC-82.04. Desktop occurrences own effects, automation and locks
        // in the same ID namespace as the mutually exclusive clip graph.
        other_targets.extend(intent.splices.iter().flatten().map(|p| u128::from(p.id)));
        other_targets.extend(graphics.iter().map(|layer| layer.id.0));
        other_targets.extend(
            attachments
                .iter()
                .filter(|l| l.policy.mix_lane.is_some())
                .map(|l| l.child.0),
        );
    }
    let target = |id: ClipId| instances.contains_key(&id.0) || other_targets.contains(&id.0);
    let mut locks = BTreeSet::new();
    for &id in &intent.locked {
        check()?;
        if !target(id) || !locks.insert(id.0) {
            return Err(INVALID);
        }
    }
    for effect in &intent.effects {
        check()?;
        if !target(effect.target)
            || !name(&effect.effect)
            || !name(&effect.version)
            || effect
                .parameters
                .iter()
                .any(|(key, value)| !name(key) || !value.is_finite())
        {
            return Err(INVALID);
        }
    }
    for a in &intent.automation {
        check()?;
        if !target(a.target)
            || !name(&a.operation)
            || a.choice.trim().is_empty()
            || a.model_id.is_some() != a.model_version.is_some()
            || a.model_id.as_ref().is_some_and(|v| !name(v))
            || a.model_version.as_ref().is_some_and(|v| !name(v))
        {
            return Err(INVALID);
        }
    }

    // CC-185.04–05. Calibration points live on source clocks. A retime
    // changes sequence positions only. Validate the map against original
    // camera gaps, including reversed playback and stationary holds.
    if !intent.angles.is_empty() {
        let by_clip: BTreeMap<_, _> = maps.iter().map(|map| (map.clip.0, &map.segments)).collect();
        let before = |a: Timestamp, b: Timestamp| {
            i128::from(a.ticks)
                * i128::from(a.rate.denominator.get())
                * i128::from(b.rate.numerator.get())
                < i128::from(b.ticks)
                    * i128::from(b.rate.denominator.get())
                    * i128::from(a.rate.numerator.get())
        };
        let mut seen = BTreeSet::new();
        for a in &intent.angles {
            check()?;
            let clip = instances.get(&a.clip.0).ok_or(INVALID)?;
            if !seen.insert(a.clip.0)
                || clip.source != a.camera
                || !tracks.contains_key(&(a.master.0, a.master_stream))
                || !probability(a.confidence)
                || a.drift_ppb <= -1_000_000_000
                || (a.method == AngleMethod::Manual && a.points.is_empty())
                || a.points.iter().any(|p| !probability(p.confidence))
                || a.points.windows(2).any(|p| {
                    !before(p[0].camera, p[1].camera) || !before(p[0].reference, p[1].reference)
                })
            {
                return Err(INVALID);
            }
            for spans in [&a.dropped, &a.uncertain] {
                let mut last = None;
                for &range in spans {
                    check()?;
                    span_clock(range)?;
                    if last.is_some_and(|end| before(range.start, end)) {
                        return Err(INVALID);
                    }
                    last = Some(range.end_exclusive);
                }
            }
            let Some(segments) = by_clip.get(&a.clip.0) else {
                // An ambiguous take may be retained for manual correction.
                if a.uncertain.is_empty() || a.confidence != 0. {
                    return Err(INVALID);
                }
                continue;
            };
            if !a.uncertain.is_empty() {
                return Err(INVALID);
            }
            if !a.dropped.is_empty() {
                for segment in *segments {
                    check()?;
                    let (lo, hi) = if before(segment.to, segment.from) {
                        (segment.to, segment.from)
                    } else {
                        (segment.from, segment.to)
                    };
                    let i = a
                        .dropped
                        .partition_point(|gap| !before(lo, gap.end_exclusive));
                    if a.dropped
                        .get(i)
                        .is_some_and(|gap| before(gap.start, hi) || !before(lo, gap.start))
                    {
                        return Err(INVALID);
                    }
                }
            }
        }
    }

    // CC-30.03–05. Use only the supplied project settings. Never merge
    // personal preferences, credentials or hardware detection results.
    check()?;
    Ok(ProjectSnapshot {
        project_id: project.project_id.clone(),
        revision: project.revision,
        settings: ProjectSettings {
            intent: settings.intent.clone(),
            timeline_rate: settings.timeline_rate,
            audio_rate: settings.audio_rate,
            layouts,
        },
        media,
        clips,
        attachments,
        maps,
        graphics,
        audio,
        dependencies: project.dependencies.clone(),
        dependency_versions: project.dependency_versions.clone(),
    })
}
