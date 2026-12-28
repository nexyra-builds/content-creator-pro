//! CC-38 · Define the typed Rust render-worker boundary
//! Assignment: planning/tickets/CC-38.md
//! Prerequisites: CC-04, CC-30, CC-37

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-38.03 / CC-41.01–05 / CC-214.05. Additional audio originals are
/// explicit live grants, never paths resolved from an authored project.
pub struct RenderGrants<'a> {
    pub source: &'a MediaSource,
    pub original: Option<&'a std::sync::Arc<std::sync::Mutex<std::fs::File>>>,
    pub audio: &'a [(&'a MediaSource, &'a std::sync::Arc<std::sync::Mutex<std::fs::File>>)],
    /// CC-214. A frozen export may reuse bounded raw original frames. Its
    /// owner must finish this guard before any output can be published.
    pub delivery: Option<&'a DeliveryReuse>,
}
impl<'a> From<(&'a MediaSource, Option<&'a std::sync::Arc<std::sync::Mutex<std::fs::File>>>)> for RenderGrants<'a> {
    fn from((source, original): (&'a MediaSource, Option<&'a std::sync::Arc<std::sync::Mutex<std::fs::File>>>)) -> Self {
        Self { source, original, audio: &[], delivery: None }
    }
}

/// CC-38.01–06 / CC-214.01 / CC-221.01. Explicit original-only batch lease.
/// No project path is opened. New decode batches hash their grants; every
/// frame checks descriptor identity. `finish` rehashes the registered originals
/// after all render work and before the delivery supervisor publishes output.
pub struct DeliveryReuse {
    owner: (u128,u64,u128,Digest),
    originals: std::sync::Mutex<std::collections::BTreeMap<(Digest,usize),(std::sync::Weak<std::sync::Mutex<std::fs::File>>,FileRecord)>>,
}
impl DeliveryReuse {
    pub fn new(ctx:&TaskContext,digest:Digest)->Result<Self,creator_ipc::Fault>{
        Ok(Self{owner:(ctx.project.ok_or(creator_ipc::Fault::StaleRequest)?,ctx.revision.ok_or(creator_ipc::Fault::StaleRequest)?,ctx.job.ok_or(creator_ipc::Fault::StaleRequest)?,digest),originals:Default::default()})
    }
    pub fn finish(&self,ctx:&TaskContext)->Result<(),creator_ipc::Fault>{
        use creator_ipc::Fault;use sha2::{Digest as _,Sha256};use std::{io::{Read,Seek},sync::atomic::Ordering};
        if (ctx.project,ctx.revision,ctx.job)!=(Some(self.owner.0),Some(self.owner.1),Some(self.owner.2)){return Err(Fault::StaleRequest);}
        let sources=self.originals.lock().map_err(|_|Fault::MissingGrant)?;
        for (weak,record) in sources.values(){
            let handle=weak.upgrade().ok_or(Fault::MissingGrant)?;
            let mut file=handle.try_lock().map_err(|_|Fault::MissingGrant)?;
            let before=file.metadata().map_err(|_|Fault::MissingGrant)?;
            if !before.is_file()||before.len()!=record.bytes{return Err(Fault::MissingGrant);}
            #[cfg(unix)]{use std::os::unix::fs::MetadataExt;if before.nlink()==0{return Err(Fault::MissingGrant);}}
            file.rewind().map_err(|_|Fault::MissingGrant)?;
            let mut hash=Sha256::new();let mut count=0u64;let mut block=[0u8;65536];
            loop{if ctx.cancelled.load(Ordering::Acquire){return Err(Fault::Cancelled);}let n=file.read(&mut block).map_err(|_|Fault::MissingGrant)?;if n==0{break;}hash.update(&block[..n]);count+=n as u64;}
            let after=file.metadata().map_err(|_|Fault::MissingGrant)?;
            if count!=record.bytes||<[u8;32]>::from(hash.finalize())!=record.sha256||after.len()!=before.len()||after.modified().ok()!=before.modified().ok(){return Err(Fault::MissingGrant);}
            #[cfg(unix)]{use std::os::unix::fs::MetadataExt;if after.nlink()==0||after.ctime()!=before.ctime()||after.ctime_nsec()!=before.ctime_nsec(){return Err(Fault::MissingGrant);}}
        }
        Ok(())
    }
}

/// CC-38 · Define the typed Rust render-worker boundary
///
/// Use versioned requests and owned media buffers to communicate with the isolated compositor safely.
///
/// The desktop can request frames and samples asynchronously and recover from a worker fault.
///
/// # Implementation checklist
/// - [ ] `CC-38.01` Represent project digest, revision, sequence, interval, layout, media policy, quality, profile and seek generation in requests.
/// - [ ] `CC-38.02` Return frame PTS, duration, surface, pixel format, color and alpha.
/// - [ ] `CC-38.03` Return first audio sample, rate, channel layout, role and float buffers.
/// - [ ] `CC-38.04` Bound queues and pool buffers with producer, consumer and fence ownership.
/// - [ ] `CC-38.05` Check native ownership and thread rules inside audited FFI wrappers.
/// - [ ] `CC-38.06` Invalidate dead-worker handles, reclaim buffers and restart cleanly.
/// - [ ] `CC-38.07` Keep native pointers outside serializable state.
///
/// CC-140-sub-1 · Qualified decode and bounded surfaces
/// - [ ] `CC-140-sub-1.01` Pass the qualified source/profile/device route into both existing render-buffer requests and source-viewer playback rather than hardcoding software FFmpeg or assuming a probe controls the real consumer.
/// - [ ] `CC-140-sub-1.02` Retain bounded decode sessions/pools across compatible sequential requests and respect seeks, source changes, exact PTS and generation cancellation; discard obsolete preview results while preserving required export frames.
/// - [ ] `CC-140-sub-1.03` Pass hardware surfaces between compatible same-device decode/composition stages when format and API interoperation are verified. Otherwise negotiate explicit download/upload with the correct depth, chroma, alpha and color metadata.
/// - [ ] `CC-140-sub-1.04` Represent surface ownership and completion explicitly within the worker/render contract. Prevent premature reuse, use-after-free and resource leaks during cancellation, device loss, format changes and shutdown.
/// - [ ] `CC-140-sub-1.05` Keep software RGBA output and existing CPU rendering available for incompatible consumers; charge pool memory and copies to shared budgets and avoid blocking UI/audio delivery.
/// - [ ] `CC-140-sub-1.06` Report the actual active backend and transfer path per request, and use shared one-retry CPU recovery for a failed accelerator without changing timing or disabling unrelated encoders/inference.
///
/// # Required behavior and failure handling
/// Kill a worker with frames in flight, replay a stale buffer and submit an invalid handle. The UI must remain responsive, reject stale data and decode the next valid frame.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// CC-38.01–07 · Service one bounded queue item on the render executor.
/// The UI holds only Pending and polls it with the current envelope. The
/// scheduler supplies its live request separately from the queued copy,
/// replacing the job and lease on every seek. The grant is an already open
/// original, never a path from the project. Reuse its Arc for the lifetime
/// of that grant only. A pool starts with Arc::default()
/// per admitted slot. A consumer holds a read fence until its last Arc drops.
///
/// CC-43.03–06. The second grant contains the immutable index returned
/// by build_indexed_proxy and its open derivative. It is optional. Only
/// ProxyAllowed preview can use it. A picture-only proxy preview can run
/// offline. Delivery and original sound always need the original grant.
/// A quality change replaces the live request before any old reply can
/// publish. Times, the edit list and audio stay on the original clocks.
///
/// CC-39.01, .04–07. Compose needs the companion pins from the compiled
/// scene, the executor's resolved effect versions in ascending name order,
/// and any independent
/// picture grants. A picture is the source identity, verified digest, open
/// original, matching CC-38 request and borrowed video reply. The owner
/// holds each read fence through publication. Decode and Mix do not use
/// these inputs. No path in the pinned scene grants access to a file.
///
/// Each decode request spans one resolved source picture and/or the matching
/// project-rate sample interval. This is the input to the shared compositor,
/// before CC-39 layering or CC-41 mixing. Compose evaluates the active
/// visual layers and the same audio graph as Mix. Decode returns the raw
/// stream. A combined stereo master uses the bus ordinal immediately
/// following the last authored lane. A single route retains its ordinal.
/// A grant authorizes only its own streams. A second required original
/// needs a separate grant and cannot be silently omitted from a master.
/// Unsupported mappings cannot be
/// silently played at unit speed. The media result (including faults) goes
/// to Pending. The return value reports delivery to that receiver.
///
/// CC-38.01–07 · Exercise the real granted HD and UHD sources using the
/// Linux development decoder. No UI thread waits for a frame.
/// ```rust
/// # #[cfg(target_os = "linux")]
/// # {
/// use creator_contracts::{TaskContext,domain::*};
/// use creator_ipc::{Envelope, Fault, PROTOCOL_VERSION, Request, queue, render::*};
/// use creator_media::cc_038::request_render_buffers;
/// use sha2::{Digest as _, Sha256};
/// use std::{fs::File, sync::{Arc, Mutex, RwLock}, time::Instant};
/// let nz = |n: u32| NonZeroU32::new(n).unwrap();
/// let hz = |n| Rate { numerator:nz(n), denominator:nz(1) };
/// let span = |rate| TimeSpan { start: Timestamp { ticks:0, rate:hz(rate) },
///     end_exclusive: Timestamp { ticks:9*i64::from(rate), rate:hz(rate) } };
/// let env = Envelope { protocol:PROTOCOL_VERSION, worker:creator_ipc::WorkerKind::Render,
///     project_id:1, revision:3, job_id:5, lease_id:6, worker_generation:2 };
/// let payload = RenderRequest { project_digest:[7;32], sequence_id:8, ticks_per_second:nz(48000),
///     start_tick:180000, end_tick:180800, layout_id:9, source_policy:SourcePolicy::Original,
///     quality:Quality::Preview, output_profile:10, seek_generation:11 };
/// let live = RwLock::new(Request { envelope:env, payload:payload.clone() });
/// let ctx = TaskContext { project:Some(1), revision:Some(3), job:Some(5), ..Default::default() };
/// let job = WorkerRequest { worker:WorkerKind::Render, stage:Stage::Decode, version:env.protocol,
///     job:JobHandle { project_id:"1".into(), revision:Revision(3), job_id:"5".into() },
///     demand:ResourceBudget { threads:2, ram_bytes:256 << 20, ..Default::default() },
///     class:WorkClass::Realtime, generation:2, deadline:SystemTime::now()+Duration::from_secs(120) };
/// let media = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/media");
/// let (sender,receiver) = queue::bounded(env.worker, 1.try_into().unwrap());
/// let mut slots = [Arc::default(),Arc::default()];
/// for (name,width,height) in [("hd.mp4",1920,1080), ("uhd.mp4",3840,2160)] {
///     let path = media.join(name);
///     let bytes = std::fs::read(&path).unwrap();
///     let sha256 = Sha256::digest(&bytes).into();
///     let source = MediaSource { display_name: None, id:SourceId(sha256), sampled_sha256:None,
///         original:FileRecord { path:path.clone(), sha256, bytes:bytes.len() as u64 },
///         metadata:Some(MediaMetadata { format:"mp4".into(), width, height, duration_ms:9000 }),
///         streams:[(0,"h264",15360),(1,"aac",48000)].map(|(index,codec,rate)| StreamDescriptor {
///             index, device:None, codec:codec.into(), time_base:hz(rate), geometry:None }).into() };
///     let layout = LayoutVariant { aspect:Rate{numerator:nz(16),denominator:nz(9)},
///         crop:Rect {origin:Point{x:0.,y:0.},width:1.,height:1.}, layers:vec![],
///         style:FrameStyle {background:Background::None,padding:0.,radius:0.,blur:0.,shadow:0.} };
///     let clip = Occurrence { id:ClipId(1), source:source.id, stream:0,
///         original:span(15360),sequence:span(48000) };
///     let track = AudioTrack { source:source.id, stream:1, role:AudioRole::Voice,
///         scope:span(48000), muted:false, gain:GainEnvelope {points:vec![]} };
///     // CC-38.01 / CC-39.01. Decode against the same frozen plan after a later edit.
///     let segment = TimeSegment { sequence:clip.sequence, from:clip.original.start,
///         to:clip.original.end_exclusive, knots:vec![] };
///     let map = TimeMap { clip:clip.id, segments:vec![segment] };
///     let mut document = ProjectSnapshot { project_id:"1".into(), revision:Revision(3),
///         settings:ProjectSettings { intent:Default::default(), timeline_rate:hz(60), audio_rate:nz(48000), layouts:vec![layout] },
///         media:vec![source.clone()], clips:vec![clip], maps:vec![map], audio:vec![track],
///         graphics:vec![], attachments:vec![], dependencies:vec![], dependency_versions:vec![] };
///     document.audio[0].gain.points.push((span(48000).start, 1.5));
///     let (scene, pins) = creator_media::cc_039::compile_shared_scene(
///         &ctx, &document, &document.settings.layouts[0],&[],&[]).unwrap();
///     let plan=scene.content;
///     assert!(plan.maps == document.maps && plan.mix.tracks == document.audio);
///     // CC-43.03–06 / CC-44.02–05. Switch quality on the same playhead.
///     // Exercise actual CC-38 pairs, including the original soundtrack,
///     // an offline picture, and the original-only delivery boundary.
///     if width == 1920 {
///         use creator_media::{cc_043::build_indexed_proxy,cc_044::query_visible_timeline_tiles};
///         let temp=tempfile::tempdir().unwrap();
///         let profile=VideoProfile{width:320,height:180,pixel_aspect:hz(1),fps:hz(60),
///             codec:"mjpeg".into(),color_space:"bt709".into(),alpha_mode:"opaque".into()};
///         let budget=ResourceBudget{scratch_bytes:128<<20,..job.demand};
///         let cache=Arc::new(build_indexed_proxy(&ctx,&source,&profile,temp.path(),
///             (&mut File::open(&path).unwrap(),0),&budget,&[],&mut String::new()).unwrap());
///         let small=Arc::new(Mutex::new(File::open(&cache.proxy.path).unwrap()));
///         let file=Arc::new(Mutex::new(File::open(&path).unwrap()));
///         let snapshot=Arc::new(document);
///         let mut reference=None;
///         let mut picture_only=creator_media::cc_039::compile_shared_scene(
///             &ctx,&snapshot,&snapshot.settings.layouts[0],&[],&[]).unwrap().0.content;
///         picture_only.mix.tracks.clear();
///         for mode in ["original","proxy","original","proxy","sequential","compose","missing",
///                       "offline","wrong-file","deliver","relink","bad-map"] {
///             let delivery=matches!(mode,"deliver"|"relink");
///             let mut p=payload.clone();
///             if delivery {p.quality=Quality::Delivery;}
///             if !delivery && mode!="original" {p.source_policy=SourcePolicy::ProxyAllowed;}
///             let active=Request{envelope:env,payload:p.clone()};
///             live.write().unwrap().payload=p.clone();
///             let pending=sender.submit(Request{envelope:env,payload:p.clone()},
///                 Instant::now()+Duration::from_secs(15)).unwrap();
///             let input=if mode=="offline" {&picture_only} else {&plan};
///             let original=(!matches!(mode,"missing"|"offline"|"relink")).then_some(&file);
///             let mut altered;
///             let index=if mode=="bad-map" {
///                 altered=ProxyIndex{source:cache.source,proxy:cache.proxy.clone(),timestamps:cache.timestamps.clone()};
///                 altered.timestamps[1].1.ticks+=1;
///                 Arc::new(altered)
///             }else{cache.clone()};
///             let derivative=if mode=="wrong-file"{&file}else{&small};
///             let mut work=WorkerRequest{job:job.job.clone(),..job};
///             if mode=="sequential" {work.demand.threads=1;}
///             if mode=="compose" {work.stage=Stage::Compose;}
///             request_render_buffers(&ctx,&work,input,receiver.try_recv().unwrap(),&live,
///                 (&source,original),Some((&index,derivative)),
///                 (mode=="compose").then_some((&pins,&[],&[])),&mut slots).unwrap();
///             let reply=pending.poll(env).unwrap().result;
///             if matches!(mode,"wrong-file"|"missing"|"relink"){
///                 assert!(matches!(reply,Err(Fault::MissingGrant)),"{mode}");
///                 continue;
///             }
///             if mode=="bad-map" {assert!(matches!(reply,Err(Fault::InvalidInput)));continue;}
///             let pair=reply.unwrap();
///             let f=pair.0.as_ref().unwrap();
///             assert_eq!(f.pts,p.start_tick);
///             assert_eq!(f.width.get(),if matches!(mode,"proxy"|"sequential"|"offline"){320}else{width});
///             if mode=="offline" {assert!(pair.1.is_none());continue;}
///             if mode=="compose" {continue;}
///             let pcm=&pair.1.as_ref().unwrap().samples;
///             assert_eq!(reference.get_or_insert_with(||pcm.clone()),pcm);
///             if !delivery {
///                 let page=(source.id,source.original.sha256,Some(0),Arc::downgrade(&file),
///                     &active,Arc::downgrade(&pair));
///                 let tiles=query_visible_timeline_tiles(&ctx,&snapshot,span(48000),0..4,1440,
///                     &job,&live,&[page.clone(),page]).unwrap();
///                 assert_eq!(tiles.iter().filter(|t|t.thumbnail.is_some()).count(),1);
///                 assert_eq!(tiles.iter().filter(|t|!t.peaks.is_empty()).count(),1);
///                 assert!(tiles.iter().flat_map(|t|&t.peaks).any(|&(lo,hi)|lo<0. && hi>0.));
///             }
///         }
///         document=Arc::try_unwrap(snapshot).ok().unwrap();
///         live.write().unwrap().payload=payload.clone();
///     }
///     document.audio.clear();
///     document.maps.clear();
///     document.clips.clear();
///     assert_eq!(plan.mix.tracks[0].gain.points[0].1, 1.5);
///     let file = Arc::new(Mutex::new(File::open(&path).unwrap()));
///     let mut run = |active: &Arc<Mutex<File>>, seek: u64| {
///         let mut message = live.read().unwrap().payload.clone();
///         message.seek_generation = seek;
///         let pending = sender.submit(Request {envelope:env,payload:message},
///             Instant::now()+Duration::from_secs(15)).unwrap();
///         assert!(pending.poll(env).is_none());
///         let work = receiver.try_recv().unwrap();
///         request_render_buffers(&ctx,&job,&plan,work,&live,(&source,Some(active)),None,None,&mut slots).unwrap();
///         pending.poll(env).unwrap().result
///     };
///     let wrong = Arc::new(Mutex::new(File::open(media.join(if width==1920 {"uhd.mp4"} else {"hd.mp4"})).unwrap()));
///     assert!(matches!(run(&wrong,11), Err(Fault::MissingGrant)));
///     assert!(matches!(run(&file,10), Err(Fault::StaleRequest)));
///     let first = run(&file,11).unwrap();
///     let frame = first.0.as_ref().unwrap();
///     let audio = first.1.as_ref().unwrap();
///     assert_eq!((frame.width.get(),frame.height.get(),frame.pts,frame.duration_ticks.get()),
///         (width,height,180000,800));
///     assert_eq!((audio.first_sample,audio.sample_rate.get(),audio.samples.len()),(180000,48000,1600));
///     assert!(audio.samples.iter().any(|x| x.abs()>0.1));
///     let mut next = payload.clone();
///     next.seek_generation += 1;
///     assert_eq!(frame.validate(&next),Err(Fault::StaleRequest));
///     assert_eq!(audio.validate(&next),Err(Fault::StaleRequest));
///     live.write().unwrap().payload = next;
///     let second = run(&file,12).unwrap();
///     assert!(!Arc::ptr_eq(&first,&second));
///     assert_eq!(frame.pixels,second.0.as_ref().unwrap().pixels);
///     assert!(matches!(run(&file,12),Err(Fault::QueueFull)));
///     drop(second);
///     // CC-38.01 / CC-39.07. The delivery request rejects a proxy and a
///     // deleted original, even when its open descriptor still reads.
///     let mut delivery = payload.clone();
///     delivery.quality = Quality::Delivery;
///     delivery.seek_generation = 13;
///     delivery.source_policy = SourcePolicy::ProxyAllowed;
///     live.write().unwrap().payload = delivery.clone();
///     assert!(matches!(run(&file,13), Err(Fault::InvalidInput)));
///     delivery.source_policy = SourcePolicy::Original;
///     live.write().unwrap().payload = delivery;
///     let scratch = tempfile::tempdir().unwrap();
///     let copy = scratch.path().join(name);
///     std::fs::write(&copy, &bytes).unwrap();
///     let held = Arc::new(Mutex::new(File::open(&copy).unwrap()));
///     std::fs::remove_file(copy).unwrap();
///     assert!(matches!(run(&held,13), Err(Fault::MissingGrant)));
///     assert!(matches!(run(&wrong,13), Err(Fault::MissingGrant)));
///     let delivered = run(&file,13).unwrap();
///     assert_eq!(frame.pixels,delivered.0.as_ref().unwrap().pixels);
///     assert_eq!(audio.samples,delivered.1.as_ref().unwrap().samples);
///     drop(delivered);
///     // CC-26.02 / CC-38.02. Seek into the displayed picture, preserving
///     // its pixels but returning only the requested samples up to the cut.
///     let mut inside = payload.clone();
///     inside.start_tick += 25;
///     inside.seek_generation = 14;
///     live.write().unwrap().payload = inside.clone();
///     let scrub = run(&file,14).unwrap();
///     let short = scrub.0.as_ref().unwrap();
///     assert_eq!((short.pts,short.duration_ticks.get()),(180025,775));
///     assert_eq!(frame.pixels,short.pixels);
///     assert_eq!(scrub.1.as_ref().unwrap().first_sample,180025);
///     assert_eq!(scrub.1.as_ref().unwrap().samples.len(),1550);
///     drop(scrub);
///     inside.end_tick += 1;
///     live.write().unwrap().payload = inside;
///     assert!(matches!(run(&file,14),Err(Fault::InvalidInput)));
///     let cut_reference = (Sha256::digest(&frame.pixels), audio.samples.clone());
///     drop(first);
///     // CC-38.01–04 / CC-40.04. A contiguous run crosses the cache
///     // boundary. Compare each source pair with an independent decode.
///     let mut expected = Vec::new();
///     for n in 0..6 {
///         let mut next = payload.clone();
///         next.seek_generation = 15;
///         next.start_tick += n*800;
///         next.end_tick += n*800;
///         live.write().unwrap().payload = next.clone();
///         let result = run(&file,15).unwrap();
///         let video = result.0.as_ref().unwrap();
///         let audio = result.1.as_ref().unwrap();
///         assert_eq!((video.pts,audio.first_sample),(next.start_tick,next.start_tick));
///         expected.push((Sha256::digest(&video.pixels), audio.samples.clone()));
///     }
///     for (n,(hash, samples)) in expected.into_iter().enumerate().rev() {
///         let mut next = payload.clone();
///         next.seek_generation = 16;
///         next.quality = Quality::Delivery;
///         next.start_tick += n as i64*800;
///         next.end_tick += n as i64*800;
///         live.write().unwrap().payload = next;
///         let pair = run(&file,16).unwrap();
///         assert_eq!(Sha256::digest(&pair.0.as_ref().unwrap().pixels),hash);
///         assert_eq!(pair.1.as_ref().unwrap().samples,samples);
///     }
///     // CC-27.01–05 / CC-38.01. Repeat one original three times,
///     // split the middle appearance at a click and reorder the outer
///     // appearances. Keep the click bound to the right-hand occurrence.
///     if width == 1920 {
///         use creator_core::cc_027::register_media_occurrence as register;
///         let ts = |ticks, n| Timestamp {ticks,rate:hz(n)};
///         let segment = |a,b| TimeSpan {start:ts(a,15360),end_exclusive:ts(b,15360)};
///         let make = |a,b,t| register(&ctx,&source,segment(a,b),ts(t,48000)).unwrap();
///         let middle = make(57344,57856,179200);
///         let mut left = middle.clone();
///         let right = make(57600,57856,180000);
///         left.original.end_exclusive = ts(57600,15360);
///         left.sequence.end_exclusive = ts(180000,48000);
///         let mut before = make(57344,57856,177600);
///         let mut after = make(57344,57856,180800);
///         let mut original = creator_core::cc_030::snapshot_project_v2(
///             &ctx, &document, &document.settings).unwrap();
///         original.audio = plan.mix.tracks.clone();
///         original.clips = vec![before.clone(),middle.clone(),after.clone()];
///         for (id,clip,offset) in [(7,&middle,ts(1,60)),(8,&before,ts(0,48000)),
///             (9,&after,ts(0,48000)),(10,&middle,ts(799,48000)),(11,&middle,ts(17,1000))] {
///             original.graphics.push(Overlay {id:ClipId(id),layer:1,text:Some("Click".into()),
///                 source:None,placement:Region{range:clip.sequence,
///                 bounds:original.settings.layouts[0].crop.clone()},motion:vec![]});
///             original.attachments.push(Attachment{policy:Default::default(),child:ClipId(id),parent:Some(clip.id),offset});
///         }
///         std::mem::swap(&mut before.sequence,&mut after.sequence);
///         let edit=EditPlan{expected:Revision(3),media:vec![],removed:vec![],
///             upsert:vec![before.clone(),right.clone(),after.clone(),left.clone()],
///             links:vec![],overlays:vec![],audio:vec![],warnings:vec![]};
///         let mut req=EditRequest{expected:Revision(3),scope:&Selection::WholeVideo,
///             action:EditAction::Preview(&edit),locked:&[ClipId(7)],audio_locked:false,
///             retention:HistoryRetention::KeepAll};
///         use creator_core::cc_033::commit_reversible_edit as commit;
///         assert!(commit(&ctx,&original,&req,None).is_err());
///         req.locked=&[];
///         let mut split=commit(&ctx,&original,&req,None).unwrap().project;
///         assert_eq!(split.revision,Revision(3));
///         assert!(original.attachments[0].parent==Some(middle.id));
///         assert_eq!(split.attachments.len(),5);
///         for (id,parent,offset) in [(7,right.id,ts(0,60)),(8,before.id,ts(0,48000)),
///             (9,after.id,ts(0,48000)),(10,left.id,ts(799,48000)),(11,right.id,ts(1,3000))] {
///             let link=split.attachments.iter().find(|a|a.child==ClipId(id)).unwrap();
///             assert!(link.parent==Some(parent) && link.offset==offset);
///         }
///         req.action=EditAction::Apply(&edit);
///         let applied=commit(&ctx,&original,&req,None).unwrap();
///         assert_eq!(applied.receipt.revision,Revision(4));
///         assert!(applied.project.attachments==split.attachments && applied.project.clips==split.clips);
///         let mut alternative=EditPlan{upsert:edit.upsert.clone(),links:vec![
///             Attachment{policy:Default::default(),child:ClipId(7),parent:None,offset:ts(180000,48000)}],
///             expected:Revision(3),media:vec![],removed:vec![],overlays:vec![],audio:vec![],warnings:vec![]};
///         let manual=commit(&ctx,&original,&EditRequest{action:EditAction::Apply(&alternative),
///             ..req},None).unwrap();
///         assert!(manual.project.attachments[0].parent.is_none());
///         alternative.upsert[1].sequence.start=ts(179999,48000);
///         assert!(commit(&ctx,&original,&EditRequest{action:EditAction::Apply(&alternative),
///             ..req},None).is_err());
///         let (scene, _) = creator_media::cc_039::compile_shared_scene(
///             &ctx,&split,&split.settings.layouts[0],&[],&[]).unwrap();
///         assert!(scene.content.clips==[after,left,right.clone(),before.clone()]);
///         assert!(split.clips[0]==before && split.attachments[0].parent==Some(right.id));
///         let mut at_cut = payload.clone();
///         at_cut.seek_generation = 17;
///         live.write().unwrap().payload = at_cut.clone();
///         let pending = sender.submit(Request{envelope:env,payload:at_cut},
///             Instant::now()+Duration::from_secs(15)).unwrap();
///         request_render_buffers(&ctx,&job,&scene.content,receiver.try_recv().unwrap(),
///             &live,(&source,Some(&file)),None,None,&mut slots).unwrap();
///         let pair = pending.poll(env).unwrap().result.unwrap();
///         assert_eq!(pair.1.as_ref().unwrap().first_sample,180000);
///         assert_eq!(pair.0.as_ref().unwrap().pts,180000);
///         assert_eq!(Sha256::digest(&pair.0.as_ref().unwrap().pixels),cut_reference.0);
///         assert_eq!(pair.1.as_ref().unwrap().samples,cut_reference.1);
///         split.clips.iter_mut().find(|c|c.id==right.id).unwrap().sequence.start = ts(179999,48000);
///         assert!(creator_media::cc_039::compile_shared_scene(
///             &ctx,&split,&split.settings.layouts[0],&[],&[]).is_err());
///     }
///     live.write().unwrap().payload = payload.clone();
///     // CC-39.02–06. Both modes shape the same text and sample the
///     // same cropped image. The ended layer must leave no residue.
///     document.clips = plan.clips.clone();
///     document.maps = plan.maps.clone();
///     document.audio = plan.mix.tracks.clone();
///     let mut variant = plan.layout.clone();
///     variant.crop = Rect {origin:Point{x:120., y:60.},width:width as f32/2.,height:height as f32/2.};
///     variant.style.padding = 128.;
///     let sample = |dx,opacity| MotionSample {offset:Point{x:dx,y:0.},opacity,scale:1.};
///     let title = |id,y| Overlay {id:ClipId(id), layer:1, source:None,
///         text:Some("Nexyra café".into()), placement:Region{range:span(48000),
///         bounds:Rect{origin:Point{x:64.,y},width:400.,height:64.}},
///         motion:vec![MotionCurve{keys:vec![(Duration::ZERO,sample(0.,0.)),
///             (Duration::from_millis(7500),sample(40.,1.))]}]};
///     document.graphics.push(title(2,16.));
///     variant.layers.push(title(3,height as f32-90.));
///     let mut ended = title(4,16.);
///     ended.placement.range.end_exclusive.ticks=180000;
///     ended.placement.bounds.origin.x=740.;
///     variant.layers.push(ended);
///     let (compiled,pins) = creator_media::cc_039::compile_shared_scene(&ctx,&document,&variant,&[],&[]).unwrap();
///     let compose = WorkerRequest {stage:Stage::Compose, job:job.job.clone(), ..job};
///     let mut evaluate = |quality, threads| {
///         let mut request = WorkerRequest {job:compose.job.clone(), ..compose};
///         request.demand.threads = threads;
///         let message = RenderRequest {quality, ..payload.clone()};
///         live.write().unwrap().payload = message.clone();
///         let pending = sender.submit(Request{envelope:env,payload:message},
///             Instant::now()+Duration::from_secs(15)).unwrap();
///         request_render_buffers(&ctx,&request,&compiled.content,receiver.try_recv().unwrap(),
///             &live,(&source,Some(&file)),None,Some((&pins,&[],&[])),&mut slots).unwrap();
///         pending.poll(env).unwrap().result.unwrap()
///     };
///     let a = evaluate(Quality::Preview, 1);
///     let b = evaluate(Quality::Delivery, 3);
///     let image = a.0.as_ref().unwrap();
///     assert_eq!(image.pixels,b.0.as_ref().unwrap().pixels);
///     assert_eq!(a.1.as_ref().unwrap().samples,b.1.as_ref().unwrap().samples);
///     for y in [0,height as usize-112] {
///         let band=&image.pixels[y * image.stride_bytes..(y+112) * image.stride_bytes];
///         assert_eq!(band.chunks_exact(4).map(|p|p[3]).max(),Some(128));
///         assert!(band.chunks_exact(image.stride_bytes).all(|row|
///             row[700*4..].chunks_exact(4).all(|p|p[3]==0)));
///     }
///     assert_eq!(image.pixels[height as usize/2*image.stride_bytes+width as usize*2+3],255);
///     live.write().unwrap().payload=payload.clone();
///     // CC-38.04–06. Two completed replies occupy the pool. A small
///     // lease cannot reclaim the last reader's frame, but must recover
///     // after release. The consumer only submits and polls.
///     if width == 1920 {
///         drop(b);
///         let mut reduced = WorkerRequest {job:job.job.clone(),..job};
///         reduced.demand.ram_bytes=u64::from(width)*u64::from(height)*4+128*1024;
///         let mut pinned=Some(a);
///         for case in ["fenced","cancel","stale","invalid","recover"] {
///             let current=if case=="invalid" {&wrong} else {&file};
///             let pending=sender.submit(Request{envelope:env,payload:payload.clone()},
///                 Instant::now()+Duration::from_secs(15)).unwrap();
///             let work=receiver.try_recv().unwrap();
///             std::thread::scope(|scope| {
///                 let (start,gate)=std::sync::mpsc::sync_channel(1);
///                 let (bank,live,ctx,reduced,plan,source)=(&mut slots,&live,&ctx,&reduced,&plan,&source);
///                 let worker=scope.spawn(move || {
///                     gate.recv().unwrap();
///                     request_render_buffers(ctx,reduced,plan,work,live,(source,Some(current)),None,None,bank)
///                 });
///                 assert!(pending.poll(env).is_none());
///                 if case=="cancel" {pending.control().cancel();}
///                 if case=="stale" {live.write().unwrap().payload.seek_generation+=1;}
///                 start.send(()).unwrap();
///                 let reply=loop {
///                     if let Some(r)=pending.poll(env) {break r.result;}
///                     std::thread::sleep(Duration::from_millis(1));
///                 };
///                 worker.join().unwrap().unwrap();
///                 match case {
///                     "fenced"=>assert!(matches!(reply,Err(Fault::QueueFull))),
///                     "cancel"=>assert!(matches!(reply,Err(Fault::Cancelled))),
///                     "stale"=>assert!(matches!(reply,Err(Fault::StaleRequest))),
///                     "invalid"=>assert!(matches!(reply,Err(Fault::MissingGrant))),
///                     _=>{
///                         let pair=reply.unwrap();
///                         assert_eq!(Sha256::digest(&pair.0.as_ref().unwrap().pixels),cut_reference.0);
///                         assert_eq!(pair.1.as_ref().unwrap().samples,cut_reference.1);
///                     }
///                 }
///             });
///             live.write().unwrap().payload=payload.clone();
///             drop(pinned.take());
///         }
///         assert_eq!(slots.iter().filter(|s|s.0.is_some()).count(),1);
///         // CC-39.01–07. An independent UHD picture over transparent
///         // padding stays frame-fixed. Cover an interval starting within
///         // this picture. The recording label is drawn before magnification.
///         use creator_media::cc_039::compile_shared_scene;
///         let camera_path=media.join("uhd.mp4");
///         let camera_bytes=std::fs::read(&camera_path).unwrap();
///         let camera_sha=Sha256::digest(&camera_bytes).into();
///         let camera=MediaSource{display_name:None,id:SourceId(camera_sha),
///             original:FileRecord{path:camera_path,sha256:camera_sha,bytes:camera_bytes.len() as u64},
///             metadata:Some(MediaMetadata{format:"mp4".into(),width:3840,height:2160,duration_ms:9000}),
///             ..source.clone()};
///         let mut camera_doc=ProjectSnapshot {project_id:"1".into(),revision:Revision(3),
///             settings:document.settings.clone(),media:vec![camera.clone()],
///             clips:vec![Occurrence{id:ClipId(7),source:camera.id,..document.clips[0].clone()}],
///             attachments:vec![],audio:vec![],graphics:vec![],maps:vec![],
///             dependencies:vec![],dependency_versions:vec![]};
///         let (camera_scene,_)=compile_shared_scene(&ctx,&camera_doc,&plan.layout,&[],&[]).unwrap();
///         document.media.push(camera.clone());
///         document.clips.push(camera_doc.clips.pop().unwrap());
///         let mut label=title(5,280.);
///         label.placement.bounds.origin.x=360.;
///         label.motion.clear();
///         document.graphics.push(label);
///         variant.layers.push(Overlay{id:ClipId(6),layer:0,text:None,source:Some(camera.id),
///             placement:Region{range:span(48000),bounds:Rect{origin:Point{x:1500.,y:5.},
///             width:192.,height:108.}},motion:vec![]});
///         document.dependency_versions.push(DependencyVersion{name:"fx".into(),version:"1".into()});
///         let mut mask=Region{range:span(48000),bounds:Rect{origin:Point{x:300.,y:200.},
///             width:620.,height:300.}};
///         mask.range.start.ticks=180001;
///         let protection=[(ClipId(1),mask,[5,57,241])];
///         assert!(compile_shared_scene(&ctx,&document,&variant,&[(ClipId(5),ClipId(99))],&protection).is_err());
///         let (scene,pins)=compile_shared_scene(&ctx,&document,&variant,
///             &[(ClipId(5),ClipId(1))],&protection).unwrap();
///         document.graphics.clear();
///         document.dependency_versions[0].version="2".into();
///         let mut camera_pool=[Arc::default()];
///         let mut preview=None;
///         for quality in [Quality::Preview,Quality::Delivery] {
///             let m=RenderRequest{quality,..payload.clone()};
///             live.write().unwrap().payload=m.clone();
///             let origin=Request{envelope:env,payload:m.clone()};
///             let submit=||sender.submit(Request{envelope:env,payload:m.clone()},
///                 Instant::now()+Duration::from_secs(15)).unwrap();
///             let pending=submit();
///             request_render_buffers(&ctx,&job,&camera_scene.content,receiver.try_recv().unwrap(),
///                 &live,(&camera,Some(&wrong)),None,None,&mut camera_pool).unwrap();
///             let tapped=pending.poll(env).unwrap().result.unwrap();
///             let mut layer=|mode| {
///                 let pending=submit();
///                 let stale=Request{envelope:Envelope{lease_id:9,..env},payload:m.clone()};
///                 let tag=if mode==3 {&stale} else {&origin};
///                 let inputs=[(camera.id,camera_sha,&wrong,tag,tapped.0.as_ref().unwrap())];
///                 let versions=if mode==1 {&document.dependency_versions} else {&pins.3};
///                 request_render_buffers(&ctx,&compose,&scene.content,receiver.try_recv().unwrap(),
///                     &live,(&source,Some(&file)),None,Some((&pins,versions,if mode==2{&[]}else{&inputs})),
///                     &mut slots).unwrap();
///                 pending.poll(env).unwrap().result
///             };
///             assert!(matches!(layer(1),Err(Fault::Unsupported)));
///             assert!(matches!(layer(2),Err(Fault::MissingGrant)));
///             assert!(matches!(layer(3),Err(Fault::StaleRequest)));
///             let result=layer(0).unwrap();
///             let out=result.0.as_ref().unwrap();
///             let pixel=|x:usize,y:usize|&out.pixels[y*out.stride_bytes+x*4..][..4];
///             assert_eq!(pixel(1560,36)[3],255);
///             assert_eq!(pixel(1710,36)[3],0);
///             assert_eq!(pixel(600,400),[5,57,241,255]);
///             assert!((455..540).any(|y|(620..1180).any(|x|pixel(x,y)[0]>200)));
///             let hash=Sha256::digest(&out.pixels);
///             assert_eq!(*preview.get_or_insert(hash),hash);
///         }
///     }
/// }
/// # }
/// ```
pub fn request_render_buffers<'a>(
    ctx: &TaskContext,
    request: &WorkerRequest,
    plan: &RenderPlan,
    work: creator_ipc::queue::Work<
        creator_ipc::render::RenderRequest,
        std::sync::Arc<(
            Option<creator_ipc::render::VideoResult>,
            Option<creator_ipc::render::AudioResult>,
        )>,
    >,
    live: &std::sync::RwLock<creator_ipc::Request<creator_ipc::render::RenderRequest>>,
    grant: impl Into<RenderGrants<'a>>,
    proxy: Option<(
        &std::sync::Arc<ProxyIndex>,
        &std::sync::Arc<std::sync::Mutex<std::fs::File>>,
    )>,
    composition: Option<(
        &(
            String,
            Revision,
            Vec<MediaSource>,
            Vec<DependencyVersion>,
            std::collections::BTreeMap<u128, (Vec<Overlay>, Vec<(Region, [u8; 3])>)>,
        ),
        &[DependencyVersion],
        &[(
            SourceId,
            Digest,
            &std::sync::Arc<std::sync::Mutex<std::fs::File>>,
            &creator_ipc::Request<creator_ipc::render::RenderRequest>,
            &creator_ipc::render::VideoResult,
        )],
    )>,
    pool: &mut [std::sync::Arc<(
        Option<creator_ipc::render::VideoResult>,
        Option<creator_ipc::render::AudioResult>,
    )>],
) -> Result<(), creator_ipc::Fault> {
    use creator_core::cc_026::rescale_media_ticks;
    use creator_ipc::{
        Fault, Request, WorkerKind as Service,
        render::{AlphaMode, AudioResult, ColorTags, PixelFormat, RenderRequest, VideoResult},
    };
    use sha2::{Digest as _, Sha256};
    use std::{
        env,
        io::{Read, Seek},
        process::{Command, Stdio},
        sync::{Arc, Mutex, TryLockError, Weak, atomic::Ordering},
        thread,
        time::Instant,
    };

    let envelope = work.envelope();
    let RenderGrants { source, original, audio: audio_grants, delivery } = grant.into();
    let started = Instant::now();
    let budget = request
        .deadline
        .duration_since(SystemTime::now())
        .unwrap_or_default();
    let running = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Fault::Cancelled)
        } else if started.elapsed() >= budget || SystemTime::now() >= request.deadline {
            Err(Fault::DeadlineExceeded)
        } else {
            Ok(())
        }
    };
    // CC-38.01. Only the owning scheduler can resolve these IDs. A matching
    // worker generation alone cannot authorize a new seek or a new layout.
    let current = |active: &Request<RenderRequest>| {
        let (message, _) = work.begin(active.envelope)?;
        let other = &active.payload;
        if message.project_digest != other.project_digest
            || message.sequence_id != other.sequence_id
            || message.layout_id != other.layout_id
            || message.output_profile != other.output_profile
            || message.source_policy != other.source_policy
            || message.quality != other.quality
            || message.ticks_per_second != other.ticks_per_second
            || message.start_tick != other.start_tick
            || message.end_tick != other.end_tick
            || message.seek_generation != other.seek_generation
        {
            return Err(Fault::StaleRequest);
        }
        running()
    };
    let checkpoint = || loop {
        running()?;
        match live.try_read() {
            Ok(active) => return current(&active),
            Err(TryLockError::Poisoned(_)) => return Err(Fault::StaleRequest),
            Err(TryLockError::WouldBlock) => {
                work.begin(envelope)?;
                thread::sleep(Duration::from_millis(1));
            }
        }
    };

    // CC-38.01–06 / CC-40.04 / CC-45.02. Cache only uncomposited
    // inputs. A generation owns a short queue of complete picture / PCM
    // pairs, never a live file, decoder, published slot or editor snapshot.
    // Taking the queue before validation retires it on every early failure.
    use std::collections::VecDeque;
    // CC-38.04. Only a tagged pair is readable. Consumed surfaces
    // rotate to the back as untagged, exclusively owned write buffers.
    type Pair = (Option<(i64, i64)>, Vec<u8>, Vec<f32>);
    use creator_core::time::{PresentationIndex, Source, TimeBase, Timestamp as MediaTime};
    thread_local! {
        static VERIFIED: std::cell::RefCell<Option<(Weak<Mutex<std::fs::File>>, Digest)>> =
            const { std::cell::RefCell::new(None) };
        // CC-43.03–04. Neither cache pins a file or a mapping. The
        // original identity survives switches to the derivative and back.
        static INSET: std::cell::RefCell<Option<(Weak<Mutex<std::fs::File>>, Digest)>> =
            const { std::cell::RefCell::new(None) };
        static DERIVATIVE: std::cell::RefCell<Option<(Weak<Mutex<std::fs::File>>, Digest)>> =
            const { std::cell::RefCell::new(None) };
        static MAPPING: std::cell::RefCell<Option<(Weak<ProxyIndex>, Digest, u32, Rate, i64)>> =
            const { std::cell::RefCell::new(None) };
        static PROXY_PICTURES: std::cell::RefCell<Option<(
            Weak<Mutex<std::fs::File>>, Digest, u32, PresentationIndex, i64, u64, String
        )>> = const { std::cell::RefCell::new(None) };
        static PICTURES: std::cell::RefCell<Option<(
            Weak<Mutex<std::fs::File>>, Digest, u32, PresentationIndex, i64, u64, String
        )>> = const { std::cell::RefCell::new(None) };
        static AHEAD: std::cell::RefCell<Option<(
            Weak<Mutex<std::fs::File>>, Digest, i64, VecDeque<Pair>
        )>> = const { std::cell::RefCell::new(None) };
    }
    let previous = AHEAD.take();
    let mut next_window = None;
    let result = (|| {
        checkpoint()?;
        let (msg, control) = work.begin(envelope)?;
        msg.validate()?;
        if let Some(delivery)=delivery {
            if delivery.owner!=(envelope.project_id,envelope.revision,envelope.job_id,msg.project_digest)
                ||msg.quality!=creator_ipc::render::Quality::Delivery
                ||msg.source_policy!=creator_ipc::render::SourcePolicy::Original||proxy.is_some(){return Err(Fault::StaleRequest);}
        }
        if request.version != envelope.protocol {
            return Err(Fault::ProtocolMismatch);
        }
        if !matches!(request.worker, WorkerKind::Render) || envelope.worker != Service::Render {
            return Err(Fault::WrongWorker);
        }
        if !matches!(request.stage, Stage::Decode | Stage::Compose | Stage::Mix) {
            return Err(Fault::Unsupported);
        }
        if request.generation != envelope.worker_generation
            || request.job.project_id != envelope.project_id.to_string()
            || request.job.job_id != envelope.job_id.to_string()
            || request.job.revision != plan.revision
            || envelope.revision != plan.revision.0
            || ctx.project != Some(envelope.project_id)
            || ctx.revision != Some(envelope.revision)
            || ctx.job != Some(envelope.job_id)
        {
            return Err(Fault::StaleRequest);
        }

        // CC-39.01, .07. Resolve assets by identity, independent of a
        // filename after relink. A changed profile or missing effect pin
        // must not silently alter a frozen revision.
        let (local, images, inventory) = if request.stage == Stage::Compose
            && (composition.is_some()
                || !plan.clips.is_empty()
                || !plan.graphics.is_empty()
                || !plan.layout.layers.is_empty())
        {
            let ((project, revision, assets, pins, local), resolved, images) =
                composition.ok_or(Fault::MissingGrant)?;
            if project != &request.job.project_id || *revision != plan.revision {
                return Err(Fault::StaleRequest);
            }
            if pins.as_slice() != resolved {
                return Err(Fault::Unsupported);
            }
            let i = assets
                .binary_search_by_key(&source.id.0, |m| m.id.0)
                .map_err(|_| Fault::MissingGrant)?;
            let saved = &assets[i];
            if saved.original.sha256 != source.original.sha256
                || saved.original.bytes != source.original.bytes
                || saved.streams != source.streams
                || saved.metadata != source.metadata
            {
                return Err(Fault::MissingGrant);
            }
            (Some(local), images, assets.as_slice())
        } else {
            if composition.is_some() {
                return Err(Fault::InvalidInput);
            }
            (None, &[][..], &[][..])
        };

        // CC-38.04. Count retained surfaces against the byte reservation.
        // The producer may write only a uniquely held slot. A full pool
        // applies backpressure, never steals an in-flight picture.
        let mut free = None;
        let mut slots_in_use = 0usize;
        let mut remaining = request.demand.ram_bytes;
        for (i, slot) in pool.iter_mut().enumerate() {
            if let Some(owned) = Arc::get_mut(slot) {
                if free.is_none() {
                    free = Some(i);
                } else {
                    // CC-38.04, .06 / CC-45.02. A released picture must
                    // not prevent a smaller lease from ever recovering.
                    // Keep one producer slot and release the other bytes
                    // before sizing the bounded read-ahead window.
                    *owned = (None, None);
                }
                continue;
            }
            if slot.0.is_some() || slot.1.is_some() {
                slots_in_use += 1;
            }
            if let Some(frame) = &slot.0 {
                remaining = remaining
                    .checked_sub(frame.pixels.len() as u64)
                    .ok_or(Fault::QueueFull)?;
            }
            if let Some(block) = &slot.1 {
                remaining = remaining
                    .checked_sub(std::mem::size_of_val(&*block.samples) as u64)
                    .ok_or(Fault::QueueFull)?;
            }
        }
        // CC-38.02, .04 / CC-39.05. A secondary image has its own
        // source grant but must be in this exact render lease and interval.
        // Only the supervisor supplies these already-decoded read fences.
        for (index, (asset, digest, _, origin, image)) in images.iter().enumerate() {
            checkpoint()?;
            let i = inventory
                .binary_search_by_key(&asset.0, |m| m.id.0)
                .map_err(|_| Fault::MissingGrant)?;
            if inventory[i].original.sha256 != *digest || *asset == source.id {
                return Err(Fault::MissingGrant);
            }
            if images[..index].iter().any(|g| g.0 == *asset) {
                return Err(Fault::InvalidInput);
            }
            origin.envelope.validate_against(envelope)?;
            let p = &origin.payload;
            if p.project_digest != msg.project_digest
                || p.sequence_id != msg.sequence_id
                || p.output_profile != msg.output_profile
                || p.layout_id != msg.layout_id
                || p.quality != msg.quality
                || p.source_policy != msg.source_policy
                || p.seek_generation != msg.seek_generation
                || p.ticks_per_second != msg.ticks_per_second
                || p.start_tick != msg.start_tick
                || p.end_tick != msg.end_tick
            {
                return Err(Fault::StaleRequest);
            }
            image.validate(p)?;
            if image.pts != msg.start_tick
                || image.pts.checked_add(i64::from(image.duration_ticks.get()))
                    != Some(msg.end_tick)
            {
                return Err(Fault::InvalidInput);
            }
            if !matches!(image.pixel_format, PixelFormat::Rgba8)
                || image.color.matrix != 0
                || !image.color.full_range
            {
                return Err(Fault::Unsupported);
            }
            if !pool
                .iter()
                .any(|slot| slot.0.as_ref().is_some_and(|v| std::ptr::eq(v, *image)))
            {
                remaining = remaining
                    .checked_sub(image.pixels.len() as u64)
                    .ok_or(Fault::QueueFull)?;
            }
        }
        let index = free.ok_or(Fault::QueueFull)?;
        if request.demand.threads == 0 {
            return Err(Fault::QueueFull);
        }

        // Resolve one authorized producer, keeping source PTS separate
        // from sequence ticks. Selection and sampling use exact clocks.
        let hz = |numerator| Rate {
            numerator,
            denominator: NonZeroU32::MIN,
        };
        let clock = hz(msg.ticks_per_second);
        let ticks = |at: Timestamp, rate, mode| {
            rescale_media_ticks(ctx, at, rate, mode)
                .map(|v| v.ticks)
                .map_err(|e| match e {
                    Failure::Cancelled(_) => Fault::Cancelled,
                    _ => Fault::InvalidInput,
                })
        };
        let inside = |span: TimeSpan| -> Result<bool, Fault> {
            let a = ticks(span.start, clock, Rounding::Ceiling)?;
            let b = ticks(span.end_exclusive, clock, Rounding::Ceiling)?;
            if ticks(span.start, clock, Rounding::Floor)? >= msg.end_tick || b <= msg.start_tick {
                return Ok(false);
            }
            if a > msg.start_tick
                || ticks(span.end_exclusive, clock, Rounding::Floor)? < msg.end_tick
            {
                return Err(Fault::InvalidInput);
            }
            Ok(true)
        };
        let stream = |id| {
            let mut found = source.streams.iter().filter(|s| s.index == id);
            let descriptor = found.next().ok_or(Fault::MissingGrant)?;
            if found.next().is_some() {
                return Err(Fault::InvalidInput);
            }
            Ok(descriptor)
        };
        // CC-26.01, .03–04. Keep a cut on its exact source grid even when
        // its offset is a fraction of a request tick (e.g. 30000/1001 video
        // and a 48 kHz transport). Only the two output sinks round.
        let at = |ticks| Timestamp { ticks, rate: clock };
        let common_clock = |times: &[Timestamp]| {
            let mut rate = msg.ticks_per_second.get();
            for time in times {
                let normalized = creator_core::time::Rate::new(
                    time.rate.numerator.get(),
                    time.rate.denominator.get(),
                )
                .map_err(|_| Fault::InvalidInput)?;
                let n = normalized.parts().0;
                let (mut a, mut b) = (rate, n);
                while b != 0 {
                    (a, b) = (b, a % b);
                }
                rate = (rate / a).checked_mul(n).ok_or(Fault::InvalidInput)?;
            }
            Ok(hz(NonZeroU32::new(rate).ok_or(Fault::InvalidInput)?))
        };
        let mut source_clock = clock;
        let mut picture = None;
        let mut picture_start = None;
        let mut occurrence = 0_u128;
        let mut limit = i64::MAX;
        let mut offset = 0;
        // CC-27.02–05 / CC-38.01. CC-39 indexes each immutable
        // source-stream lane. Skip ended occurrences with an integer
        // comparison, including the left side of an exact shared cut.
        let mut lanes = plan.clips.as_slice();
        if request.stage != Stage::Compose {
            let start = lanes.partition_point(|clip| clip.source.0 < source.id.0);
            lanes = &lanes[start..];
            lanes = &lanes[..lanes.partition_point(|clip| clip.source == source.id)];
        }
        while let Some(first_clip) = lanes.first() {
            checkpoint()?;
            let n = lanes.partition_point(|clip| {
                clip.source == first_clip.source && clip.stream == first_clip.stream
            });
            if n == 0 {
                return Err(Fault::InvalidInput);
            }
            let (lane, tail) = lanes.split_at(n);
            lanes = tail;
            let at = lane.partition_point(|clip| {
                let end = clip.sequence.end_exclusive;
                i128::from(end.ticks)
                    * i128::from(end.rate.denominator.get())
                    * i128::from(clock.numerator.get())
                    <= i128::from(msg.start_tick) * i128::from(end.rate.numerator.get())
            });
            let Some(clip) = lane.get(at) else { continue };
            if !inside(clip.sequence)? {
                continue;
            }
            if clip.source != source.id {
                // Never substitute a raw camera tap for an occurrence
                // that still requires its own protection or graphics.
                if local.is_some_and(|map| map.contains_key(&clip.id.0)) {
                    return Err(Fault::Unsupported);
                }
                // A separately decoded camera occupies a frame overlay.
                // An unrelated second clip cannot disappear from delivery.
                if request.stage == Stage::Compose
                    && images.iter().any(|g| g.0 == clip.source)
                    && plan.graphics.iter().chain(&plan.layout.layers).any(|item| {
                        item.source == Some(clip.source)
                            && matches!(inside(item.placement.range), Ok(true))
                    })
                {
                    continue;
                }
                return Err(Fault::MissingGrant);
            }
            if picture.is_some() {
                return Err(Fault::Unsupported);
            }
            let base = stream(clip.stream)?.time_base;
            let mut from = clip.original.start;
            let mut to = clip.original.end_exclusive;
            let mut span = clip.sequence;
            if let Ok(i) = plan.maps.binary_search_by_key(&clip.id.0, |m| m.clip.0) {
                let map = &plan.maps[i];
                let mut found = false;
                for segment in &map.segments {
                    if inside(segment.sequence)? {
                        if found || !segment.knots.is_empty() {
                            return Err(Fault::Unsupported);
                        }
                        (from, to, span) = (segment.from, segment.to, segment.sequence);
                        found = true;
                    }
                }
                if !found {
                    return Err(Fault::InvalidInput);
                }
            }
            source_clock = common_clock(&[from, to, span.start, span.end_exclusive])?;
            let first = ticks(from, source_clock, Rounding::ExactOnly)?;
            let last = ticks(to, source_clock, Rounding::ExactOnly)?;
            let a = ticks(span.start, source_clock, Rounding::ExactOnly)?;
            let b = ticks(span.end_exclusive, source_clock, Rounding::ExactOnly)?;
            if i128::from(last) - i128::from(first) != i128::from(b) - i128::from(a) {
                return Err(Fault::Unsupported);
            }
            if first < ticks(clip.original.start, source_clock, Rounding::Ceiling)?
                || last > ticks(clip.original.end_exclusive, source_clock, Rounding::Floor)?
            {
                return Err(Fault::InvalidInput);
            }
            offset = first.checked_sub(a).ok_or(Fault::InvalidInput)?;
            occurrence = clip.id.0;
            limit = ticks(span.end_exclusive, clock, Rounding::Floor)?;
            picture = Some((clip.stream, base));
            picture_start = Some(span.start);
        }
        // CC-38.03 / CC-41.01–05. Decode is the unprocessed source tap.
        // Compose and Mix use the same sample path. A lane is never
        // resolved through the untrusted pathname in a document.
        let mixing = request.stage != Stage::Decode;
        if mixing && plan.mix.delay_samples != 0 {
            return Err(Fault::Unsupported);
        }
        let mut sound = None;
        let mut routes = 0usize;
        let mut enabled = 0usize;
        let mut voice = None;
        let mut music = false;
        let mut voice_count = 0;
        for (role, track) in plan.mix.tracks.iter().enumerate() {
            checkpoint()?;
            if !mixing && track.source != source.id {
                continue;
            }
            if !inside(track.scope)? {
                continue;
            }
            if track.source != source.id {
                if track.muted {
                    continue;
                }
                let mut choices = audio_grants.iter().filter(|(media, _)| media.id == track.source);
                let (media, _) = choices.next().ok_or(Fault::MissingGrant)?;
                if choices.next().is_some() || !media.streams.iter().any(|stream| stream.index == track.stream) {
                    return Err(Fault::MissingGrant);
                }
            } else {
                stream(track.stream)?;
            }
            if !mixing && sound.is_some() {
                return Err(Fault::Unsupported);
            }
            routes += 1;
            if !track.muted {
                enabled += 1;
                // A muted first lane cannot select the demux position of
                // an enabled mix or force us to decode a silent stream.
                if mixing && enabled == 1 {
                    sound = Some((track.stream, role as u128));
                }
                match &track.role {
                    AudioRole::Voice => {
                        voice = Some(role);
                        voice_count += 1;
                    }
                    AudioRole::Music => music = true,
                    _ => {}
                }
            }
            limit = limit.min(ticks(track.scope.end_exclusive, clock, Rounding::Floor)?);
            sound.get_or_insert((track.stream, role as u128));
        }
        // Never select a sidechain by level or by the first matching
        // stream. Only a single enabled narration bus is unambiguous.
        let duck = mixing && music && voice_count == 1;
        if mixing && music && voice_count > 1 {
            return Err(Fault::Unsupported);
        }
        if duck {
            let index = voice.ok_or(Fault::InvalidInput)?;
            sound = Some((plan.mix.tracks[index].stream, index as u128));
        }
        // The supervisor selects the narration/first active route as the
        // primary audio grant. Companion routes retain independent cursors.
        if sound.is_some_and(|(_, role)| plan.mix.tracks[role as usize].source != source.id) {
            return Err(Fault::MissingGrant);
        }
        let mapped_picture = picture.is_some();
        if !mapped_picture && let Some((_, role)) = sound {
            let track = &plan.mix.tracks[role as usize];
            source_clock = common_clock(&[track.scope.start])?;
            offset = ticks(track.scope.start, source_clock, Rounding::ExactOnly)?
                .checked_neg()
                .ok_or(Fault::InvalidInput)?;
        }
        if request.stage == Stage::Mix {
            picture = None;
        }
        if picture.is_none() && sound.is_none() {
            return Err(Fault::MissingGrant);
        }
        let source_time = |t| -> Result<Timestamp, Fault> {
            let value = ticks(at(t), source_clock, Rounding::ExactOnly)?;
            Ok(Timestamp {
                ticks: value.checked_add(offset).ok_or(Fault::InvalidInput)?,
                rate: source_clock,
            })
        };
        let first = source_time(msg.start_tick)?;
        let last = source_time(msg.end_tick)?;
        // CC-43.03–06. Resolve on the native source grid, before
        // converting to the derivative's dense ordinal clock. In particular
        // the last occurrence owns a tied PTS. A request may not straddle
        // an image boundary even when the proxy uses constant spacing.
        let preview = msg.quality == creator_ipc::render::Quality::Preview;
        let delivery_batch=delivery.is_some()&&picture.is_some()&&sound.is_none();
        // CC-39.04 / CC-43.04. An unprotected derivative may have
        // sampled a private pixel into an adjacent one while scaling.
        // Fall back to the granted original before masking these frames.
        let mut protected = false;
        if let Some((_, masks)) = local.and_then(|map| map.get(&occurrence)) {
            for (region, _) in masks {
                checkpoint()?;
                let span = region.range;
                if ticks(span.start, clock, Rounding::Floor)? < msg.end_tick
                    && ticks(span.end_exclusive, clock, Rounding::Ceiling)? > msg.start_tick
                {
                    protected = true;
                    break;
                }
            }
        }
        let proxy = proxy.filter(|_| {
            !protected
                && preview
                && msg.source_policy == creator_ipc::render::SourcePolicy::ProxyAllowed
                && picture.is_some()
        });
        let mut video = if let Some((id, base)) = picture {
            let meta = source.metadata.as_ref().ok_or(Fault::InvalidInput)?;
            let width = NonZeroU32::new(meta.width).ok_or(Fault::InvalidInput)?;
            let height = NonZeroU32::new(meta.height).ok_or(Fault::InvalidInput)?;
            let duration = msg
                .end_tick
                .checked_sub(msg.start_tick)
                .and_then(|v| u32::try_from(v).ok())
                .and_then(NonZeroU32::new)
                .ok_or(Fault::InvalidInput)?;
            let stride = (meta.width as usize)
                .checked_mul(4)
                .ok_or(Fault::InvalidInput)?;
            let size = stride
                .checked_mul(meta.height as usize)
                .ok_or(Fault::InvalidInput)?;
            if proxy.is_none() || request.stage == Stage::Compose {
                remaining = remaining.checked_sub(size as u64).ok_or(Fault::QueueFull)?;
            }
            let pts = ticks(first, base, Rounding::Floor)?;
            let end = ticks(last, base, Rounding::Ceiling)?;
            let (id, base, pts, end) = if let Some((index, _)) = proxy {
                if index.source != source.id || index.timestamps.is_empty() {
                    return Err(Fault::MissingGrant);
                }
                let mapping = Arc::downgrade(index);
                let known = MAPPING.with_borrow(|prior| {
                    prior.as_ref().and_then(|(old, sha, stream, rate, end)| {
                        (old.ptr_eq(&mapping)
                            && *sha == source.original.sha256
                            && *stream == id
                            && *rate == base)
                            .then_some(*end)
                    })
                });
                let source_end = if let Some(end) = known {
                    end
                } else {
                    // Validate the issuing stream and complete ordinal map
                    // once per immutable grant, never trust project paths.
                    use std::fmt::Write as _;
                    let mut prefix = String::from("cc43-");
                    for b in source.original.sha256 {
                        write!(prefix, "{b:02x}").map_err(|_| Fault::InvalidInput)?;
                    }
                    write!(prefix, "-{id}-").map_err(|_| Fault::InvalidInput)?;
                    let (key, expected) = index
                        .proxy
                        .path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .and_then(|n| n.strip_prefix(&prefix))
                        .and_then(|n| n.strip_suffix(".mov"))
                        .and_then(|n| n.split_once('-'))
                        .ok_or(Fault::MissingGrant)?;
                    if key.len() != 64 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
                        return Err(Fault::MissingGrant);
                    }
                    let (bound, expected) = expected.split_once('-').ok_or(Fault::InvalidInput)?;
                    let bound =
                        u64::from_str_radix(bound, 16).map_err(|_| Fault::InvalidInput)? as i64;
                    let mut hash = Sha256::new();
                    hash.update(bound.to_le_bytes());
                    let proxy_rate = index.timestamps[0].0.rate;
                    let mut previous = None;
                    for (i, &(derivative, native)) in index.timestamps.iter().enumerate() {
                        if i.is_multiple_of(2048) {
                            checkpoint()?;
                        }
                        if native.rate != base
                            || derivative.rate != proxy_rate
                            || previous
                                .is_some_and(|(p, n)| derivative.ticks <= p || native.ticks < n)
                        {
                            return Err(Fault::InvalidInput);
                        }
                        for t in [derivative, native] {
                            hash.update(t.ticks.to_le_bytes());
                            hash.update(t.rate.numerator.get().to_le_bytes());
                            hash.update(t.rate.denominator.get().to_le_bytes());
                        }
                        previous = Some((derivative.ticks, native.ticks));
                    }
                    if format!("{:x}", hash.finalize()) != expected {
                        return Err(Fault::InvalidInput);
                    }
                    if index
                        .timestamps
                        .last()
                        .is_none_or(|row| row.1.ticks >= bound)
                    {
                        return Err(Fault::InvalidInput);
                    }
                    MAPPING.set(Some((mapping, source.original.sha256, id, base, bound)));
                    bound
                };
                if end > source_end {
                    return Err(Fault::InvalidInput);
                }
                let next = index
                    .timestamps
                    .partition_point(|(_, time)| time.ticks <= pts);
                let ordinal = next.checked_sub(1).ok_or(Fault::InvalidInput)?;
                if index
                    .timestamps
                    .get(next)
                    .is_some_and(|(_, time)| end > time.ticks)
                {
                    return Err(Fault::InvalidInput);
                }
                let target = index.timestamps[ordinal].0;
                (
                    0,
                    target.rate,
                    target.ticks,
                    target.ticks.checked_add(1).ok_or(Fault::InvalidInput)?,
                )
            } else {
                (id, base, pts, end)
            };
            Some((id, base, pts, end, width, height, duration, stride, size))
        } else {
            None
        };
        let rate = plan.mix.sample_rate;
        let audio = if let Some((id, role)) = sound {
            let sample = |time| ticks(time, hz(rate), Rounding::Ceiling);
            let start = sample(first)?;
            let end = sample(last)?;
            let position = sample(at(msg.start_tick))?;
            let frames = end.checked_sub(start).ok_or(Fault::InvalidInput)?;
            if frames <= 0 || position.checked_add(frames) != Some(sample(at(msg.end_tick))?) {
                return Err(Fault::InvalidInput);
            }
            let count = usize::try_from(frames)
                .ok()
                .and_then(|n| n.checked_mul(2))
                .ok_or(Fault::InvalidInput)?;
            remaining = remaining
                .checked_sub(count.checked_mul(4).ok_or(Fault::InvalidInput)? as u64)
                .ok_or(Fault::QueueFull)?;
            Some((id, role, start, end, position, count))
        } else {
            None
        };

        // CC-41.03–05. Reserve the stereo summing scratch once for all
        // additional routes. The finite narration history makes seeks and
        // consecutive playback agree without delaying output by a block.
        let attack = (u64::from(rate.get()) * 12).div_ceil(1000) as usize;
        let release = (u64::from(rate.get()) * 300).div_ceil(1000) as usize;
        let mut lead = 0usize;
        let mut scratch_len = 0;
        if let Some((_, role, start, _, position, count)) = audio
            && enabled > 1
        {
            if duck {
                let mut first_key = ticks(
                    plan.mix.tracks[role as usize].scope.start,
                    hz(rate),
                    Rounding::Ceiling,
                )?;
                // CC-41.04. Pre-roll must not react to narration trimmed
                // away before this occurrence or source-map segment.
                if let Some(edge) = picture_start {
                    first_key = first_key.max(ticks(edge, hz(rate), Rounding::Ceiling)?);
                }
                let history = position.saturating_sub(first_key).min(start).max(0);
                lead = (attack + release).min(usize::try_from(history).unwrap_or(usize::MAX));
            }
            scratch_len = count.checked_add(2 * lead).ok_or(Fault::QueueFull)?;
            let total = scratch_len
                .checked_add(if duck { count / 2 } else { 0 })
                .and_then(|n| n.checked_mul(std::mem::size_of::<f32>()))
                .ok_or(Fault::QueueFull)?;
            remaining = remaining
                .checked_sub(total as u64)
                .ok_or(Fault::QueueFull)?;
        }

        // CC-38.05–07. Never resolve an asset path in a render request.
        // A copied file descriptor shares its cursor. Hash and rewind the
        // granted file here, then lend it to one native process at a time.
        let (handle, record) = if let Some((index, derivative)) = proxy {
            (derivative, &index.proxy)
        } else {
            (original.ok_or(Fault::MissingGrant)?, &source.original)
        };
        let lock_error = |err| match err {
            TryLockError::WouldBlock => Fault::QueueFull,
            TryLockError::Poisoned(_) => Fault::MissingGrant,
        };
        let mut file = handle.try_lock().map_err(lock_error)?;
        // Reuse verification for a live preview grant or raw pictures in
        // an explicitly owned delivery batch. Keep only weak references.
        // Replacement, generation, revision and metadata changes miss.
        // Ordinary Delivery calls hash every request; batch owners hash
        // before each new decode batch and again before publication.
        let identity = |m: &std::fs::Metadata, record: &FileRecord| -> Result<Digest, Fault> {
            if !m.is_file() || m.len() != record.bytes || m.len() == 0 {
                return Err(Fault::MissingGrant);
            }
            let mut key = Sha256::new();
            key.update(envelope.project_id.to_le_bytes());
            key.update(envelope.revision.to_le_bytes());
            key.update(envelope.worker_generation.to_le_bytes());
            key.update(msg.project_digest);
            if delivery.is_some(){key.update(envelope.job_id.to_le_bytes());key.update(envelope.lease_id.to_le_bytes());}
            key.update(source.id.0);
            key.update(source.original.sha256);
            key.update(record.sha256);
            key.update(m.len().to_le_bytes());
            let modified = m.modified().map_err(|_| Fault::MissingGrant)?;
            let stamp = modified.duration_since(SystemTime::UNIX_EPOCH).map_or_else(
                |e| -(e.duration().as_nanos() as i128),
                |d| d.as_nanos() as i128,
            );
            key.update(stamp.to_le_bytes());
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                // CC-38.01, .06 / CC-39.07. An open descriptor can outlive
                // the last link to an original. Check both before decode
                // and at publication without resolving a project path.
                if msg.quality == creator_ipc::render::Quality::Delivery && m.nlink() == 0 {
                    return Err(Fault::MissingGrant);
                }
                key.update(m.dev().to_le_bytes());
                key.update(m.ino().to_le_bytes());
                key.update(m.ctime().to_le_bytes());
                key.update(m.ctime_nsec().to_le_bytes());
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if m.file_attributes() & 0x400 != 0 {
                    return Err(Fault::MissingGrant);
                }
                key.update(m.creation_time().to_le_bytes());
            }
            Ok(key.finalize().into())
        };
        let reusable_delivery=delivery_batch&&previous.as_ref().is_some_and(|(_,_,_,frames)|frames.iter().any(|pair|pair.0.is_some()));
        let verify = |file: &mut std::fs::File,
                      handle: &Arc<Mutex<std::fs::File>>,
                      record: &FileRecord,
                      cache: &'static std::thread::LocalKey<
            std::cell::RefCell<Option<(Weak<Mutex<std::fs::File>>, Digest)>>,
        >| {
            let before = file.metadata().map_err(|_| Fault::MissingGrant)?;
            let key = identity(&before, record)?;
            let grant_id = Arc::downgrade(handle);
            let verified = (preview || reusable_delivery)
                && cache.with_borrow(|last| {
                    last.as_ref()
                        .is_some_and(|(prior, digest)| grant_id.ptr_eq(prior) && *digest == key)
                });
            if !verified {
                file.rewind().map_err(|_| Fault::MissingGrant)?;
                let mut hash = Sha256::new();
                let mut buffer = [0u8; 64 * 1024];
                let mut left = before.len();
                while left != 0 {
                    checkpoint()?;
                    let n = left.min(buffer.len() as u64) as usize;
                    file.read_exact(&mut buffer[..n])
                        .map_err(|_| Fault::MissingGrant)?;
                    hash.update(&buffer[..n]);
                    left -= n as u64;
                }
                if <[u8; 32]>::from(hash.finalize()) != record.sha256
                    || identity(&file.metadata().map_err(|_| Fault::MissingGrant)?, record)? != key
                {
                    return Err(Fault::MissingGrant);
                }
            }
            if let Some(delivery)=delivery{
                delivery.originals.lock().map_err(|_|Fault::MissingGrant)?.entry((record.sha256,Arc::as_ptr(handle) as usize)).or_insert_with(||(grant_id.clone(),record.clone()));
            }
            Ok((grant_id, key, verified))
        };
        let (grant_id, key, verified) = verify(
            &mut file,
            handle,
            record,
            if proxy.is_some() {
                &DERIVATIVE
            } else {
                &VERIFIED
            },
        )?;
        // CC-39.05, .07. Check each held original against the snapshot.
        // Cache one independent camera grant without pinning the file.
        // Ordinary Delivery checks every inset; the explicit batch guard
        // also registers its originals for final whole-job verification.
        let mut held = Vec::new();
        held.try_reserve_exact(images.len())
            .map_err(|_| Fault::QueueFull)?;
        for (id, _, input, _, _) in images {
            checkpoint()?;
            let i = inventory
                .binary_search_by_key(&id.0, |m| m.id.0)
                .map_err(|_| Fault::MissingGrant)?;
            let record = &inventory[i].original;
            let mut lock = input.try_lock().map_err(lock_error)?;
            let checked = verify(&mut lock, input, record, &INSET)?;
            held.push((lock, record, checked));
        }

        // A proxy has picture data only. Use a separately authenticated
        // cursor for the unmodified original soundtrack. Never race two
        // clones of one seek position or quietly drop an audio role.
        let mut soundtrack = if proxy.is_some() && audio.is_some() {
            let handle = original.ok_or(Fault::MissingGrant)?;
            let mut input = handle.try_lock().map_err(lock_error)?;
            let check = verify(&mut input, handle, &source.original, &VERIFIED)?;
            Some((input, check))
        } else {
            None
        };
        let exe = env::current_exe()
            .map_err(|_| Fault::Unsupported)?
            .with_file_name(format!("ffmpeg{}", env::consts::EXE_SUFFIX));
        #[cfg(target_os = "linux")]
        let exe = if !exe.exists() {
            PathBuf::from("/usr/bin/ffmpeg")
        } else {
            exe
        };
        if !exe.is_file() || exe.is_symlink() {
            return Err(Fault::Unsupported);
        }

        let window_slots = if delivery_batch {15} else if routes > 1 || proxy.is_some() {
            0
        } else {
            pool.len().min(3).saturating_sub(1 + slots_in_use)
        };
        let slot = Arc::get_mut(&mut pool[index]).ok_or(Fault::QueueFull)?;
        // Unpublish old values before the first native write. On failure
        // both owned buffers are dropped, including any partial frame.
        let (old_video, old_audio) = std::mem::take(slot);
        let mut pixels = old_video.map(|v| v.pixels.into_vec()).unwrap_or_default();
        let mut samples = old_audio.map(|a| a.samples.into_vec()).unwrap_or_default();
        if (proxy.is_none() || request.stage == Stage::Compose)
            && pixels.len() != video.map_or(0, |v| v.8)
        {
            pixels = Vec::new();
        }
        if samples.len() != audio.map_or(0, |a| a.5) {
            samples = Vec::new();
        }
        // CC-26.02, .03 / CC-38.01, .04. Packet order is decode order.
        // Build the presentation index from integer timestamps on the granted
        // file, never from nominal FPS, an edit list's filename or UI time.
        // CC-43.04. Keep one weak index per quality so a quality
        // switch need not probe every packet again. Evict the inactive
        // index first when the reservation shrinks or a source closes.
        let (selected_cache, other_cache) = if proxy.is_some() {
            (&PROXY_PICTURES, &PICTURES)
        } else {
            (&PICTURES, &PROXY_PICTURES)
        };
        let cached = selected_cache.take();
        let mut alternate = other_cache.take().filter(|other| {
            video.is_some() && preview && other.0.strong_count() > 0 && other.5 <= remaining / 4
        });
        let mut picture_key = key;
        if let Some((index, _)) = proxy {
            // Independent derivative mappings can share identical pixels.
            let mut hash = Sha256::new();
            hash.update(key);
            hash.update(
                index
                    .proxy
                    .path
                    .file_name()
                    .ok_or(Fault::MissingGrant)?
                    .as_encoded_bytes(),
            );
            picture_key = hash.finalize().into();
        }
        // CC-38.01. Hash both stream identities into the immutable timeline
        // context. A new clip using the same original is a different edit.
        // Job and lease IDs remain per-message and are checked at publication.
        let mut stream_key = Sha256::new();
        stream_key.update(b"CC-38/preview-inputs/1");
        stream_key.update([u8::from(delivery_batch)]);
        stream_key.update(picture_key);
        stream_key.update(msg.sequence_id.to_le_bytes());
        stream_key.update(msg.layout_id.to_le_bytes());
        stream_key.update(msg.output_profile.to_le_bytes());
        stream_key.update(msg.ticks_per_second.get().to_le_bytes());
        stream_key.update(msg.seek_generation.to_le_bytes());
        stream_key.update(occurrence.to_le_bytes());
        stream_key.update(routes.to_le_bytes());
        stream_key.update(offset.to_le_bytes());
        stream_key.update(source_clock.numerator.get().to_le_bytes());
        stream_key.update([
            u8::from(request.stage == Stage::Compose),
            u8::from(msg.source_policy == creator_ipc::render::SourcePolicy::Original),
            u8::from(audio.is_some()),
        ]);
        if let Some((id, role, ..)) = audio {
            stream_key.update(id.to_le_bytes());
            stream_key.update(role.to_le_bytes());
            stream_key.update(rate.get().to_le_bytes());
        }
        if let Some((id, base, _, _, w, h, duration, ..)) = video {
            stream_key.update(id.to_le_bytes());
            for n in [base.numerator, base.denominator, w, h, duration] {
                stream_key.update(n.get().to_le_bytes());
            }
        }
        let stream_key: Digest = stream_key.finalize().into();
        let mut pending = previous
            .filter(|(owner, digest, tick, _)| {
                verified
                    && grant_id.ptr_eq(owner)
                    && *digest == stream_key
                    && (delivery_batch||*tick == msg.start_tick)
            })
            .map(|(_, _, _, q)| q);
        let sequential = pending.is_some();
        let mut ahead = pending.take().unwrap_or_default();
        let mut ready = false;

        let mut pcm_end = audio.map_or(0, |a| a.3);
        let mut picture_end = None;
        let resolved = if let Some((id, base, query, out, ..)) = video {
            let time_base = TimeBase::new(base.denominator.get(), base.numerator.get())
                .map_err(|_| Fault::InvalidInput)?;
            let cached = cached.filter(|(owner, identity, stream, ..)| {
                owner.ptr_eq(&grant_id) && *identity == picture_key && *stream == id
            });
            let entry = if let Some(saved) = cached {
                saved
            } else {
                let probe = env::current_exe()
                    .map_err(|_| Fault::Unsupported)?
                    .with_file_name(format!("ffprobe{}", env::consts::EXE_SUFFIX));
                #[cfg(target_os = "linux")]
                let probe = if !probe.exists() {
                    PathBuf::from("/usr/bin/ffprobe")
                } else {
                    probe
                };
                if !probe.is_file() || probe.is_symlink() {
                    return Err(Fault::Unsupported);
                }
                file.rewind().map_err(|_| Fault::MissingGrant)?;
                let mut command = Command::new(probe);
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    command.creation_flags(0x0800_0000);
                }
                let mut child = command
                    .stdin(Stdio::from(file.try_clone().map_err(|_| Fault::MissingGrant)?))
                    .stdout(Stdio::piped()).stderr(Stdio::null()).env_remove("FFREPORT")
                    .args(["-v","error","-threads","1","-protocol_whitelist","fd",
                        "-format_whitelist",creator_probe::DEMUXERS,
                        "-select_streams"])
                    .arg(id.to_string())
                    .args(["-show_entries",
                        "packet=pts,duration,flags:stream=codec_type,width,height,time_base,start_pts,duration_ts,pix_fmt,color_range,color_space,color_transfer,color_primaries:packet_side_data=:stream_side_data=",
                        "-of","compact=p=1:nk=0","fd:"])
                    .spawn().map_err(|_| Fault::Unsupported)?;
                drop(command);
                // Read incrementally. The reader owns the pipe while the
                // executor observes cancellation, supersession and deadline.
                let (mut points, end, bytes, properties) = thread::scope(|scope| {
                    let capacity = usize::try_from(remaining / 8).unwrap_or(usize::MAX);
                    let reader = child.stdout.take().and_then(|pipe| {
                        thread::Builder::new()
                            .spawn_scoped(scope, move || {
                                use std::io::{BufRead, BufReader};
                                let mut input = BufReader::new(pipe);
                                let mut line = String::new();
                                let mut points = Vec::<i64>::new();
                                let mut stream = None;
                                let mut final_packet = None;
                                loop {
                                    line.clear();
                                    // Only numeric packet fields and fixed codec
                                    // enums are requested. No tags or side data.
                                    let read = input
                                        .by_ref()
                                        .take(4096)
                                        .read_line(&mut line)
                                        .map_err(|_| Fault::InvalidInput)?;
                                    if read == 0 {
                                        break;
                                    }
                                    if !line.ends_with('\n') {
                                        return Err(Fault::InvalidInput);
                                    }
                                    let row = line.trim_end();
                                    let field = |name: &str| {
                                        row.split('|').find_map(|part| part.strip_prefix(name))
                                    };
                                    if row.starts_with("packet|") {
                                        let flags = field("flags=").ok_or(Fault::InvalidInput)?;
                                        if flags.contains('C') {
                                            return Err(Fault::InvalidInput);
                                        }
                                        if flags.contains('D') {
                                            continue;
                                        }
                                        let pts = field("pts=")
                                            .and_then(|x| x.parse::<i64>().ok())
                                            .ok_or(Fault::InvalidInput)?;
                                        if points.len() == points.capacity() {
                                            let extra = capacity
                                                .saturating_sub(points.len())
                                                .min(points.len().max(256));
                                            if extra == 0 {
                                                return Err(Fault::QueueFull);
                                            }
                                            points
                                                .try_reserve_exact(extra)
                                                .map_err(|_| Fault::QueueFull)?;
                                        }
                                        points.push(pts);
                                        if final_packet.is_none_or(|(p, _)| pts >= p) {
                                            let duration = field("duration=")
                                                .and_then(|x| x.parse::<i64>().ok());
                                            final_packet = Some((pts, duration));
                                        }
                                    } else if row.starts_with("stream|") {
                                        if stream.is_some() || field("codec_type=") != Some("video")
                                        {
                                            return Err(Fault::InvalidInput);
                                        }
                                        let (num, den) = field("time_base=")
                                            .and_then(|v| v.split_once('/'))
                                            .ok_or(Fault::InvalidInput)?;
                                        let actual = TimeBase::new(
                                            num.parse().map_err(|_| Fault::InvalidInput)?,
                                            den.parse().map_err(|_| Fault::InvalidInput)?,
                                        )
                                        .map_err(|_| Fault::InvalidInput)?;
                                        if actual != time_base {
                                            return Err(Fault::InvalidInput);
                                        }
                                        let start =
                                            field("start_pts=").and_then(|x| x.parse::<i64>().ok());
                                        let length = field("duration_ts=")
                                            .and_then(|x| x.parse::<i64>().ok());
                                        let out =
                                            start.zip(length).and_then(|(a, b)| a.checked_add(b));
                                        stream = Some((out, row.to_owned()));
                                    } else if !row.is_empty() {
                                        return Err(Fault::InvalidInput);
                                    }
                                }
                                let (limit, properties) = stream.ok_or(Fault::InvalidInput)?;
                                let (last, duration) = final_packet.ok_or(Fault::InvalidInput)?;
                                // A MOV edit list can report its last PTS as
                                // the duration after tying two timestamps.
                                let end = limit
                                    .filter(|&end| end > last)
                                    .or_else(|| duration.and_then(|n| last.checked_add(n)))
                                    .filter(|&end| end > last)
                                    .ok_or(Fault::InvalidInput)?;
                                let bytes = points.capacity() as u64 * 8;
                                Ok((points, end, bytes, properties))
                            })
                            .ok()
                    });
                    let status = loop {
                        let poll = if reader.is_some() {
                            checkpoint()
                                .and_then(|_| child.try_wait().map_err(|_| Fault::Disconnected))
                        } else {
                            Err(Fault::QueueFull)
                        };
                        match poll {
                            Ok(Some(status)) => break status,
                            Ok(None) => thread::sleep(Duration::from_millis(2)),
                            Err(error) => {
                                let _ = child.kill();
                                let _ = child.wait();
                                if let Some(reader) = reader {
                                    let _ = reader.join();
                                }
                                return Err(error);
                            }
                        }
                    };
                    let data = reader
                        .ok_or(Fault::QueueFull)?
                        .join()
                        .map_err(|_| Fault::Disconnected)?;
                    if matches!(data, Err(Fault::QueueFull)) {
                        return Err(Fault::QueueFull);
                    }
                    if !status.success() {
                        return Err(if status.code().is_none_or(|n| n < 0 || n == 101) {
                            Fault::Disconnected
                        } else {
                            Fault::InvalidInput
                        });
                    }
                    data
                })?;
                checkpoint()?;
                // Equal PTS retain all ordinal slots. Sort only timestamps,
                // in place, including pictures decoded out of order.
                points.sort_unstable();
                let index =
                    PresentationIndex::new(time_base, points).map_err(|_| Fault::InvalidInput)?;
                checkpoint()?;
                if identity(&file.metadata().map_err(|_| Fault::MissingGrant)?, record)? != key {
                    return Err(Fault::MissingGrant);
                }
                // CC-43.02–04. Verify each mapped sample against the
                // actual derivative. The count includes duplicate images.
                if let Some((map, _)) = proxy {
                    if index.timestamp(map.timestamps.len()).is_some() {
                        return Err(Fault::InvalidInput);
                    }
                    for (ordinal, (p, _)) in map.timestamps.iter().enumerate() {
                        if ordinal.is_multiple_of(2048) {
                            checkpoint()?;
                        }
                        if index.timestamp(ordinal).map(|v| v.ticks()) != Some(p.ticks) {
                            return Err(Fault::InvalidInput);
                        }
                    }
                }
                (
                    grant_id.clone(),
                    picture_key,
                    id,
                    index,
                    end,
                    bytes,
                    properties,
                )
            };
            remaining = remaining.checked_sub(entry.5).ok_or(Fault::QueueFull)?;
            if proxy.is_some() && request.stage == Stage::Decode {
                // Return the derivative's native raster for cheap inspection.
                // Composition keeps authored coordinates and output dimensions.
                let dimension = |name| {
                    entry
                        .6
                        .split('|')
                        .find_map(|f| f.strip_prefix(name))
                        .and_then(|s| s.parse::<NonZeroU32>().ok())
                        .ok_or(Fault::InvalidInput)
                };
                let w = dimension("width=")?;
                let h = dimension("height=")?;
                let v = video.as_mut().ok_or(Fault::InvalidInput)?;
                let stride = (w.get() as usize).checked_mul(4).ok_or(Fault::QueueFull)?;
                let size = stride
                    .checked_mul(h.get() as usize)
                    .ok_or(Fault::QueueFull)?;
                remaining = remaining.checked_sub(size as u64).ok_or(Fault::QueueFull)?;
                (v.4, v.5, v.7, v.8) = (w, h, stride, size);
                if pixels.len() != size {
                    pixels = Vec::new();
                }
            }
            let index = &entry.3;
            let ordinal = index
                .at_or_before(MediaTime::<Source>::new(query, time_base))
                .map_err(|_| Fault::InvalidInput)?
                .ok_or(Fault::InvalidInput)?;
            let selected = index.timestamp(ordinal).ok_or(Fault::InvalidInput)?.ticks();
            // A VFR picture owns the interval to the next distinct PTS,
            // regardless of the nominal packet duration. Never return just
            // its first frame for a request spanning two visible pictures.
            let boundary = index
                .timestamp(ordinal + 1)
                .map_or(entry.4, |time| time.ticks());
            if query >= boundary || out > boundary {
                return Err(Fault::InvalidInput);
            }
            let first_equal = if let Some(prior) = selected.checked_sub(1) {
                index
                    .at_or_before(MediaTime::<Source>::new(prior, time_base))
                    .map_err(|_| Fault::InvalidInput)?
                    .map_or(0, |n| n + 1)
            } else {
                0
            };
            // CC-26.02 / CC-38.02–04. Do not speculate on a random
            // seek. Only contiguous full-frame playback may open a longer
            // window, with no more than three preview surfaces in total.
            // Reconcile by native picture and exact source sample as well
            // as timeline position. Never reorder or round to nominal FPS.
            let (_, _, _, _, _, _, duration, _, size) = video.ok_or(Fault::InvalidInput)?;
            let count = audio.map_or(0, |a| a.5);
            let sample = audio.map_or(0, |a| a.2);
            let pair_bytes = (size as u64)
                .checked_add(count as u64 * 4)
                .ok_or(Fault::QueueFull)?;
            let scratch = if request.stage == Stage::Compose {
                size as u64
            } else {
                0
            };
            if let Some(other) = alternate.take()
                && other.5 <= remaining.saturating_sub(scratch) / 4
            {
                remaining -= other.5;
                other_cache.set(Some(other));
            }
            let available = remaining.saturating_sub(scratch).saturating_sub(if delivery_batch{size as u64}else{0});
            let extra =
                window_slots.min(usize::try_from(available / pair_bytes).unwrap_or(usize::MAX));
            if delivery_batch {
                while ahead.front().is_some_and(|(tag,_,_)|tag.is_none_or(|(at,_)|at<selected)){ahead.pop_front();}
                if let Some((Some((at,_)),image,_))=ahead.front(){
                    if *at==selected&&image.len()==size {
                        if pixels.len()!=size{pixels.try_reserve_exact(size.saturating_sub(pixels.len())).map_err(|_|Fault::QueueFull)?;pixels.resize(size,0);}
                        pixels.copy_from_slice(image);ready=true;
                    }
                }
                if !ready{ahead.clear();}
            } else if let Some((tag, image, pcm)) = ahead.front_mut()
                && let Some((at, start)) = *tag
            {
                if at == selected && start == sample && image.len() == size && pcm.len() == count {
                    // CC-38.04. The pool yielded a unique slot. Neither
                    // buffer can still be held by a consumer. Swap ownership
                    // without copying or zero-filling another RGBA surface.
                    *tag = None;
                    std::mem::swap(&mut pixels, image);
                    std::mem::swap(&mut samples, pcm);
                    if image.len() == size && pcm.len() == count {
                        ahead.rotate_left(1);
                    } else {
                        ahead.pop_front();
                    }
                    ready = true;
                } else {
                    ahead.clear();
                }
            }
            // Reapply both the current slot and byte limits even if this
            // request inherited a larger reservation from the last one.
            ahead.truncate(extra+usize::from(delivery_batch&&ready));
            let mut scheduled = 0;
            let aligned = |t: Timestamp, value: i64| {
                i128::from(t.ticks)
                    * i128::from(t.rate.denominator.get())
                    * i128::from(base.numerator.get())
                    == i128::from(value)
                        * i128::from(base.denominator.get())
                        * i128::from(t.rate.numerator.get())
            };
            if delivery_batch&&!ready&&extra!=0&&first_equal==ordinal {
                let source_limit=ticks(source_time(limit)?,base,Rounding::Ceiling)?;
                let mut prior=selected;
                for n in 1..=extra {
                    checkpoint()?;
                    let Some(next)=index.timestamp(ordinal+n).map(|time|time.ticks())else{break};
                    if next<=prior||next>=source_limit{break;}
                    let mut image=Vec::new();image.try_reserve_exact(size).map_err(|_|Fault::QueueFull)?;image.resize(size,0);
                    ahead.push_back((Some((next,0)),image,Vec::new()));
                    picture_end=Some(next.checked_add(1).ok_or(Fault::InvalidInput)?);prior=next;scheduled+=1;
                }
            } else if !ready
                && sequential
                && extra != 0
                && first_equal == ordinal
                && aligned(first, selected)
                && aligned(last, boundary)
                && (audio.is_none() || request.demand.threads > 1)
            {
                let mut next_pts = boundary;
                let mut next_tick = msg.end_tick;
                for n in 1..=extra {
                    checkpoint()?;
                    let Some(t) = next_tick.checked_add(i64::from(duration.get())) else {
                        break;
                    };
                    if t > limit {
                        break;
                    }
                    let Some(p) = index.timestamp(ordinal + n) else {
                        break;
                    };
                    let edge = index
                        .timestamp(ordinal + n + 1)
                        .map_or(entry.4, |v| v.ticks());
                    let Ok(time) = source_time(t) else { break };
                    if p.ticks() != next_pts || edge <= next_pts || !aligned(time, edge) {
                        break;
                    }
                    let Some(end) = next_pts.checked_add(1) else {
                        break;
                    };
                    let samples_at_end = if audio.is_some() {
                        let Ok(at) = ticks(time, hz(rate), Rounding::Ceiling) else {
                            break;
                        };
                        if at.checked_sub(pcm_end) != i64::try_from(count / 2).ok() {
                            break;
                        }
                        at
                    } else {
                        0
                    };
                    // Any previously composited bytes are scratch only.
                    // The decoder must overwrite both planes completely
                    // and exit cleanly before this window is published.
                    let tag = Some((next_pts, pcm_end));
                    if let Some((prior, image, pcm)) = ahead.get_mut(scheduled) {
                        if prior.is_some() || image.len() != size || pcm.len() != count {
                            break;
                        }
                        *prior = tag;
                    } else {
                        let (mut image, mut pcm) = (Vec::new(), Vec::new());
                        if image.try_reserve_exact(size).is_err()
                            || pcm.try_reserve_exact(count).is_err()
                        {
                            break;
                        }
                        image.resize(size, 0);
                        pcm.resize(count, 0.);
                        ahead.push_back((tag, image, pcm));
                    }
                    scheduled += 1;
                    pcm_end = samples_at_end;
                    picture_end = Some(end);
                    next_pts = edge;
                    next_tick = t;
                }
            }
            if !ready {
                ahead.truncate(scheduled);
            }
            remaining = remaining
                .checked_sub((ahead.len()+usize::from(delivery_batch&&!ready)) as u64 * pair_bytes)
                .ok_or(Fault::QueueFull)?;
            // Every newly decoded delivery batch rechecks the full original.
            // Cached raw pictures reuse only this batch's descriptor identity.
            if delivery_batch&&!ready&&verified {
                VERIFIED.set(None);
                let (_,fresh,_)=verify(&mut file,handle,record,&VERIFIED)?;
                if fresh!=key{return Err(Fault::MissingGrant);}
            }
            let properties = entry.6.clone();
            selected_cache.set(Some(entry));
            Some((selected, ordinal - first_equal, properties))
        } else {
            drop(cached);
            None
        };

        // CC-38.02–05. Each output has one bounded pipe. Fill owned
        // slots directly and require exact lengths and a successful exit.
        // Revalidate PCM on every published block, including cache hits.
        let decode = |file: &mut std::fs::File,
                      parallelism: usize,
                      id: u32,
                      seek_at: Timestamp,
                      args: &[&str],
                      bytes: &mut [u8],
                      extra: &mut VecDeque<Pair>,
                      paired: Option<(u32, i64, i64, &mut [f32])>|
         -> Result<(), Fault> {
            checkpoint()?;
            file.rewind().map_err(|_| Fault::MissingGrant)?;
            let mut command = Command::new(&exe);
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                command.creation_flags(0x0800_0000);
            }
            let threads = parallelism.min(i32::MAX as usize).to_string();
            command
                .stdin(Stdio::from(
                    file.try_clone().map_err(|_| Fault::MissingGrant)?,
                ))
                .stdout(Stdio::piped())
                .stderr(if paired.is_some() {
                    Stdio::piped()
                } else {
                    Stdio::null()
                })
                .env_remove("FFREPORT")
                .env("OMP_NUM_THREADS", &threads)
                .env("OMP_THREAD_LIMIT", &threads)
                .env("OMP_MAX_ACTIVE_LEVELS", "1")
                .env("OMP_WAIT_POLICY", "PASSIVE")
                .args([
                    "-nostdin",
                    "-hide_banner",
                    "-nostats",
                    "-v",
                    if paired.is_some() { "quiet" } else { "error" },
                    "-xerror",
                    "-filter_threads",
                    "1",
                    "-protocol_whitelist",
                    "fd",
                    "-threads",
                    &threads,
                    "-copyts",
                    "-noautorotate",
                ]);
            if paired.is_some() {
                // CC-38.04. The admission splits off one audio decoder
                // slot. Keep the video thread count local to video.
                command.args(["-threads:a", "1"]);
            }
            // CC-38 / CC-84. Detect supported container bytes through the
            // granted fd; playlist/network/resource-opening formats stay excluded.
            command.args(["-format_whitelist",
                creator_probe::DEMUXERS]);
            if let Some((_, _, _, _, width, height, ..)) = video {
                // A separate original soundtrack still probes the original
                // video stream. Its dimensions can exceed the proxy raster.
                let (width, height) = if proxy.is_some() && args.first() == Some(&"-vn") {
                    let meta = source.metadata.as_ref().ok_or(Fault::InvalidInput)?;
                    (meta.width, meta.height)
                } else {
                    (width.get(), height.get())
                };
                command.arg("-max_pixels:v").arg(
                    (u64::from(width)
                        .next_multiple_of(64)
                        .checked_mul(u64::from(height).next_multiple_of(64))
                        .ok_or(Fault::InvalidInput)?)
                    .to_string(),
                );
            }
            // Seek down to the preceding microsecond. The integer PTS
            // filters still determine the exact source boundaries.
            let seek = (i128::from(seek_at.ticks)
                * i128::from(seek_at.rate.denominator.get())
                * 1_000_000)
                .div_euclid(i128::from(seek_at.rate.numerator.get()));
            if seek > 0 {
                let seek = i64::try_from(seek).map_err(|_| Fault::InvalidInput)?;
                command
                    .args(["-seek_timestamp", "1", "-ss"])
                    .arg(format!("{seek}us"));
            }
            command
                .args(["-i", "fd:", "-sn", "-dn", "-map"])
                .arg(format!("0:{id}"))
                .args(["-threads", "1"])
                .args(args)
                .arg("pipe:1");
            // CC-38.02–05. One seekable demuxer owns the authorized
            // cursor. Reserve pipe 2 exclusively for PCM (no banner, stats
            // or diagnostic output). Drain both pipes concurrently so
            // neither producer can block behind the other. Each pipe must
            // return exactly its admitted bytes and a successful EOF.
            if let Some((stream, start, end, _)) = &paired {
                command.args([
                    "-map",
                    &format!("0:{stream}"),
                    "-threads",
                    "1",
                    "-vn",
                    "-af",
                    &format!("aresample={rate},atrim=start_pts={start}:end_pts={end}"),
                    "-ac",
                    "2",
                    "-ar",
                    &rate.to_string(),
                    "-c:a",
                    "pcm_f32le",
                    "-f",
                    "f32le",
                    "pipe:2",
                ]);
            }
            let (images, sounds): (Vec<_>, Vec<_>) = extra
                .iter_mut()
                .map(|(_, image, sound)| (image, sound))
                .unzip();
            let mut child = command.spawn().map_err(|_| Fault::Unsupported)?;
            drop(command);
            thread::scope(|scope| {
                let reader = child.stdout.take().and_then(|mut pipe| {
                    thread::Builder::new()
                        .spawn_scoped(scope, move || {
                            pipe.read_exact(bytes)?;
                            for image in images {
                                pipe.read_exact(image)?;
                            }
                            pipe.read(&mut [0u8; 1])
                        })
                        .ok()
                });
                let two = paired.is_some();
                let sound_reader = paired.and_then(|(_, _, _, samples)| {
                    let mut pipe = child.stderr.take()?;
                    thread::Builder::new()
                        .spawn_scoped(scope, move || {
                            pipe.read_exact(bytemuck::cast_slice_mut(samples))?;
                            for sound in sounds {
                                pipe.read_exact(bytemuck::cast_slice_mut(sound))?;
                            }
                            pipe.read(&mut [0u8; 1])
                        })
                        .ok()
                });
                let status = loop {
                    let poll = if reader.is_none() || (two && sound_reader.is_none()) {
                        Err(Fault::QueueFull)
                    } else {
                        checkpoint().and_then(|_| child.try_wait().map_err(|_| Fault::Disconnected))
                    };
                    match poll {
                        Ok(Some(status)) => break status,
                        Ok(None) => thread::sleep(
                            control
                                .deadline()
                                .saturating_duration_since(Instant::now())
                                .min(Duration::from_millis(2)),
                        ),
                        Err(error) => {
                            let _ = child.kill();
                            let _ = child.wait();
                            if let Some(reader) = reader {
                                let _ = reader.join();
                            }
                            if let Some(reader) = sound_reader {
                                let _ = reader.join();
                            }
                            return Err(error);
                        }
                    }
                };
                let received = reader
                    .ok_or(Fault::QueueFull)?
                    .join()
                    .map_err(|_| Fault::Disconnected)?;
                checkpoint()?;
                if !status.success() {
                    return Err(
                        if status.code().is_none_or(|code| code < 0 || code == 101) {
                            Fault::Disconnected
                        } else {
                            Fault::InvalidInput
                        },
                    );
                }
                let sound_received = match sound_reader {
                    Some(reader) => reader.join().map_err(|_| Fault::Disconnected)?,
                    None => Ok(0),
                };
                if !matches!(received, Ok(0)) || !matches!(sound_received, Ok(0)) {
                    return Err(Fault::InvalidInput);
                }
                Ok(())
            })
        };

        // CC-38.03–05 / CC-41.01–05. A single demuxer owns the cursor.
        // Two aligned audio streams can share a seek and decode into two
        // independently drained pipes. Keep one compute slot for picture
        // composition when that runs alongside the audio worker.
        let slots = request
            .demand
            .threads
            .min(thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get));
        let concurrent_picture = video.is_some() && request.stage == Stage::Compose;
        // A filtered lane must never be satisfied by an unprocessed paired pipe.
        let cleanup = mixing && !plan.mix.trade_show.is_empty();
        let paired_lanes = !cleanup && audio_grants.is_empty() && enabled > 1 && slots >= 2 + usize::from(concurrent_picture);
        let read_audio = |file: &mut std::fs::File,
                          mut samples: Vec<f32>,
                          decoded: bool|
         -> Result<Option<AudioResult>, Fault> {
            let block = if let Some((_, role_id, start, end, first_sample, count)) = audio {
                if samples.is_empty() {
                    samples
                        .try_reserve_exact(count)
                        .map_err(|_| Fault::QueueFull)?;
                    samples.resize(count, 0.0);
                }
                // CC-41.01–03. Both raw and paired paths have the same
                // channel order. Read each additional native stream through
                // the same authorized descriptor, with one reusable block.
                let load_pcm = |file: &mut std::fs::File,
                                lane: &AudioTrack,
                                mapped_edge: Option<Timestamp>,
                                mut pts: Timestamp,
                                low: i64,
                                high: i64,
                                data: &mut [f32],
                                ready: bool,
                                peer: Option<(u32, i64, i64, &mut [f32])>|
                 -> Result<(), Fault> {
                    if !ready {
                        let stream_id = lane.stream;
                        let filter = if cleanup && matches!(lane.role, AudioRole::Voice)
                            && plan.mix.trade_show.get(&lane.source.0) == Some(&stream_id)
                        {
                            // Warm the gate across adjacent blocks. Stay within both
                            // the lane and the mapped occurrence, including any
                            // earlier samples already requested for ducking.
                            let mut edge = ticks(lane.scope.start, hz(rate), Rounding::Ceiling)?;
                            if let Some(mapped) = mapped_edge {
                                edge = edge.max(ticks(mapped, hz(rate), Rounding::Ceiling)?);
                            }
                            let prior = high.saturating_sub(low).saturating_sub((count / 2) as i64);
                            let position = first_sample.saturating_sub(prior.max(0));
                            let history = position.saturating_sub(edge).min(low)
                                .clamp(0, i64::from(rate.get()) / 4);
                            let begin = low.checked_sub(history).ok_or(Fault::InvalidInput)?;
                            let count = high.checked_sub(begin).ok_or(Fault::InvalidInput)?;
                            pts = Timestamp { ticks: begin, rate: hz(rate) };
                            format!(
                                "aresample={rate},atrim=start_pts={begin}:end_pts={high},asetpts=PTS-STARTPTS,aresample=48000,{},aresample={rate},atrim=start_sample={history}:end_sample={count}",
                                crate::cc_041::TRADE_SHOW_FILTER
                            )
                        } else {
                            format!("aresample={rate},atrim=start_pts={low}:end_pts={high}")
                        };
                        let rate_arg = rate.to_string();
                        decode(
                            file,
                            1,
                            stream_id,
                            pts,
                            &[
                                "-vn",
                                "-af",
                                &filter,
                                "-ac",
                                "2",
                                "-ar",
                                &rate_arg,
                                "-c:a",
                                "pcm_f32le",
                                "-f",
                                "f32le",
                            ],
                            bytemuck::cast_slice_mut(data),
                            &mut VecDeque::new(),
                            peer,
                        )?;
                    }
                    #[cfg(target_endian = "big")]
                    for sample in &mut *data {
                        *sample = f32::from_bits(sample.to_bits().swap_bytes());
                    }
                    if mixing && !data.iter().all(|v| v.is_finite()) {
                        return Err(Fault::InvalidInput);
                    }
                    Ok(())
                };

                // CC-41.03 / CC-119.06. GainEnvelope is dB, on the
                // sequence clock. Evaluate absolute samples so a block
                // split cannot stretch a fade. Subtract adjacent integer
                // parts before converting time differences to float.
                let levels = |lane: &AudioTrack,
                              origin: i64,
                              data: &mut [f32]|
                 -> Result<(), Fault> {
                    if lane.muted {
                        data.fill(0.);
                        return Ok(());
                    }
                    let keys = &lane.gain.points;
                    if keys.is_empty() {
                        return Ok(());
                    }
                    let position = |t: Timestamp| {
                        let a = i128::from(t.ticks)
                            * i128::from(t.rate.denominator.get())
                            * i128::from(rate.get());
                        let b = i128::from(t.rate.numerator.get());
                        (a.div_euclid(b), a.rem_euclid(b) as f64 / b as f64)
                    };
                    let reached = |time: Timestamp, frame: i128| {
                        let (whole, part) = position(time);
                        whole < frame || whole == frame && part == 0.
                    };
                    let mut key =
                        keys.partition_point(|&(time, _)| reached(time, i128::from(origin)));
                    let mut index = 0;
                    while index < data.len() / 2 {
                        checkpoint()?;
                        let frame = i128::from(origin) + index as i128;
                        while key < keys.len() && reached(keys[key].0, frame) {
                            key += 1;
                        }
                        let (a, db) = keys[key.saturating_sub(1)];
                        let (b, finish) = keys[key.min(keys.len() - 1)];
                        let (x, xf) = position(a);
                        let (y, yf) = position(b);
                        let end = if key == keys.len() {
                            data.len() / 2
                        } else {
                            let boundary = y + i128::from(yf > 0.) - i128::from(origin);
                            (data.len() / 2)
                                .min(usize::try_from(boundary).map_err(|_| Fault::InvalidInput)?)
                        };
                        if end <= index || !db.is_finite() || !finish.is_finite() {
                            return Err(Fault::InvalidInput);
                        }
                        let span = (y - x) as f64 + (yf - xf);
                        let slope = if db == finish {
                            0.
                        } else if span > 0. {
                            (f64::from(finish) - f64::from(db)) / span
                        } else {
                            return Err(Fault::InvalidInput);
                        };
                        let mut gain = 10_f64.powf(f64::from(db) / 20.) as f32;
                        for pair in data[2 * index..2 * end].chunks_exact_mut(2) {
                            if index.is_multiple_of(2048) {
                                checkpoint()?;
                            }
                            if slope != 0. {
                                let elapsed = (i128::from(origin) + index as i128 - x) as f64 - xf;
                                gain = 10_f64.powf((f64::from(db) + elapsed * slope) / 20.) as f32;
                            }
                            pair[0] *= gain;
                            pair[1] *= gain;
                            if !pair[0].is_finite() || !pair[1].is_finite() {
                                return Err(Fault::InvalidInput);
                            }
                            index += 1;
                        }
                    }
                    Ok(())
                };
                let primary = &plan.mix.tracks[role_id as usize];
                // The validation pass above checked every interval. Keep
                // summation in document order regardless of the pipe that
                // delivered a lane. Only pair matching source positions.
                let mut lanes = plan
                    .mix
                    .tracks
                    .iter()
                    .enumerate()
                    .filter_map(|(ordinal, lane)| {
                        (mixing
                            && ordinal as u128 != role_id
                            && !lane.muted
                            && matches!(inside(lane.scope), Ok(true)))
                        .then_some(lane)
                    })
                    .peekable();
                let mut buffered = if paired_lanes {
                    lanes
                        .peek()
                        .filter(|lane| mapped_picture || lane.scope.start == primary.scope.start)
                        .map(|lane| lane.stream)
                } else {
                    None
                };
                let mut scratch = Vec::new();
                scratch
                    .try_reserve_exact(scratch_len)
                    .map_err(|_| Fault::QueueFull)?;
                scratch.resize(scratch_len, 0f32);
                let mut reduction = Vec::new();
                if duck {
                    reduction
                        .try_reserve_exact(count / 2)
                        .map_err(|_| Fault::QueueFull)?;
                    let begin = start.checked_sub(lead as i64).ok_or(Fault::InvalidInput)?;
                    load_pcm(
                        file,
                        primary,
                        picture_start,
                        Timestamp {
                            ticks: begin,
                            rate: hz(rate),
                        },
                        begin,
                        end,
                        &mut scratch,
                        false,
                        buffered.map(|stream| (stream, start, end, samples.as_mut_slice())),
                    )?;
                    levels(
                        primary,
                        first_sample
                            .checked_sub(lead as i64)
                            .ok_or(Fault::InvalidInput)?,
                        &mut scratch,
                    )?;
                    // CC-41.04. Use the documented baseline threshold,
                    // ratio and attack/release in a causal, linked stereo
                    // detector. Look behind by at most one attack plus
                    // one full release. Music alone consumes this curve.
                    let energy = |i: usize| {
                        let value = scratch[2 * i].abs().max(scratch[2 * i + 1].abs()) as f64;
                        value * value
                    };
                    let mut power = 0_f64;
                    let mut attenuation = 0_f64;
                    for i in 0..scratch.len() / 2 {
                        if i.is_multiple_of(2048) {
                            checkpoint()?;
                        }
                        if i >= attack {
                            power = (power - energy(i - attack)).max(0.);
                        }
                        power += energy(i);
                        let rms = (power / attack as f64).sqrt();
                        let target = if rms > 0.035 {
                            1. - (0.035 / rms).powf(7. / 8.)
                        } else {
                            0.
                        };
                        attenuation = target.max(attenuation - 1. / release as f64);
                        if i >= lead {
                            reduction.push((1. - attenuation) as f32);
                        }
                    }
                    // The detector has consumed the full history. The
                    // second pipe wrote the next raw lane to the output
                    // slot while the first filled the narration buffer.
                    if buffered.is_some() {
                        samples.swap_with_slice(&mut scratch[2 * lead..]);
                    } else {
                        samples.copy_from_slice(&scratch[2 * lead..]);
                    }
                } else if mixing && enabled == 0 {
                    samples.fill(0.);
                } else {
                    load_pcm(
                        file,
                        primary,
                        picture_start,
                        first,
                        start,
                        end,
                        &mut samples,
                        decoded,
                        buffered.map(|stream| (stream, start, end, scratch.as_mut_slice())),
                    )?;
                    if mixing {
                        levels(primary, first_sample, &mut samples)?;
                    }
                }
                if enabled > 1 {
                    let mut block = &mut scratch[2 * lead..];
                    // CC-41.05 / CC-45.02. For longer audio-only mixes,
                    // reuse one extra block for subsequent pairs. Low
                    // memory or a single admitted decoder uses one pipe.
                    let mut second = Vec::new();
                    if video.is_none()
                        && paired_lanes
                        && enabled >= 3 + usize::from(buffered.is_some())
                        && std::mem::size_of_val(block) as u64 <= remaining
                        && second.try_reserve_exact(count).is_ok()
                    {
                        second.resize(count, 0.);
                    }
                    let mut other = second.as_mut_slice();
                    while let Some(lane) = lanes.next() {
                        checkpoint()?;
                        let mut mapped_edge = picture_start;
                        let (low, high, pts) = if lane.source == source.id && (mapped_picture
                            || lane.scope.start == primary.scope.start)
                        {
                            (start, end, first)
                        } else {
                            // CC-41.03 / CC-214.05. A companion original can
                            // have its own trimmed occurrence and source map.
                            // Resolve that lane independently; the primary
                            // original's source offset cannot authorize its PCM.
                            mapped_edge = None;
                            let mut mapping=None;
                            for clip in plan.clips.iter().filter(|clip|clip.source==lane.source) {
                                if !inside(clip.sequence)? {continue;}
                                if mapping.is_some(){return Err(Fault::Unsupported);}
                                let (mut from,mut to,mut span)=(clip.original.start,clip.original.end_exclusive,clip.sequence);
                                if let Ok(index)=plan.maps.binary_search_by_key(&clip.id.0,|map|map.clip.0) {
                                    let mut chosen=None;
                                    for segment in &plan.maps[index].segments {
                                        if inside(segment.sequence)? {
                                            if chosen.is_some()||!segment.knots.is_empty(){return Err(Fault::Unsupported);}
                                            chosen=Some((segment.from,segment.to,segment.sequence));
                                        }
                                    }
                                    (from,to,span)=chosen.ok_or(Fault::InvalidInput)?;
                                }
                                let base=common_clock(&[from,to,span.start,span.end_exclusive,clip.original.start,clip.original.end_exclusive])?;
                                let source_start=ticks(from,base,Rounding::ExactOnly)?;
                                let source_end=ticks(to,base,Rounding::ExactOnly)?;
                                let sequence_start=ticks(span.start,base,Rounding::ExactOnly)?;
                                let sequence_end=ticks(span.end_exclusive,base,Rounding::ExactOnly)?;
                                if i128::from(source_end)-i128::from(source_start)!=i128::from(sequence_end)-i128::from(sequence_start) {
                                    return Err(Fault::Unsupported);
                                }
                                if source_start<ticks(clip.original.start,base,Rounding::ExactOnly)?
                                    ||source_end>ticks(clip.original.end_exclusive,base,Rounding::ExactOnly)? {
                                    return Err(Fault::InvalidInput);
                                }
                                mapped_edge = Some(span.start);
                                mapping=Some((base,source_start.checked_sub(sequence_start).ok_or(Fault::InvalidInput)?));
                            }
                            let (base,offset)=if let Some(mapping)=mapping {mapping}else{
                                let base=common_clock(&[lane.scope.start])?;
                                (base,ticks(lane.scope.start,base,Rounding::ExactOnly)?.checked_neg().ok_or(Fault::InvalidInput)?)
                            };
                            let relative = |t| -> Result<Timestamp, Fault> {
                                Ok(Timestamp {
                                    ticks: ticks(at(t), base, Rounding::ExactOnly)?
                                        .checked_add(offset)
                                        .ok_or(Fault::InvalidInput)?,
                                    rate: base,
                                })
                            };
                            let from = relative(msg.start_tick)?;
                            let low = ticks(from, hz(rate), Rounding::Ceiling)?;
                            let high = ticks(relative(msg.end_tick)?, hz(rate), Rounding::Ceiling)?;
                            if high.checked_sub(low) != Some((count / 2) as i64) {
                                return Err(Fault::InvalidInput);
                            }
                            (low, high, from)
                        };
                        let ready = buffered.take().is_some();
                        let next = if !ready && !other.is_empty() {
                            lanes
                                .peek()
                                .filter(|peer| {
                                    mapped_picture || peer.scope.start == lane.scope.start
                                })
                                .map(|peer| peer.stream)
                        } else {
                            None
                        };
                        if lane.source == source.id {
                            load_pcm(file, lane, mapped_edge, pts, low, high, block, ready,
                                next.map(|stream| (stream, low, high, &mut *other)))?;
                        } else {
                            let (media, input) = audio_grants.iter().find(|(media, _)| media.id == lane.source)
                                .ok_or(Fault::MissingGrant)?;
                            let mut input_file = input.try_lock().map_err(lock_error)?;
                            let (_, digest, _) = verify(&mut input_file, input, &media.original, &INSET)?;
                            load_pcm(&mut input_file, lane, mapped_edge, pts, low, high, block, false, None)?;
                            if identity(&input_file.metadata().map_err(|_| Fault::MissingGrant)?, &media.original)? != digest {
                                return Err(Fault::MissingGrant);
                            }
                        }
                        levels(lane, first_sample, block)?;
                        let sidechain = duck && matches!(lane.role, AudioRole::Music);
                        for (i, (dst, src)) in samples
                            .chunks_exact_mut(2)
                            .zip(block.chunks_exact(2))
                            .enumerate()
                        {
                            if i.is_multiple_of(2048) {
                                checkpoint()?;
                            }
                            let gain = if sidechain { reduction[i] } else { 1. };
                            dst[0] += src[0] * gain;
                            dst[1] += src[1] * gain;
                        }
                        if next.is_some() {
                            std::mem::swap(&mut block, &mut other);
                            buffered = next;
                        }
                    }
                }
                if mixing {
                    // CC-41.03, .05. Apply peak protection once, after all
                    // sends. One linked scale preserves the stereo image.
                    // The raw CC-38 decode tap remains unmastered.
                    for (i, pair) in samples.chunks_exact_mut(2).enumerate() {
                        if i.is_multiple_of(2048) {
                            checkpoint()?;
                        }
                        let peak = pair[0].abs().max(pair[1].abs());
                        if peak > 0.95 {
                            let gain = 0.95 / peak;
                            pair[0] *= gain;
                            pair[1] *= gain;
                        }
                    }
                }
                let role_id = if routes > 1 {
                    plan.mix.tracks.len() as u128
                } else {
                    role_id
                };
                let block = AudioResult {
                    seek_generation: msg.seek_generation,
                    first_sample,
                    sample_rate: rate,
                    channel_layout: Box::new([0, 1]), // AV_CHAN_FRONT_LEFT, AV_CHAN_FRONT_RIGHT
                    role_id,
                    samples: samples.into_boxed_slice(),
                };
                block.validate(msg)?;
                Some(block)
            } else {
                None
            };
            Ok(block)
        };
        let (frame, block) = if let Some((
            id,
            base,
            _,
            _,
            width,
            height,
            duration_ticks,
            stride_bytes,
            size,
        )) = video
        {
            if pixels.is_empty() {
                pixels
                    .try_reserve_exact(size)
                    .map_err(|_| Fault::QueueFull)?;
                pixels.resize(size, 0);
            }
            // CC-26.02 / CC-38.02. Seek to the selected native PTS, not
            // the later scrub point. Some decoders increment duplicate PTS
            // by a tick. Retain the last tied ordinal in presentation order.
            let (pts, tie, properties) = resolved.ok_or(Fault::InvalidInput)?;
            let selection = if tie == 0 {
                let after = picture_end
                    .or_else(|| pts.checked_add(1))
                    .ok_or(Fault::InvalidInput)?;
                format!("trim=start_pts={pts}:end_pts={after}")
            } else {
                format!(
                    "trim=start_pts={pts},trim=start_frame={tie}:end_frame={}",
                    tie + 1
                )
            };
            // CC-38.02 / CC-39.03. The profile's CPU surface carries
            // straight RGBA8. Resolve only whitelisted color fields. Never
            // interpolate media-provided text into a filter expression.
            let property = |name: &str| {
                properties
                    .split('|')
                    .find_map(|p| p.strip_prefix(name))
                    .unwrap_or("unknown")
            };
            let resize = if property("width=").parse::<u32>().ok() == Some(width.get())
                && property("height=").parse::<u32>().ok() == Some(height.get())
            {
                String::new()
            } else if proxy.is_some() && request.stage == Stage::Compose {
                format!("scale={width}:{height}:flags=bilinear,")
            } else {
                return Err(Fault::InvalidInput);
            };
            let mut primaries = match property("color_primaries=") {
                "bt709" => 1,
                "bt470m" => 4,
                "bt470bg" => 5,
                "smpte170m" => 6,
                "smpte240m" => 7,
                "bt2020" => 9,
                "smpte431" => 11,
                "smpte432" => 12,
                _ => 2,
            };
            let mut transfer = match property("color_transfer=") {
                "bt709" => 1,
                "gamma22" => 4,
                "gamma28" => 5,
                "smpte170m" => 6,
                "smpte240m" => 7,
                "linear" => 8,
                "iec61966-2-1" => 13,
                "bt2020-10" => 14,
                "bt2020-12" => 15,
                "smpte2084" => 16,
                "arib-std-b67" => 18,
                _ => 2,
            };
            let matrix = property("color_space=");
            let range = property("color_range=");
            let format = property("pix_fmt=");
            // Convert declared SDR YUV sources into full-range sRGB for
            // the shared composition. Preserve unspecified tags on untagged
            // material. Never strip alpha or infer a tone map for HDR.
            let transform = if request.stage == Stage::Compose && matches!(transfer, 16 | 18) {
                return Err(Fault::Unsupported);
            } else if request.stage == Stage::Compose
                && primaries != 2
                && transfer != 2
                && matches!(range, "pc" | "tv")
                && matches!(
                    matrix,
                    "bt709" | "bt470bg" | "smpte170m" | "smpte240m" | "bt2020nc"
                )
                && matches!(
                    format,
                    "yuv420p"
                        | "yuv422p"
                        | "yuv444p"
                        | "yuv420p10le"
                        | "yuv422p10le"
                        | "yuv444p10le"
                        | "yuv420p12le"
                        | "yuv422p12le"
                        | "yuv444p12le"
                )
            {
                primaries = 1;
                transfer = 13;
                "colorspace=space=bt709:primaries=bt709:trc=srgb:range=pc:format=yuv444p,scale=in_color_matrix=bt709:in_range=pc:out_range=pc,"
            } else {
                ""
            };
            let filter = format!(
                "settb={}/{},{selection},{transform}{resize}format=rgba",
                base.denominator, base.numerator
            );
            let mut paired = !cleanup && proxy.is_none()
                && routes == 1
                && audio.is_some()
                && preview
                && request.demand.threads > 1
                && i128::from(pts)
                    * i128::from(base.denominator.get())
                    * i128::from(first.rate.numerator.get())
                    == i128::from(first.ticks)
                        * i128::from(first.rate.denominator.get())
                        * i128::from(base.numerator.get());
            let mut proxy_sound = None;
            if !ready {
                // CC-43.04 / CC-38.03–05. Different grants have independent
                // demuxers. Overlap their seeks only with admitted threads.
                // Each result still crosses the same publication fence.
                let audio_slots = 1 + usize::from(paired_lanes);
                let independent = soundtrack
                    .as_mut()
                    .filter(|_| slots > audio_slots)
                    .map(|(original, _)| (&mut **original, std::mem::take(&mut samples)));
                let pcm = if let Some((stream, _, start, _, _, count)) = audio.filter(|_| paired) {
                    if samples.len() != count {
                        samples
                            .try_reserve_exact(count)
                            .map_err(|_| Fault::QueueFull)?;
                        samples.resize(count, 0.);
                    }
                    Some((stream, start, pcm_end, samples.as_mut_slice()))
                } else {
                    None
                };
                let frames = (ahead.len() + 2).to_string();
                let read_pictures =
                    |file: &mut std::fs::File,
                     threads,
                     filter: &str,
                     frames: &str,
                     pixels: &mut [u8],
                     extra: &mut VecDeque<Pair>,
                     sound: Option<(u32, i64, i64, &mut [f32])>| {
                        decode(
                            file,
                            threads,
                            id,
                            Timestamp {
                                ticks: pts,
                                rate: base,
                            },
                            &[
                                "-an",
                                "-vf",
                                filter,
                                "-fps_mode",
                                "passthrough",
                                "-frames:v",
                                frames,
                                "-c:v",
                                "rawvideo",
                                "-pix_fmt",
                                "rgba",
                                "-f",
                                "rawvideo",
                            ],
                            pixels,
                            extra,
                            sound,
                        )
                    };
                let result = if let Some((original, output)) = independent {
                    thread::scope(|scope| {
                        let sound = thread::Builder::new()
                            .spawn_scoped(scope, move || read_audio(original, output, false))
                            .map_err(|_| Fault::QueueFull)?;
                        let picture = read_pictures(
                            &mut file,
                            slots - audio_slots,
                            &filter,
                            &frames,
                            &mut pixels,
                            &mut ahead,
                            None,
                        );
                        let audio = sound.join().map_err(|_| Fault::Disconnected)?;
                        if matches!(audio, Err(Fault::Disconnected)) {
                            return Err(Fault::Disconnected);
                        }
                        picture?;
                        proxy_sound = Some(audio?);
                        Ok(())
                    })
                } else {
                    read_pictures(
                        &mut file,
                        request.demand.threads - usize::from(paired),
                        &filter,
                        &frames,
                        &mut pixels,
                        &mut ahead,
                        pcm,
                    )
                };
                if matches!(result, Err(Fault::InvalidInput)) && (!ahead.is_empty() || paired) {
                    // CC-38.02–04. A short or discontinuous audio track can end in
                    // the lookahead window. A speculative miss must never hide a
                    // valid requested pair. Retry only this interval on independent
                    // taps, without bypassing cancellation or a dead decoder.
                    checkpoint()?;
                    ahead.clear();
                    paired = false;
                    let isolated = if picture_end.is_some() {
                        format!(
                            "settb={}/{},trim=start_pts={pts}:end_pts={},{transform}format=rgba",
                            base.denominator,
                            base.numerator,
                            pts.checked_add(1).ok_or(Fault::InvalidInput)?
                        )
                    } else {
                        filter
                    };
                    read_pictures(
                        &mut file,
                        request.demand.threads,
                        &isolated,
                        "2",
                        &mut pixels,
                        &mut ahead,
                        None,
                    )?;
                } else {
                    result?;
                }
            }
            if delivery_batch&&!ready {
                let mut raw=Vec::new();raw.try_reserve_exact(pixels.len()).map_err(|_|Fault::QueueFull)?;raw.extend_from_slice(&pixels);
                ahead.push_front((Some((pts,0)),raw,Vec::new()));
            }
            if preview||delivery_batch {
                next_window = Some((grant_id.clone(), stream_key, msg.end_tick, ahead));
            }
            let finish_frame = |row_budget: usize| -> Result<VideoResult, Fault> {
                if request.stage == Stage::Compose {
                    use cosmic_text::{
                        Attrs, Buffer, Family, FontSystem, Metrics, Shaping, SwashCache,
                        SwashContent, Weight, Wrap, fontdb,
                    };

                    let layout = &plan.layout;
                    let style = &layout.style;
                    let bg = match style.background {
                        Background::None => [0; 4],
                        Background::Solid(color) => color,
                        Background::Image(_) => return Err(Fault::MissingGrant),
                        _ => return Err(Fault::Unsupported),
                    };
                    if style.blur != 0.0 || style.shadow != 0.0 || style.radius != 0.0 {
                        return Err(Fault::Unsupported);
                    }

                    // CC-39.03. Straight RGBA bytes at both boundaries. During filtering
                    // keep RGB weighted by coverage so invisible colors cannot bleed.
                    let over = |dst: &mut [u8], src: [f32; 4]| {
                        let behind = (1.0 - src[3]) * f32::from(dst[3]) / 255.0;
                        let alpha = src[3] + behind;
                        if alpha > 0.0 {
                            for c in 0..3 {
                                dst[c] =
                                    ((src[c] + f32::from(dst[c]) * behind) / alpha).round() as u8;
                            }
                            dst[3] = (alpha * 255.0).round() as u8;
                        }
                    };
                    let (w, h) = (f64::from(width.get()), f64::from(height.get()));
                    let aspect = f64::from(layout.aspect.numerator.get())
                        / f64::from(layout.aspect.denominator.get());
                    let (cw, ch) = (w.min(h * aspect), h.min(w / aspect));
                    let (cx, cy) = ((w - cw) * 0.5, (h - ch) * 0.5);
                    let pad = f64::from(style.padding);
                    let crop = &layout.crop;
                    let (sx, sy) = (f64::from(crop.origin.x), f64::from(crop.origin.y));
                    // The decoder fixture uses the unit rectangle for the full picture.
                    // Saved pixel rectangles retain their source coordinates at any DPI.
                    let (sw, sh) = if (sx, sy, crop.width, crop.height) == (0., 0., 1., 1.) {
                        (w, h)
                    } else {
                        (f64::from(crop.width), f64::from(crop.height))
                    };
                    if ![sx, sy, sw, sh, pad].into_iter().all(f64::is_finite)
                        || sw <= 0.0
                        || sh <= 0.0
                        || pad < 0.0
                        || 2.0 * pad >= cw.min(ch)
                    {
                        return Err(Fault::InvalidInput);
                    }
                    // Fit without stretching inside the current profile's surface.
                    let fit = ((cw - 2.0 * pad) / sw).min((ch - 2.0 * pad) / sh);
                    let (left, top) = ((w - sw * fit) * 0.5, (h - sh * fit) * 0.5);
                    // CC-39.02, .05–06. Use only the embedded face. Never substitute a
                    // local font or draw a placeholder for an unavailable glyph. Cache the
                    // font on the executor, keeping authored text and bitmaps job-local.
                    thread_local! {
                        static FONTS: std::cell::RefCell<FontSystem> = std::cell::RefCell::new({
                            let mut db = fontdb::Database::new();
                            // CC-38 / CC-39. Text remains available on a
                            // source-only build. Prefer the local verified
                            // branded face when installed; otherwise use the
                            // operating system font catalog for shaping.
                            db.load_system_fonts();
                            let local = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                                .join("../../assets/brand/concept-04/type/Montserrat-Medium.otf");
                            if let Ok(bytes) = std::fs::read(local) {
                                db.load_font_source(fontdb::Source::Binary(Arc::new(bytes)));
                            }
                            FontSystem::new_with_locale_and_db("en-US".into(), db)
                        });
                    }
                    let draw = |pixels: &mut [u8],
                                stack: &[Overlay],
                                recording: bool|
                     -> Result<(), Fault> {
                        let (cx, cy, cw, ch) = if recording {
                            (0., 0., w, h)
                        } else {
                            (cx, cy, cw, ch)
                        };
                        for item in stack {
                            checkpoint()?;
                            let span = item.placement.range;
                            if msg.start_tick < ticks(span.start, clock, Rounding::Ceiling)?
                                || msg.start_tick
                                    >= ticks(span.end_exclusive, clock, Rounding::Ceiling)?
                            {
                                continue;
                            }
                            let text = match (item.source, item.text.as_deref()) {
                                (None, Some(t)) if t.trim().is_empty() => continue,
                                (None, Some(t)) => t,
                                (Some(_), None) => "",
                                _ => return Err(Fault::Unsupported),
                            };
                            // Subtract on the two rational clocks before interpolating motion
                            // relative to the authored rest pose. Ties take the last key.
                            let seq_hz = i128::from(msg.ticks_per_second.get());
                            let start_hz = i128::from(span.start.rate.numerator.get());
                            let delta = i128::from(msg.start_tick) * start_hz
                                - i128::from(span.start.ticks)
                                    * i128::from(span.start.rate.denominator.get())
                                    * seq_hz;
                            let t = delta as f64 / (seq_hz * start_hz) as f64;
                            let (mut dx, mut dy, mut scale, mut opacity) = (0., 0., 1., 1.);
                            for curve in &item.motion {
                                if curve.keys.is_empty() {
                                    continue;
                                }
                                let k = curve.keys.partition_point(|(at, _)| at.as_secs_f64() <= t);
                                let (begin, a) = &curve.keys[k.saturating_sub(1)];
                                let (end, b) = &curve.keys[k.min(curve.keys.len() - 1)];
                                let f = if begin == end {
                                    0.0
                                } else {
                                    (t - begin.as_secs_f64()) / (*end - *begin).as_secs_f64()
                                };
                                let lerp =
                                    |a: f32, b: f32| f64::from(a) * (1. - f) + f64::from(b) * f;
                                dx += lerp(a.offset.x, b.offset.x);
                                dy += lerp(a.offset.y, b.offset.y);
                                scale *= lerp(a.scale, b.scale);
                                opacity *= lerp(a.opacity, b.opacity);
                            }
                            let rest = &item.placement.bounds;
                            let x =
                                cx + f64::from(rest.origin.x) + dx + f64::from(rest.width) * 0.5;
                            let y =
                                cy + f64::from(rest.origin.y) + dy + f64::from(rest.height) * 0.5;
                            let tw = f64::from(rest.width) * scale;
                            let th = f64::from(rest.height) * scale;
                            if ![x, y, tw, th].into_iter().all(f64::is_finite)
                                || tw < 0.0
                                || th < 0.0
                                || !(0.0..=1.0).contains(&opacity)
                            {
                                return Err(Fault::InvalidInput);
                            }
                            if opacity == 0.0
                                || scale == 0.0
                                || x + tw * 0.5 <= cx
                                || x - tw * 0.5 >= cx + cw
                                || y + th * 0.5 <= cy
                                || y - th * 0.5 >= cy + ch
                            {
                                continue;
                            }
                            if let Some(asset) = item.source {
                                // CC-39.03–05. Sample the independent layer
                                // directly into the clipped destination. Filter
                                // in premultiplied space, then composite once.
                                let image = images
                                    .iter()
                                    .find(|g| g.0 == asset)
                                    .map(|g| g.4)
                                    .ok_or(Fault::MissingGrant)?;
                                if image.color.primaries != primaries
                                    || image.color.transfer != transfer
                                {
                                    return Err(Fault::Unsupported);
                                }
                                let (ox, oy) = (x - tw * 0.5, y - th * 0.5);
                                let edge = |v: f64| (v - 0.5).ceil() as usize;
                                let horizontal = edge(ox.max(cx))
                                    ..edge((ox + tw).min(cx + cw)).min(width.get() as usize);
                                let vertical = edge(oy.max(cy))
                                    ..edge((oy + th).min(cy + ch)).min(height.get() as usize);
                                let sample = |i: usize, begin: f64, size: f64, count: u32| {
                                    let max = count - 1;
                                    let px = (((i as f64 + 0.5 - begin) / size) * f64::from(count)
                                        - 0.5)
                                        .clamp(0., f64::from(max));
                                    let lo = px as usize;
                                    let next = (lo + 1).min(max as usize);
                                    let f = (px - lo as f64) as f32;
                                    [(lo, 1. - f), (next, f)]
                                };
                                for row in vertical {
                                    checkpoint()?;
                                    let ys = sample(row, oy, th, image.height.get());
                                    for col in horizontal.clone() {
                                        let xs = sample(col, ox, tw, image.width.get());
                                        let mut rgba = [0.; 4];
                                        for (iy, wy) in ys {
                                            for (ix, wx) in xs {
                                                let i = iy * image.stride_bytes + ix * 4;
                                                let src = &image.pixels[i..i + 4];
                                                let a = match image.alpha {
                                                    AlphaMode::Opaque => 1.,
                                                    _ => f32::from(src[3]) / 255.,
                                                };
                                                let weight = wx * wy * opacity as f32;
                                                let rgb = match image.alpha {
                                                    AlphaMode::Premultiplied => weight,
                                                    _ => a * weight,
                                                };
                                                for c in 0..3 {
                                                    rgba[c] += f32::from(src[c]) * rgb;
                                                }
                                                rgba[3] += a * weight;
                                            }
                                        }
                                        let i = row * stride_bytes + col * 4;
                                        over(&mut pixels[i..i + 4], rgba);
                                    }
                                }
                                continue;
                            }
                            FONTS.with(|cell| -> Result<(), Fault> {
                                let mut fonts =
                                    cell.try_borrow_mut().map_err(|_| Fault::QueueFull)?;
                                let mut buffer = Buffer::new(&mut fonts, Metrics::new(1.0, 1.0));
                                buffer.set_wrap(&mut fonts, Wrap::None);
                                let attrs = Attrs::new()
                                    .family(Family::Name("Montserrat"))
                                    .weight(Weight::MEDIUM);
                                buffer.set_text(&mut fonts, text, attrs, Shaping::Advanced);
                                let mut longest = 0.0_f32;
                                let mut lines = 0usize;
                                for run in buffer.layout_runs() {
                                    checkpoint()?;
                                    longest = longest.max(run.line_w);
                                    lines += 1;
                                }
                                if longest <= 0.0 || lines == 0 {
                                    return Err(Fault::Unsupported);
                                }
                                let em = (tw / f64::from(longest)).min(th / lines as f64);
                                if em <= 0.0 || em.ceil().powi(2) > remaining as f64 {
                                    return Err(Fault::QueueFull);
                                }
                                let mut masks = SwashCache::new();
                                let mut budget = remaining;
                                for run in buffer.layout_runs() {
                                    let origin = (
                                        (x - f64::from(run.line_w) * em * 0.5) as f32,
                                        (y + (f64::from(run.line_y) - lines as f64 * 0.5) * em)
                                            as f32,
                                    );
                                    for glyph in run.glyphs {
                                        checkpoint()?;
                                        if glyph.glyph_id == 0 {
                                            return Err(Fault::Unsupported);
                                        }
                                        let g = glyph.physical(origin, em as f32);
                                        let hit = masks.image_cache.contains_key(&g.cache_key);
                                        let mask = masks
                                            .get_image(&mut fonts, g.cache_key)
                                            .as_ref()
                                            .ok_or(Fault::Unsupported)?;
                                        if !matches!(mask.content, SwashContent::Mask) {
                                            return Err(Fault::Unsupported);
                                        }
                                        if !hit {
                                            budget = budget
                                                .checked_sub(mask.data.len() as u64)
                                                .ok_or(Fault::QueueFull)?;
                                        }
                                        let p = &mask.placement;
                                        if p.width == 0 || p.height == 0 {
                                            continue;
                                        }
                                        let gx = i64::from(g.x) + i64::from(p.left);
                                        let gy = i64::from(g.y) - i64::from(p.top);
                                        for (dy, row) in
                                            mask.data.chunks_exact(p.width as usize).enumerate()
                                        {
                                            let iy = gy + dy as i64;
                                            let py = iy as f64 + 0.5;
                                            if py < cy || py >= cy + ch {
                                                continue;
                                            }
                                            for (dx, &coverage) in row.iter().enumerate() {
                                                let ix = gx + dx as i64;
                                                let px = ix as f64 + 0.5;
                                                if coverage != 0 && px >= cx && px < cx + cw {
                                                    let off = iy as usize * stride_bytes
                                                        + ix as usize * 4;
                                                    let a = f32::from(coverage) * opacity as f32;
                                                    over(
                                                        &mut pixels[off..off + 4],
                                                        [a, a, a, a / 255.0],
                                                    );
                                                }
                                            }
                                        }
                                    }
                                }
                                Ok(())
                            })?;
                        }
                        Ok(())
                    };
                    if let Some((stack, masks)) = local.and_then(|map| map.get(&occurrence)) {
                        // CC-39.04. Protect before any neighboring pixels
                        // can contribute to the screen transform. Round
                        // outward in source pixels and cover a partial
                        // temporal intersection for the entire picture.
                        for (region, rgb) in masks {
                            checkpoint()?;
                            let span = region.range;
                            if ticks(span.start, clock, Rounding::Floor)? >= msg.end_tick
                                || ticks(span.end_exclusive, clock, Rounding::Ceiling)?
                                    <= msg.start_tick
                            {
                                continue;
                            }
                            let b = &region.bounds;
                            let (x, y) = (f64::from(b.origin.x), f64::from(b.origin.y));
                            let right = x + f64::from(b.width);
                            let bottom = y + f64::from(b.height);
                            if !(0. <= x
                                && x < right
                                && right <= w
                                && 0. <= y
                                && y < bottom
                                && bottom <= h)
                            {
                                return Err(Fault::InvalidInput);
                            }
                            let a = x.floor() as usize * 4;
                            let end = right.ceil() as usize * 4;
                            for row in y.floor() as usize..bottom.ceil() as usize {
                                checkpoint()?;
                                let start = row * stride_bytes;
                                for px in pixels[start + a..start + end].chunks_exact_mut(4) {
                                    px.copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
                                }
                            }
                        }
                        draw(&mut pixels, stack, true)?;
                    }
                    if (sx, sy, sw, sh, fit) != (0., 0., w, h, 1.) || bg[3] != 0 {
                        if pixels.len() as u64 > remaining {
                            return Err(Fault::QueueFull);
                        }
                        let mut output = Vec::new();
                        output
                            .try_reserve_exact(pixels.len())
                            .map_err(|_| Fault::QueueFull)?;
                        output.resize(pixels.len(), 0u8);
                        let axis = |at: f64, origin: f64, span: f64, limit: f64| {
                            let low = origin.floor().max(0.);
                            let high = (origin + span).ceil().min(limit) - 1.;
                            let pos = (at - 0.5).max(low).min(high);
                            let a = pos.floor();
                            (a as usize, (a + 1.).min(high) as usize, (pos - a) as f32)
                        };
                        // CC-38.04–05 / CC-39.03–05. Split only disjoint
                        // destination rows. All consumers see the same filter
                        // order and no worker can publish a partial image.
                        let render_rows = |start_row: usize,
                                           dest: &mut [u8]|
                         -> Result<(), Fault> {
                            for (row_index, row) in dest.chunks_exact_mut(stride_bytes).enumerate()
                            {
                                let y = start_row + row_index;
                                checkpoint()?;
                                let py = y as f64 + 0.5;
                                if py < cy || py >= cy + ch {
                                    continue;
                                }
                                let v = sy + (py - top) / fit;
                                let visible = py >= top && py < top + sh * fit && v >= 0.0 && v < h;
                                let (y0, y1, fy) = axis(v, sy, sh, h);
                                for (x, dst) in row.chunks_exact_mut(4).enumerate() {
                                    let px = x as f64 + 0.5;
                                    if px < cx || px >= cx + cw {
                                        continue;
                                    }
                                    dst.copy_from_slice(&bg);
                                    let u = sx + (px - left) / fit;
                                    if !visible
                                        || px < left
                                        || px >= left + sw * fit
                                        || u < 0.0
                                        || u >= w
                                    {
                                        continue;
                                    }
                                    let (x0, x1, fx) = axis(u, sx, sw, w);
                                    let mut sample = [0.0; 4];
                                    for (i, wy) in [(y0, 1.0 - fy), (y1, fy)] {
                                        for (j, wx) in [(x0, 1.0 - fx), (x1, fx)] {
                                            let off = i * stride_bytes + j * 4;
                                            let a = f32::from(pixels[off + 3]) * (wx * wy) / 255.0;
                                            sample[3] += a;
                                            for c in 0..3 {
                                                sample[c] += f32::from(pixels[off + c]) * a;
                                            }
                                        }
                                    }
                                    over(dst, sample);
                                }
                            }
                            Ok(())
                        };
                        let threads = row_budget.min(height.get() as usize);
                        let rows = (height.get() as usize).div_ceil(threads);
                        let band = rows.checked_mul(stride_bytes).ok_or(Fault::InvalidInput)?;
                        thread::scope(|scope| {
                            let mut chunks = output.chunks_mut(band).enumerate();
                            let (_, local) = chunks.next().ok_or(Fault::InvalidInput)?;
                            let mut handles = Vec::new();
                            for (i, target) in chunks {
                                let render = &render_rows;
                                let handle = thread::Builder::new()
                                    .spawn_scoped(scope, move || render(i * rows, target))
                                    .map_err(|_| Fault::QueueFull)?;
                                handles.push(handle);
                            }
                            let mut status = render_rows(0, local);
                            for child in handles {
                                let result = child.join().unwrap_or(Err(Fault::Disconnected));
                                status = status.and(result);
                            }
                            status
                        })?;
                        pixels = output;
                    }

                    draw(&mut pixels, &plan.graphics, false)?;
                    draw(&mut pixels, &layout.layers, false)?;
                }
                let frame = VideoResult {
                    seek_generation: msg.seek_generation,
                    pts: msg.start_tick,
                    duration_ticks,
                    width,
                    height,
                    stride_bytes,
                    pixel_format: PixelFormat::Rgba8,
                    alpha: AlphaMode::Straight,
                    // The raw RGBA tap is full-range RGB. Unspecified source
                    // primaries/transfer must not be advertised as Rec. 709.
                    color: ColorTags {
                        primaries,
                        transfer,
                        matrix: 0,
                        full_range: true,
                    },
                    pixels: pixels.into_boxed_slice(),
                };
                frame.validate(msg)?;
                Ok(frame)
            };
            // CC-38.02–06 / CC-39.03–05 / CC-45.04. Once the picture has
            // left the decoder, compose from owned pixels while the independent
            // audio job streams PCM. Do not race two clones of a shared cursor.
            // Reserve the admitted audio slots. Join both workers before
            // the publication fence. The caller retains the font cache.
            let source_file = match &mut soundtrack {
                Some((original, _)) => &mut **original,
                None => &mut *file,
            };
            if let Some(block) = proxy_sound {
                (Some(finish_frame(slots)?), block)
            } else if ready || paired {
                (
                    Some(finish_frame(slots)?),
                    read_audio(source_file, samples, true)?,
                )
            } else if request.stage == Stage::Compose && audio.is_some() && slots > 1 {
                thread::scope(|scope| {
                    let task = thread::Builder::new()
                        .spawn_scoped(scope, move || read_audio(source_file, samples, false))
                        .map_err(|_| Fault::QueueFull)?;
                    let rendered = finish_frame(slots - 1 - usize::from(paired_lanes));
                    let sound = task.join().map_err(|_| Fault::Disconnected)??;
                    Ok::<_, Fault>((Some(rendered?), sound))
                })?
            } else {
                (
                    Some(finish_frame(slots)?),
                    read_audio(source_file, samples, false)?,
                )
            }
        } else {
            (None, read_audio(&mut file, samples, false)?)
        };
        let after = file.metadata().map_err(|_| Fault::MissingGrant)?;
        if identity(&after, record)? != key {
            return Err(Fault::MissingGrant);
        }
        checkpoint()?;
        for (input, original, (owner, digest, hit)) in held {
            if identity(
                &input.metadata().map_err(|_| Fault::MissingGrant)?,
                original,
            )? != digest
            {
                return Err(Fault::MissingGrant);
            }
            if preview && !hit {
                INSET.set(Some((owner, digest)));
            }
        }
        if let Some((sound, (owner, digest, hit))) = soundtrack {
            if identity(
                &sound.metadata().map_err(|_| Fault::MissingGrant)?,
                &source.original,
            )? != digest
            {
                return Err(Fault::MissingGrant);
            }
            if !hit {
                VERIFIED.set(Some((owner, digest)));
            }
        }
        if (preview && !verified)||delivery_batch {
            let cache = if proxy.is_some() {
                &DERIVATIVE
            } else {
                &VERIFIED
            };
            cache.set(Some((grant_id, key)));
        }
        *slot = (frame, block);
        Ok(Arc::clone(&pool[index]))
    })();

    // CC-38.04–06. Retire executor-owned data before taking the UI's
    // publication lock. A consumer may still hold an immutable old pair.
    // Never mutate or recycle it until its last read fence is released.
    let disconnected = matches!(result, Err(Fault::Disconnected));
    if disconnected {
        VERIFIED.set(None);
        INSET.set(None);
        DERIVATIVE.set(None);
        MAPPING.set(None);
        PICTURES.set(None);
        PROXY_PICTURES.set(None);
        drop(next_window.take());
        for slot in pool.iter_mut() {
            if let Some(owned) = Arc::get_mut(slot) {
                *owned = (None, None);
            }
        }
    }

    // CC-38.06. Serialize the publication fence with lease and seek changes.
    // A failed process retires only its own generation. Each subsequent
    // accepted grant starts with a new child and private pipe.
    loop {
        match live.try_write() {
            Ok(mut active) => {
                let validation = current(&active);
                if disconnected && envelope == active.envelope {
                    // A detached frame carries only the seek generation.
                    // Retire it as well, even on retry at the same PTS.
                    if let (Some(next), Some(seek)) = (
                        active.envelope.worker_generation.checked_add(1),
                        active.payload.seek_generation.checked_add(1),
                    ) {
                        active.envelope.worker_generation = next;
                        active.payload.seek_generation = seek;
                    } else {
                        // Exhaustion retires this lease. Never reuse generation zero.
                        active.envelope.protocol = 0;
                    }
                }
                let result = validation.and(result);
                let retain = result.is_ok();
                let sent = work.finish(active.envelope, result);
                if retain && sent.is_ok() {
                    AHEAD.set(next_window);
                }
                return sent;
            }
            Err(TryLockError::Poisoned(_)) => {
                return work.finish(envelope, Err(Fault::StaleRequest));
            }
            Err(TryLockError::WouldBlock) => {
                if let Err(fault) = running().and_then(|_| work.begin(envelope).map(|_| ())) {
                    return work.finish(envelope, Err(fault));
                }
                thread::sleep(Duration::from_millis(1));
            }
        }
    }
}
