//! CC-32 · Create a transactional local project and snapshot store
//! Assignment: planning/tickets/CC-32.md
//! Prerequisites: CC-30

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-32 · Create a transactional local project and snapshot store
///
/// Use a patched SQLite build with a serialized writer, local WAL and consistent backups to support durable edits.
///
/// Restart recovers the last committed state without reading a partial save.
///
/// # Implementation checklist
/// - [ ] `CC-32.01` Define versioned project, revision and journal tables.
/// - [ ] `CC-32.02` Enforce local WAL placement and an explicit sync and checkpoint policy.
/// - [ ] `CC-32.03` Serialize writes and transactionally publish valid revisions.
/// - [ ] `CC-32.04` Create periodic consistent snapshots via the backup API.
/// - [ ] `CC-32.05` Validate snapshot integrity and retain the previous good copy.
/// - [ ] `CC-32.06` Measure recovery duration and surface failures.
///
/// # Required behavior and failure handling
/// Interrupt a checkpoint and unplug the destination during backup. Recover the last committed revision, including WAL-resident changes, and verify the previous backup still opens.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// CC-32.01, .03 / CC-33.05 / CC-08.06. Reopen a pre-attribution v2
/// document, retry its save, then cross that revision with undo and redo.
/// ```rust
/// use creator_contracts::{TaskContext, domain::*};
/// use creator_storage::cc_032::save_transactional_snapshot as save;
/// use rusqlite::{Connection, params};
/// use sha2::{Digest as _, Sha256};
/// let dir = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
/// let path = dir.path().join("history.ccp");
/// let ctx = TaskContext { project: Some(8), ..Default::default() };
/// let nz = |v| NonZeroU32::new(v).unwrap();
/// let doc = ProjectSnapshot { project_id:"8".into(), revision:Revision(0),
///     settings:ProjectSettings { intent:Default::default(), timeline_rate:Rate {numerator:nz(30),denominator:nz(1)},
///         audio_rate:nz(48000), layouts:vec![] }, media:vec![], clips:vec![], attachments:vec![],
///     maps:vec![], graphics:vec![], audio:vec![], dependencies:vec![], dependency_versions:vec![] };
/// save(&ctx, ProjectCommand::Create(&doc), &path).unwrap();
/// let db = Connection::open(&path).unwrap();
/// let (old, name):(String,String) = db.query_row(
///     "SELECT json_remove(document,'$.application'),json_extract(document,'$.application')
///      FROM revisions", [], |r| Ok((r.get(0)?,r.get(1)?))).unwrap();
/// assert_eq!(name, "Content Creator Pro by Nexyra");
/// let digest = Sha256::digest(old.as_bytes());
/// db.execute("UPDATE revisions SET document=?1,digest=?2",params![old,&digest[..]]).unwrap();
/// drop(db);
/// std::fs::remove_file(dir.path().join("history.ccp.r0.snapshot")).unwrap();
/// let legacy = save(&ctx, ProjectCommand::Open, &path).unwrap().project;
/// save(&ctx, ProjectCommand::Save(&legacy), &path).unwrap();
/// let hd = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/media/hd.mp4");
/// let bytes = std::fs::read(&hd).unwrap();
/// let sha256 = Sha256::digest(&bytes).into();
/// let source = MediaSource { display_name: None, id:SourceId(sha256), original:FileRecord {
///     path:hd, sha256, bytes:bytes.len() as u64 }, streams:vec![], metadata:None, sampled_sha256:None };
/// let plan = EditPlan {expected:legacy.revision, maps:vec![], media:vec![source], removed:vec![],
///     upsert:vec![], links:vec![], overlays:vec![], audio:vec![], warnings:vec![]};
/// for (revision,action,count) in [(0,EditAction::Apply(&plan),1),(1,EditAction::Undo,0),
///                                (2,EditAction::Redo,1)] {
///     let request = EditRequest {expected:Revision(revision),action,scope:&Selection::WholeVideo,
///         locked:&[],audio_locked:false,retention:HistoryRetention::KeepAll};
///     save(&ctx, ProjectCommand::Edit(&request), &path).unwrap();
///     let head = save(&ctx, ProjectCommand::Open, &path).unwrap().project;
///     assert_eq!((head.revision.0,head.media.len()), (revision+1,count));
/// }
/// let db = Connection::open(&path).unwrap();
/// let unchanged:bool = db.query_row("SELECT document=?1 AND digest=?2 FROM revisions
///     WHERE revision='0'",params![old,&digest[..]],|r|r.get(0)).unwrap();
/// assert!(unchanged);
/// let branded:u32 = db.query_row("SELECT count(*) FROM revisions WHERE
///     json_extract(document,'$.application')=?1", [name], |r|r.get(0)).unwrap();
/// assert_eq!(branded,3);
/// ```
pub fn save_transactional_snapshot(
    ctx: &TaskContext,
    command: ProjectCommand<'_>,
    store: &Path,
) -> Result<ProjectUpdate, Failure> {
    use rusqlite::{
        Connection, OpenFlags, TransactionBehavior,
        backup::{Backup, StepResult},
        params,
    };
    use serde_json::{Value, json};
    use sha2::{Digest as _, Sha256};
    use std::{fs, sync::atomic::Ordering, time::Instant};

    const INVALID: Failure = Failure::Invalid("CC-32");
    const IO: Failure = Failure::Unavailable("CC-32");
    const CANCELLED: Failure = Failure::Cancelled("CC-32");
    const APP: i32 = i32::from_be_bytes(*b"CCP2");
    const VERSION: i32 = 2;
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(CANCELLED)
        } else {
            Ok(())
        }
    };
    check()?;

    // CC-33.01, .03–04. Reject cancelled or unscoped commands before
    // opening a database. The caller's model is never the authority for Edit.
    const INVALID_EDIT: Failure = Failure::Invalid("CC-33");
    if let ProjectCommand::Edit(request) = command {
        if matches!(request.action, EditAction::Cancel) {
            return Err(Failure::Cancelled("CC-33"));
        }
        if ctx.project.is_none()
            || ctx.revision.is_some_and(|r| r != request.expected.0)
            || matches!(request.retention, HistoryRetention::Since(floor) if floor.0 > request.expected.0)
        {
            return Err(INVALID_EDIT);
        }
    }
    let supplied = match command {
        ProjectCommand::Create(snapshot) | ProjectCommand::Save(snapshot) => {
            if ctx
                .project
                .is_some_and(|id| id.to_string() != snapshot.project_id)
            {
                return Err(INVALID);
            }
            Some(creator_core::cc_030::snapshot_project_v2(
                ctx,
                snapshot,
                &snapshot.settings,
            )?)
        }
        _ => None,
    };
    // CC-32.01. Keep a single canonical representation for incoming edits,
    // recovered heads and historical inverses, including pre-CC-33 stores.
    let rate = |r: Rate| json!({"numerator":r.numerator.get(),"denominator":r.denominator.get()});
    let time = |t: Timestamp| json!({"ticks":t.ticks,"rate":rate(t.rate)});
    let span = |s: TimeSpan| json!({"start":time(s.start),"end_exclusive":time(s.end_exclusive)});
    let encode = |model: &ProjectSnapshot, include_product: bool| -> Result<String, Failure> {
        let project = &model.project_id;
        let revision = model.revision.0.to_string();
        let source = |id: SourceId| id.0.iter().map(|b| format!("{b:02x}")).collect::<String>();
        // JSON has no NaN or infinity. Never silently replace authored values with null.
        let finite = |n: f32| if n.is_finite() { Ok(n) } else { Err(INVALID) };
        let rect = |r: &Rect| -> Result<Value, Failure> {
            Ok(
                json!({"origin":{"x":finite(r.origin.x)?,"y":finite(r.origin.y)?},
                  "width":finite(r.width)?,"height":finite(r.height)?}),
            )
        };
        let layers = |items: &[Overlay]| -> Result<Vec<Value>, Failure> {
            let mut result = Vec::with_capacity(items.len());
            for layer in items {
                check()?;
                let mut motion = Vec::with_capacity(layer.motion.len());
                for curve in &layer.motion {
                    let mut keys = Vec::with_capacity(curve.keys.len());
                    for (at, sample) in &curve.keys {
                        check()?;
                        keys.push(json!([{"secs":at.as_secs(),"nanos":at.subsec_nanos()},
                        {"offset":{"x":finite(sample.offset.x)?,"y":finite(sample.offset.y)?},
                         "scale":finite(sample.scale)?,"opacity":finite(sample.opacity)?}]));
                    }
                    motion.push(json!({"keys":keys}));
                }
                result.push(json!({"id":layer.id.0.to_string(), "text":layer.text,
                "placement":{"range":span(layer.placement.range),"bounds":rect(&layer.placement.bounds)?},
                "layer":layer.layer, "source":layer.source.map(source), "motion":motion}));
            }
            Ok(result)
        };
        let mut layouts = Vec::with_capacity(model.settings.layouts.len());
        for layout in &model.settings.layouts {
            check()?;
            let style = &layout.style;
            let background = match &style.background {
                Background::None => Value::Null,
                Background::Solid(rgba) => json!({"solid":rgba}),
                Background::Gradient(stops) => json!({"gradient":stops}),
                Background::Image(id) => json!({"image":source(*id)}),
                Background::Wallpaper(name) => json!({"wallpaper":name}),
            };
            layouts.push(json!({"aspect":rate(layout.aspect),"crop":rect(&layout.crop)?,
            "style":{"background":background,"padding":finite(style.padding)?,
                "radius":finite(style.radius)?,"blur":finite(style.blur)?,"shadow":finite(style.shadow)?},
            "layers":layers(&layout.layers)?}));
        }
        let mut media = Vec::with_capacity(model.media.len());
        for asset in &model.media {
            check()?;
            let mut streams = Vec::with_capacity(asset.streams.len());
            for stream in &asset.streams {
                check()?;
                let device = match &stream.device {
                    None => Value::Null,
                    Some(DeviceChoice::Display(id)) => json!({"display":id}),
                    Some(DeviceChoice::Window(id)) => json!({"window":id}),
                    Some(DeviceChoice::Microphone(id)) => json!({"microphone":id}),
                    Some(DeviceChoice::SystemAudio(id)) => json!({"system_audio":id}),
                    Some(DeviceChoice::Camera(id)) => json!({"camera":id}),
                };
                streams.push(json!({"index":stream.index,"codec":stream.codec,"device":device,
                "time_base":rate(stream.time_base),"geometry":stream.geometry.as_ref().map(rect).transpose()?}));
            }
            let original = &asset.original;
            let path = original
                .path
                .to_str()
                .filter(|s| !s.is_empty() && !s.contains('\0'))
                .ok_or(INVALID)?;
            let mut item = json!({"id":source(asset.id),"original":{"path":path,
            "sha256":original.sha256,"bytes":original.bytes},"streams":streams});
            // CC-30.02 / CC-36.01. A label survives content-addressed packet
            // relocation. Omit absent legacy labels to retain canonical hashes
            // and durable undo/redo endpoints from existing v2 documents.
            if let Some(name) = &asset.display_name {
                if name.is_empty() || name.len() > 4096 || name.chars().any(char::is_control) {
                    return Err(INVALID);
                }
                item["display_name"] = json!(name);
            }
            if let Some(info) = &asset.metadata {
                // CC-84. Still images have dimensions but no invented
                // playback duration; timed movie/audio metadata stays strict.
                if (info.duration_ms == 0
                    && !(creator_probe::is_still(&info.format)
                        && info.width > 0
                        && info.height > 0))
                    || info.format.trim().is_empty()
                    || (info.width == 0) != (info.height == 0)
                {
                    return Err(INVALID);
                }
                item["metadata"] = json!({"format":info.format, "duration_ms":info.duration_ms,
                                     "width":info.width,"height":info.height});
            }
            // CC-35.03. Omit absent hints so existing v2 documents and their
            // durable undo records retain their original canonical digest.
            if let Some(sample) = asset.sampled_sha256 {
                item["sampled_sha256"] = json!(sample);
            }
            media.push(item);
        }
        let mut clips = Vec::with_capacity(model.clips.len());
        for clip in &model.clips {
            check()?;
            clips.push(
                json!({"id":clip.id.0.to_string(),"source":source(clip.source),
            "stream":clip.stream,"original":span(clip.original),"sequence":span(clip.sequence)}),
            );
        }
        let mut links = Vec::with_capacity(model.attachments.len());
        for link in &model.attachments {
            check()?;
            let mut item = json!({"child":link.child.0.to_string(),
                "parent":link.parent.map(|id|id.0.to_string()),"offset":time(link.offset)});
            // CC-29.06 / CC-32.01. The journal authenticates the exact JSON.
            // Leave pre-policy documents byte-identical on re-encode.
            let policy = link.policy;
            if policy != AttachmentPolicy::default() {
                let role = match policy.role {
                    AttachmentRole::Generic => "generic",
                    AttachmentRole::Scene => "scene",
                    AttachmentRole::Camera => "camera",
                    AttachmentRole::Narration => "narration",
                    AttachmentRole::Mask => "mask",
                    AttachmentRole::Cursor => "cursor",
                    AttachmentRole::Word => "word",
                    AttachmentRole::Label => "label",
                    AttachmentRole::Focus => "focus",
                    AttachmentRole::Sound => "sound",
                };
                item["policy"] = json!({"role":role,"generated":policy.generated,
                    "output":policy.timing == AttachmentTiming::Output,"mix_lane":policy.mix_lane});
            }
            links.push(item);
        }
        let mut maps = Vec::with_capacity(model.maps.len());
        for map in &model.maps {
            let mut segments = Vec::with_capacity(map.segments.len());
            for segment in &map.segments {
                check()?;
                let knots: Vec<_> = segment
                    .knots
                    .iter()
                    .map(|(a, b)| [time(*a), time(*b)])
                    .collect();
                segments.push(
                    json!({"sequence":span(segment.sequence),"from":time(segment.from),
                "to":time(segment.to),"knots":knots}),
                );
            }
            maps.push(json!({"clip":map.clip.0.to_string(),"segments":segments}));
        }
        let mut audio = Vec::with_capacity(model.audio.len());
        for track in &model.audio {
            check()?;
            let role = match &track.role {
                AudioRole::Voice => json!("voice"),
                AudioRole::System => json!("system"),
                AudioRole::Music => json!("music"),
                AudioRole::Effect => json!("effect"),
                AudioRole::Subrole(name) => json!({"subrole":name}),
            };
            let mut points = Vec::with_capacity(track.gain.points.len());
            for (at, value) in &track.gain.points {
                check()?;
                points.push(json!([time(*at), finite(*value)?]));
            }
            audio.push(json!({"source":source(track.source),"stream":track.stream,
            "scope":span(track.scope),"role":role,"gain":{"points":points},"muted":track.muted}));
        }
        // Move the vectors into the document so large timelines are not cloned.
        let mut document = json!({"schema_version":VERSION,"project_id":project,
        "revision":revision,"settings":{"timeline_rate":rate(model.settings.timeline_rate),
            "audio_rate":model.settings.audio_rate.get()}});
        // CC-32.01 / CC-08.06. Hash the product name with the revision,
        // including portable copies. It never enters the rendered scene.
        if include_product {
            document["application"] = Value::from("Content Creator Pro by Nexyra");
        }
        document["settings"]["layouts"] = Value::Array(layouts);
        // CC-30 / CC-185.05. The absent extension encodes exactly the
        // original v2 default. Historical SHA-256 and inverse records must
        // still reproduce their canonical bytes. IDs remain full u128 text.
        let i = &model.settings.intent;
        if i != &ProjectIntent::default() {
            let mut value = json!({"working_color":i.working_color,"delivery":i.delivery,
                "preferred":i.preferred,"ducking":i.ducking,"burn_in":i.burn_in,
                "caption_style":i.caption_style,"audio_locked":i.audio_locked});
            // Omit bypassed processing to preserve legacy canonical documents.
            if let Some(import) = &i.legacy_import {
                value["legacy_import_v1"] = json!(import);
            }
            if !i.track_types.is_empty() {
                value["track_types_v1"] = json!(i.track_types);
            }
            if !i.acoustic.is_empty() {
                value["acoustic_v1"] = json!(i.acoustic);
            }
            if i.layouts_v1!=LayoutBook::default(){value["variants_v1"]=json!(i.layouts_v1);}
            if let Some(frame)=&i.frame_recipe {value["frame_v1"]=json!(frame);}
            if !i.connections.is_empty() {value["connections_v1"]=json!(i.connections);}
            if !i.chapters.is_empty() {value["chapters_v1"]=json!(i.chapters);}
            if !i.buses.is_empty() {value["buses_v1"]=json!(i.buses);}
            if !i.shots.is_empty() {value["shots_v1"]=json!(i.shots);}
            if !i.poses.is_empty() {value["canvas_v1"]=json!(i.poses);}
            if !i.focus.is_empty() { value["focus_v1"] = json!(i.focus); }
            if !i.scene_placements.is_empty() {
                // Preserve the canonical bytes of historical v1 snapshots.
                if i.scene_placements.values().all(|v| v.3 == 100 && v.4.is_none()) {
                    let legacy = i.scene_placements.iter().map(|(id,(key,x,y,..))|
                        (*id,(key,x,y))).collect::<std::collections::BTreeMap<_,_>>();
                    value["scene_placements_v1"] = json!(legacy);
                } else {
                    value["scene_placements_v2"] = json!(i.scene_placements);
                }
            }
            if !i.animation_media.is_empty() {
                value["animation_media_v1"] = json!(i.animation_media);
            }
            if let Some(tree) = i.animation.as_deref() {
                value["animation_sources_v1"] = json!(tree);
            }
            if !i.transitions.is_empty() {
                value["transitions_v1"] = json!(i.transitions);
            }
            if !i.layer_labels.is_empty() {
                value["layer_labels_v1"] = json!(i.layer_labels);
            }
            if i.audio_rows != 0 {
                value["audio_rows_v1"] = json!(i.audio_rows);
            }
            if let Some(pieces) = &i.splices {
                value["splices_v1"] = json!(pieces);
            }
            if let Some(previous) = &i.timeline_inverse {
                // CC-82.06. Encode directly to retain full u128 word IDs
                // without routing them through a JSON number value.
                value["timeline_inverse_v1"] = Value::String(
                    serde_json::to_string(previous).map_err(|_| INVALID)?
                );
            }
            if !i.stream_info.is_empty() {
                let mut entries = Vec::with_capacity(i.stream_info.len());
                for (id, streams) in &i.stream_info {
                    check()?;
                    entries.push(json!({"source":source(SourceId(*id)), "streams":streams}));
                }
                value["stream_info_v1"] = Value::Array(entries);
            }
            if !i.trade_show.is_empty() {
                let mut entries = Vec::with_capacity(i.trade_show.len());
                for (id, index) in &i.trade_show {
                    check()?;
                    entries.push(json!({"source":source(SourceId(*id)), "stream":index}));
                }
                value["trade_show_v1"] = Value::Array(entries);
            }
            let mut words = Vec::with_capacity(i.words.len());
            // CC-30.02. Adjacent transcript words typically share a source.
            // Cache one digest without retaining media or a global identity map.
            let mut last = None;
            let mut hex = String::new();
            for w in &i.words {
                check()?;
                if last != Some(w.source) {
                    hex = source(w.source);
                    last = Some(w.source);
                }
                words.push(json!({"id":w.id.0.to_string(),"source":hex,"text":w.text,
                    "timing":w.timing,"confidence":w.confidence,"speaker":w.speaker}));
            }
            value["words"] = Value::Array(words);
            let mut tracks = Vec::with_capacity(i.captions.len());
            for t in &i.captions {
                let mut cues = Vec::with_capacity(t.cues.len());
                for cue in &t.cues {
                    check()?;
                    let mut c = json!({"text":cue.text,"scope":cue.scope});
                    // CC-31.04. Preserve canonical bytes for previous journal entries.
                    if cue.needs_alignment {
                        c["needs_alignment"] = Value::Bool(true);
                    }
                    c["words"] = Value::Array(
                        cue.words
                            .iter()
                            .map(|id| Value::String(id.0.to_string()))
                            .collect(),
                    );
                    cues.push(c);
                }
                let mut track = json!({"format":t.format,"language":t.language});
                track["cues"] = Value::Array(cues);
                tracks.push(track);
            }
            value["captions"] = Value::Array(tracks);
            let mut effects = Vec::with_capacity(i.effects.len());
            for e in &i.effects {
                check()?;
                effects.push(json!({"target":e.target.0.to_string(),"effect":e.effect,
                    "version":e.version,"enabled":e.enabled,"parameters":e.parameters}));
            }
            value["effects"] = Value::Array(effects);
            let mut decisions = Vec::with_capacity(i.automation.len());
            for a in &i.automation {
                check()?;
                decisions.push(json!({"target":a.target.0.to_string(),"operation":a.operation,
                    "model_id":a.model_id,"model_version":a.model_version,"choice":a.choice,"pinned":a.pinned}));
            }
            value["automation"] = Value::Array(decisions);
            value["locked"] = Value::Array(
                i.locked
                    .iter()
                    .map(|id| Value::String(id.0.to_string()))
                    .collect(),
            );
            let mut angles = Vec::with_capacity(i.angles.len());
            for a in &i.angles {
                check()?;
                angles.push(json!({"clip":a.clip.0.to_string(),"master":source(a.master),"master_stream":a.master_stream,
                    "camera":source(a.camera),"offset":time(a.offset),"drift_ppb":a.drift_ppb,"confidence":a.confidence,
                    "method":a.method,"points":a.points,"dropped":a.dropped,"uncertain":a.uncertain}));
            }
            value["angles"] = Value::Array(angles);
            document["settings"]["intent"] = value;
        }
        document["media"] = Value::Array(media);
        document["clips"] = Value::Array(clips);
        document["maps"] = Value::Array(maps);
        document["attachments"] = Value::Array(links);
        document["graphics"] = Value::Array(layers(&model.graphics)?);
        document["audio"] = Value::Array(audio);
        // CC-36.02. Dependency files, grants, credits and pinned versions
        // travel with the revision. They never authorize opening local paths.
        if !model.dependencies.is_empty() {
            let mut dependencies = Vec::with_capacity(model.dependencies.len());
            for dependency in &model.dependencies {
                check()?;
                let kind = match dependency.kind {
                    DependencyKind::Recording => "recording",
                    DependencyKind::Subtitle => "subtitle",
                    DependencyKind::SourceGraphic => "source_graphic",
                    DependencyKind::Font => "font",
                    DependencyKind::AnimationSource => "animation_source",
                };
                let path = dependency
                    .file
                    .path
                    .to_str()
                    .filter(|s| !s.is_empty() && !s.contains('\0'))
                    .ok_or(INVALID)?;
                let logical_path = dependency.logical_path.to_str().ok_or(INVALID)?;
                let credit = &dependency.credit;
                dependencies.push(json!({"logical_path":logical_path,"kind":kind,
                    "file":{"path":path,"sha256":dependency.file.sha256,"bytes":dependency.file.bytes},
                    "redistributable":dependency.redistributable,"version":dependency.version,
                    "credit":{"work":credit.work,"author":credit.author,"license":credit.license,
                        "notice":credit.notice,"source":credit.source}}));
            }
            document["dependencies"] = Value::Array(dependencies);
        }
        if !model.dependency_versions.is_empty() {
            document["dependency_versions"] = Value::Array(
                model
                    .dependency_versions
                    .iter()
                    .map(|pin| json!({"name":pin.name,"version":pin.version}))
                    .collect(),
            );
        }
        serde_json::to_string(&document).map_err(|_| INVALID)
    };
    // CC-32.06 / CC-33.02, .05. A revision is also a durable inverse.
    // Decode the whole document before making it visible. Asset references
    // are data only. Reopening or undoing an edit never opens a media path.
    let decode = |encoded: &str| -> Result<(ProjectSnapshot, bool), Failure> {
        check()?;
        let doc: Value = serde_json::from_str(encoded).map_err(|_| INVALID)?;
        if doc["schema_version"].as_i64() != Some(i64::from(VERSION)) {
            return Err(INVALID);
        }
        let string = |v: &Value| v.as_str().map(str::to_owned).ok_or(INVALID);
        let uint = |v: &Value| {
            v.as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or(INVALID)
        };
        let nonzero = |v: &Value| NonZeroU32::new(uint(v)?).ok_or(INVALID);
        let scalar = |v: &Value| {
            let n = v.as_f64().ok_or(INVALID)? as f32;
            n.is_finite().then_some(n).ok_or(INVALID)
        };
        let rate = |v: &Value| -> Result<Rate, Failure> {
            Ok(Rate {
                numerator: nonzero(&v["numerator"])?,
                denominator: nonzero(&v["denominator"])?,
            })
        };
        let time = |v: &Value| -> Result<Timestamp, Failure> {
            Ok(Timestamp {
                ticks: v["ticks"].as_i64().ok_or(INVALID)?,
                rate: rate(&v["rate"])?,
            })
        };
        let span = |v: &Value| -> Result<TimeSpan, Failure> {
            Ok(TimeSpan {
                start: time(&v["start"])?,
                end_exclusive: time(&v["end_exclusive"])?,
            })
        };
        let point = |v: &Value| -> Result<Point, Failure> {
            Ok(Point {
                x: scalar(&v["x"])?,
                y: scalar(&v["y"])?,
            })
        };
        let rect = |v: &Value| -> Result<Rect, Failure> {
            Ok(Rect {
                origin: point(&v["origin"])?,
                width: scalar(&v["width"])?,
                height: scalar(&v["height"])?,
            })
        };
        let clip_id = |v: &Value| -> Result<ClipId, Failure> {
            let id = v
                .as_str()
                .ok_or(INVALID)?
                .parse::<u128>()
                .map_err(|_| INVALID)?;
            Ok(ClipId(id))
        };
        let source = |v: &Value| -> Result<SourceId, Failure> {
            let hex = v.as_str().ok_or(INVALID)?;
            let mut id = [0; 32];
            if hex.len() != id.len() * 2 || !hex.is_ascii() {
                return Err(INVALID);
            }
            for (i, byte) in id.iter_mut().enumerate() {
                *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).map_err(|_| INVALID)?;
            }
            Ok(SourceId(id))
        };
        let layers = |items: &Value| -> Result<Vec<Overlay>, Failure> {
            let items = items.as_array().ok_or(INVALID)?;
            let mut result = Vec::with_capacity(items.len());
            for layer in items {
                check()?;
                let placement = &layer["placement"];
                let mut motion = Vec::new();
                for curve in layer["motion"].as_array().ok_or(INVALID)? {
                    check()?;
                    let mut keys = Vec::new();
                    for key in curve["keys"].as_array().ok_or(INVALID)? {
                        check()?;
                        let [at, sample] = key.as_array().ok_or(INVALID)?.as_slice() else {
                            return Err(INVALID);
                        };
                        let secs = at["secs"].as_u64().ok_or(INVALID)?;
                        let nanos = uint(&at["nanos"])?;
                        if nanos >= 1_000_000_000 {
                            return Err(INVALID);
                        }
                        keys.push((
                            Duration::new(secs, nanos),
                            MotionSample {
                                offset: point(&sample["offset"])?,
                                scale: scalar(&sample["scale"])?,
                                opacity: scalar(&sample["opacity"])?,
                            },
                        ));
                    }
                    motion.push(MotionCurve { keys });
                }
                result.push(Overlay {
                    id: clip_id(&layer["id"])?,
                    placement: Region {
                        range: span(&placement["range"])?,
                        bounds: rect(&placement["bounds"])?,
                    },
                    layer: layer["layer"]
                        .as_i64()
                        .and_then(|n| i32::try_from(n).ok())
                        .ok_or(INVALID)?,
                    text: match &layer["text"] {
                        Value::Null => None,
                        v => Some(string(v)?),
                    },
                    source: match &layer["source"] {
                        Value::Null => None,
                        v => Some(source(v)?),
                    },
                    motion,
                });
            }
            Ok(result)
        };

        let settings = &doc["settings"];
        // CC-30.02–05 / CC-185.05. Decode typed fields by reference and
        // check cancellation while walking long transcripts. The normal
        // reference and canonical byte checks below cover this block too.
        let mut intent = ProjectIntent::default();
        if let Some(i) = settings.get("intent") {
            use serde::Deserialize;
            macro_rules! field {
                ($obj:expr,$key:literal) => {
                    Deserialize::deserialize($obj.get($key).ok_or(INVALID)?).map_err(|_| INVALID)?
                };
            }
            intent.delivery = field!(i, "delivery");
            intent.working_color = field!(i, "working_color");
            intent.preferred = field!(i, "preferred");
            intent.ducking = field!(i, "ducking");
            intent.burn_in = field!(i, "burn_in");
            intent.caption_style = field!(i, "caption_style");
            intent.audio_locked = field!(i, "audio_locked");
            if i.get("legacy_import_v1").is_some() {
                intent.legacy_import = Some(field!(i, "legacy_import_v1"));
            }
            if i.get("track_types_v1").is_some() {
                intent.track_types = field!(i, "track_types_v1");
            }
            if i.get("acoustic_v1").is_some() {
                intent.acoustic = field!(i, "acoustic_v1");
            }
            if i.get("variants_v1").is_some(){intent.layouts_v1=field!(i,"variants_v1");}
            if i.get("frame_v1").is_some(){intent.frame_recipe=Some(field!(i,"frame_v1"));}
            if i.get("connections_v1").is_some() {intent.connections=field!(i,"connections_v1");}
            if i.get("chapters_v1").is_some() {intent.chapters=field!(i,"chapters_v1");}
            if i.get("buses_v1").is_some() {intent.buses=field!(i,"buses_v1");}
            if i.get("shots_v1").is_some() {intent.shots=field!(i,"shots_v1");}
            if i.get("canvas_v1").is_some() {intent.poses=field!(i,"canvas_v1");}
            if i.get("focus_v1").is_some() { intent.focus = field!(i,"focus_v1"); }
            if i.get("scene_placements_v1").is_some() {
                let legacy: std::collections::BTreeMap<u64,(String,i16,i16)> = field!(i, "scene_placements_v1");
                intent.scene_placements = legacy.into_iter().map(|(id,(key,x,y))|
                    (id,(key,x,y,100,None))).collect();
            } else if i.get("scene_placements_v2").is_some() {
                intent.scene_placements = field!(i, "scene_placements_v2");
            }
            if i.get("animation_media_v1").is_some() {
                intent.animation_media = field!(i, "animation_media_v1");
            }
            if i.get("animation_sources_v1").is_some() {
                intent.animation = Some(std::sync::Arc::new(field!(i, "animation_sources_v1")));
            }
            if i.get("transitions_v1").is_some() {
                intent.transitions = field!(i, "transitions_v1");
            }
            if i.get("layer_labels_v1").is_some() {
                intent.layer_labels = field!(i, "layer_labels_v1");
            }
            if i.get("audio_rows_v1").is_some() {
                intent.audio_rows = field!(i, "audio_rows_v1");
            }
            if i.get("splices_v1").is_some() {
                intent.splices = Some(field!(i, "splices_v1"));
            }
            if let Some(previous) = i.get("timeline_inverse_v1") {
                intent.timeline_inverse = Some(serde_json::from_str(
                    previous.as_str().ok_or(INVALID)?).map_err(|_| INVALID)?);
            }
            if let Some(entries) = i.get("stream_info_v1") {
                for entry in entries.as_array().ok_or(INVALID)? {
                    check()?;
                    let id = source(&entry["source"])?;
                    let streams = field!(entry, "streams");
                    if intent.stream_info.insert(id.0, streams).is_some() {
                        return Err(INVALID);
                    }
                }
            }
            if let Some(entries) = i.get("trade_show_v1") {
                for entry in entries.as_array().ok_or(INVALID)? {
                    check()?;
                    let id = source(&entry["source"])?;
                    if intent.trade_show.insert(id.0, uint(&entry["stream"])?).is_some() {
                        return Err(INVALID);
                    }
                }
            }
            let words = i["words"].as_array().ok_or(INVALID)?;
            intent.words.reserve(words.len());
            let mut last = None;
            for w in words {
                check()?;
                let hex = w["source"].as_str().ok_or(INVALID)?;
                let id = match last {
                    Some((prior, id)) if prior == hex => id,
                    _ => {
                        let id = source(&w["source"])?;
                        last = Some((hex, id));
                        id
                    }
                };
                intent.words.push(SpokenWord {
                    id: WordId(clip_id(&w["id"])?.0),
                    source: id,
                    text: string(&w["text"])?,
                    timing: field!(w, "timing"),
                    confidence: field!(w, "confidence"),
                    speaker: field!(w, "speaker"),
                });
            }
            for t in i["captions"].as_array().ok_or(INVALID)? {
                let items = t["cues"].as_array().ok_or(INVALID)?;
                let mut cues = Vec::with_capacity(items.len());
                for c in items {
                    check()?;
                    let words = c["words"]
                        .as_array()
                        .ok_or(INVALID)?
                        .iter()
                        .map(|v| clip_id(v).map(|id| WordId(id.0)))
                        .collect::<Result<_, _>>()?;
                    cues.push(CaptionCue {
                        text: string(&c["text"])?,
                        scope: field!(c, "scope"),
                        words,
                        needs_alignment: match c.get("needs_alignment") {
                            None => false,
                            Some(v) => v.as_bool().ok_or(INVALID)?,
                        },
                    });
                }
                intent.captions.push(SubtitleTrack {
                    format: string(&t["format"])?,
                    language: string(&t["language"])?,
                    cues,
                });
            }
            for e in i["effects"].as_array().ok_or(INVALID)? {
                check()?;
                intent.effects.push(ProjectEffect {
                    target: clip_id(&e["target"])?,
                    effect: string(&e["effect"])?,
                    version: string(&e["version"])?,
                    enabled: field!(e, "enabled"),
                    parameters: field!(e, "parameters"),
                });
            }
            for a in i["automation"].as_array().ok_or(INVALID)? {
                check()?;
                intent.automation.push(AutomationDecision {
                    target: clip_id(&a["target"])?,
                    operation: string(&a["operation"])?,
                    model_id: field!(a, "model_id"),
                    model_version: field!(a, "model_version"),
                    choice: string(&a["choice"])?,
                    pinned: field!(a, "pinned"),
                });
            }
            intent.locked = i["locked"]
                .as_array()
                .ok_or(INVALID)?
                .iter()
                .map(clip_id)
                .collect::<Result<_, _>>()?;
            for a in i["angles"].as_array().ok_or(INVALID)? {
                check()?;
                intent.angles.push(AngleSync {
                    clip: clip_id(&a["clip"])?,
                    master: source(&a["master"])?,
                    master_stream: uint(&a["master_stream"])?,
                    camera: source(&a["camera"])?,
                    offset: time(&a["offset"])?,
                    drift_ppb: field!(a, "drift_ppb"),
                    confidence: scalar(&a["confidence"])?,
                    method: field!(a, "method"),
                    points: field!(a, "points"),
                    dropped: field!(a, "dropped"),
                    uncertain: field!(a, "uncertain"),
                });
            }
        }
        let mut layouts = Vec::new();
        for layout in settings["layouts"].as_array().ok_or(INVALID)? {
            check()?;
            let style = &layout["style"];
            let background = match &style["background"] {
                Value::Null => Background::None,
                Value::Object(fields) if fields.len() == 1 => {
                    let (key, value) = fields.iter().next().ok_or(INVALID)?;
                    match key.as_str() {
                        "solid" => Background::Solid(
                            serde_json::from_value(value.clone()).map_err(|_| INVALID)?,
                        ),
                        "gradient" => {
                            let mut stops = Vec::new();
                            for color in value.as_array().ok_or(INVALID)? {
                                check()?;
                                stops.push(
                                    serde_json::from_value(color.clone()).map_err(|_| INVALID)?,
                                );
                            }
                            Background::Gradient(stops)
                        }
                        "image" => Background::Image(source(value)?),
                        "wallpaper" => Background::Wallpaper(string(value)?),
                        _ => return Err(INVALID),
                    }
                }
                _ => return Err(INVALID),
            };
            layouts.push(LayoutVariant {
                aspect: rate(&layout["aspect"])?,
                crop: rect(&layout["crop"])?,
                style: FrameStyle {
                    background,
                    padding: scalar(&style["padding"])?,
                    radius: scalar(&style["radius"])?,
                    blur: scalar(&style["blur"])?,
                    shadow: scalar(&style["shadow"])?,
                },
                layers: layers(&layout["layers"])?,
            });
        }
        let mut media = Vec::new();
        for item in doc["media"].as_array().ok_or(INVALID)? {
            check()?;
            let original = &item["original"];
            let path = original["path"]
                .as_str()
                .filter(|s| !s.is_empty() && !s.contains('\0'))
                .ok_or(INVALID)?;
            let mut streams = Vec::new();
            for stream in item["streams"].as_array().ok_or(INVALID)? {
                check()?;
                let device = match &stream["device"] {
                    Value::Null => None,
                    Value::Object(fields) if fields.len() == 1 => {
                        let (key, value) = fields.iter().next().ok_or(INVALID)?;
                        let id = string(value)?;
                        Some(match key.as_str() {
                            "display" => DeviceChoice::Display(id),
                            "window" => DeviceChoice::Window(id),
                            "microphone" => DeviceChoice::Microphone(id),
                            "system_audio" => DeviceChoice::SystemAudio(id),
                            "camera" => DeviceChoice::Camera(id),
                            _ => return Err(INVALID),
                        })
                    }
                    _ => return Err(INVALID),
                };
                streams.push(StreamDescriptor {
                    index: uint(&stream["index"])?,
                    device,
                    codec: string(&stream["codec"])?,
                    time_base: rate(&stream["time_base"])?,
                    geometry: match &stream["geometry"] {
                        Value::Null => None,
                        value => Some(rect(value)?),
                    },
                });
            }
            let metadata = match item.get("metadata") {
                None => None,
                Some(v) => Some(MediaMetadata {
                    format: string(&v["format"])?,
                    duration_ms: v["duration_ms"].as_u64().ok_or(INVALID)?,
                    width: uint(&v["width"])?,
                    height: uint(&v["height"])?,
                }),
            };
            media.push(MediaSource {
                id: source(&item["id"])?,
                display_name: item.get("display_name").map(string).transpose()?,
                original: FileRecord {
                    path: PathBuf::from(path),
                    sha256: serde_json::from_value(original["sha256"].clone())
                        .map_err(|_| INVALID)?,
                    bytes: original["bytes"].as_u64().ok_or(INVALID)?,
                },
                streams,
                metadata,
                sampled_sha256: item
                    .get("sampled_sha256")
                    .map(|v| serde_json::from_value(v.clone()).map_err(|_| INVALID))
                    .transpose()?,
            });
        }
        let mut clips = Vec::new();
        for item in doc["clips"].as_array().ok_or(INVALID)? {
            check()?;
            clips.push(Occurrence {
                id: clip_id(&item["id"])?,
                source: source(&item["source"])?,
                stream: uint(&item["stream"])?,
                original: span(&item["original"])?,
                sequence: span(&item["sequence"])?,
            });
        }
        let mut attachments = Vec::new();
        for item in doc["attachments"].as_array().ok_or(INVALID)? {
            check()?;
            // CC-29.04, .06. Unknown ownership must never authorize a deletion.
            let policy = match item.get("policy") {
                None => AttachmentPolicy::default(),
                Some(p) => AttachmentPolicy {
                    role: match p["role"].as_str().ok_or(INVALID)? {
                        "generic" => AttachmentRole::Generic,
                        "scene" => AttachmentRole::Scene,
                        "camera" => AttachmentRole::Camera,
                        "narration" => AttachmentRole::Narration,
                        "mask" => AttachmentRole::Mask,
                        "cursor" => AttachmentRole::Cursor,
                        "word" => AttachmentRole::Word,
                        "label" => AttachmentRole::Label,
                        "focus" => AttachmentRole::Focus,
                        "sound" => AttachmentRole::Sound,
                        _ => return Err(INVALID),
                    },
                    generated: p["generated"].as_bool().ok_or(INVALID)?,
                    timing: if p["output"].as_bool().ok_or(INVALID)? {
                        AttachmentTiming::Output
                    } else {
                        AttachmentTiming::Source
                    },
                    mix_lane: match p.get("mix_lane").ok_or(INVALID)? {
                        Value::Null => None,
                        lane => Some(
                            u32::try_from(lane.as_u64().ok_or(INVALID)?).map_err(|_| INVALID)?,
                        ),
                    },
                },
            };
            attachments.push(Attachment {
                policy,
                child: clip_id(&item["child"])?,
                parent: match &item["parent"] {
                    Value::Null => None,
                    v => Some(clip_id(v)?),
                },
                offset: time(&item["offset"])?,
            });
        }
        let mut maps = Vec::new();
        for item in doc["maps"].as_array().ok_or(INVALID)? {
            check()?;
            let mut segments = Vec::new();
            for segment in item["segments"].as_array().ok_or(INVALID)? {
                check()?;
                let mut knots = Vec::new();
                for knot in segment["knots"].as_array().ok_or(INVALID)? {
                    check()?;
                    let [a, b] = knot.as_array().ok_or(INVALID)?.as_slice() else {
                        return Err(INVALID);
                    };
                    knots.push((time(a)?, time(b)?));
                }
                segments.push(TimeSegment {
                    sequence: span(&segment["sequence"])?,
                    from: time(&segment["from"])?,
                    to: time(&segment["to"])?,
                    knots,
                });
            }
            maps.push(TimeMap {
                clip: clip_id(&item["clip"])?,
                segments,
            });
        }
        let mut audio = Vec::new();
        for track in doc["audio"].as_array().ok_or(INVALID)? {
            check()?;
            let role = match &track["role"] {
                Value::String(v) => match v.as_str() {
                    "voice" => AudioRole::Voice,
                    "system" => AudioRole::System,
                    "music" => AudioRole::Music,
                    "effect" => AudioRole::Effect,
                    _ => return Err(INVALID),
                },
                Value::Object(fields) if fields.len() == 1 => {
                    AudioRole::Subrole(string(fields.get("subrole").ok_or(INVALID)?)?)
                }
                _ => return Err(INVALID),
            };
            let mut points = Vec::new();
            for entry in track["gain"]["points"].as_array().ok_or(INVALID)? {
                check()?;
                let [at, gain] = entry.as_array().ok_or(INVALID)?.as_slice() else {
                    return Err(INVALID);
                };
                points.push((time(at)?, scalar(gain)?));
            }
            audio.push(AudioTrack {
                source: source(&track["source"])?,
                stream: uint(&track["stream"])?,
                scope: span(&track["scope"])?,
                role,
                gain: GainEnvelope { points },
                muted: track["muted"].as_bool().ok_or(INVALID)?,
            });
        }
        // CC-36.02. Old v2 projects have no extra dependency fields. Unknown
        // kinds and incomplete records fail before any project switch.
        let mut dependencies = Vec::new();
        if let Some(items) = doc.get("dependencies") {
            for item in items.as_array().ok_or(INVALID)? {
                check()?;
                let file = &item["file"];
                let credit = &item["credit"];
                dependencies.push(ProjectDependency {
                    logical_path: PathBuf::from(string(&item["logical_path"])?),
                    kind: match item["kind"].as_str() {
                        Some("recording") => DependencyKind::Recording,
                        Some("subtitle") => DependencyKind::Subtitle,
                        Some("source_graphic") => DependencyKind::SourceGraphic,
                        Some("font") => DependencyKind::Font,
                        Some("animation_source") => DependencyKind::AnimationSource,
                        _ => return Err(INVALID),
                    },
                    file: FileRecord {
                        path: PathBuf::from(string(&file["path"])?),
                        bytes: file["bytes"].as_u64().ok_or(INVALID)?,
                        sha256: serde_json::from_value(file["sha256"].clone())
                            .map_err(|_| INVALID)?,
                    },
                    redistributable: item["redistributable"].as_bool().ok_or(INVALID)?,
                    credit: Credit {
                        work: serde_json::from_value(credit["work"].clone())
                            .map_err(|_| INVALID)?,
                        author: string(&credit["author"])?,
                        license: string(&credit["license"])?,
                        notice: string(&credit["notice"])?,
                        source: string(&credit["source"])?,
                    },
                    version: match &item["version"] {
                        Value::Null => None,
                        value => Some(string(value)?),
                    },
                });
            }
        }
        let mut dependency_versions = Vec::new();
        if let Some(items) = doc.get("dependency_versions") {
            for item in items.as_array().ok_or(INVALID)? {
                check()?;
                dependency_versions.push(DependencyVersion {
                    name: string(&item["name"])?,
                    version: string(&item["version"])?,
                });
            }
        }
        check()?;
        let model = ProjectSnapshot {
            project_id: string(&doc["project_id"])?,
            revision: Revision(
                doc["revision"]
                    .as_str()
                    .ok_or(INVALID)?
                    .parse::<u64>()
                    .map_err(|_| INVALID)?,
            ),
            settings: ProjectSettings {
                intent,
                timeline_rate: rate(&settings["timeline_rate"])?,
                audio_rate: nonzero(&settings["audio_rate"])?,
                layouts,
            },
            media,
            clips,
            attachments,
            maps,
            graphics: layers(&doc["graphics"])?,
            audio,
            dependencies,
            dependency_versions,
        };
        Ok((model, doc.get("application").is_some()))
    };

    // Verify old snapshots against their own revision. A caller's expected
    // head never doubles as the revision of an inverse being restored.
    let validated = |document: &str,
                     project: &str,
                     revision: &str|
     -> Result<(ProjectSnapshot, bool), Failure> {
        let (decoded, includes_product) = decode(document)?;
        if decoded.project_id != project || decoded.revision.0.to_string() != revision {
            return Err(INVALID);
        }
        let revision_ctx = TaskContext {
            project: ctx.project,
            revision: Some(decoded.revision.0),
            job: ctx.job,
            ..TaskContext::default()
        };
        let model =
            creator_core::cc_030::snapshot_project_v2(&revision_ctx, &decoded, &decoded.settings)?;
        check()?;
        if encode(&model, includes_product)? != document {
            return Err(INVALID);
        }
        Ok((model, includes_product))
    };
    check()?;

    // CC-32.02. Determine the actual volume after resolving the parent.
    // A mapped share can look like an ordinary local path. Unknown mounts
    // must not receive a live WAL or shared-memory index.
    let parent = store
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()
        .map_err(|_| IO)?;
    let filename = store.file_name().ok_or(INVALID)?;
    let path = parent.join(filename);
    if !parent.is_dir() || path.to_str().is_none() {
        return Err(INVALID);
    }

    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd;
        let dir = fs::File::open(&parent).map_err(|_| IO)?;
        let info =
            fs::read_to_string(format!("/proc/self/fdinfo/{}", dir.as_raw_fd())).map_err(|_| IO)?;
        let mount = info
            .lines()
            .find_map(|line| line.strip_prefix("mnt_id:"))
            .ok_or(IO)?
            .trim();
        let table = fs::read("/proc/self/mountinfo").map_err(|_| IO)?;
        let mounts = String::from_utf8_lossy(&table);
        let filesystem = mounts
            .lines()
            .find(|line| line.split_ascii_whitespace().next() == Some(mount))
            .and_then(|line| line.split_once(" - "))
            .and_then(|(_, rest)| rest.split_ascii_whitespace().next())
            .ok_or(IO)?;
        if !matches!(
            filesystem,
            "ext2"
                | "ext3"
                | "ext4"
                | "xfs"
                | "btrfs"
                | "f2fs"
                | "zfs"
                | "bcachefs"
                | "overlay"
                | "vfat"
                | "exfat"
                | "ntfs3"
                | "jfs"
                | "reiserfs"
                | "ubifs"
        ) {
            return Err(IO);
        }
    }
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::MetadataExt;
        let dev = parent.metadata().map_err(|_| IO)?.dev();
        let output = std::process::Command::new("/sbin/mount")
            .env_clear()
            .env("LC_ALL", "C")
            .output()
            .map_err(|_| IO)?;
        let local = String::from_utf8_lossy(&output.stdout).lines().any(|line| {
            let Some((_, mount)) = line.split_once(" on ") else {
                return false;
            };
            let Some((mount, options)) = mount.rsplit_once(" (") else {
                return false;
            };
            options
                .trim_end_matches(')')
                .split(',')
                .any(|s| s.trim() == "local")
                && parent.starts_with(mount)
                && fs::metadata(mount).is_ok_and(|m| m.dev() == dev)
        });
        if !output.status.success() || !local {
            return Err(IO);
        }
    }
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        let Some(Component::Prefix(prefix)) = parent.components().next() else {
            return Err(IO);
        };
        let (Prefix::Disk(drive) | Prefix::VerbatimDisk(drive)) = prefix.kind() else {
            return Err(IO);
        };
        let system = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .ok_or(IO)?;
        let volume = std::process::Command::new(system.join("System32/mountvol.exe"))
            .arg(format!("{}:\\", char::from(drive)))
            .arg("/L")
            .output()
            .map_err(|_| IO)?;
        if !volume.status.success()
            || !String::from_utf8_lossy(&volume.stdout)
                .trim()
                .starts_with(r"\\?\Volume{")
        {
            return Err(IO);
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    return Err(IO);

    #[cfg(unix)]
    let device = {
        use std::os::unix::fs::MetadataExt;
        parent.metadata().map_err(|_| IO)?.dev()
    };
    let missing = |name: &Path| match name.symlink_metadata() {
        Ok(meta) if meta.is_file() => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if meta.nlink() != 1 || meta.dev() != device {
                    return Err(INVALID);
                }
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if meta.file_attributes() & 0x400 != 0 {
                    return Err(INVALID);
                }
            }
            Ok(false)
        }
        Ok(_) => Err(INVALID),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(_) => Err(IO),
    };
    // CC-32 / CC-54. Auto Save reads one immutable, already journaled
    // revision. Never acquire the writer lease, checkpoint the live WAL,
    // or hold the read connection while hashing and copying the media.
    if matches!(command, ProjectCommand::ReadRevision) {
        let project = ctx.project.ok_or(INVALID)?.to_string();
        let revision = ctx.revision.ok_or(INVALID)?.to_string();
        if missing(&path)? { return Err(INVALID); }
        for suffix in ["-wal", "-shm", "-journal"] {
            let mut sibling = path.as_os_str().to_owned();
            sibling.push(suffix);
            missing(Path::new(&sibling))?;
        }
        let read = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_NOFOLLOW
            | OpenFlags::SQLITE_OPEN_PRIVATE_CACHE | OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|_| IO)?;
        read.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON;").map_err(|_| IO)?;
        let (stored, document): (Vec<u8>, String) = read.query_row(
            "SELECT r.digest,r.document FROM revisions r
             JOIN journal j USING(project_id,revision) JOIN projects p USING(project_id)
             WHERE p.singleton=1 AND r.project_id=?1 AND r.revision=?2
               AND (SELECT application_id FROM pragma_application_id)=?3
               AND (SELECT user_version FROM pragma_user_version)=?4",
            params![project,revision,APP,VERSION], |row| Ok((row.get(0)?,row.get(1)?)))
            .map_err(|_| IO)?;
        drop(read);
        if stored.as_slice() != &Sha256::digest(document.as_bytes())[..] { return Err(INVALID); }
        check()?;
        let (project, _) = validated(&document, &project, &revision)?;
        return Ok(ProjectUpdate {
            receipt: CommitReceipt { revision: project.revision, inverse_id: String::new(),
                invalidated: Vec::new() },
            project,
            document_digest: Some(stored.try_into().map_err(|_| INVALID)?),
            maintenance_pending: false,
        });
    }
    // CC-32.03. BEGIN IMMEDIATE serializes the database transaction.
    // A separate OS lock also covers first creation, the checkpoint and
    // snapshot publication. Leave the empty lock file in place so that a
    // retry never locks a replacement inode while another writer owns it.
    let mut lock_name = filename.to_owned();
    lock_name.push(".writer");
    let lock_path = parent.join(lock_name);
    let create = missing(&lock_path)?;
    let writer = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(create)
        .open(&lock_path)
        .map_err(|_| IO)?;
    writer.try_lock().map_err(|_| IO)?;
    if missing(&lock_path)? || writer.metadata().map_err(|_| IO)?.len() != 0 {
        return Err(INVALID);
    }
    check()?;
    let new = missing(&path)?;
    match command {
        ProjectCommand::Create(_) if !new => return Err(INVALID),
        ProjectCommand::Open | ProjectCommand::Edit(_) if new => return Err(INVALID),
        _ => {}
    }
    // Reject symlinked WAL sidecars and orphaned state at a new destination.
    for suffix in ["-wal", "-shm", "-journal"] {
        let mut sidecar = path.as_os_str().to_owned();
        sidecar.push(suffix);
        if !missing(Path::new(&sidecar))? && new {
            return Err(INVALID);
        }
    }
    let mut staging = tempfile::Builder::new();
    staging.prefix(".cc-32-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        staging.permissions(fs::Permissions::from_mode(0o700));
    }
    let private = staging.tempdir_in(&parent).map_err(|_| IO)?;
    let initial = if new {
        Some(tempfile::NamedTempFile::new_in(private.path()).map_err(|_| IO)?)
    } else {
        None
    };
    let database = initial.as_ref().map_or(path.as_path(), |tmp| tmp.path());
    let flags = OpenFlags::SQLITE_OPEN_NOFOLLOW | OpenFlags::SQLITE_OPEN_PRIVATE_CACHE;
    let sql = |error: rusqlite::Error| match error {
        rusqlite::Error::QueryReturnedNoRows | rusqlite::Error::InvalidColumnType(..) => INVALID,
        _ => IO,
    };
    let identify = |db: &Connection| -> Result<(), Failure> {
        let app: i32 = db
            .query_row("PRAGMA application_id", [], |r| r.get(0))
            .map_err(sql)?;
        let schema: i32 = db
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(sql)?;
        // A foreign trigger must never be able to rewrite the recovered
        // history when the project head or journal advances.
        let redirects: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='trigger'
               AND lower(tbl_name) IN ('projects','revisions','journal','edit_history'))",
                [],
                |r| r.get(0),
            )
            .map_err(sql)?;
        if app != APP || schema != VERSION || redirects {
            return Err(INVALID);
        }
        Ok(())
    };
    let verify = |db: &Connection,
                  project: &str,
                  revision: &str,
                  digest: &[u8],
                  encoded: &str,
                  entry: i64,
                  predecessor: Option<&str>|
     -> Result<(), Failure> {
        identify(db)?;
        let integrity: String = db
            .query_row("PRAGMA integrity_check(1)", [], |r| r.get(0))
            .map_err(sql)?;
        let broken: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_foreign_key_check)",
                [],
                |r| r.get(0),
            )
            .map_err(sql)?;
        let matches: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM projects p JOIN revisions r ON r.project_id=p.project_id AND r.revision=p.head
              JOIN journal j ON j.project_id=p.project_id AND j.revision=p.head
              WHERE p.singleton=1 AND p.project_id=?1 AND p.head=?2 AND r.digest=?3 AND r.document=?4
                AND j.entry=?5 AND j.previous_revision IS ?6
                AND j.entry=(SELECT max(entry) FROM journal WHERE project_id=p.project_id)
                AND j.previous_revision IS (SELECT revision FROM journal
                    WHERE project_id=p.project_id AND entry<j.entry ORDER BY entry DESC LIMIT 1))",
            params![project, revision, digest, encoded, entry, predecessor],
            |r| r.get(0),
        ).map_err(sql)?;
        if integrity != "ok" || broken || !matches {
            return Err(INVALID);
        }
        Ok(())
    };
    // CC-32.04–05. Snapshot cadence is one image per committed revision.
    // Both the recovered and incoming head use revision-specific paths.
    // With no read transaction, preflight a conflicting destination only.
    let archive = |read: Option<&Connection>,
                   project: &str,
                   revision: &str,
                   digest: &[u8],
                   encoded: &str,
                   entry: i64,
                   predecessor: Option<&str>,
                   cancellable: bool|
     -> Result<(), Failure> {
        let mut backup_name = filename.to_owned();
        backup_name.push(format!(".r{revision}.snapshot"));
        let backup_path = parent.join(backup_name);
        let backup_standalone = || -> Result<(), Failure> {
            for suffix in ["-wal", "-shm", "-journal"] {
                let mut name = backup_path.as_os_str().to_owned();
                name.push(suffix);
                if !missing(Path::new(&name))? {
                    return Err(INVALID);
                }
            }
            Ok(())
        };
        backup_standalone()?;
        let existing_backup = || -> Result<(), Failure> {
            if missing(&backup_path)? {
                return Err(IO);
            }
            let db =
                Connection::open_with_flags(&backup_path, flags | OpenFlags::SQLITE_OPEN_READ_ONLY)
                    .map_err(sql)?;
            db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON;")
                .map_err(sql)?;
            let mode: String = db
                .query_row("PRAGMA journal_mode", [], |r| r.get(0))
                .map_err(sql)?;
            if !mode.eq_ignore_ascii_case("delete") {
                return Err(INVALID);
            }
            verify(&db, project, revision, digest, encoded, entry, predecessor)?;
            db.close().map_err(|_| IO)
        };
        if !missing(&backup_path)? {
            existing_backup()?;
            if cancellable {
                check()?;
            }
            return Ok(());
        }
        let Some(read) = read else {
            return Ok(());
        };
        let copy = tempfile::NamedTempFile::new_in(private.path()).map_err(|_| IO)?;
        let mut out =
            Connection::open_with_flags(copy.path(), flags | OpenFlags::SQLITE_OPEN_READ_WRITE)
                .map_err(sql)?;
        out.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA synchronous=FULL;")
            .map_err(sql)?;
        let pinned: String = read
            .query_row(
                "SELECT head FROM projects WHERE singleton=1 AND project_id=?1",
                [project],
                |row| row.get(0),
            )
            .map_err(sql)?;
        if pinned != revision {
            return Err(IO);
        }
        {
            let backup = Backup::new(read, &mut out).map_err(sql)?;
            loop {
                // A new save or recovery can still stop. Once a live write
                // committed, finish securing its backup even on cancellation.
                if cancellable {
                    check()?;
                }
                match backup.step(128).map_err(sql)? {
                    StepResult::Done => break,
                    StepResult::More => continue,
                    _ => return Err(IO),
                }
            }
        }
        // Reopen the staged file so SQLite reads the copied header's WAL
        // state before switching the portable image to rollback journaling.
        out.close().map_err(|_| IO)?;
        let out =
            Connection::open_with_flags(copy.path(), flags | OpenFlags::SQLITE_OPEN_READ_WRITE)
                .map_err(sql)?;
        out.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA synchronous=FULL;")
            .map_err(sql)?;
        identify(&out)?;
        let mode: String = out
            .query_row("PRAGMA journal_mode=DELETE", [], |r| r.get(0))
            .map_err(sql)?;
        if !mode.eq_ignore_ascii_case("delete") {
            return Err(IO);
        }
        out.close().map_err(|_| IO)?;
        copy.as_file().sync_all().map_err(|_| IO)?;
        let saved =
            Connection::open_with_flags(copy.path(), flags | OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map_err(sql)?;
        saved
            .execute_batch("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON;")
            .map_err(sql)?;
        let saved_mode: String = saved
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))
            .map_err(sql)?;
        if !saved_mode.eq_ignore_ascii_case("delete") {
            return Err(IO);
        }
        verify(
            &saved,
            project,
            revision,
            digest,
            encoded,
            entry,
            predecessor,
        )?;
        saved.close().map_err(|_| IO)?;

        // A concurrent retry can only win with the identical backup.
        // Prior revisions remain available even after an I/O failure.
        backup_standalone()?;
        if cancellable {
            check()?;
        }
        match copy.persist_noclobber(&backup_path) {
            Ok(_) => {}
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => existing_backup()?,
            Err(_) => return Err(IO),
        }
        #[cfg(unix)]
        fs::File::open(&parent)
            .and_then(|dir| dir.sync_all())
            .map_err(|_| IO)?;
        Ok(())
    };

    // CC-32.06. The first reads include SQLite's automatic WAL recovery.
    // Report duration only. Do not put project data or paths into logs.
    check()?;
    let started = Instant::now();
    let mut backup_pending = false;
    let mut legacy_head = None;
    let recovery = (|| {
        let mut db =
            Connection::open_with_flags(database, flags | OpenFlags::SQLITE_OPEN_READ_WRITE)
                .map_err(sql)?;
        db.execute_batch(
            "PRAGMA trusted_schema=OFF; PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;",
        )
        .map_err(sql)?;
        if new {
            return Ok((db, None));
        }
        // CC-32.04–06. A crash can leave a valid revision in the WAL
        // between commit and the checkpoint or backup. Pin it before
        // advancing the journal, even when the caller has a newer edit.
        let read = db
            .transaction_with_behavior(TransactionBehavior::Deferred)
            .map_err(sql)?;
        identify(&read)?;
        // Only the live store uses WAL. Never turn a verified standalone
        // snapshot into a writable project through this save entry point.
        let mode: String = read
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))
            .map_err(sql)?;
        if !mode.eq_ignore_ascii_case("wal") {
            return Err(INVALID);
        }
        let project: String = read
            .query_row(
                "SELECT project_id FROM projects WHERE singleton=1",
                [],
                |r| r.get(0),
            )
            .map_err(sql)?;
        if ctx.project.is_some_and(|id| id.to_string() != project)
            || supplied
                .as_ref()
                .is_some_and(|input| input.project_id != project)
        {
            return Err(INVALID);
        }
        let (head, stored, document, entry, previous): (String, Vec<u8>, String, i64, Option<String>) =
            read.query_row(
                "SELECT p.head,r.digest,r.document,j.entry,j.previous_revision
                 FROM projects p JOIN revisions r ON p.project_id=r.project_id AND p.head=r.revision
                 JOIN journal j ON p.project_id=j.project_id AND p.head=j.revision
                 WHERE p.singleton=1 AND p.project_id=?1
                   AND json_extract(r.document,'$.project_id')=p.project_id
                   AND json_extract(r.document,'$.revision')=p.head
                   AND json_extract(r.document,'$.schema_version')=?2
                   AND j.entry=(SELECT max(entry) FROM journal WHERE project_id=p.project_id)
                   AND j.previous_revision IS (SELECT revision FROM journal
                       WHERE project_id=p.project_id AND entry<j.entry ORDER BY entry DESC LIMIT 1)",
                params![project,VERSION],
                |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)),
            ).map_err(sql)?;
        let number = head.parse::<u64>().map_err(|_| INVALID)?;
        if number.to_string() != head
            || stored.as_slice() != &Sha256::digest(document.as_bytes())[..]
            || previous.as_deref().is_some_and(|s| {
                !s.parse::<u64>()
                    .is_ok_and(|n| n < number && n.to_string() == s)
            })
        {
            return Err(INVALID);
        }
        check()?;
        if matches!(command, ProjectCommand::Open) && ctx.revision.is_some_and(|r| r != number)
            || matches!(command, ProjectCommand::Edit(request) if request.expected.0 != number)
        {
            return Err(INVALID_EDIT);
        }
        let (base, includes_product) = validated(&document, &project, &head)?;
        if !includes_product {
            legacy_head = Some(base.revision);
        }
        // CC-32.05–06. An earlier backup cannot certify the live WAL or
        // its history. A verified head can still be opened for recovery
        // when backup publication fails. Never advance it in that state.
        if matches!(command, ProjectCommand::Open) {
            verify(
                &read,
                &project,
                &head,
                &stored,
                &document,
                entry,
                previous.as_deref(),
            )?;
        }
        if !matches!(command, ProjectCommand::Edit(request) if matches!(request.action, EditAction::Preview(_)))
        {
            match archive(
                Some(&read),
                &project,
                &head,
                &stored,
                &document,
                entry,
                previous.as_deref(),
                true,
            ) {
                Ok(()) => {}
                Err(error @ Failure::Cancelled(_)) => return Err(error),
                Err(_) if matches!(command, ProjectCommand::Open) => backup_pending = true,
                Err(error) => return Err(error),
            }
        }
        read.commit().map_err(sql)?;
        Ok((db, Some((head, stored, document, entry, previous, base))))
    })();
    if !new {
        eprintln!(
            "CC-32 · Committed revision recovery {} after {:?}",
            if recovery.is_ok() {
                "finished"
            } else {
                "stopped"
            },
            started.elapsed()
        );
    }
    let (mut db, mut recovered) = recovery?;
    if matches!(command, ProjectCommand::Open) {
        let (_, stored, _, _, _, project) = recovered.take().ok_or(INVALID)?;
        check()?;
        return Ok(ProjectUpdate {
            receipt: CommitReceipt {
                revision: project.revision,
                inverse_id: String::new(),
                invalidated: Vec::new(),
            },
            project,
            document_digest: Some(stored.try_into().map_err(|_| INVALID)?),
            maintenance_pending: backup_pending,
        });
    }
    if let ProjectCommand::Edit(request) = command
        && matches!(request.action, EditAction::Preview(_))
    {
        let (_, _, _, _, _, project) = recovered.take().ok_or(INVALID)?;
        return creator_core::cc_033::commit_reversible_edit(ctx, &project, request, None);
    }
    check()?;
    let mode: String = db
        .query_row("PRAGMA journal_mode=WAL", [], |row| row.get(0))
        .map_err(sql)?;
    if !mode.eq_ignore_ascii_case("wal") {
        return Err(IO);
    }
    // One passive checkpoint per explicit save. A busy reader can retain WAL
    // frames without changing the durability of a FULL synchronous commit.
    db.execute_batch("PRAGMA synchronous=FULL; PRAGMA wal_autocheckpoint=0;")
        .map_err(sql)?;
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(sql)?;
    if new {
        tx.pragma_update(None, "application_id", APP).map_err(sql)?;
        tx.pragma_update(None, "user_version", VERSION)
            .map_err(sql)?;
        // Store unsigned revision counters as canonical decimal text. Never
        // narrow a u64 revision or a u128 clip ID to a signed SQL integer.
        tx.execute_batch(
            "CREATE TABLE revisions(
                 project_id TEXT NOT NULL, revision TEXT NOT NULL,
                 digest BLOB NOT NULL CHECK(length(digest)=32),
                 document TEXT NOT NULL CHECK(json_valid(document)),
                 PRIMARY KEY(project_id,revision)
             ) STRICT;
             CREATE TABLE projects(
                 singleton INTEGER PRIMARY KEY CHECK(singleton=1),
                 project_id TEXT NOT NULL UNIQUE, head TEXT NOT NULL,
                 FOREIGN KEY(project_id,head) REFERENCES revisions(project_id,revision)
             ) STRICT;
             CREATE TABLE journal(
                 entry INTEGER PRIMARY KEY, project_id TEXT NOT NULL, revision TEXT NOT NULL,
                 previous_revision TEXT, UNIQUE(project_id,revision),
                 FOREIGN KEY(project_id,revision) REFERENCES revisions(project_id,revision),
                 FOREIGN KEY(project_id,previous_revision) REFERENCES revisions(project_id,revision)
             ) STRICT;",
        )
        .map_err(sql)?;
    }
    // CC-33.02, .05. The immutable CC-32 revision pair is the inverse and
    // forward command. Keep only references in the stack. A NULL state is
    // an audit entry (undo/redo, abandoned branch or retired undo point).
    // Creating this table in the write transaction also upgrades old v2
    // files without reinterpreting legacy saves as user actions.
    let mut history_target = None;
    let mut history_kind = "apply";
    let mut floor_entry = 0i64;
    let mut update = if let ProjectCommand::Edit(request) = command {
        let (head, _, _, _, _, current) = recovered.as_ref().ok_or(INVALID_EDIT)?;
        let id = &current.project_id;
        identify(&tx)?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS edit_history(
               entry INTEGER PRIMARY KEY REFERENCES journal(entry),
               action TEXT NOT NULL CHECK(action IN ('apply','undo','redo')),
               target INTEGER REFERENCES edit_history(entry),
               state INTEGER CHECK(state IN (0,1)),
               regions TEXT NOT NULL CHECK(json_valid(regions)),
               CHECK((action='apply' AND target IS NULL) OR
                     (action!='apply' AND target IS NOT NULL AND state IS NULL))
             ) STRICT;
             CREATE INDEX IF NOT EXISTS edit_stack ON edit_history(state,entry);",
        )
        .map_err(sql)?;
        if let HistoryRetention::Since(floor) = request.retention {
            // Unsigned revisions are canonical decimal text. Select the
            // first retained base without casting a u64 through SQLite i64.
            floor_entry = tx
                .query_row(
                    "SELECT min(entry) FROM journal WHERE project_id=?1 AND
                  (length(revision)>length(?2) OR
                   (length(revision)=length(?2) AND revision>=?2))",
                    params![id, floor.0.to_string()],
                    |r| r.get(0),
                )
                .map_err(sql)?;
        }
        let restored = match request.action {
            EditAction::Undo | EditAction::Redo => {
                let undo = matches!(request.action, EditAction::Undo);
                history_kind = if undo { "undo" } else { "redo" };
                // CC-32.01 / CC-33.05 / CC-08.06. Match the opposite
                // endpoint to the verified live head. A legacy endpoint
                // predates application metadata. Ignore that field on the
                // live side only when the historical field was absent.
                let (target, revision, stored, document, matches_head): (
                    i64,
                    String,
                    Vec<u8>,
                    String,
                    bool,
                ) = tx
                    .query_row(
                        "SELECT h.entry,d.revision,d.digest,d.document,
                             json_remove(s.document,'$.revision')=CASE
                               WHEN json_type(s.document,'$.application') IS NULL
                               THEN json_remove(live.document,'$.revision','$.application')
                               ELSE json_remove(live.document,'$.revision') END
                         FROM edit_history h JOIN journal j ON j.entry=h.entry
                         JOIN revisions d ON d.project_id=j.project_id AND d.revision=
                              CASE ?2 WHEN 1 THEN j.previous_revision ELSE j.revision END
                         JOIN revisions s ON s.project_id=j.project_id AND s.revision=
                              CASE ?2 WHEN 1 THEN j.revision ELSE j.previous_revision END
                         JOIN revisions live ON live.project_id=j.project_id AND live.revision=?3
                         WHERE j.project_id=?1 AND h.action='apply'
                           AND h.entry=(CASE ?2 WHEN 1 THEN
                               (SELECT max(entry) FROM edit_history WHERE state=1)
                               ELSE (SELECT min(entry) FROM edit_history WHERE state=0) END)
                           AND h.entry>?4",
                        params![id, undo, head, floor_entry],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                    )
                    .map_err(|err| match err {
                        rusqlite::Error::QueryReturnedNoRows => Failure::Unavailable("CC-33"),
                        _ => sql(err),
                    })?;
                if !matches_head || stored.as_slice() != &Sha256::digest(document.as_bytes())[..] {
                    return Err(INVALID_EDIT);
                }
                history_target = Some(target);
                Some(validated(&document, id, &revision)?.0)
            }
            EditAction::Apply(_) | EditAction::Relink(_) | EditAction::Settings(_) | EditAction::PlaceMedia(..)
            | EditAction::PlaceBatch(..) | EditAction::ImportBatch(..) | EditAction::RemoveMedia(_) => None,
            _ => return Err(INVALID_EDIT),
        };
        let mut staged =
            creator_core::cc_033::commit_reversible_edit(ctx, current, request, restored)?;
        check()?;
        if staged.project.revision == current.revision {
            // Even schema creation and the retention cursor roll back on a no-op.
            tx.rollback().map_err(sql)?;
            let (_, stored, _, _, _, _) = recovered.as_ref().ok_or(INVALID)?;
            staged.document_digest = Some(stored.as_slice().try_into().map_err(|_| INVALID)?);
            return Ok(staged);
        }
        if current.revision.0.checked_add(1) != Some(staged.project.revision.0)
            || staged.project.project_id != current.project_id
            || staged.receipt.revision != staged.project.revision
        {
            return Err(INVALID_EDIT);
        }
        staged
    } else {
        let project = supplied.ok_or(INVALID)?;
        ProjectUpdate {
            receipt: CommitReceipt {
                revision: project.revision,
                inverse_id: String::new(),
                invalidated: Vec::new(),
            },
            project,
            document_digest: None,
            maintenance_pending: false,
        }
    };
    let model = &update.project;
    let project = &model.project_id;
    let revision = model.revision.0.to_string();
    // CC-32.03 / CC-08.06. Retrying a legacy revision must reproduce its
    // original bytes and digest. Only a new revision receives new metadata.
    let encoded = encode(model, legacy_head != Some(model.revision))?;
    let digest: [u8; 32] = Sha256::digest(encoded.as_bytes()).into();
    check()?;
    // Check again under the write transaction. Never append an edit
    // to a different head than the one whose backup just passed validation.
    let previous = recovered.as_ref().map(|(head, ..)| head.as_str());
    let identical = previous == Some(revision.as_str());
    let mut predecessor = previous;
    if let Some((head, stored, document, recovered_entry, parent_revision, _)) = &recovered {
        identify(&tx)?;
        let same_head: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM projects p JOIN revisions r ON p.project_id=r.project_id AND p.head=r.revision
             JOIN journal j ON p.project_id=j.project_id AND p.head=j.revision
             WHERE p.singleton=1 AND p.project_id=?1 AND p.head=?2 AND r.digest=?3
               AND j.entry=?4 AND j.previous_revision IS ?5 AND r.document=?6
               AND j.entry=(SELECT max(entry) FROM journal WHERE project_id=p.project_id)
               AND j.previous_revision IS (SELECT revision FROM journal
                   WHERE project_id=p.project_id AND entry<j.entry ORDER BY entry DESC LIMIT 1))",
            params![project, head, stored, recovered_entry, parent_revision, document],
            |r| r.get(0)
        ).map_err(sql)?;
        if !same_head || head.parse::<u64>().map_err(|_| INVALID)? > model.revision.0 {
            return Err(INVALID);
        }
        if matches!(command, ProjectCommand::Save(_)) && !identical {
            let has_history: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='edit_history')",
                    [],
                    |r| r.get(0),
                )
                .map_err(sql)?;
            // An unjournaled replacement must not bypass a project's edit
            // history. Plain Save can still retry the exact committed head.
            if has_history {
                return Err(INVALID_EDIT);
            }
        }
        if identical {
            if stored.as_slice() != digest || *document != encoded {
                return Err(INVALID);
            }
            predecessor = parent_revision.as_deref();
        }
    }
    // CC-32.03. Append immutable state and the previous head in one write
    // transaction. A retry of the same revision reuses its journal entry.
    if !identical {
        tx.execute(
            "INSERT INTO revisions(project_id,revision,digest,document) VALUES(?1,?2,?3,?4)",
            params![project, revision, &digest[..], encoded],
        )
        .map_err(sql)?;
        tx.execute(
            "INSERT INTO journal(project_id,revision,previous_revision) VALUES(?1,?2,?3)",
            params![project, revision, previous],
        )
        .map_err(sql)?;
        tx.execute(
            "INSERT INTO projects(singleton,project_id,head) VALUES(1,?1,?2)
                    ON CONFLICT(singleton) DO UPDATE SET head=excluded.head",
            params![project, revision],
        )
        .map_err(sql)?;
    }
    let entry: i64 = tx
        .query_row(
            "SELECT entry FROM journal WHERE project_id=?1 AND revision=?2",
            params![project, revision],
            |r| r.get(0),
        )
        .map_err(sql)?;
    if matches!(command, ProjectCommand::Edit(_)) {
        // CC-33.02, .05–06. Branch, inverse pointer and dependent time
        // regions become durable in the same commit as the new model.
        if floor_entry > 0 {
            tx.execute(
                "UPDATE edit_history SET state=NULL WHERE state IS NOT NULL AND entry<=?1",
                [floor_entry],
            )
            .map_err(sql)?;
        }
        if let Some(target) = history_target {
            let undo = history_kind == "undo";
            if tx
                .execute(
                    "UPDATE edit_history SET state=?1 WHERE entry=?2 AND state=?3",
                    params![!undo, target, undo],
                )
                .map_err(sql)?
                != 1
            {
                return Err(INVALID_EDIT);
            }
        } else {
            tx.execute("UPDATE edit_history SET state=NULL WHERE state=0", [])
                .map_err(sql)?;
        }
        let mut regions = Vec::with_capacity(update.receipt.invalidated.len());
        for range in &update.receipt.invalidated {
            check()?;
            regions.push(span(*range));
        }
        tx.execute(
            "INSERT INTO edit_history(entry,action,target,state,regions) VALUES(?1,?2,?3,?4,?5)",
            params![
                entry,
                history_kind,
                history_target,
                history_target.is_none().then_some(1),
                serde_json::to_string(&regions).map_err(|_| INVALID_EDIT)?
            ],
        )
        .map_err(sql)?;
    }
    // Validate the pending head and its journal together while rollback
    // is still possible, including repairs retried after an interrupted save.
    verify(
        &tx,
        project,
        &revision,
        &digest,
        &encoded,
        entry,
        predecessor,
    )?;
    // Refuse a conflicting destination before publishing the live head.
    if !identical {
        archive(
            None,
            project,
            &revision,
            &digest,
            &encoded,
            entry,
            predecessor,
            true,
        )?;
    }
    check()?;
    tx.commit().map_err(sql)?;

    // An existing WAL is authoritative once the transaction commits. A
    // subsequent backup failure must never look like a rejected command,
    // since resubmitting it could apply the same gesture twice.
    let mut published = !new;
    let maintenance = (|| -> Result<(), Failure> {
        // A new database must be complete in a single file before renaming
        // it. On an existing store a reader may still need the live WAL.
        let checkpoint = if new {
            "PRAGMA wal_checkpoint(TRUNCATE)"
        } else {
            "PRAGMA wal_checkpoint(PASSIVE)"
        };
        let (busy, log, copied): (i32, i32, i32) = db
            .query_row(checkpoint, [], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })
            .map_err(sql)?;
        if busy != 0 || (new && (log != 0 || copied != 0)) {
            return Err(IO);
        }

        // A replay already secured its image during recovery. A new head
        // needs its own pinned read transaction, including uncheckpointed pages.
        if !identical {
            let read = db
                .transaction_with_behavior(TransactionBehavior::Deferred)
                .map_err(sql)?;
            archive(
                Some(&read),
                project,
                &revision,
                &digest,
                &encoded,
                entry,
                predecessor,
                new,
            )?;
            read.commit().map_err(sql)?;
        }
        db.close().map_err(|_| IO)?;
        if let Some(tmp) = initial {
            // The last cancellation point precedes publication of the first
            // verified backup. Finish the pair once that boundary is crossed.
            tmp.as_file().sync_all().map_err(|_| IO)?;
            for suffix in ["-wal", "-shm", "-journal"] {
                let mut sidecar = path.as_os_str().to_owned();
                sidecar.push(suffix);
                if !missing(Path::new(&sidecar))? {
                    return Err(INVALID);
                }
            }
            tmp.persist_noclobber(&path).map_err(|_| IO)?;
            published = true;
        }
        #[cfg(unix)]
        fs::File::open(&parent)
            .and_then(|folder| folder.sync_all())
            .map_err(|_| IO)?;

        Ok(())
    })();
    if let Err(error) = maintenance {
        if !published {
            return Err(error);
        }
        update.maintenance_pending = true;
    }
    update.receipt.inverse_id = entry.to_string();
    // CC-32.03 / .05. Expose the digest of the exact bytes that passed
    // transactional verification, including preserved legacy encoding.
    update.document_digest = Some(digest);
    Ok(update)
}
