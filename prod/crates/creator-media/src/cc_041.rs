//! CC-41 · Build one role-aware mixer and stem contract
//! Assignment: planning/tickets/CC-41.md
//! Prerequisites: CC-38, CC-39

pub use creator_audio::cc_119::place_waveform_clip;
pub use creator_audio::cc_118::{SPEAKER_MODEL, TRADE_SHOW_FILTER, VOICE_MODEL};

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-41 · Build one role-aware mixer and stem contract
///
/// Replace preview-only gain caps and export-only ducking with a common, delay-compensated audio graph.
///
/// The user hears the finished voice, system, music and effects mix in the editor and can export its stems.
///
/// # Implementation checklist
/// - [x] `CC-41.01` Convert streams into float project-rate buffers starting at 48 kHz.
/// - [x] `CC-41.02` Route roles and subroles to named buses and declared channel layouts.
/// - [x] `CC-41.03` Apply independent cleanup, gain above unity, mute, solo, pan, fades, ducking and final limiting in a fixed order.
/// - [x] `CC-41.04` Use only selected narration to duck music by default.
/// - [x] `CC-41.05` Compensate filter latency and preallocate realtime buffers.
/// - [x] `CC-41.06` Export pre-master stems with metadata and a documented nonlinear master recombination policy.
///
/// # Required behavior and failure handling
/// Test 150 percent gain, music, spoken words, a loud system tone and a finger snap. Only narration may duck music. Recombine stems and verify no doubled channels, clipping or silent route.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// CC-41.01–05. GainEnvelope stores dB at sequence instants. Keep the
/// original time bases through compilation, including fractional samples.
/// The immutable lane ordinal is the CC-38 route ID. Empty gain means
/// unity. Sorting never changes the order of the buses or source edits.
///
/// ```rust
/// use creator_contracts::{TaskContext,Failure,domain::*};
/// use creator_media::cc_041::compile_audio_mix as compile;
/// let ctx=TaskContext::default();
/// let nz=|i|NonZeroU32::new(i).unwrap();
/// let at=|ticks,n| Timestamp{ticks,rate:Rate{numerator:nz(n),denominator:nz(1)}};
/// let scope=TimeSpan{start:at(0,48000),end_exclusive:at(48000,48000)};
/// let boost=20.*1.5f32.log10();
/// let mut lanes:Vec<_>=[AudioRole::Voice,AudioRole::System,AudioRole::Music,AudioRole::Effect,
///     AudioRole::Subrole("Presenter B".into())].into_iter().enumerate().map(|(i,role)|
///     AudioTrack{source:SourceId([1;32]),stream:i as u32,scope,role,muted:i==4,
///         gain:GainEnvelope{points:vec![(at(24000,48000),boost),(at(1,60),-6.)]}}).collect();
/// let mix=compile(&ctx,&lanes,nz(48000)).unwrap();
/// assert_eq!((mix.sample_rate.get(),mix.delay_samples,mix.tracks.len()),(48000,0,5));
/// assert!(mix.tracks.iter().enumerate().all(|(i,t)|t.role==lanes[i].role && t.stream==i as u32
///     && t.gain.points[0]==(at(1,60),-6.) && t.gain.points[1].1==boost));
/// assert!(mix.tracks[4].muted && lanes[0].gain.points[0].1==boost);
/// let mut duplicate=lanes[0].clone();
/// duplicate.scope.end_exclusive=at(1,1);
/// lanes.push(duplicate);
/// assert!(matches!(compile(&ctx,&lanes,nz(48000)),Err(Failure::Invalid("CC-41"))));
/// lanes.last_mut().unwrap().muted=true;
/// assert!(compile(&ctx,&lanes,nz(48000)).is_ok());
/// lanes.pop();
/// lanes[0].gain.points.push((at(800,48000),2.));
/// assert!(matches!(compile(&ctx,&lanes,nz(48000)),Err(Failure::Invalid("CC-41"))));
/// lanes[0].gain.points.pop();
/// lanes[0].gain.points[0].1=f32::NAN;
/// assert!(compile(&ctx,&lanes,nz(44100)).is_err());
/// lanes[0].gain.points.clear();
/// lanes[0].scope.end_exclusive=scope.start;
/// assert!(compile(&ctx,&lanes,nz(44100)).is_err());
/// assert!(compile(&ctx,&[],nz(44100)).unwrap().tracks.is_empty());
/// ctx.cancelled.store(true,std::sync::atomic::Ordering::Release);
/// assert!(matches!(compile(&ctx,&[],nz(48000)),Err(Failure::Cancelled("CC-41"))));
/// ```
///
/// CC-41.01–05 / CC-38.03. Four independent stereo tracks in one
/// granted MOV. Put the bed on the right and all potential triggers on
/// the left so that attenuation can be checked separately from summing.
///
/// ```rust
/// # #[cfg(target_os="linux")]
/// # {
/// use creator_contracts::{TaskContext,domain::*};
/// use creator_ipc::{Envelope,Fault,PROTOCOL_VERSION,Request,queue,render::*};
/// use creator_media::{cc_038::request_render_buffers,cc_041::compile_audio_mix};
/// use sha2::{Digest as _,Sha256};
/// use std::{fs::File,sync::{Arc,Mutex,RwLock},time::Instant};
/// let dir=tempfile::tempdir().unwrap();
/// let path=dir.path().join("roles.mov");
/// let mut cmd=std::process::Command::new("/usr/bin/ffmpeg");
/// cmd.args(["-nostdin","-v","error"]);
/// for signal in ["0.2*between(t,0.2,0.4)|0","0.8*sin(2*PI*1000*t)*between(t,0.05,0.1)|0",
///                "0|0.125","0.75*eq(n,40000)|0"] {
///     cmd.args(["-f","lavfi","-i",&format!("aevalsrc='{signal}':s=48000:d=1")]);
/// }
/// assert!(cmd.args(["-map","0:a","-map","1:a","-map","2:a","-map","3:a","-c:a","pcm_f32le"])
///     .arg(&path).status().unwrap().success());
/// let bytes=std::fs::read(&path).unwrap();
/// let sha256=Sha256::digest(&bytes).into();
/// let nz=|v|NonZeroU32::new(v).unwrap();
/// let hz=|n|Rate{numerator:nz(n),denominator:nz(1)};
/// let at=|ticks|Timestamp{ticks,rate:hz(48000)};
/// let scope=TimeSpan{start:at(0),end_exclusive:at(48000)};
/// let source=MediaSource{display_name:None,id:SourceId(sha256),original:FileRecord{path:path.clone(),
///    sha256,bytes:bytes.len() as u64},sampled_sha256:None,metadata:None,
///    streams:(0..4).map(|index|StreamDescriptor{index,device:None,codec:"pcm_f32le".into(),
///    time_base:hz(48000),geometry:None}).collect()};
/// let mut tracks:Vec<_>=[AudioRole::Music,AudioRole::Effect,AudioRole::Voice,AudioRole::System]
///    .into_iter().zip([2,3,0,1]).map(|(role,stream)|AudioTrack{source:source.id,
///        stream,role,scope,muted:false,gain:GainEnvelope{points:vec![]}}).collect();
/// tracks[2].gain.points.push((at(0),20.*1.5f32.log10()));
/// let env=Envelope{protocol:PROTOCOL_VERSION,worker:creator_ipc::WorkerKind::Render,
///     project_id:1,revision:3,job_id:5,lease_id:6,worker_generation:2};
/// let ctx=TaskContext{project:Some(1),revision:Some(3),job:Some(5),..Default::default()};
/// let file=Arc::new(Mutex::new(File::open(&path).unwrap()));
/// let (sender,rx)=queue::bounded(env.worker,1.try_into().unwrap());
/// let mut slots=[Arc::default(),Arc::default()];
/// let mut mix=|lanes:&[AudioTrack],quality,start_tick,end_tick,stage,ram_bytes,threads| {
///     let job=WorkerRequest{worker:WorkerKind::Render,stage,version:env.protocol,
///         job:JobHandle{project_id:"1".into(),revision:Revision(3),job_id:"5".into()},
///         demand:ResourceBudget{threads,ram_bytes,..Default::default()},
///         class:WorkClass::Realtime,generation:2,deadline:SystemTime::now()+Duration::from_secs(15)};
///     let msg=RenderRequest{project_digest:[1;32],sequence_id:1,ticks_per_second:nz(48000),
///        start_tick,end_tick,layout_id:2,source_policy:SourcePolicy::Original,
///        quality,output_profile:3,seek_generation:8};
///     let plan=RenderPlan{revision:Revision(3),clips:vec![],maps:vec![],graphics:vec![],
///         mix:compile_audio_mix(&ctx,lanes,nz(48000)).unwrap(),layout:LayoutVariant{
///         aspect:hz(1),crop:Rect{origin:Point{x:0.,y:0.},width:1.,height:1.},layers:vec![],
///         style:FrameStyle{background:Background::None,padding:0.,shadow:0.,blur:0.,radius:0.}}};
///     let pending=sender.submit(Request{envelope:env,payload:msg.clone()},
///         Instant::now()+Duration::from_secs(15)).unwrap();
///     let live=RwLock::new(Request{envelope:env,payload:msg});
///     request_render_buffers(&ctx,&job,&plan,rx.try_recv().unwrap(),&live,
///         (&source,Some(&file)),None,None,&mut slots).unwrap();
///     pending.poll(env).unwrap().result.map(|pair| {
///         let output=pair.1.as_ref().unwrap();
///         assert_eq!(output.first_sample,start_tick);
///         assert_eq!(output.samples.len(),(end_tick-start_tick) as usize*2);
///         if lanes.len()>1 {assert_eq!(output.role_id,lanes.len() as u128);}
///         output.samples.to_vec()
///     })
/// };
/// let budget=4<<20;
/// let preview=mix(&tracks,Quality::Preview,0,48000,Stage::Compose,budget,2).unwrap();
/// let master=mix(&tracks,Quality::Delivery,0,48000,Stage::Mix,budget,2).unwrap();
/// assert_eq!(preview,master);
/// // One decoder, two concurrent taps, and memory for only the mandatory
/// // buffers must sum in the same order, including through a seek.
/// assert_eq!(master,mix(&tracks,Quality::Preview,0,48000,Stage::Mix,budget,1).unwrap());
/// assert_eq!(master,mix(&tracks,Quality::Preview,0,48000,Stage::Mix,960000,2).unwrap());
/// assert!((master[2*12000]-0.3).abs()<1e-6 && master[2*12000+1]<0.04);
/// assert!(master[2*2988]>0.7 && master[2*2988+1]==0.125);
/// assert_eq!(&master[80000..80002],&[0.75,0.125]);
/// assert!(master.iter().all(|s|s.abs()<=0.950001));
/// let seek=mix(&tracks,Quality::Preview,21600,24200,Stage::Mix,budget,2).unwrap();
/// assert_eq!(&master[43200..48400],seek.as_slice());
/// assert_eq!(seek,mix(&tracks,Quality::Preview,21600,24200,Stage::Mix,budget,1).unwrap());
/// assert_eq!(mix(&tracks,Quality::Preview,0,48000,Stage::Mix,384000,2),Err(Fault::QueueFull));
/// tracks[2].muted=true;
/// let muted=mix(&tracks,Quality::Preview,0,48000,Stage::Mix,budget,2).unwrap();
/// assert!(muted[24000]==0. && muted.chunks_exact(2).all(|s|s[1]==0.125));
/// assert_eq!(muted,mix(&tracks,Quality::Preview,0,48000,Stage::Mix,budget,1).unwrap());
/// let mut quiet=tracks.clone();
/// for lane in &mut quiet {lane.muted=true;}
/// assert!(mix(&quiet,Quality::Preview,0,800,Stage::Mix,6400,2).unwrap().iter().all(|v|*v==0.));
/// tracks[0].gain.points=vec![(at(0),-12.),(at(48000),0.)];
/// let fade=mix(&tracks[0..1],Quality::Preview,12000,36000,Stage::Mix,budget,2).unwrap();
/// assert!((fade[24001]-0.125*10f32.powf(-6./20.)).abs()<1e-6);
/// tracks[0].gain.points=vec![(at(0),24.)];
/// let limited=mix(&tracks[0..1],Quality::Preview,0,800,Stage::Mix,budget,2).unwrap();
/// assert!((limited[1]-0.95).abs()<1e-6);
/// tracks[1].source=SourceId([9;32]);
/// assert_eq!(mix(&tracks,Quality::Preview,0,800,Stage::Mix,budget,2),Err(Fault::MissingGrant));
/// # }
/// ```
pub fn compile_audio_mix(
    ctx: &TaskContext,
    tracks: &[AudioTrack],
    sample_rate: NonZeroU32,
) -> Result<MixPlan, Failure> {
    use std::sync::atomic::Ordering;
    const INVALID: Failure = Failure::Invalid("CC-41");
    const CAPACITY: Failure = Failure::Unavailable("CC-41");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-41"))
        } else {
            Ok(())
        }
    };
    check()?;
    // CC-41.01. Map both edges by ceiling for half-open intervals as in
    // AudioResult::validate. Never round a breakpoint to a video frame.
    let hz = Rate {
        numerator: sample_rate,
        denominator: NonZeroU32::MIN,
    };
    let edge = |at: Timestamp| {
        creator_core::cc_026::rescale_media_ticks(ctx, at, hz, Rounding::Ceiling)
            .map(|t| t.ticks)
            .map_err(|e| match e {
                Failure::Cancelled(_) => Failure::Cancelled("CC-41"),
                _ => INVALID,
            })
    };
    let compare = |a: Timestamp, b: Timestamp| {
        let lhs = i128::from(a.ticks)
            * i128::from(a.rate.denominator.get())
            * i128::from(b.rate.numerator.get());
        let rhs = i128::from(b.ticks)
            * i128::from(b.rate.denominator.get())
            * i128::from(a.rate.numerator.get());
        lhs.cmp(&rhs)
    };
    let mut routes = Vec::new();
    let mut sends = std::collections::HashSet::new();
    sends.try_reserve(tracks.len()).map_err(|_| CAPACITY)?;
    routes
        .try_reserve_exact(tracks.len())
        .map_err(|_| CAPACITY)?;
    for lane in tracks {
        check()?;
        let start = edge(lane.scope.start)?;
        let end = edge(lane.scope.end_exclusive)?;
        if !compare(lane.scope.start, lane.scope.end_exclusive).is_lt() || start >= end {
            return Err(INVALID);
        }
        // CC-41.02. Two equivalent time bases must not accidentally
        // send the same enabled channel to the same bus twice.
        let subrole = match &lane.role {
            AudioRole::Subrole(name) if name.trim().is_empty() || name.chars().any(char::is_control) => return Err(INVALID),
            AudioRole::Subrole(name) => Some(name.trim()),
            _ => None,
        };
        if !lane.muted
            && !sends.insert((
                lane.source.0,
                lane.stream,
                start,
                end,
                std::mem::discriminant(&lane.role),
                subrole,
            ))
        {
            return Err(INVALID);
        }
        // CC-41.02–03. Preserve separate sends, even when two source
        // streams have the same semantic role. Compile automation on the
        // planning worker. No sort or cloning runs on the sample callback.
        let mut points = Vec::new();
        points
            .try_reserve_exact(lane.gain.points.len())
            .map_err(|_| CAPACITY)?;
        for &(time, db) in &lane.gain.points {
            check()?;
            if !db.is_finite() || !10.0_f32.powf(db / 20.).is_finite() {
                return Err(INVALID);
            }
            edge(time)?;
            points.push((time, db));
        }
        points.sort_unstable_by(|a, b| compare(a.0, b.0));
        for pair in points.windows(2) {
            check()?;
            if compare(pair[0].0, pair[1].0).is_eq() && pair[0].1 != pair[1].1 {
                return Err(INVALID);
            }
        }
        points.dedup_by(|a, b| compare(a.0, b.0).is_eq());
        routes.push(AudioTrack {
            source: lane.source,
            stream: lane.stream,
            scope: lane.scope,
            role: subrole.map_or_else(||lane.role.clone(), |name|AudioRole::Subrole(name.to_owned())),
            gain: GainEnvelope { points },
            muted: lane.muted,
        });
    }
    check()?;
    // CC-41.05. The decoder trims resampled PCM to the exact project
    // interval. In-place level, mute and peak protection add no delay.
    Ok(MixPlan {
        trade_show: Default::default(),
        sample_rate,
        tracks: routes,
        delay_samples: 0,
    })
}
