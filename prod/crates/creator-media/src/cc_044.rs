//! CC-44 · Virtualize visible lanes, thumbnails and waveform tiles
//! Assignment: planning/tickets/CC-44.md
//! Prerequisites: CC-33, CC-38

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-44 · Virtualize visible lanes, thumbnails and waveform tiles
///
/// Replace rebuilding all timeline nodes with interval queries and incremental analysis pages.
///
/// Long projects scroll and zoom while thumbnail and waveform analysis progresses in the background.
///
/// # Implementation checklist
/// - [ ] `CC-44.01` Index lanes by sequence interval and query viewport plus overscan.
/// - [ ] `CC-44.02` Build multiresolution min/max audio tiles and sparse video thumbnail pages.
/// - [ ] `CC-44.03` Prioritize currently visible pages and coalesce duplicate requests.
/// - [ ] `CC-44.04` Invalidate only affected spans after each command.
/// - [ ] `CC-44.05` Reject stale tiles by content identity and generation.
/// - [ ] `CC-44.06` Release offscreen nodes and unused players.
///
/// # Required behavior and failure handling
/// Scroll a 1000-object timeline while moving one clip, then close the source during analysis. Check visible tiles, affected-span rebuilds and release of obsolete player handles.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// CC-44.01–06. Run on an admitted tile executor with the current
/// CC-38 raw decode request and the available sparse pages for this
/// window. Each grant supplies the source ID, original SHA-256, native
/// picture stream if present, weak open source, immutable request and
/// weak returned pair. Release the caller's weak pool references after
/// submission. No source path, full-resolution buffer or player is cached.
/// Rows follow the desktop order of graphics, picture, audio and music
/// with effects. A bare interval marks occupancy without decoded data.
///
/// 1,000 reversed-order occurrences, a changed clip, retained unaffected
/// page, stale delivery, memory pressure, closure and pool read fences.
///
/// ```rust
/// use creator_contracts::{TaskContext,Failure,domain::*};
/// use creator_ipc::{PROTOCOL_VERSION,Envelope,Request,render::*};
/// use creator_media::cc_044::query_visible_timeline_tiles as tiles;
/// use std::sync::{Arc,Mutex,RwLock};
/// let nz=|n|NonZeroU32::new(n).unwrap();
/// let rate=Rate{numerator:nz(48000),denominator:nz(1)};
/// let at=|ticks|Timestamp{ticks,rate};
/// let span=|a,b|TimeSpan{start:at(a),end_exclusive:at(b)};
/// let area=span(40000,40080);
/// let id=SourceId([7;32]);
/// let file=Arc::new(Mutex::new(tempfile::tempfile().unwrap()));
/// let mut doc=Arc::new(ProjectSnapshot{
///     project_id:"9".to_owned(),revision:Revision(1),
///     settings:ProjectSettings{ intent:Default::default(),timeline_rate:rate,audio_rate:nz(48000),layouts:vec![]},
///     media:vec![MediaSource{display_name:None,id,original:FileRecord{path:"untrusted.mov".into(),sha256:[3;32],bytes:1},
///         streams:(0..2).map(|index|StreamDescriptor{index,device:None,codec:"PCM".into(),time_base:rate,
///            geometry:None}).collect(),metadata:None,sampled_sha256:None}],
///     clips:(0..1000).rev().map(|n|Occurrence{id:ClipId(n as u128+1),source:id,stream:0,
///         original:span(0,80),sequence:span(n*80,n*80+80)}).collect(),
///     audio:vec![AudioTrack{source:id,stream:1,scope:area,role:AudioRole::Music,
///         gain:GainEnvelope{points:vec![]},muted:false}],
///     graphics:vec![],maps:vec![],attachments:vec![],dependencies:vec![],dependency_versions:vec![]});
/// let mut ctx=TaskContext{project:Some(9),job:Some(3),revision:Some(1),..Default::default()};
/// let mut env=Envelope{protocol:PROTOCOL_VERSION,worker:creator_ipc::WorkerKind::Render,worker_generation:2,
///     project_id:9,job_id:3,revision:1,lease_id:4};
/// let mut job=WorkerRequest{version:env.protocol,worker:WorkerKind::Render,stage:Stage::Decode,
///     class:WorkClass::Visible,generation:2,deadline:SystemTime::now()+Duration::from_secs(15),
///     job:JobHandle{project_id:"9".into(),revision:Revision(1),job_id:"3".into()},
///     demand:ResourceBudget{threads:1,ram_bytes:1<<20,..Default::default()}};
/// let payload=RenderRequest{project_digest:[5;32],sequence_id:8,ticks_per_second:nz(48000),
///     start_tick:40000,end_tick:40080,layout_id:1,source_policy:SourcePolicy::Original,
///     quality:Quality::Preview,output_profile:1,seek_generation:13};
/// let msg=Request{envelope:env,payload:payload.clone()};
/// let live=RwLock::new(Request{envelope:env,payload:payload.clone()});
/// let mut slot=Arc::new((Some(VideoResult{seek_generation:13,pts:40000,duration_ticks:nz(80),
///     width:nz(320),height:nz(180),stride_bytes:1280,pixel_format:PixelFormat::Rgba8,
///     color:ColorTags{primaries:1,transfer:1,matrix:0,full_range:true},alpha:AlphaMode::Straight,
///     pixels:vec![63;320*180*4].into_boxed_slice()}),Some(AudioResult{seek_generation:13,
///     first_sample:40000,sample_rate:nz(48000),channel_layout:Box::new([0,1]),role_id:0,
///     samples:(0..80).flat_map(|i|[i as f32,-(i as f32)]).collect()})));
/// let grant=(id,[3;32],Some(0),Arc::downgrade(&file),&msg,Arc::downgrade(&slot));
/// for i in (10..980).step_by(7){
///     let got=tiles(&ctx,&doc,span(i*80,i*80+80),1..2,160,&job,&live,&[]).unwrap();
///     assert_eq!(got.len(),3);
///     assert_eq!(got[0].range.start.ticks,i*80);
/// }
/// let got=tiles(&ctx,&doc,area,0..4,20,&job,&live,&[grant.clone(),grant.clone()]).unwrap();
/// assert_eq!(got.len(),4);
/// assert_eq!(got[0].thumbnail.as_ref().unwrap().size,[160,90]);
/// assert_eq!(got[1].lane,3);
/// assert_eq!(got[1].peaks.len(),20);
/// assert_eq!(got[1].peaks[0],(-3.,3.));
/// assert_eq!(got[1].peaks[19],(-79.,79.));
/// let fine=tiles(&ctx,&doc,area,1..4,80,&job,&live,&[grant.clone()]).unwrap();
/// assert_eq!(fine[1].peaks.len(),80);
/// // CC-44.05. Switching between two equally sized proxy pictures
/// // at the same timestamp must not return the first one's thumbnail.
/// let allowed=Request{envelope:env,payload:RenderRequest{
///     source_policy:SourcePolicy::ProxyAllowed,..payload.clone()}};
/// live.write().unwrap().payload=allowed.payload.clone();
/// let mut page=grant.clone();
/// page.4=&allowed;
/// let first=tiles(&ctx,&doc,area,1..2,160,&job,&live,&[page.clone()]).unwrap();
/// let other=Arc::new((Some(VideoResult{seek_generation:13,pts:40000,duration_ticks:nz(80),
///     width:nz(320),height:nz(180),stride_bytes:1280,pixel_format:PixelFormat::Rgba8,
///     color:ColorTags{primaries:1,transfer:1,matrix:0,full_range:true},alpha:AlphaMode::Straight,
///     pixels:vec![91;320*180*4].into_boxed_slice()}),None));
/// page.5=Arc::downgrade(&other);
/// let second=tiles(&ctx,&doc,area,1..2,160,&job,&live,&[page]).unwrap();
/// assert_eq!(first[0].thumbnail.as_ref().unwrap().pixels[0],63);
/// assert_eq!(second[0].thumbnail.as_ref().unwrap().pixels[0],91);
/// live.write().unwrap().payload=payload.clone();
/// // Move the right neighbor away, preserve the central tile.
/// let mut moved=Arc::try_unwrap(doc).ok().unwrap();
/// moved.clips[498].sequence=span(90000,90080);
/// moved.revision=Revision(2);
/// doc=Arc::new(moved);
/// env.revision=2;job.job.revision=Revision(2);ctx.revision=Some(2);
/// let next=Request{envelope:env,payload:RenderRequest{project_digest:[6;32],..payload.clone()}};
/// *live.write().unwrap()=Request{envelope:env,payload:next.payload.clone()};
/// let mut active=grant.clone();active.4=&next;
/// let updated=tiles(&ctx,&doc,area,1..2,160,&job,&live,&[active.clone()]).unwrap();
/// assert_eq!(updated.len(),2);
/// assert_eq!(updated[0].revision,Revision(2));
/// assert_eq!(updated[0].thumbnail.as_ref().unwrap().pixels,got[0].thumbnail.as_ref().unwrap().pixels);
/// assert!(matches!(tiles(&ctx,&doc,area,1..2,160,&job,&live,&[grant.clone()]),Err(Failure::Cancelled(_))));
/// let mut wrong=active.clone();wrong.1=[4;32];
/// assert!(matches!(tiles(&ctx,&doc,area,1..2,160,&job,&live,&[wrong]),Err(Failure::Invalid(_))));
/// job.demand.ram_bytes=1;
/// assert!(matches!(tiles(&ctx,&doc,area,1..2,160,&job,&live,&[]),Err(Failure::Unavailable(_))));
/// job.demand.ram_bytes=1<<20;
/// live.write().unwrap().payload.seek_generation+=1;
/// assert!(matches!(tiles(&ctx,&doc,area,1..2,160,&job,&live,&[active.clone()]),Err(Failure::Cancelled(_))));
/// live.write().unwrap().payload.seek_generation-=1;
/// drop(file);
/// assert!(matches!(tiles(&ctx,&doc,area,1..2,160,&job,&live,&[active]),Err(Failure::Cancelled(_))));
/// drop(grant);
/// assert!(Arc::get_mut(&mut slot).is_some());
/// ```
pub fn query_visible_timeline_tiles(
    ctx: &TaskContext,
    snapshot: &std::sync::Arc<ProjectSnapshot>,
    range: TimeSpan,
    lanes: std::ops::Range<usize>,
    pixels: u32,
    request: &WorkerRequest,
    live: &std::sync::RwLock<creator_ipc::Request<creator_ipc::render::RenderRequest>>,
    pages: &[(
        SourceId,
        Digest,
        Option<u32>,
        std::sync::Weak<std::sync::Mutex<std::fs::File>>,
        &creator_ipc::Request<creator_ipc::render::RenderRequest>,
        std::sync::Weak<(
            Option<creator_ipc::render::VideoResult>,
            Option<creator_ipc::render::AudioResult>,
        )>,
    )],
) -> Result<Vec<TimelineTile>, Failure> {
    use creator_ipc::render::{PixelFormat, Quality, SourcePolicy};
    use sha2::{Digest as _, Sha256};
    use std::{
        cell::RefCell,
        mem::size_of,
        sync::{Arc, Weak, atomic::Ordering},
        time::Instant,
    };
    const INVALID: Failure = Failure::Invalid("CC-44");
    const WAIT: Failure = Failure::Unavailable("CC-44");
    const CANCEL: Failure = Failure::Cancelled("CC-44");
    let now = Instant::now();
    let timeout = request
        .deadline
        .duration_since(SystemTime::now())
        .unwrap_or_default();
    let running = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(CANCEL)
        } else if now.elapsed() >= timeout {
            Err(WAIT)
        } else {
            Ok(())
        }
    };
    running()?;
    let (env, view) = {
        let state = live.try_read().map_err(|_| WAIT)?;
        (state.envelope, state.payload.clone())
    };
    env.validate_against(env).map_err(|_| INVALID)?;
    view.validate().map_err(|_| INVALID)?;
    if request.version != env.protocol
        || request.generation != env.worker_generation
        || env.worker != creator_ipc::WorkerKind::Render
        || !matches!(request.worker, WorkerKind::Render)
        || request.stage != Stage::Decode
        || view.quality != Quality::Preview
        || request.job.project_id != snapshot.project_id
        || snapshot.project_id != env.project_id.to_string()
        || request.job.revision != snapshot.revision
        || env.revision != snapshot.revision.0
        || request.job.job_id != env.job_id.to_string()
        || ctx.project != Some(env.project_id)
        || ctx.revision != Some(env.revision)
        || ctx.job != Some(env.job_id)
        || pixels == 0
        || lanes.start > lanes.end
    {
        return Err(INVALID);
    }
    if request.demand.threads == 0 {
        return Err(WAIT);
    }
    let compatible = |r: &creator_ipc::Request<creator_ipc::render::RenderRequest>| {
        let p = &r.payload;
        r.envelope == env
            && p.project_digest == view.project_digest
            && p.sequence_id == view.sequence_id
            && p.layout_id == view.layout_id
            && p.output_profile == view.output_profile
            && p.source_policy == view.source_policy
            && p.quality == view.quality
            && p.seek_generation == view.seek_generation
    };
    let check = || {
        running()?;
        let guard = live.try_read().map_err(|_| WAIT)?;
        if !compatible(&guard)
            || guard.payload.start_tick != view.start_tick
            || guard.payload.end_tick != view.end_tick
            || guard.payload.ticks_per_second != view.ticks_per_second
        {
            Err(CANCEL)
        } else {
            Ok(())
        }
    };
    // CC-44.01. Keep authored cut edges exact. Overscan by one page
    // (one 160-pixel sparse thumbnail, capped at the visible span).
    let cmp = |a: Timestamp, b: Timestamp| {
        let left = i128::from(a.ticks)
            * i128::from(a.rate.denominator.get())
            * i128::from(b.rate.numerator.get());
        let right = i128::from(b.ticks)
            * i128::from(b.rate.denominator.get())
            * i128::from(a.rate.numerator.get());
        left.cmp(&right)
    };
    let valid = |span: TimeSpan| cmp(span.start, span.end_exclusive).is_lt();
    if !valid(range) {
        return Err(INVALID);
    }
    let edge = |t: Timestamp, rate: Rate, rounding: Rounding| {
        creator_core::cc_026::rescale_media_ticks(ctx, t, rate, rounding)
            .map(|t| t.ticks)
            .map_err(|e| {
                if matches!(e, Failure::Cancelled(_)) {
                    CANCEL
                } else {
                    INVALID
                }
            })
    };
    let hz = |n| Rate {
        numerator: n,
        denominator: NonZeroU32::MIN,
    };
    let clock = hz(view.ticks_per_second);
    let begin = edge(range.start, clock, Rounding::Floor)?;
    let end = edge(range.end_exclusive, clock, Rounding::Ceiling)?;
    let length = begin.abs_diff(end);
    let extra =
        (u128::from(length) * u128::from(160.min(pixels))).div_ceil(u128::from(pixels)) as u64;
    let margin = TimeSpan {
        start: Timestamp {
            ticks: begin.saturating_sub_unsigned(extra),
            rate: clock,
        },
        end_exclusive: Timestamp {
            ticks: end.saturating_add_unsigned(extra),
            rate: clock,
        },
    };
    let intersects = |span: TimeSpan, window: TimeSpan| {
        cmp(span.start, window.end_exclusive).is_lt()
            && cmp(window.start, span.end_exclusive).is_lt()
    };
    // The executor owns one immutable-snapshot index, sorted by start
    // with a running maximum end for overlapping graphics and audio.
    // A Weak identity avoids keeping the project or its media alive.
    type Entry = (usize, TimeSpan, Timestamp, usize);
    type Index = (
        Weak<ProjectSnapshot>,
        Vec<Entry>,
        Vec<(Digest, usize)>,
        Vec<(u128, usize)>,
    );
    type Cached = (Digest, Weak<std::sync::Mutex<std::fs::File>>, TimelineTile);
    thread_local! {
        static INDEX:RefCell<Option<Index>>=const{RefCell::new(None)};
        static CACHE:RefCell<Vec<Cached>>=const{RefCell::new(Vec::new())};
    }
    let mut old = CACHE.take();
    let saved = INDEX.take();
    // CC-44.04, .06. The previous page set must yield immediately
    // to a smaller admission. Caching is always discretionary.
    let cap = usize::try_from(request.demand.ram_bytes).unwrap_or(usize::MAX);
    let cost = |t: &TimelineTile| {
        t.peaks
            .capacity()
            .saturating_mul(size_of::<(f32, f32)>())
            .saturating_add(t.thumbnail.as_ref().map_or(0, |v| {
                v.pixels.capacity() + v.format.capacity() + v.color_space.capacity()
            }))
    };
    let mut held = old.capacity().saturating_mul(size_of::<Cached>());
    for e in &old {
        held = held.saturating_add(cost(&e.2));
    }
    if held > cap {
        old = Vec::new();
        held = 0;
    }
    old.sort_unstable_by_key(|e| e.0);
    let old = RefCell::new(old);
    let mut left = cap - held;
    let mut charge = |items: usize, bytes: usize| -> Result<(), Failure> {
        let needed = items.checked_mul(bytes).ok_or(WAIT)?;
        if left < needed && held > 0 {
            *old.borrow_mut() = Vec::new();
            left += held;
            held = 0;
        }
        left = left.checked_sub(needed).ok_or(WAIT)?;
        Ok(())
    };
    let items = snapshot
        .clips
        .len()
        .checked_add(snapshot.audio.len())
        .and_then(|n| n.checked_add(snapshot.graphics.len()))
        .ok_or(WAIT)?;
    charge(items, size_of::<Entry>())?;
    charge(snapshot.media.len(), size_of::<(Digest, usize)>())?;
    charge(snapshot.maps.len(), size_of::<(u128, usize)>())?;
    let owner = Arc::downgrade(snapshot);
    let index = if let Some(saved) = saved.filter(|e| owner.ptr_eq(&e.0)) {
        saved
    } else {
        let mut entries = Vec::new();
        entries.try_reserve_exact(items).map_err(|_| WAIT)?;
        let mut add = |row, span: TimeSpan, i| {
            running()?;
            if !valid(span) {
                return Err(INVALID);
            }
            entries.push((row, span, span.end_exclusive, i));
            Ok(())
        };
        for (i, g) in snapshot.graphics.iter().enumerate() {
            add(0, g.placement.range, i)?
        }
        for (i, c) in snapshot.clips.iter().enumerate() {
            add(1, c.sequence, i)?
        }
        for (i, a) in snapshot.audio.iter().enumerate() {
            add(
                if matches!(a.role, AudioRole::Music | AudioRole::Effect) {
                    3
                } else {
                    2
                },
                a.scope,
                i,
            )?
        }
        entries.sort_unstable_by(|a: &Entry, b| {
            a.0.cmp(&b.0)
                .then_with(|| cmp(a.1.start, b.1.start))
                .then(a.3.cmp(&b.3))
        });
        for i in 1..entries.len() {
            if entries[i - 1].0 == entries[i].0 && cmp(entries[i - 1].2, entries[i].2).is_gt() {
                entries[i].2 = entries[i - 1].2;
            }
        }
        let mut sources = Vec::new();
        sources
            .try_reserve_exact(snapshot.media.len())
            .map_err(|_| WAIT)?;
        for (i, m) in snapshot.media.iter().enumerate() {
            sources.push((m.id.0, i));
        }
        sources.sort_unstable();
        let mut maps = Vec::new();
        maps.try_reserve_exact(snapshot.maps.len())
            .map_err(|_| WAIT)?;
        for (i, m) in snapshot.maps.iter().enumerate() {
            maps.push((m.clip.0, i));
        }
        maps.sort_unstable();
        if sources.windows(2).any(|p| p[0].0 == p[1].0) || maps.windows(2).any(|p| p[0].0 == p[1].0)
        {
            return Err(INVALID);
        }
        (owner, entries, sources, maps)
    };
    let (_, entries, sources, maps) = &index;
    check()?;
    let mut visible = Vec::new();
    for row in lanes.start..lanes.end.min(4) {
        let low = entries
            .partition_point(|e| e.0 < row || (e.0 == row && !cmp(e.2, margin.start).is_gt()));
        let high = entries.partition_point(|e| {
            e.0 < row || (e.0 == row && cmp(e.1.start, margin.end_exclusive).is_lt())
        });
        for e in &entries[low..high] {
            if intersects(e.1, margin) {
                charge(
                    if visible.is_empty() { 4 } else { 2 },
                    size_of::<(&Entry, bool)>(),
                )?;
                visible.try_reserve(1).map_err(|_| WAIT)?;
                visible.push((e, false));
            }
        }
    }
    // CC-44.03. Sort only the sparse page descriptors, not their
    // contents. Exact duplicate submissions borrow a single read fence.
    type Page = (bool, TimeSpan, usize);
    let mut pending = Vec::new();
    for (i, (_, _, _, _, r, _)) in pages.iter().enumerate() {
        running()?;
        let p = &r.payload;
        let time = |ticks| Timestamp {
            ticks,
            rate: hz(p.ticks_per_second),
        };
        let span = TimeSpan {
            start: time(p.start_tick),
            end_exclusive: time(p.end_tick),
        };
        if !valid(span) {
            return Err(INVALID);
        }
        if !intersects(span, margin) {
            continue;
        }
        if !compatible(r) {
            return Err(CANCEL);
        }
        charge(if pending.is_empty() { 4 } else { 2 }, size_of::<Page>())?;
        pending.try_reserve(1).map_err(|_| WAIT)?;
        pending.push((!intersects(span, range), span, i));
    }
    pending.sort_unstable_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| cmp(a.1.start, b.1.start))
            .then(a.2.cmp(&b.2))
    });
    // Collapse identical submissions before touching PCM. Never
    // coalesce different source grants or conflicting stream identities.
    pending.dedup_by(|a, b| {
        let (id, sha, stream, grant, _, raw) = &pages[a.2];
        let other = &pages[b.2];
        a.1 == b.1
            && *id == other.0
            && *sha == other.1
            && *stream == other.2
            && grant.ptr_eq(&other.3)
            && raw.ptr_eq(&other.5)
    });
    let mut memo = Vec::new();
    let mut out = Vec::new();
    let mut reads = Vec::new();
    let mut keys = std::collections::HashSet::new();
    let mut last_picture = None;
    for (_, span, i) in pending {
        check()?;
        let (source, digest, stream, file, r, weak) = &pages[i];
        if file.strong_count() == 0 {
            return Err(CANCEL);
        }
        let source_index = sources
            .binary_search_by_key(&source.0, |e| e.0)
            .map_err(|_| INVALID)?;
        let media = &snapshot.media[sources[source_index].1];
        if media.original.sha256 != *digest {
            return Err(INVALID);
        }
        let pair = weak.upgrade().ok_or(CANCEL)?;
        let p = &r.payload;
        if pair.0.is_none() && pair.1.is_none() {
            return Err(INVALID);
        }
        charge(if reads.is_empty() { 4 } else { 2 }, size_of::<usize>())?;
        reads.try_reserve(1).map_err(|_| WAIT)?;
        reads.push(i);
        for (lane, body, ordinal) in [
            (1, pair.0.is_some(), None),
            (2, pair.1.is_some(), pair.1.as_ref().map(|a| a.role_id)),
            (3, pair.1.is_some(), pair.1.as_ref().map(|a| a.role_id)),
        ] {
            if !body || !lanes.contains(&lane) {
                continue;
            }
            let visible_entry = visible.partition_point(|(e, _)| {
                e.0 < lane || (e.0 == lane && !cmp(e.2, span.start).is_gt())
            });
            let mut matches = visible[visible_entry..]
                .iter_mut()
                .take_while(|(e, _)| e.0 == lane && cmp(e.1.start, span.end_exclusive).is_lt())
                .filter(|(e, _)| {
                    if !intersects(e.1, span) {
                        return false;
                    }
                    if let Some(role) = ordinal {
                        let a = &snapshot.audio[e.3];
                        e.3 as u128 == role && a.source == *source
                    } else {
                        let c = &snapshot.clips[e.3];
                        c.source == *source && Some(c.stream) == *stream
                    }
                });
            let Some((entry, filled)) = matches.next() else {
                if lane > 1 {
                    let audio = snapshot
                        .audio
                        .get(usize::try_from(ordinal.ok_or(INVALID)?).map_err(|_| INVALID)?)
                        .ok_or(INVALID)?;
                    if (lane == 3) != matches!(audio.role, AudioRole::Music | AudioRole::Effect) {
                        continue;
                    }
                }
                return Err(INVALID);
            };
            if matches.next().is_some()
                || cmp(entry.1.start, span.start).is_gt()
                || cmp(entry.1.end_exclusive, span.end_exclusive).is_lt()
            {
                return Err(INVALID);
            }
            let native = if lane == 1 {
                stream.ok_or(INVALID)?
            } else {
                snapshot.audio[entry.3].stream
            };
            if media.streams.iter().filter(|s| s.index == native).count() != 1 {
                return Err(INVALID);
            }
            let mut h = Sha256::new();
            // CC-44.04–05. Exclude the mutable document revision from
            // source-page reuse after validating the incoming generation.
            // Bind actual local geometry, clocks and source maps instead.
            h.update(env.project_id.to_le_bytes());
            h.update(env.worker_generation.to_le_bytes());
            h.update(p.sequence_id.to_le_bytes());
            h.update(p.layout_id.to_le_bytes());
            h.update(p.output_profile.to_le_bytes());
            h.update([
                u8::from(p.source_policy == SourcePolicy::Original),
                lane as u8,
            ]);
            h.update(source.0);
            h.update(digest);
            h.update(native.to_le_bytes());
            let stamp = |h: &mut Sha256, at: Timestamp| {
                h.update(at.ticks.to_le_bytes());
                h.update(at.rate.numerator.get().to_le_bytes());
                h.update(at.rate.denominator.get().to_le_bytes());
            };
            for t in [
                entry.1.start,
                entry.1.end_exclusive,
                span.start,
                span.end_exclusive,
            ] {
                stamp(&mut h, t);
            }
            if lane == 1 {
                let c = &snapshot.clips[entry.3];
                stamp(&mut h, c.original.start);
                stamp(&mut h, c.original.end_exclusive);
                if let Ok(n) = maps.binary_search_by_key(&c.id.0, |e| e.0) {
                    let segments = &snapshot.maps[maps[n].1].segments;
                    h.update(segments.len().to_le_bytes());
                    for m in segments {
                        check()?;
                        h.update(m.knots.len().to_le_bytes());
                        stamp(&mut h, m.sequence.start);
                        stamp(&mut h, m.sequence.end_exclusive);
                        stamp(&mut h, m.from);
                        stamp(&mut h, m.to);
                        for &(x, y) in &m.knots {
                            running()?;
                            stamp(&mut h, x);
                            stamp(&mut h, y);
                        }
                    }
                }
                h.update(c.id.0.to_le_bytes());
            }

            let mut tile = TimelineTile {
                revision: snapshot.revision,
                lane,
                range: span,
                thumbnail: None,
                peaks: vec![],
            };
            let mut group = 1;
            let mut columns = 0;
            let mut dims = [0usize; 2];
            if lane == 1 {
                let frame = pair.0.as_ref().ok_or(INVALID)?;
                frame.validate(p).map_err(|_| INVALID)?;
                if frame.pts != p.start_tick
                    || frame.pts.checked_add(frame.duration_ticks.get().into()) != Some(p.end_tick)
                {
                    return Err(INVALID);
                }
                if !matches!(frame.pixel_format, PixelFormat::Rgba8) {
                    return Err(WAIT);
                }
                let index = edge(span.start, clock, Rounding::Floor)?;
                let cell = ((i128::from(index) - i128::from(begin)) * i128::from(pixels))
                    .div_euclid(160 * i128::from(length));
                if last_picture == Some((entry.3, cell)) {
                    continue;
                }
                last_picture = Some((entry.3, cell));
                let (w, d) = (u64::from(frame.width.get()), u64::from(frame.height.get()));
                let den = w.max(d).max(160);
                dims = [
                    (w * 160 / den).max(1) as usize,
                    (d * 160 / den).max(1) as usize,
                ];
                h.update(w.to_le_bytes());
                h.update(d.to_le_bytes());
                h.update(frame.color.primaries.to_le_bytes());
                h.update(frame.color.transfer.to_le_bytes());
                h.update([u8::from(frame.color.full_range)]);
            } else {
                let audio = pair.1.as_ref().ok_or(INVALID)?;
                let channels = audio.channel_layout.len();
                if audio.seek_generation != view.seek_generation
                    || channels == 0
                    || audio.samples.is_empty()
                    || !audio.samples.len().is_multiple_of(channels)
                {
                    return Err(INVALID);
                }
                let rate = hz(audio.sample_rate);
                let lo = edge(span.start, rate, Rounding::Ceiling)?;
                let hi = edge(span.end_exclusive, rate, Rounding::Ceiling)?;
                let count = audio.samples.len() / channels;
                if lo != audio.first_sample || hi.checked_sub(lo) != i64::try_from(count).ok() {
                    return Err(INVALID);
                }
                let a = edge(range.start, rate, Rounding::Floor)?;
                let b = edge(range.end_exclusive, rate, Rounding::Ceiling)?;
                let per_pixel = a.abs_diff(b).div_ceil(u64::from(pixels)).max(1);
                group = usize::try_from(per_pixel)
                    .unwrap_or(usize::MAX)
                    .min(count)
                    .checked_next_power_of_two()
                    .ok_or(WAIT)?;
                columns = count.div_ceil(group);
                h.update(group.to_le_bytes());
                h.update(channels.to_le_bytes());
                h.update(audio.sample_rate.get().to_le_bytes());
                h.update(audio.role_id.to_le_bytes());
                // A sound lane can follow a different retimed picture.
                // Bind the decoded page so even a local recut with the
                // same source, duration and PTS cannot reuse wrong peaks.
                for chunk in audio.samples.chunks(16384) {
                    check()?;
                    if file.strong_count() == 0 {
                        return Err(CANCEL);
                    }
                    h.update(bytemuck::cast_slice(chunk));
                }
            }
            let key: Digest = h.finalize().into();
            if keys.contains(&key) {
                continue;
            }
            let payload = if lane == 1 {
                dims[0] * dims[1] * 4 + 96
            } else {
                columns.checked_mul(8).ok_or(WAIT)?
            };
            charge(
                if out.is_empty() { 4 } else { 2 },
                size_of::<TimelineTile>(),
            )?;
            charge(
                if memo.is_empty() { 4 } else { 2 },
                size_of::<(Digest, usize)>(),
            )?;
            charge(if keys.is_empty() { 4 } else { 3 }, size_of::<Digest>() + 1)?;
            charge(1, payload)?;
            keys.try_reserve(1).map_err(|_| WAIT)?;
            keys.insert(key);
            *filled = true;
            let mut prior = old.borrow_mut();
            let previous = prior
                .binary_search_by_key(&key, |e| e.0)
                .ok()
                .filter(|&n| file.ptr_eq(&prior[n].1));
            if let Some(n) = previous {
                std::mem::swap(&mut tile, &mut prior[n].2);
                tile.revision = snapshot.revision;
                if lane == 1 && p.source_policy == SourcePolicy::ProxyAllowed {
                    // CC-44.04–05. A grant identifies the original, not
                    // which derivative supplied the visible pixels. Retain
                    // the allocation but refresh its sparse RGBA samples.
                    // Never hash an entire UHD surface on a quality switch.
                    tile.thumbnail.as_mut().ok_or(INVALID)?.pixels.clear();
                }
            }
            if lane == 1 && tile.thumbnail.as_ref().is_none_or(|t| t.pixels.is_empty()) {
                let frame = pair.0.as_ref().ok_or(INVALID)?;
                let [w, d] = dims;
                let mut rgba = tile.thumbnail.take().map(|t| t.pixels).unwrap_or_default();
                rgba.try_reserve_exact(w * d * 4).map_err(|_| WAIT)?;
                // The same source columns are used on every scanline.
                let mut offsets = [0usize; 160];
                for (x, pos) in offsets[..w].iter_mut().enumerate() {
                    *pos = ((2 * x + 1) * frame.width.get() as usize / (2 * w)) * 4;
                }
                for y in 0..d {
                    let row =
                        ((2 * y + 1) * frame.height.get() as usize / (2 * d)) * frame.stride_bytes;
                    for &x in &offsets[..w] {
                        rgba.extend_from_slice(&frame.pixels[row + x..row + x + 4]);
                    }
                }
                tile.thumbnail = Some(VideoFrame {
                    pts: span.start,
                    size: [w as u32, d as u32],
                    stride: w * 4,
                    format: "rgba8".into(),
                    color_space: format!(
                        "primaries={} transfer={} range={}",
                        frame.color.primaries,
                        frame.color.transfer,
                        if frame.color.full_range {
                            "full"
                        } else {
                            "limited"
                        }
                    ),
                    pixels: rgba,
                });
            } else if previous.is_none() {
                let audio = pair.1.as_ref().ok_or(INVALID)?;
                tile.peaks.try_reserve_exact(columns).map_err(|_| WAIT)?;
                let stride = group.checked_mul(audio.channel_layout.len()).ok_or(WAIT)?;
                for (i, bin) in audio.samples.chunks(stride).enumerate() {
                    if i % 1024 == 0 {
                        check()?;
                    }
                    let mut peak = (f32::INFINITY, f32::NEG_INFINITY);
                    for chunk in bin.chunks(16384) {
                        if file.strong_count() == 0 {
                            return Err(CANCEL);
                        }
                        if chunk.len() == 16384 {
                            check()?;
                        }
                        for &v in chunk {
                            if !v.is_finite() {
                                return Err(INVALID);
                            }
                            peak.0 = peak.0.min(v);
                            peak.1 = peak.1.max(v);
                        }
                    }
                    tile.peaks.push(peak);
                }
            }
            memo.try_reserve(1).map_err(|_| WAIT)?;
            memo.push((key, i));
            out.try_reserve(1).map_err(|_| WAIT)?;
            out.push(tile);
        }
    }
    for (entry, filled) in visible {
        if !filled {
            charge(
                if out.is_empty() { 4 } else { 2 },
                size_of::<TimelineTile>(),
            )?;
            out.try_reserve(1).map_err(|_| WAIT)?;
            out.push(TimelineTile {
                revision: snapshot.revision,
                lane: entry.0,
                range: entry.1,
                thumbnail: None,
                peaks: vec![],
            });
        }
    }
    // CC-44.03–06. Only cache reduced values after all required
    // output fits. A preview never pins a full-size pool slot or file.
    drop(old);
    left += held;
    let mut cache = Vec::new();
    let slots = memo.len().min(left / size_of::<Cached>());
    if cache.try_reserve_exact(slots).is_ok() {
        left -= slots * size_of::<Cached>();
        for ((key, i), tile) in memo.into_iter().zip(&out).take(slots) {
            let bytes = cost(tile);
            if bytes > left {
                continue;
            }
            check()?;
            left -= bytes;
            let thumbnail = tile.thumbnail.as_ref().map(|v| VideoFrame {
                pts: v.pts,
                size: v.size,
                stride: v.stride,
                format: v.format.clone(),
                color_space: v.color_space.clone(),
                pixels: v.pixels.clone(),
            });
            cache.push((
                key,
                pages[i].3.clone(),
                TimelineTile {
                    revision: tile.revision,
                    lane: tile.lane,
                    range: tile.range,
                    thumbnail,
                    peaks: tile.peaks.clone(),
                },
            ));
        }
    }
    out.sort_unstable_by(|a, b| {
        intersects(b.range, range)
            .cmp(&intersects(a.range, range))
            .then(a.lane.cmp(&b.lane))
            .then_with(|| cmp(a.range.start, b.range.start))
    });
    if reads.into_iter().any(|i| pages[i].3.strong_count() == 0) {
        return Err(CANCEL);
    }
    check()?;
    INDEX.set(Some(index));
    CACHE.set(cache);
    Ok(out)
}
