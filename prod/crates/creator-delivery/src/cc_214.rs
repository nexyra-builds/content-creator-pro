//! CC-214 · Implement CPU-first H.264 and AAC MP4 profiles
//! Assignment: planning/tickets/CC-214.md
//! Prerequisites: CC-42, CC-131

use creator_contracts::{TaskContext, domain::*};

/// CC-214 · Implement CPU-first H.264 and AAC MP4 profiles
///
/// Provide the baseline video path for the nine-second exercise and sustained product demo delivery.
///
/// Every installed platform can render a full-quality 1080p60 and 4K60 MP4 without accelerated codecs.
///
/// # Implementation checklist
/// - [ ] `CC-214.01` Use the shared render plan and original sources for H.264/AAC output.
/// - [ ] `CC-214.02` Offer source, 720p, 1080p, 1440p, 3840×2160 and compatible custom dimensions.
/// - [ ] `CC-214.03` Support 24, 30, 60 and custom rational rates and map variable-rate PTS explicitly.
/// - [ ] `CC-214.04` Expose frame repetition or interpolation and predicted upscaling.
/// - [ ] `CC-214.05` Preserve selected audio and caption treatment and separate offline throughput from real-time capture claims.
///
/// # Required behavior and failure handling
/// Run both installed timing cases and a sustained real-motion project. Inspect decoded frame count, timestamps, audio sync and target-player playback. An unavailable profile must yield a specific error without reducing quality.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn encode_cpu_mp4(
    ctx: &TaskContext,
    plan: &RenderPlan,
    profile: &DeliveryProfile,
    staging: &Path,
    pins: &ScenePins,
    grants: &std::collections::BTreeMap<[u8; 32], std::sync::Arc<std::sync::Mutex<std::fs::File>>>,
    options: &EncodingOptions,
    budget: ResourceBudget,
    progress: &(dyn Fn(u64, u64, Duration) + Sync),
) -> Result<FileRecord, String> {
    use creator_core::cc_026::rescale_media_ticks;
    use creator_ipc::{Envelope, Request, PROTOCOL_VERSION, queue, render::*};
    use creator_media::cc_038::{request_render_buffers, DeliveryReuse, RenderGrants};
    use sha2::{Digest as _, Sha256};
    use std::{fs::{File, OpenOptions}, io::{Read, Write}, num::NonZeroUsize, process::{Command, Stdio},
        sync::{Arc, RwLock, atomic::Ordering}, time::Instant};

    options.validate(profile)?;
    creator_compute::cc_131::plan_cpu_only_route(ctx, profile, &[Stage::Decode, Stage::Compose, Stage::Mix, Stage::Encode])
        .map_err(|err| match err {
            creator_contracts::Failure::Cancelled(_) => "Export cancelled.",
            _ => "Select an opaque BT.709 export with a compatible video and audio profile.",
        })?;
    let video = profile.video.as_ref().ok_or("Select a video profile.")?;
    let output_bytes=u64::from(video.width)*u64::from(video.height)*4;
    if budget.threads==0 || budget.ram_bytes<output_bytes.saturating_mul(8) {
        return Err("The Performance memory budget is too small for this output resolution.".into());
    }
    let render_budget=ResourceBudget{ram_bytes:budget.ram_bytes-output_bytes*4,..budget};
    let project_id = ctx.project.ok_or("The export has no project owner.")?;
    let job_id = ctx.job.ok_or("The export has no job owner.")?;
    if pins.0 != project_id.to_string() || pins.1 != plan.revision || ctx.revision != Some(plan.revision.0) {
        return Err("The export no longer belongs to this project revision.".into());
    }
    let check = || if ctx.cancelled.load(Ordering::Acquire) { Err("Export cancelled.".to_owned()) } else { Ok(()) };
    check()?;
    let delivery=DeliveryReuse::new(ctx,options.project_digest).map_err(|_|"Cannot establish the frozen delivery lease.")?;
    if plan.clips.is_empty() { return Err("Add a video or image source before exporting.".into()); }
    if plan.layout.style.radius != 0. || plan.layout.style.blur != 0. || plan.layout.style.shadow != 0.
        || !matches!(plan.layout.style.background, Background::None | Background::Solid(_))
        || !pins.3.is_empty()
    {
        return Err("This project uses effects or a background whose delivery renderer is not yet available. No output was replaced.".into());
    }
    if let Review::Blocked(reasons)=crate::cc_216::review_mov_webm_profiles(ctx,std::slice::from_ref(profile),options,&[])
        .map_err(|_|"The container capability review was cancelled or invalid.")? {
        return Err(reasons.join(" "));
    }

    let output = OpenOptions::new().write(true).create_new(true).open(staging)
        .map_err(|_| "Choose an unused staging file on the output volume.")?;
    drop(output);
    let root = staging.parent().ok_or("The output folder is unavailable.")?;
    let scratch = tempfile::Builder::new().prefix(".ccpro-encode-").tempdir_in(root)
        .map_err(|_| "Cannot reserve export scratch space.")?;
    // Keep the destination's native timestamp precision through the
    // video-only pass. A millisecond Matroska intermediate quantizes 60 FPS
    // before MP4 remuxing (540 frames became 540000/8999 FPS in actual export).
    let picture_path = scratch.path().join(format!("picture.{}", profile.container));
    let sound_path = scratch.path().join("sound.f32le");
    let encoder = options.video_encoder(profile)?;
    // CC-26 / CC-214.03. One exact integral clock resolves output frames,
    // authored cuts and project samples. Only final frame count rounds up.
    let mut clock = plan.mix.sample_rate.get();
    let mut clocks = vec![video.fps.numerator.get()];
    for clip in &plan.clips { clocks.extend([clip.sequence.start.rate.numerator.get(), clip.sequence.end_exclusive.rate.numerator.get()]); }
    for lane in &plan.mix.tracks { clocks.extend([lane.scope.start.rate.numerator.get(), lane.scope.end_exclusive.rate.numerator.get()]); }
    for map in &plan.maps {for segment in &map.segments{clocks.extend([segment.sequence.start.rate.numerator.get(),segment.sequence.end_exclusive.rate.numerator.get()]);}}
    for layer in plan.graphics.iter().chain(&plan.layout.layers) {
        let range = layer.placement.range;
        clocks.extend([range.start.rate.numerator.get(), range.end_exclusive.rate.numerator.get()]);
    }
    for n in clocks {
        let (mut a, mut b) = (clock, n);
        while b != 0 { (a, b) = (b, a % b); }
        clock = (clock / a).checked_mul(n).ok_or("The requested rational clock exceeds this renderer's supported range.")?;
    }
    let rate = Rate { numerator: NonZeroU32::new(clock).ok_or("Invalid clock.")?, denominator: NonZeroU32::MIN };
    let tick = |at, rounding| rescale_media_ticks(ctx, at, rate, rounding)
        .map(|at| at.ticks).map_err(|_| "Cannot map the project timing exactly.".to_owned());
    let mut end = 0i64;
    let mut boundaries = std::collections::BTreeSet::from([0i64]);
    for clip in &plan.clips {
        let a = tick(clip.sequence.start, Rounding::ExactOnly)?;
        let b = tick(clip.sequence.end_exclusive, Rounding::ExactOnly)?;
        if a < 0 || b <= a { return Err("The sequence has an invalid clip interval.".into()); }
        boundaries.extend([a, b]); end = end.max(b);
    }
    for lane in &plan.mix.tracks {
        boundaries.insert(tick(lane.scope.start, Rounding::ExactOnly)?);
        boundaries.insert(tick(lane.scope.end_exclusive, Rounding::ExactOnly)?);
        end = end.max(tick(lane.scope.end_exclusive, Rounding::ExactOnly)?);
    }
    for map in &plan.maps {
        for segment in &map.segments {
            boundaries.insert(tick(segment.sequence.start,Rounding::ExactOnly)?);
            boundaries.insert(tick(segment.sequence.end_exclusive,Rounding::ExactOnly)?);
        }
    }
    if end <= 0 { return Err("The project has no exportable duration.".into()); }
    let frame_step = u64::from(clock / video.fps.numerator.get()) * u64::from(video.fps.denominator.get());
    let frames = u64::try_from(end).map_err(|_| "Invalid project duration.")?.div_ceil(frame_step);
    let duration = end as f64 / f64::from(clock);
    let video_bitrate = options.video_bitrate(profile, duration)?;
    let mut cmd = Command::new(tool("ffmpeg")?);
    cmd.args(["-nostdin", "-hide_banner", "-loglevel", "error", "-nostats", "-xerror", "-threads"])
        .arg(budget.threads.max(1).to_string())
        .args(["-f", "rawvideo", "-pixel_format", "rgba", "-video_size"])
        .arg(format!("{}x{}", video.width, video.height))
        .arg("-framerate").arg(format!("{}/{}", video.fps.numerator, video.fps.denominator))
        .arg("-filter_threads").arg(budget.threads.clamp(1, 4).to_string())
        .args(["-i", "pipe:0", "-map", "0:v:0", "-an", "-vf",
            "scale=out_color_matrix=bt709:out_range=tv:flags=bicubic+accurate_rnd,format=yuv420p,setsar=1,setparams=range=tv:color_primaries=bt709:color_trc=bt709:colorspace=bt709", "-c:v", encoder, "-pix_fmt", "yuv420p", "-threads"])
        .arg(budget.threads.max(1).to_string());
    match encoder {
        "libx264" | "libx265" => {
            cmd.args(["-preset", options.compression.as_str()]);
            if options.rate_control == "Quality" { cmd.arg("-crf").arg(options.quality.to_string()); }
        }
        "libvpx-vp9" => {
            cmd.args(["-deadline", "good", "-row-mt", "1", "-cpu-used"])
                .arg(match options.compression.as_str() { "veryfast" => "5", "slow" => "0", _ => "2" });
            if options.rate_control == "Quality" { cmd.arg("-crf").arg(options.quality.to_string()); }
        }
        _ => return Err("The selected encoder is not part of the qualified CPU route.".into()),
    }
    if options.rate_control == "Quality" {
        if encoder == "libvpx-vp9" { cmd.args(["-b:v", "0"]); }
    } else { cmd.arg("-b:v").arg(video_bitrate.to_string()); }
    cmd.args(["-fps_mode", "cfr", "-color_primaries", "bt709", "-color_trc", "bt709", "-colorspace", "bt709", "-f"]).arg(&profile.container).arg("-y")
        .arg(&picture_path).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped()).env_remove("FFREPORT");
    #[cfg(windows)] { use std::os::windows::process::CommandExt; cmd.creation_flags(0x0800_0000); }
    let mut child = cmd.spawn().map_err(|_| "Cannot start the selected encoder.")?;
    let mut stdin = child.stdin.take().ok_or("The encoder did not open an input pipe.")?;
    let stderr = child.stderr.take().ok_or("The encoder did not open a diagnostic pipe.")?;
    let started = Instant::now();
    let rendered = std::thread::scope(|scope| -> Result<(), String> {
        let diagnostics = scope.spawn(move || { let mut pipe = stderr; let mut retained = Vec::new(); let mut buffer=[0u8;4096]; loop { let Ok(n)=pipe.read(&mut buffer) else {break}; if n==0 {break}; let keep=n.min(16_384usize.saturating_sub(retained.len())); retained.extend_from_slice(&buffer[..keep]); } retained });
        let producer = scope.spawn(|| -> Result<(), String> {
            let env = Envelope { protocol: PROTOCOL_VERSION, worker: creator_ipc::WorkerKind::Render,
                project_id, revision: plan.revision.0, job_id, lease_id: job_id, worker_generation: 1 };
            let (sender, receiver) = queue::bounded(env.worker, NonZeroUsize::new(1).unwrap());
            let mut slots = [Arc::default(), Arc::default()];
            let picture_plan = RenderPlan { revision: plan.revision, layout: plan.layout.clone(),
                clips: plan.clips.clone(), graphics: plan.graphics.clone(), maps: plan.maps.clone(),
                mix: MixPlan { trade_show: Default::default(), sample_rate: plan.mix.sample_rate, tracks: vec![], delay_samples: 0 } };
            // CC-07. Resolve only the authored image sources, once per export.
            // Keep each grant alive for the shared compositor and its final
            // identity check. The compositor counts these pixels in its budget.
            let mut artwork = std::collections::BTreeMap::new();
            let mut image_room = render_budget.ram_bytes;
            for source in plan.graphics.iter().chain(&plan.layout.layers).filter_map(|o| o.source) {
                check()?;
                let std::collections::btree_map::Entry::Vacant(slot) = artwork.entry(source.0) else {continue};
                let identity = pins.2.binary_search_by_key(&source.0, |m| m.id.0)
                    .map_err(|_| "Relink the graphic before exporting.")?;
                let media = &pins.2[identity];
                let info = media.metadata.as_ref().filter(|m| creator_probe::is_still(&m.format))
                    .ok_or("The selected graphic needs a supported still image.")?;
                let grant = grants.get(&source.0).ok_or("The graphic is not authorized.")?;
                let bytes = u64::from(info.width).checked_mul(u64::from(info.height))
                    .and_then(|n| n.checked_mul(4)).filter(|&n| n <= image_room / 2)
                    .ok_or("The Performance memory budget cannot hold the selected graphics.")?;
                let mut input = grant.lock().map_err(|_| "The graphic is unavailable.")?;
                let pixels = creator_probe::decode_still(&mut input, &creator_probe::MediaInfo {
                    duration_ms: 0, width: info.width, height: info.height,
                    format: info.format.clone(), streams: vec![],
                }, &ctx.cancelled)?;
                image_room -= bytes;
                slot.insert((source, media.original.sha256, grant, VideoResult {
                    seek_generation: 1, pts: 0, duration_ticks: NonZeroU32::MIN,
                    width: NonZeroU32::new(info.width).ok_or("Invalid graphic width.")?,
                    height: NonZeroU32::new(info.height).ok_or("Invalid graphic height.")?,
                    stride_bytes: info.width as usize * 4, pixel_format: PixelFormat::Rgba8,
                    color: ColorTags {primaries: 1, transfer: 13, matrix: 0, full_range: true},
                    alpha: AlphaMode::Straight, pixels: pixels.into_boxed_slice(),
                }));
            }
            let mut last_notice = Instant::now();
            let mut still_cache:Option<([u8;32],Vec<u8>)>=None;
            for index in 0..frames {
                check()?;
                let position = i64::try_from(index.checked_mul(frame_step).ok_or("Export duration overflow.")?)
                    .map_err(|_| "Export duration overflow.")?.min(end - 1);
                let clip = plan.clips.iter().find(|clip|
                    tick(clip.sequence.start, Rounding::Floor).is_ok_and(|a| a <= position)
                    && tick(clip.sequence.end_exclusive, Rounding::Ceiling).is_ok_and(|b| position < b));
                let Some(clip) = clip else {
                    let black = vec![0u8; video.width as usize * video.height as usize * 4];
                    stdin.write_all(&black).map_err(|_| "The encoder stopped accepting video.")?;
                    continue;
                };
                let media = pins.2.iter().find(|media| media.id == clip.source).ok_or("A sequence source is missing.")?;
                let file = grants.get(&media.id.0).ok_or("A sequence source is not authorized.")?;
                if let Some(info)=media.metadata.as_ref().filter(|info|creator_probe::is_still(&info.format)) {
                    // CC-214.01. A still has no video presentation-index packets.
                    // Decode its authorized original once and repeat its exact
                    // held image; never substitute a synthetic video stream.
                    if !plan.graphics.is_empty() || !plan.layout.layers.is_empty()
                        || plan.layout.style.padding!=0. || plan.layout.crop.origin.x!=0.
                        || plan.layout.crop.origin.y!=0. || plan.layout.crop.width!=1.
                        || plan.layout.crop.height!=1.
                    {return Err("Still-image export with authored crop, graphics or framing needs the shared still compositor. Simplify that image layout before exporting.".into());}
                    if still_cache.as_ref().is_none_or(|(id,_)|*id!=media.id.0) {
                        if u64::from(info.width)*u64::from(info.height)*12>image_room {
                            return Err("The Performance memory budget cannot hold this source image and output frame.".into());
                        }
                        let mut original=file.lock().map_err(|_|"The still-image grant is unavailable.")?;
                        let decoded=creator_probe::decode_still(&mut original,&creator_probe::MediaInfo{duration_ms:0,width:info.width,height:info.height,format:info.format.clone(),streams:vec![]},&ctx.cancelled)?;
                        let source=image::RgbaImage::from_raw(info.width,info.height,decoded).ok_or("Invalid still-image pixel layout.")?;
                        let scale=(video.width as f64/info.width as f64).min(video.height as f64/info.height as f64);
                        let width=(info.width as f64*scale).round().max(1.)as u32;
                        let height=(info.height as f64*scale).round().max(1.)as u32;
                        let image=image::imageops::resize(&source,width,height,image::imageops::FilterType::Lanczos3);
                        let color=match plan.layout.style.background{Background::Solid(color)=>color,_=>[0,0,0,255]};
                        let mut output=image::RgbaImage::from_pixel(video.width,video.height,image::Rgba([color[0],color[1],color[2],255]));
                        image::imageops::overlay(&mut output,&image,i64::from((video.width-width)/2),i64::from((video.height-height)/2));
                        still_cache=Some((media.id.0,output.into_raw()));
                    }
                    stdin.write_all(&still_cache.as_ref().unwrap().1).map_err(|_|"The encoder stopped accepting still frames.")?;
                    if last_notice.elapsed()>=Duration::from_millis(100)||index+1==frames{progress(index+1,frames,started.elapsed());last_notice=Instant::now();}
                    continue;
                }
                still_cache=None;
                let message = RenderRequest { project_digest: options.project_digest, sequence_id: 1,
                    ticks_per_second: rate.numerator, start_tick: position, end_tick: position + 1,
                    layout_id: 1, source_policy: SourcePolicy::Original, quality: Quality::Delivery,
                    output_profile: 1, seek_generation: 1 };
                let live = RwLock::new(Request { envelope: env, payload: message.clone() });
                let origin = (!artwork.is_empty()).then(|| Request { envelope: env, payload: message.clone() });
                let pending = sender.submit(Request { envelope: env, payload: message }, Instant::now() + Duration::from_secs(120))
                    .map_err(|_| "The render queue is unavailable.")?;
                let job = WorkerRequest { class: WorkClass::Background, demand: render_budget, generation: 1, version: PROTOCOL_VERSION,
                    worker: WorkerKind::Render, job: JobHandle { project_id: project_id.to_string(), revision: plan.revision, job_id: job_id.to_string() },
                    deadline: SystemTime::now() + Duration::from_secs(120), stage: Stage::Compose };
                let mut images = Vec::with_capacity(artwork.len());
                if let Some(origin) = &origin {
                    for (source, digest, grant, image) in artwork.values_mut() {
                        image.pts = position;
                        images.push((*source, *digest, *grant, origin, &*image));
                    }
                }
                request_render_buffers(ctx, &job, &picture_plan, receiver.try_recv().map_err(|_| "The render queue disconnected.")?,
                    &live, RenderGrants{source:media,original:Some(file),audio:&[],delivery:Some(&delivery)}, None, Some((pins, &pins.3, &images)), &mut slots)
                    .map_err(|fault| format!("The shared compositor could not render this frame: {fault:?}."))?;
                let pair = pending.poll(env).ok_or("The compositor did not return this frame.")?.result
                    .map_err(|fault| format!("The shared compositor rejected this frame: {fault:?}."))?;
                let frame = pair.0.as_ref().ok_or("The compositor returned no video frame.")?;
                if !matches!(frame.pixel_format, PixelFormat::Rgba8) { return Err("This output needs an unsupported high-bit-depth route.".into()); }
                // CC-213 / CC-214. Preserve the shared composition's centered
                // destination canvas; resample one bounded frame to final pixels.
                let target_aspect = video.width as f64 / video.height as f64;
                let w = frame.width.get(); let h = frame.height.get();
                let crop_w = w.min((h as f64 * target_aspect).round() as u32).max(1);
                let crop_h = h.min((w as f64 / target_aspect).round() as u32).max(1);
                if w==video.width&&h==video.height&&frame.stride_bytes==w as usize*4 {
                    stdin.write_all(&frame.pixels).map_err(|_|"The encoder stopped accepting video.")?;
                }else{
                    let image=image::ImageBuffer::<image::Rgba<u8>,&[u8]>::from_raw(w,h,&frame.pixels).ok_or("Invalid compositor pixel layout.")?;
                    let cropped=image::imageops::crop_imm(&image,(w-crop_w)/2,(h-crop_h)/2,crop_w,crop_h);
                    let output=image::imageops::resize(&*cropped,video.width,video.height,image::imageops::FilterType::Lanczos3);
                    stdin.write_all(output.as_raw()).map_err(|_|"The encoder stopped accepting video.")?;
                }
                if last_notice.elapsed() >= Duration::from_millis(100) || index + 1 == frames {
                    progress(index + 1, frames, started.elapsed()); last_notice = Instant::now();
                }
            }
            drop(stdin);
            Ok(())
        });
        let status = loop {
            if ctx.cancelled.load(Ordering::Acquire) { let _ = child.kill(); let _ = child.wait(); break Err("Export cancelled.".to_owned()); }
            match child.try_wait() {
                Ok(Some(status)) => break if status.success() { Ok(()) } else { Err("The video encoder failed. Check the selected profile and free disk space.".into()) },
                Ok(None) => std::thread::sleep(Duration::from_millis(20)),
                Err(_) => { let _ = child.kill(); let _ = child.wait(); break Err("The encoder process could not be monitored.".into()); }
            }
        };
        let result = producer.join().map_err(|_| "The render worker failed.".to_owned())?;
        let _ = diagnostics.join();
        result.and(status)
    });
    rendered?;

    // CC-41 / CC-214.05. Audio uses the same gain, ducking and limiter as
    // preview. Separate fd grants permit narration/music from different files.
    if profile.audio_codec.is_some() {
        let mut pcm = File::create(&sound_path).map_err(|_| "Cannot stage the shared audio mix.")?;
        let env = Envelope { protocol: PROTOCOL_VERSION, worker: creator_ipc::WorkerKind::Render,
            project_id, revision: plan.revision.0, job_id, lease_id: job_id, worker_generation: 1 };
        let (sender, receiver) = queue::bounded(env.worker, NonZeroUsize::new(1).unwrap());
        let mut slots = [Arc::default(), Arc::default()];
        let mut position = 0i64;
        while position < end {
            check()?;
            let next_edge = boundaries.range((position+1)..).next().copied().unwrap_or(end);
            // Offline delivery amortizes process startup over up to one
            // second, bounded by available sample buffers and authored edges.
            let block_samples=(budget.ram_bytes/32).min(u64::from(plan.mix.sample_rate.get())).max(1);
            let block_ticks=(u128::from(block_samples)*u128::from(clock)/u128::from(plan.mix.sample_rate.get())).max(1).min(i64::MAX as u128)as i64;
            let next=position.saturating_add(block_ticks).min(next_edge).min(end);
            let active = plan.mix.tracks.iter().filter(|lane| !lane.muted
                && tick(lane.scope.start, Rounding::Floor).is_ok_and(|a| a <= position)
                && tick(lane.scope.end_exclusive, Rounding::Ceiling).is_ok_and(|b| b >= next)).collect::<Vec<_>>();
            let primary = if active.iter().any(|lane|matches!(lane.role,AudioRole::Music))
                &&active.iter().filter(|lane|matches!(lane.role,AudioRole::Voice)).count()==1 {
                active.iter().find(|lane|matches!(lane.role,AudioRole::Voice))
            }else{active.first()};
            if let Some(lane) = primary {
                let media = pins.2.iter().find(|media| media.id == lane.source).ok_or("An audio source is missing.")?;
                let file = grants.get(&media.id.0).ok_or("An audio source is not authorized.")?;
                let audio_grants = pins.2.iter().filter(|m| m.id != media.id)
                    .filter_map(|m| grants.get(&m.id.0).map(|file| (m, file))).collect::<Vec<_>>();
                let message = RenderRequest { project_digest: options.project_digest, sequence_id: 1,
                    ticks_per_second: rate.numerator, start_tick: position, end_tick: next,
                    layout_id: 1, source_policy: SourcePolicy::Original, quality: Quality::Delivery,
                    output_profile: 1, seek_generation: 1 };
                let live = RwLock::new(Request { envelope: env, payload: message.clone() });
                let pending = sender.submit(Request { envelope: env, payload: message }, Instant::now()+Duration::from_secs(120))
                    .map_err(|_| "The audio queue is unavailable.")?;
                let job = WorkerRequest { class: WorkClass::Background, demand: budget, generation: 1, version: PROTOCOL_VERSION,
                    worker: WorkerKind::Render, job: JobHandle { project_id: project_id.to_string(), revision: plan.revision, job_id: job_id.to_string() },
                    deadline: SystemTime::now()+Duration::from_secs(120), stage: Stage::Mix };
                request_render_buffers(ctx, &job, plan, receiver.try_recv().map_err(|_| "The audio queue disconnected.")?, &live,
                    RenderGrants { source: media, original: Some(file), audio: &audio_grants, delivery:Some(&delivery) }, None, None, &mut slots)
                    .map_err(|fault| format!("The shared mixer could not render this interval: {fault:?}."))?;
                let pair = pending.poll(env).ok_or("The mixer returned no interval.")?.result
                    .map_err(|fault| format!("The shared mixer rejected this interval: {fault:?}."))?;
                let audio = pair.1.as_ref().ok_or("The mixer returned no audio.")?;
                #[cfg(target_endian="little")]
                pcm.write_all(bytemuck::cast_slice(&audio.samples)).map_err(|_|"Cannot write the shared audio mix.")?;
                #[cfg(target_endian="big")]
                {let bytes=audio.samples.iter().flat_map(|sample|sample.to_le_bytes()).collect::<Vec<_>>();pcm.write_all(&bytes).map_err(|_|"Cannot write the shared audio mix.")?;}
            } else {
                let count = |t| ((t as i128 * i128::from(plan.mix.sample_rate.get()) + i128::from(clock)-1)/i128::from(clock)) as i64;
                let zeros = vec![0u8; usize::try_from(count(next)-count(position)).map_err(|_| "Invalid audio interval.")?*8];
                pcm.write_all(&zeros).map_err(|_| "Cannot write the silent audio interval.")?;
            }
            position = next;
        }
        pcm.sync_all().map_err(|_| "Cannot flush the shared audio mix.")?;
    }
    check()?;
    delivery.finish(ctx).map_err(|fault|format!("An original failed final delivery verification: {fault:?}."))?;
    let mut mux = Command::new(tool("ffmpeg")?);
    mux.args(["-nostdin", "-hide_banner", "-v", "error", "-xerror", "-i"]).arg(&picture_path);
    if let Some(audio) = &profile.audio_codec {
        mux.args(["-f", "f32le", "-ar"]).arg(plan.mix.sample_rate.to_string()).args(["-ac", "2", "-i"]).arg(&sound_path)
            .args(["-map", "0:v:0", "-map", "1:a:0", "-c:v", "copy", "-c:a", audio_encoder(audio)?])
            .arg("-ar").arg(profile.audio_rate.ok_or("Select an audio sample rate.")?.to_string())
            .arg("-ac").arg(options.channels.to_string());
        if !audio.starts_with("pcm_") && audio != "alac" { mux.arg("-b:a").arg(options.audio_bitrate.to_string()); }
        if audio == "opus" { mux.arg("-compression_level").arg(options.audio_quality.to_string()); }
    } else { mux.args(["-map", "0:v:0", "-c:v", "copy", "-an"]); }
    if matches!(profile.container.as_str(), "mp4" | "mov") { mux.args(["-movflags", "+faststart"]); }
    mux.args(["-map_metadata", "-1", "-t"]).arg(format!("{duration:.9}"))
        .arg("-f").arg(&profile.container).arg("-y").arg(staging);
    capture(ctx, mux, 4096, Duration::from_secs(3600), None)?;
    let mut file = File::open(staging).map_err(|_| "The encoder produced no output.")?;
    // CC-221 synchronizes staged bytes alongside verification before publication.
    let mut digest = Sha256::new(); let mut buffer = [0u8;65_536]; let mut bytes=0u64;
    loop { check()?; let n=file.read(&mut buffer).map_err(|_| "Cannot verify the encoded output.")?; if n==0 { break; } digest.update(&buffer[..n]); bytes+=n as u64; }
    if bytes==0 { return Err("The encoder produced an empty output.".into()); }
    Ok(FileRecord { path: staging.to_owned(), sha256: digest.finalize().into(), bytes })
}

/// CC-214 / CC-216. Runtime-only controls do not alter the persisted profile schema.
#[derive(Clone, Debug)]
pub struct EncodingOptions {
    pub rate_control: String,
    pub quality: u8,
    pub compression: String,
    pub audio_bitrate: u64,
    pub channels: u16,
    pub audio_quality: u8,
    pub target_bytes: Option<u64>,
    pub project_digest: [u8;32],
}
pub type ScenePins = (String, Revision, Vec<MediaSource>, Vec<DependencyVersion>, std::collections::BTreeMap<u128, (Vec<Overlay>, Vec<(Region, [u8;3])>)>);
/// CC-214.01. Export shares the authored scene compiler with preview.
pub fn compile_scene(ctx: &TaskContext, snapshot: &ProjectSnapshot, layout: &LayoutVariant) -> Result<(ScenePlan, ScenePins), String> {
    let intent=&snapshot.settings.intent;
    // CC-07 applies approved timed captions after verifying both clean layer stacks.
    if intent.effects.iter().any(|effect|effect.enabled)||intent.ducking.is_some() {
        return Err("This project contains enabled effects or custom ducking that the shared delivery evaluator cannot yet reproduce. No output was replaced.".into());
    }
    creator_media::cc_039::compile_shared_scene(ctx, snapshot, layout, &[], &[])
        .map_err(|fault| format!("The project cannot be compiled for delivery: {fault:?}."))
}
impl EncodingOptions {
    pub fn validate(&self, profile: &DeliveryProfile) -> Result<(), String> {
        let video=profile.video.as_ref().ok_or("Select a video profile.")?;
        if video.width<16 || video.height<16 || video.width>8192 || video.height>8192 || video.width%2!=0 || video.height%2!=0 {
            return Err("Use even output dimensions between 16 and 8192 pixels.".into());
        }
        let fps=video.fps.numerator.get() as f64/video.fps.denominator.get() as f64;
        if !(1.0..=240.0).contains(&fps) || video.alpha_mode!="opaque" || video.pixel_aspect.numerator!=video.pixel_aspect.denominator {
            return Err("Choose 1–240 FPS, square pixels and opaque video for this export route.".into());
        }
        self.video_encoder(profile)?;
        if !["Quality","Bitrate","Target size"].contains(&self.rate_control.as_str()) || self.quality>51
            || !["veryfast","medium","slow"].contains(&self.compression.as_str()) || ![1,2].contains(&self.channels) || self.audio_quality>10 {
            return Err("The export quality, compression or channel selection is invalid.".into());
        }
        if let Some(audio)=&profile.audio_codec {
            let compatible=match profile.container.as_str() { "mp4"=>audio=="aac", "mov"=>["aac","pcm_s16le","pcm_s24le","alac"].contains(&audio.as_str()), "webm"=>["opus","vorbis"].contains(&audio.as_str()), _=>false };
            if !compatible { return Err("The selected audio codec is incompatible with this container.".into()); }
            let rate=profile.audio_rate.ok_or("Select an audio sample rate.")?.get();
            if ![8000,16000,22050,24000,32000,44100,48000,88200,96000].contains(&rate) || (audio=="opus" && rate!=48000) {
                return Err("The selected sample rate is not supported by this audio codec.".into());
            }
            if !(16_000..=1_536_000).contains(&self.audio_bitrate) { return Err("Choose an audio bitrate between 16 and 1536 kbps.".into()); }
        }
        if self.rate_control=="Bitrate" && !profile.bitrate.is_some_and(|b| (100_000..=1_000_000_000).contains(&b)) {
            return Err("Choose a video bitrate between 100 kbps and 1 Gbps.".into());
        }
        if self.rate_control=="Target size" && self.target_bytes.is_none_or(|bytes| bytes<128*1024) { return Err("Enter a target size of at least 0.125 MiB.".into()); }
        if self.rate_control=="Target size"&&profile.audio_codec.as_deref()==Some("alac"){return Err("Choose AAC, Opus, Vorbis or fixed-rate PCM audio for target-size estimation; ALAC size depends on content.".into());}
        Ok(())
    }
    pub fn video_encoder(&self, profile:&DeliveryProfile)->Result<&'static str,String> {
        let codec=profile.video.as_ref().ok_or("Select video settings.")?.codec.as_str();
        match (profile.container.as_str(),codec) { ("mp4"|"mov","h264")=>Ok("libx264"), ("mp4"|"mov","hevc")=>Ok("libx265"), ("webm","vp9")=>Ok("libvpx-vp9"), _=>Err("Choose H.264/HEVC for MP4 or MOV, or VP9 for WebM.".into()) }
    }
    pub fn video_bitrate(&self,profile:&DeliveryProfile,seconds:f64)->Result<u64,String> {
        if self.rate_control!="Target size" { return Ok(profile.bitrate.unwrap_or(8_000_000)); }
        if !seconds.is_finite() || seconds<=0. {return Err("A known duration is required for target-size export.".into());}
        let total=self.target_bytes.ok_or("Enter a target size.")? as f64*8./seconds*0.97;
        let audio=self.audio_bitrate(profile) as f64;
        if total-audio<100_000. {return Err("The target size is too small for the duration and selected audio quality.".into());}
        Ok((total-audio).min(1_000_000_000.) as u64)
    }
    pub fn audio_bitrate(&self,profile:&DeliveryProfile)->u64 {
        match profile.audio_codec.as_deref(){
            None=>0,
            Some("pcm_s16le")=>u64::from(profile.audio_rate.map_or(48_000,NonZeroU32::get))*u64::from(self.channels)*16,
            Some("pcm_s24le")=>u64::from(profile.audio_rate.map_or(48_000,NonZeroU32::get))*u64::from(self.channels)*24,
            _=>self.audio_bitrate,
        }
    }
}
pub fn audio_encoder(codec:&str)->Result<&'static str,String> {
    match codec {"aac"=>Ok("aac"),"opus"=>Ok("libopus"),"vorbis"=>Ok("libvorbis"),"pcm_s16le"=>Ok("pcm_s16le"),"pcm_s24le"=>Ok("pcm_s24le"),"alac"=>Ok("alac"),_=>Err("The audio codec is unavailable in this export route.".into())}
}
/// CC-214 / CC-216. Resolve the exact local media executable; never search PATH.
pub fn tool(name:&str)->Result<std::path::PathBuf,String> {
    creator_probe::tool(name)
}
// CC-135 / CC-214-sub-1. Match diagnostic categories only. Never put
// FFmpeg's stderr (which can include user paths) into public job reports.
const STORAGE_ERRORS: &[&str] = &[
    "no space left", "disk full", "quota exceeded", "permission denied",
    "input/output error", "error writing", "error closing file", "read-only file system",
];
const INPUT_ERRORS: &[&str] = &[
    "invalid data", "corrupt", "invalid nal", "error reading input", "error while decoding",
];
const DEVICE_ERRORS: &[&str] = &[
    "device lost", "device removed", "cuda_error", "nvenc error", "nv_enc_err",
    "openencodesessionex failed", "no capable devices", "device busy",
    "failed to initialise vaapi", "amf_fail", "cannot create compression session",
    "hardware encoder failed", "cannot load libcuda", "cannot load libnvidia-encode",
    "no cuda capable devices", "driver does not support the required nvenc",
    "cannot load nvcuda", "failed to load amfrt", "amf failed to initialise",
    "amf not available", "createcomponent(amfvideoencoder", "no va display found",
    "failed to create a vaapi device", "initialisation failure: device",
    "nvenc api", "cannot init cuda", "cuinit(", "failed to initialise cuda",
    "failed to create compression session", "cannot load amfrt", "amfrt64.dll",
    "no device available for decoder", "error creating a cuda device",
];
pub const DEVICE_FAILURE: &str = "The media device is unavailable for this operation.";
const STORAGE_FAILURE: &str = "Cannot write the export. Check free disk space and folder permissions.";
const INPUT_FAILURE: &str = "The original media could not be decoded. Check the source file.";

/// CC-214 / CC-216 / CC-221. Bounded diagnostics with cancellation while a child runs.
pub fn capture(ctx:&TaskContext,mut command:std::process::Command,limit:usize,timeout:Duration, frames:Option<(&(dyn Fn(u64) + Sync), Option<&str>)>)->Result<Vec<u8>,String> {
    use std::{io::Read,process::Stdio,sync::atomic::{AtomicBool,Ordering},time::Instant};
    command.stdout(Stdio::piped())
        .stderr(if frames.is_some() { Stdio::piped() } else { Stdio::null() })
        .env_remove("FFREPORT");
    #[cfg(windows)] {use std::os::windows::process::CommandExt;command.creation_flags(0x0800_0000);}
    let mut child=command.spawn().map_err(|_|"Cannot start the installed media tool.")?;
    let output=child.stdout.take().ok_or("The media tool opened no output pipe.")?;
    let large=AtomicBool::new(false);let start=Instant::now();
    // CC-06.03. Full exports time out on inactivity, never elapsed
    // programme length. Short probes keep their hard deadlines.
    let last_advance = std::sync::atomic::AtomicU64::new(0);
    let long_export = timeout == Duration::from_secs(86400) || matches!(frames, Some((_, Some(_))));
    std::thread::scope(|scope| {
        let diagnostics = child.stderr.take().map(|pipe| scope.spawn(move || {
            use std::io::{BufRead, BufReader};
            let mut pipe = BufReader::new(pipe);
            let mut bytes = Vec::new();
            let mut checked = 0u64;
            let mut valid = true;
            if let Some((_, Some(space))) = frames {
                // CC-221.03. Consume showinfo in the same strict decode. Side
                // data can span very long lines. Never buffer a whole movie
                // or retain decoder text outside this process.
                let mut line = Vec::new();
                let mut continued = false;
                loop {
                    line.clear();
                    if Read::take(&mut pipe, 4096).read_until(b'\n', &mut line)? == 0 { break; }
                    let start = !continued;
                    continued = !line.ends_with(b"\n");
                    bytes.extend_from_slice(&line[..line.len().min(32768 - bytes.len())]);
                    if !start || !line.starts_with(b"[Parsed_showinfo_") { continue; }
                    let text = String::from_utf8_lossy(&line);
                    let field = |key: &str| text.split_ascii_whitespace().find_map(|word| word.strip_prefix(key));
                    if let Some(range) = field("color_range:") {
                        checked += 1;
                        valid &= matches!(range, "tv" | "unknown")
                            && field("color_space:") == Some(space)
                            && field("color_primaries:") == Some("bt709")
                            && field("color_trc:") == Some("bt709");
                    }
                }
            } else {
                (&mut pipe).take(32768).read_to_end(&mut bytes)?;
                std::io::copy(&mut pipe, &mut std::io::sink())?;
            }
            Ok::<_,std::io::Error>((String::from_utf8_lossy(&bytes).to_ascii_lowercase(), checked, valid))
        }));
        let reader = scope.spawn(|| -> std::io::Result<Vec<u8>> {
            let mut bytes = Vec::new();
            if let Some((notify, _)) = frames {
                // FFmpeg -progress can run for hours. Retain only the last frame
                // count and bound each line, independent of the export duration.
                use std::io::{BufRead, BufReader};
                let mut pipe = BufReader::new(output);
                let mut line = String::new();
                let mut last_time = 0u64;
                loop {
                    line.clear();
                    if Read::take(&mut pipe, 4097).read_line(&mut line)? == 0 { break; }
                    if line.len() > 4096 {
                        large.store(true, Ordering::Release);
                        break;
                    }
                    if long_export
                        && let Some(us) = line.strip_prefix("out_time_us=").and_then(|v| v.trim().parse::<u64>().ok())
                        && us > last_time
                    {
                        last_time = us;
                        last_advance.store(start.elapsed().as_secs(), Ordering::Relaxed);
                    }
                    if let Some(n) = line.strip_prefix("frame=").and_then(|v| v.trim().parse().ok()) {
                        notify(n);
                        bytes.clear();
                        bytes.extend_from_slice(line.as_bytes());
                    }
                }
            } else {
                output.take(limit as u64 + 1).read_to_end(&mut bytes)?;
                if bytes.len() > limit { large.store(true, Ordering::Release); }
            }
            Ok(bytes)
        });
        let result=loop {
            let idle = start.elapsed().saturating_sub(Duration::from_secs(last_advance.load(Ordering::Relaxed)));
            if ctx.cancelled.load(Ordering::Acquire)||idle>timeout||large.load(Ordering::Acquire){let _=child.kill();let _=child.wait();break Err(if ctx.cancelled.load(Ordering::Acquire){"Export cancelled."}else{"The media tool exceeded its output or time limit."}.to_owned());}
            match child.try_wait() {
                Ok(Some(status)) => {
                    let (log, checked, valid) = diagnostics.and_then(|reader| reader.join().ok()?.ok()).unwrap_or_default();
                    if status.success() {
                        if matches!(frames, Some((_, Some(_)))) && (!valid || checked == 0) {
                            break Err("Decoded frame color metadata is missing or differs from the selected profile.".to_owned());
                        }
                        break Ok(checked);
                    }
                    let contains = |terms: &[&str]| terms.iter().any(|term| log.contains(term));
                    let message = if contains(STORAGE_ERRORS) {
                        STORAGE_FAILURE
                    } else if contains(INPUT_ERRORS) {
                        INPUT_FAILURE
                    } else if contains(DEVICE_ERRORS) || (frames.is_some() && status.code().is_none()) {
                        DEVICE_FAILURE
                    } else {
                        "The installed media tool could not process the requested output."
                    };
                    break Err(message.to_owned());
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(20)),
                Err(_) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err("The media tool could not be monitored.".into());
                }
            }
        };
        let bytes=reader.join().map_err(|_|"The media response reader failed.")?.map_err(|_|"Cannot read the media response.")?;
        let checked = result?;
        if matches!(frames, Some((_, Some(_)))) && std::str::from_utf8(&bytes).ok()
            .and_then(|v| v.strip_prefix("frame=")).and_then(|v| v.trim().parse::<u64>().ok()) != Some(checked)
        {
            return Err("The color check did not cover every decoded frame.".into());
        }
        Ok(bytes)
    })
}
pub fn available_encoders(ctx:&TaskContext)->Result<std::sync::Arc<std::collections::BTreeSet<String>>,String>{
    // CC-213. Container preflight and delivery query the same binary.
    // Cache its compiled encoders only. Device and driver readiness must
    // still be established for each job by the actual render attempt.
    use std::sync::{Arc, Mutex, atomic::Ordering};
    type Inventory = (std::path::PathBuf, u64, std::time::SystemTime, Arc<std::collections::BTreeSet<String>>);
    static LAST: Mutex<Option<Inventory>> = Mutex::new(None);
    if ctx.cancelled.load(Ordering::Acquire) { return Err("Export cancelled.".into()); }
    let executable=tool("ffmpeg")?;
    let identity=executable.metadata().ok().and_then(|m|Some((m.len(),m.modified().ok()?)));
    if let Ok(last)=LAST.lock()
        && let Some((path,len,stamp,names))=&*last
        && *path==executable && identity==Some((*len,*stamp)) {
        return Ok(names.clone());
    }
    let mut command=std::process::Command::new(&executable);
    command.args(["-hide_banner","-encoders"]).stdin(std::process::Stdio::null());
    let bytes=capture(ctx,command,1024*1024,Duration::from_secs(15), None)?;
    let names=Arc::new(String::from_utf8_lossy(&bytes).lines().filter_map(|line|{
        let mut fields=line.split_ascii_whitespace();
        let flags=fields.next()?;
        let name=fields.next()?;
        (flags.len()==6 && (flags.starts_with('V')||flags.starts_with('A')) && name!="=").then(||name.to_owned())
    }).collect::<std::collections::BTreeSet<_>>());
    if !names.is_empty() && let Some((len,stamp))=identity && let Ok(mut last)=LAST.lock() {
        *last=Some((executable,len,stamp,names.clone()));
    }
    Ok(names)
}
// CC-84 / CC-214. Bounded, process-local constant-rate packet indexes.
// Identity, native time base, ticks/frame, frame count and sync frames.
pub type TimingIndex = (([u8; 32], u64), (u32, u32), u64, u64, Vec<u32>);
pub static TIMING: std::sync::Mutex<std::collections::VecDeque<TimingIndex>> =
    std::sync::Mutex::new(std::collections::VecDeque::new());

/// CC-214-sub-1. Fast delivery for an unedited authorized original. The caller
/// synthesizes exactly one full-duration occurrence only for selected-source
/// export. Authored compositions continue through the shared CPU evaluator.
pub fn encode_accelerated_mp4(
    ctx: &TaskContext,
    plan: &RenderPlan,
    profile: &DeliveryProfile,
    staging: &Path,
    pins: &ScenePins,
    source: &std::sync::Mutex<std::fs::File>,
    options: &EncodingOptions,
    budget: ResourceBudget,
    mode: creator_resources::Mode,
    high_quality: bool,
    progress: &(dyn Fn(u64, u64, Duration, &'static str) + Sync),
) -> Result<Option<FileRecord>, String> {
    use creator_resources::Mode;
    use sha2::{Digest as _, Sha256};
    use std::{
        fs::File,
        io::{BufRead, BufReader, Read, Seek},
        process::{Command, Stdio},
        sync::atomic::Ordering,
        time::Instant,
    };
    options.validate(profile)?;
    creator_compute::cc_131::plan_cpu_only_route(ctx, profile, &[Stage::Decode, Stage::Compose, Stage::Mix, Stage::Encode])
        .map_err(|err| match err {
            creator_contracts::Failure::Cancelled(_) => "Export cancelled.",
            _ => "Select an opaque BT.709 export with a compatible video and audio profile.",
        })?;
    let video = profile.video.as_ref().ok_or("Missing export profile.")?;
    let [clip] = plan.clips.as_slice() else {
        return Ok(None);
    };
    let pixels = u64::from(video.width) * u64::from(video.height);
    if video.color_space != "bt709"
        || plan.mix.delay_samples != 0
        || plan.mix.tracks.len() > 1
        || plan.mix.tracks.iter().any(|a| {
            a.source != clip.source
                || a.muted
                || a.scope.end_exclusive != clip.sequence.end_exclusive
                || !a.gain.points.is_empty()
                || a.scope.start.ticks != 0
        })
        || clip.sequence != clip.original
        || clip.original.start.ticks != 0
        || !plan.graphics.is_empty()
        || !plan.layout.layers.is_empty()
        || !plan.maps.is_empty()
        || !pins.3.is_empty()
        || !pins.4.is_empty()
        || budget.threads == 0
        || budget.ram_bytes < pixels * 96
        || options.project_digest == [0; 32]
    {
        return Ok(None);
    }
    if ctx.project.map(|p| p.to_string()).as_ref() != Some(&pins.0)
        || ctx.revision != Some(plan.revision.0)
        || pins.1 != plan.revision
        || ctx.job.is_none()
    {
        return Err("The export no longer belongs to this project revision.".into());
    }
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err("Export cancelled.".to_owned())
        } else {
            Ok(())
        }
    };
    check()?;
    let end = clip.original.end_exclusive;
    let n = u128::try_from(end.ticks).map_err(|_| "Invalid video duration.")?
        * u128::from(end.rate.denominator.get())
        * u128::from(video.fps.numerator.get());
    let d = u128::from(end.rate.numerator.get()) * u128::from(video.fps.denominator.get());
    // Include the last partial picture, just like the scene evaluator.
    if n == 0 {
        return Ok(None);
    }
    let frames = u64::try_from(n.div_ceil(d)).map_err(|_| "Export too long.")?;
    let seconds = end.ticks as f64 * f64::from(end.rate.denominator.get())
        / f64::from(end.rate.numerator.get());
    let file = source
        .lock()
        .map_err(|_| "The authorized original is busy.")?;
    let input = |grant: &File| -> Result<Stdio, String> {
        let mut handle = grant
            .try_clone()
            .map_err(|_| "Cannot open the authorized input.")?;
        handle
            .rewind()
            .map_err(|_| "Cannot rewind the authorized input.")?;
        Ok(Stdio::from(handle))
    };
    let probe = tool("ffprobe")?;
    let ffmpeg = tool("ffmpeg")?;
    let mut inspect = Command::new(&probe);
    inspect.stdin(input(&file)?).args([
        "-v",
        "error",
        "-threads",
        "1",
        "-protocol_whitelist",
        "fd",
        "-f",
        "mov",
        "-show_streams",
        "-of",
        "json",
        "-i",
        "fd:",
    ]);
    let Ok(bytes) = capture(ctx, inspect, 128 * 1024, Duration::from_secs(15), None) else {
        check()?;
        return Ok(None);
    };
    let info: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|_| "Invalid input stream inventory.")?;
    let Some(streams) = info["streams"].as_array() else {
        return Ok(None);
    };
    let Some(v) = streams.first() else {
        return Ok(None);
    };
    let sd = v["color_space"].as_str().unwrap_or("smpte170m");
    // CC-214.02 / CC-214-sub-1.03. A simple, full-frame resize can
    // stay in the streaming YUV pipeline. Crops and authored
    // transforms still require the shared scene compositor.
    let (Some(sw), Some(sh)) = (v["width"].as_u64(), v["height"].as_u64()) else {
        return Ok(None);
    };
    let (dw, dh) = (u64::from(video.width), u64::from(video.height));
    let resize = (sw, sh) != (dw, dh);
    if streams.len() != 1 + plan.mix.tracks.len()
        || clip.stream != 0
        || v["codec_name"] != "h264"
        || v["pix_fmt"] != "yuv420p"
        || sw == 0 || sh == 0 || sw > 16384 || sh > 16384
        || budget.ram_bytes < sw * sh * 96
        || v["sample_aspect_ratio"]
            .as_str()
            .is_some_and(|r| r != "1:1")
        || v["field_order"]
            .as_str()
            .is_some_and(|r| r != "progressive" && r != "unknown")
        || v["color_range"] == "pc"
        || !matches!(sd, "bt709" | "smpte170m" | "bt470bg")
        || !matches!(v["color_transfer"].as_str(), None | Some("bt709"))
        || !matches!(v["color_primaries"].as_str(), None | Some("bt709"))
        || streams.iter().any(|s| s["start_time"] != "0.000000")
        || streams.get(1).is_some_and(|a| {
            a["codec_name"] != "aac"
                || a["sample_rate"] != "48000"
                || a["channels"] != 2
                || plan.mix.tracks[0].stream != 1
        })
    {
        return Ok(None);
    }
    let fps = format!("{}/{}", video.fps.numerator, video.fps.denominator);
    let baked = high_quality && video.codec == "h264" && options.rate_control == "Quality"
        && pins
            .2
            .iter()
            .any(|m| m.id == clip.source && m.display_name.as_deref() == Some("Recording.mp4"));
    // Both untouched maximum-fidelity presets can preserve an exact
    // matching picture. Average FPS alone cannot rule out variable PTS.
    // Check every packet on the original clock, allowing reordered B frames.
    let copy = high_quality && video.codec == "h264" && options.rate_control == "Quality"
        && options.quality == 16 && profile.container == "mp4"
        && !resize
        && sd == "bt709" && v["color_transfer"]=="bt709" && v["color_primaries"]=="bt709"
        && v["r_frame_rate"] == fps
        && v["avg_frame_rate"] == fps
        && v["nb_frames"].as_str().and_then(|s| s.parse::<u64>().ok()) == Some(frames)
        && frames <= 1_000_000
        && (|| -> Option<bool> {
            let (num, den) = v["time_base"].as_str()?.split_once('/')?;
            let ticks = den.parse::<u64>().ok()?.checked_mul(u64::from(video.fps.denominator.get()))?;
            let scale = num.parse::<u64>().ok()?.checked_mul(u64::from(video.fps.numerator.get()))?;
            if scale == 0 || ticks < scale || ticks % scale != 0 { return None; }
            let step = ticks / scale;
            if let Some(source) = pins.2.iter().find(|m| m.id == clip.source)
                && let Ok(index) = TIMING.lock()
                && index.iter().any(|(id, clock, spacing, count, _)| {
                    *id == (source.original.sha256, source.original.bytes)
                        && *clock == (num.parse().unwrap_or_default(), den.parse().unwrap_or_default())
                        && *spacing == step && *count == frames
                })
            {
                return Some(true);
            }
            let mut packets = Command::new(&probe);
            packets.stdin(input(&file).ok()?).args(["-v", "error", "-protocol_whitelist", "fd",
                "-f", "mov", "-select_streams", "v:0", "-show_entries", "packet=pts,duration",
                "-of", "csv=p=0", "-i", "fd:"]);
            let limit = (budget.ram_bytes / 64).min(16 << 20) as usize;
            let bytes = capture(ctx, packets, limit, Duration::from_secs(30), None).ok()?;
            let mut seen = vec![false; frames as usize];
            for row in std::str::from_utf8(&bytes).ok()?.lines() {
                let (pts, duration) = row.split_once(',')?;
                let pts = pts.parse::<u64>().ok()?;
                if pts % step != 0 || duration.parse::<u64>().ok()? != step { return None; }
                let entry = seen.get_mut(usize::try_from(pts / step).ok()?)?;
                if std::mem::replace(entry, true) { return None; }
            }
            Some(seen.into_iter().all(|present| present))
        })().unwrap_or(false);
    check()?;
    let audio = profile.audio_codec.is_some();
    let silent = streams.len() == 1;
    let available = available_encoders(ctx)?;
    let software = options.video_encoder(profile)?;
    let sound = profile.audio_codec.as_deref().map(audio_encoder).transpose()?;
    let bitrate = options.video_bitrate(profile, seconds)?.to_string();
    let quality = options.rate_control == "Quality";
    if !copy && !available.contains(software) {
        return Err("The required software video encoder is unavailable. Check the installed runtime.".into());
    }
    if sound.is_some_and(|codec| !available.contains(codec)) {
        return Err("The selected audio encoder is unavailable.".into());
    }
    let amd = if mode != Mode::Cpu && !copy && cfg!(target_os = "linux") {
        std::fs::read_dir("/sys/class/drm")
            .into_iter()
            .flatten()
            .flatten()
            .find_map(|entry| {
                let name = entry.file_name();
                if !name.to_str()?.starts_with("renderD")
                    || std::fs::read_to_string(entry.path().join("device/vendor"))
                        .ok()?
                        .trim()
                        != "0x1002"
                {
                    return None;
                }
                Some(Path::new("/dev/dri").join(name))
            })
    } else {
        None
    };
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Scale { Standard, Cuda, Nvdec, Mlx }
    let cpu_label = match software {
        "libx265" => "CPU · x265",
        "libvpx-vp9" => "CPU · VP9",
        _ => "CPU · x264",
    };
    let cpu = (software, cpu_label, Backend::Cpu, Scale::Standard);
    let mut candidates = Vec::new();
    if !copy && mode != Mode::Cpu && video.codec != "vp9" {
        let hevc = video.codec == "hevc";
        let nv = if hevc { "hevc_nvenc" } else { "h264_nvenc" };
        let va = if hevc { "hevc_vaapi" } else { "h264_vaapi" };
        let amf = if hevc { "hevc_amf" } else { "h264_amf" };
        let vt = if hevc { "hevc_videotoolbox" } else { "h264_videotoolbox" };
        if cfg!(all(
            target_arch = "x86_64",
            any(target_os = "linux", target_os = "windows")
        )) {
            // Exercise decoder, device surfaces, scaler and encoder as a
            // unit. A failed device decode still leaves upload + NVENC.
            if sd == "bt709" && sw * sh >= 1920 * 1080
                && sw >= dw && sh >= dh {
                candidates.push((nv, if resize { "NVDEC · CUDA scale · NVENC" } else { "NVDEC · NVENC" },
                    Backend::Nvenc, Scale::Nvdec));
            }
            if resize && sw * dh == sh * dw {
                candidates.push((nv, "CUDA scale · NVIDIA NVENC", Backend::Nvenc, Scale::Cuda));
            }
            // A cold CUDA compiler or missing scale_cuda filter needn't
            // rule out the fixed-function encoder on the same card.
            candidates.push((nv, if resize { "CPU scale · NVIDIA NVENC" } else { "NVIDIA NVENC" }, Backend::Nvenc, Scale::Standard));
            if amd.is_some() {
                candidates.push((va, "AMD VAAPI", Backend::Graphics(va.into()), Scale::Standard));
            }
            if cfg!(target_os = "windows") {
                candidates.push((amf, "AMD AMF", Backend::Graphics(amf.into()), Scale::Standard));
            }
        } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
            if (sw, sh, dw, dh) == (1920, 1080, 3840, 2160) && sd == "bt709" {
                candidates.push((vt, "MLX Metal · VideoToolbox", Backend::VideoToolbox, Scale::Mlx));
            }
            candidates.push((vt, "VideoToolbox", Backend::VideoToolbox, Scale::Standard));
        }
        candidates.retain(|(codec, _, _, _)| available.contains(*codec));
    }
    // One continuous video codec session. No RGBA round trip,
    // filesystem frame queue, segment boundaries or independent audio clocks.
    let sample_frames = frames.min(if mode != Mode::Auto {
        8
    } else if pixels >= 3840 * 2160 {
        24
    } else {
        60
    });
    // A cloned descriptor shares its seek position. Only overlap probes
    // when a second open refers to the very same authorized file object.
    let independent = (|| {
        if mode != Mode::Auto || candidates.is_empty() || budget.threads < 8
            || budget.ram_bytes < (sw * sh + pixels) * 192 {
            return None;
        }
        let media = pins.2.iter().find(|m| m.id == clip.source)?;
        let original = same_file::Handle::from_file(file.try_clone().ok()?).ok()?;
        let reader = same_file::Handle::from_file(File::open(&media.original.path).ok()?).ok()?;
        (reader == original).then_some(reader)
    })();
    let reduce = v["avg_frame_rate"].as_str().and_then(|s| s.split_once('/'))
        .and_then(|(a,b)| Some((a.parse::<u64>().ok()?, b.parse::<u64>().ok()?)))
        .is_some_and(|(a,b)| b > 0 && a as u128 * u128::from(video.fps.denominator.get())
            > b as u128 * u128::from(video.fps.numerator.get()));
    use creator_ipc::Fault;
    let run = |codec: &str,
               label: &'static str,
               scale: Scale,
               path: &Path,
               sample: bool, fault: &mut Option<Fault>|
     -> Result<u64, String> {
        check()?;
        let start = Instant::now();
        let mut cmd = Command::new(&ffmpeg);
        let cpu_sample = sample && codec == software;
        let grant = if cpu_sample {
            independent.as_ref().map_or(&*file, |handle| handle.as_file())
        } else { &*file };
        let team = if sample && independent.is_some() {
            let device_threads = (budget.threads / 3).clamp(3, 8);
            if cpu_sample { budget.threads - device_threads } else { device_threads }
        } else { budget.threads }.clamp(1, 32);
        // CC-214.02. For a software UHD upscale most work is on the
        // output side. Keep the input decoder small and spend the released
        // threads on x264. Leave all device probes and hardware paths alone.
        let cpu_upscale = !sample && codec == "libx264" && pixels >= 3840 * 2160
            && sw * sh <= 1920 * 1080 && team >= 8;
        let filters = if cpu_upscale {
            (team / 5).clamp(2, 4)
        } else if sd == "bt709" && (!resize || scale != Scale::Standard) {
            1
        } else {
            (team / 4).clamp(1, 4)
        };
        let dec = if cpu_upscale { 2 } else { (team / 3).clamp(1, 6) };
        let enc = team
            .saturating_sub(dec + filters + usize::from(audio))
            .max(1);
        cmd.env_remove("FFREPORT")
            .env("OMP_NUM_THREADS", filters.to_string())
            .env("OMP_THREAD_LIMIT", filters.to_string())
            .env("OMP_SCHEDULE", "static")
            .env("OMP_MAX_ACTIVE_LEVELS", "1")
            .env("OMP_WAIT_POLICY", "PASSIVE")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .args([
                "-nostdin",
                "-hide_banner",
                "-loglevel",
                "error",
                "-xerror",
                "-nostats",
                "-stats_period",
                if sample { "0.025" } else { "0.2" },
                "-progress",
                "pipe:1",
                "-filter_threads",
            ])
            .arg(filters.to_string())
            .arg("-threads")
            .arg(dec.to_string());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        if codec.ends_with("_vaapi") {
            cmd.arg("-vaapi_device")
                .arg(amd.as_ref().ok_or("No AMD render device.")?);
        }
        if scale == Scale::Nvdec {
            cmd.args(["-hwaccel", "cuda", "-hwaccel_output_format", "cuda", "-extra_hw_frames", "10"]);
        }
        let mut upstream = Vec::<Command>::new();
        // CC-214.05. x264 lookahead can fill the shared demux queue
        // before the first video packet even at matching frame rates.
        // Reuse the independent compressed AAC input used for decimation.
        let separate = !sample && audio && !silent
            && (reduce || scale == Scale::Mlx || codec == "libx264");
        let audio_index = if separate { "1:a:0" } else { "0:a:0" };
        let track = path.with_extension("m4a");
        if separate {
            let mut extract = Command::new(&ffmpeg);
            extract.stdin(input(grant)?).args(["-nostdin","-v","error","-xerror","-protocol_whitelist","fd",
                "-f","mov","-i","fd:","-map","0:a:0","-map_metadata","-1","-map_chapters","-1",
                "-c:a","copy","-n"]).arg(&track);
            capture(ctx, extract, 1024, Duration::from_secs(3600), None)?;
        }
        cmd.stdin(input(grant)?);
        // The helper is a raw YUV transform, never a codec. It receives
        // neither file paths nor audio. Keep the original seekable grant
        // single-owner (try_clone shares its cursor).
        if scale == Scale::Mlx {
            let worker = creator_probe::tool("creator-mlx")?;
            if sample {
                if !worker.symlink_metadata().is_ok_and(|m| m.is_file()) {
                    return Err("Optional MLX worker unavailable.".into());
                }
                let mut binary=File::open(&worker).map_err(|_|"Cannot open the MLX helper.")?;
                let mut hash=Sha256::new();
                let bytes=std::io::copy(&mut binary,&mut hash).map_err(|_|"Cannot inspect the MLX helper.")?;
                let helper=FileRecord{path:worker.clone(),sha256:hash.finalize().into(),bytes};
                creator_compute::cc_143::activate_mlx_worker(ctx,&helper,Platform::MacArm64,
                    &SignerRef("anchor apple generic".into())).map_err(|_|"MLX worker unavailable.")?;
            }
            cmd.args(["-f", "rawvideo", "-pix_fmt", "yuv420p", "-video_size", "3840x2160",
                      "-framerate", &fps, "-i", "pipe:0"]);
            let mut decode = Command::new(&ffmpeg);
            decode.env_remove("FFREPORT").stdin(input(grant)?)
                .args(["-nostdin","-v","error","-xerror","-threads"]).arg(dec.to_string())
                .args(["-filter_threads","1","-protocol_whitelist","fd","-f","mov","-i","fd:",
                    "-map","0:v:0","-an","-vf"])
                .arg(format!("fps={fps}:start_time=0:round=up:eof_action=pass"))
                .args(["-frames:v"]).arg(if sample {sample_frames} else {frames}.to_string())
                .args(["-threads:v","1","-pix_fmt","yuv420p","-f","rawvideo","pipe:1"]);
            let mut mlx = Command::new(worker);
            for (key, _) in std::env::vars_os() {
                if key.to_string_lossy().starts_with("DYLD_") {
                    mlx.env_remove(key);
                }
            }
            mlx.arg("--scale-1080p-2x");
            upstream.extend([decode, mlx]);
        } else {
            cmd.args(["-protocol_whitelist", "fd", "-f", "mov", "-i", "fd:"]);
        }
        if separate {
            cmd.args(["-protocol_whitelist","file","-f","mov","-i"]).arg(track);
        }
        if silent && audio && !sample {
            cmd.args(["-f", "lavfi", "-i", "anullsrc=r=48000:cl=stereo"]);
        }
        cmd.args([
            "-map",
            "0:v:0",
            "-map_metadata",
            "-1",
            "-map_chapters",
            "-1",
            "-c:v",
            codec,
        ]);
        if codec != "copy" {
            // Change the YUV matrix once per *source* picture. Preserve the
            // existing transfer curve and primaries. Duplicate references
            // on the encoder side, including CUDA frames when supported.
            let mut filter = String::new();
            // Drop unneeded frames before scaling. Duplicate only after scaling.
            let cadence = format!("fps={fps}:start_time=0:round=up:eof_action=pass");
            if reduce && scale != Scale::Mlx {
                filter.push_str(&cadence);
                filter.push(',');
            }
            if sd != "bt709" {
                filter.push_str("colorspace=iall=bt601-6-625:all=bt709:fast=1:range=tv,");
            }
            if resize && scale == Scale::Standard {
                if sw * dh == sh * dw {
                    filter.push_str(&format!("scale={dw}:{dh}:flags=lanczos+accurate_rnd,"));
                } else {
                    filter.push_str(&format!("scale={dw}:{dh}:flags=lanczos+accurate_rnd:force_original_aspect_ratio=decrease:force_divisible_by=2,setsar=1,pad={dw}:{dh}:(ow-iw)/2:(oh-ih)/2:black,"));
                }
            }
            if scale != Scale::Nvdec {
                filter.push_str(match codec {
                    "h264_vaapi" | "hevc_vaapi" => "format=nv12,hwupload,",
                    "h264_nvenc" | "hevc_nvenc" if scale == Scale::Cuda => "format=yuv420p,hwupload_cuda,",
                    _ => "format=yuv420p,",
                });
            }
            if resize && matches!(scale, Scale::Cuda | Scale::Nvdec) {
                // Upload the smaller original once. The probe exercises this
                // exact filter chain before selecting the hardware encoder.
                if sw * dh == sh * dw {
                    filter.push_str(&format!("scale_cuda={dw}:{dh}:interp_algo=lanczos,"));
                } else {
                    filter.push_str(&format!("scale_cuda={dw}:{dh}:interp_algo=lanczos:force_original_aspect_ratio=decrease:force_divisible_by=2:reset_sar=1,pad_cuda={dw}:{dh}:(ow-iw)/2:(oh-ih)/2:black,"));
                }
            }
            if !reduce && scale != Scale::Mlx {
                filter.push_str(&cadence);
                filter.push(',');
            }
            filter.push_str(&format!("setsar=1,trim=end_frame={frames},setparams=range=tv:color_primaries=bt709:color_trc=bt709:colorspace=bt709"));
            cmd.args([
                "-vf",
                &filter,
                "-fps_mode",
                "cfr",
                "-color_primaries",
                "bt709",
                "-colorspace",
                "bt709",
                "-color_trc",
                "bt709",
                "-color_range",
                "tv",
                "-threads:v",
            ])
            .arg(enc.to_string());
            let q = options.quality.to_string();
            match codec {
                "libx264" | "libx265" => {
                    cmd.args(["-preset", &options.compression]);
                    if codec == "libx265" {
                        cmd.arg("-x265-params").arg(format!("pools={enc}:log-level=error"));
                    }
                    if quality { cmd.args(["-crf", &q]); }
                }
                "libvpx-vp9" => {
                    cmd.args(["-deadline", "good", "-row-mt", "1", "-cpu-used"])
                        .arg(match options.compression.as_str() { "veryfast" => "5", "slow" => "0", _ => "2" });
                    if enc >= 4 && dw >= 1024 {
                        cmd.args(["-tile-columns", if dw >= 2048 && enc >= 8 { "2" } else { "1" }]);
                    }
                    if quality { cmd.args(["-crf", &q, "-b:v", "0"]); }
                }
                "h264_nvenc" | "hevc_nvenc" => {
                    let preset = match options.compression.as_str() {
                        "veryfast" => "p1",
                        "slow" if !resize => "p5",
                        _ if resize => "p1",
                        _ => "p4",
                    };
                    cmd.args(["-preset", preset, "-tune", "hq", "-rc", "vbr"]);
                    if quality {
                        let cq = options.quality.saturating_sub(if resize { 2 } else { 0 }).max(1);
                        cmd.arg("-cq").arg(cq.to_string()).args(["-b:v", "0"]);
                    }
                    if resize { cmd.args(["-multipass", "disabled"]); }
                }
                "h264_vaapi" | "hevc_vaapi" => {
                    if quality { cmd.args(["-rc_mode", "CQP", "-qp", &q]); }
                }
                "h264_amf" | "hevc_amf" => {
                    cmd.args(["-quality", if options.compression == "veryfast" { "speed" } else { "quality" }]);
                    if quality { cmd.args(["-rc", "cqp", "-qp_i", &q, "-qp_p", &q]); }
                }
                "h264_videotoolbox" | "hevc_videotoolbox" => {
                    cmd.args(["-allow_sw", "0"]);
                    if quality { cmd.arg("-q:v").arg((100 - options.quality.saturating_sub(1)).to_string()); }
                }
                _ => return Err("Unknown encoder.".into()),
            }
            if !quality { cmd.args(["-b:v", &bitrate]); }
        }
        if sample {
            cmd.args(["-an", "-frames:v"])
                .arg(sample_frames.to_string());
        } else {
            if let Some(encoder) = sound {
                cmd.args(["-map", if silent { "1:a:0" } else { audio_index }]);
                let cleanup = plan.mix.tracks.first().is_some_and(|lane|
                    matches!(lane.role, AudioRole::Voice)
                    && plan.mix.trade_show.get(&lane.source.0) == Some(&lane.stream));
                if baked && !cleanup && encoder == "aac" && options.channels == 2
                    && profile.audio_rate.unwrap().get() == 48000
                    && !silent
                    && streams[1]["duration"]
                        .as_str()
                        .and_then(|s| s.parse::<f64>().ok())
                        .is_some_and(|t| (t - seconds).abs() < 0.002)
                {
                    cmd.args(["-c:a", "copy"]);
                } else {
                    let filter = if cleanup {
                        format!("{},apad", creator_media::cc_041::TRADE_SHOW_FILTER)
                    } else {
                        "apad".to_owned()
                    };
                    cmd.arg("-af").arg(format!("{filter},atrim=end={seconds:.9}"))
                        .args(["-c:a", encoder, "-threads:a", "1", "-ar"])
                        .arg(profile.audio_rate.unwrap().to_string())
                        .arg("-ac").arg(options.channels.to_string());
                    if !encoder.starts_with("pcm_") && encoder != "alac" {
                        cmd.arg("-b:a").arg(options.audio_bitrate.to_string());
                    }
                    if encoder == "libopus" {
                        cmd.arg("-compression_level").arg(options.audio_quality.to_string());
                    }
                }
            } else {
                cmd.arg("-an");
            }
            if matches!(profile.container.as_str(), "mp4" | "mov") {
                cmd.args(["-movie_timescale", "720000", "-movflags", "+faststart"]);
            }
            progress(0, frames, Duration::ZERO, label);
        }
        cmd.args(["-f", &profile.container, "-n"]).arg(path);
        // OS pipes bound the number of frames in flight. Drop parent
        // copies immediately so EOF and cancellation reach every stage.
        let mut children = Vec::<std::process::Child>::new();
        let last = upstream.len();
        for (i, mut stage) in upstream.into_iter().chain(std::iter::once(cmd)).enumerate() {
            if let Some(previous) = children.last_mut() {
                stage.stdin(previous.stdout.take().unwrap());
            }
            let stderr = if i == last && !sample { Stdio::piped() } else { Stdio::null() };
            match stage.stdout(Stdio::piped()).stderr(stderr).spawn() {
                Ok(c) => children.push(c),
                Err(_) => {
                    if scale == Scale::Mlx && i == 1 {
                        *fault = Some(Fault::Disconnected);
                    }
                    for mut c in children { let _ = c.kill(); let _ = c.wait(); }
                    return Err("Cannot start the media pipeline.".into());
                }
            }
        }
        let mut child = children.pop().unwrap();
        let pipe = child.stdout.take().unwrap();
        // Drain in parallel with progress. Never expose raw paths or
        // infinite stderr to the UI. Unknown errors stop the job.
        let diagnostics = child.stderr.take();
        let last_frame = std::sync::atomic::AtomicU64::new(0);
        let result = std::thread::scope(|scope| -> Result<_, String> {
            let errors = diagnostics.map(|mut pipe| scope.spawn(move || {
                let mut retained = Vec::new();
                let mut block = [0u8; 4096];
                while let Ok(n) = pipe.read(&mut block) {
                    if n == 0 { break; }
                    retained.extend_from_slice(&block[..n.min(32768usize.saturating_sub(retained.len()))]);
                }
                String::from_utf8_lossy(&retained).to_ascii_lowercase()
            }));
            let last_frame = &last_frame;
            let monitor = scope.spawn(move || {
                let mut count = 0;
                let mut first = None;
                let mut delivered = Duration::ZERO;
                for line in BufReader::new(pipe).lines().map_while(Result::ok) {
                    if let Some(f) = line
                        .strip_prefix("frame=")
                        .and_then(|s| s.trim().parse::<u64>().ok())
                    {
                        if !sample && f > count {
                            last_frame.store(start.elapsed().as_secs(), Ordering::Relaxed);
                        }
                        count = f;
                        if sample { delivered = start.elapsed(); }
                        if sample && f > 0 && f <= sample_frames / 2 && first.is_none() {
                            first = Some((f, delivered));
                        }
                        if !sample && f < frames {
                            progress(f, frames, start.elapsed(), label);
                        }
                    }
                }
                (count, first, delivered)
            });
            loop {
                if ctx.cancelled.load(Ordering::Acquire)
                    || start.elapsed().saturating_sub(Duration::from_secs(last_frame.load(Ordering::Relaxed)))
                        > Duration::from_secs(if !sample { 86400 }
                        else if scale == Scale::Nvdec && resize { 30 }
                        else if scale == Scale::Cuda { 3 } else { 12 })
                    // Look downstream first. If the MLX helper exits, the
                    // decoder may also have failed writing to its closed pipe.
                    || children.iter_mut().enumerate().rev().any(|(index, child)| {
                        let failed = !child.try_wait().is_ok_and(|s| s.is_none_or(|status| status.success()));
                        // Only the second upstream process is the MLX helper.
                        // Decoder errors on the first process remain terminal.
                        if failed && scale == Scale::Mlx && index == 1 {
                            *fault = Some(Fault::Disconnected);
                        }
                        failed
                    })
                {
                    let _ = child.kill();
                    let _ = child.wait();
                    check()?;
                    return Err("The media pipeline failed or timed out.".into());
                }
                match child.try_wait() {
                    Ok(None) => std::thread::sleep(Duration::from_millis(8)),
                    Ok(Some(s)) if s.success() => {
                        if children.iter_mut().all(|c| matches!(c.try_wait(), Ok(Some(_)))) { break; }
                        std::thread::sleep(Duration::from_millis(8));
                    }
                    Ok(Some(status)) => {
                        let log = errors.and_then(|r| r.join().ok()).unwrap_or_default();
                        let contains = |terms: &[&str]| terms.iter().any(|t| log.contains(t));
                        if contains(STORAGE_ERRORS) {
                            *fault = Some(Fault::StorageFailure);
                            return Err(STORAGE_FAILURE.into());
                        }
                        if contains(INPUT_ERRORS) {
                            *fault = Some(Fault::InvalidInput);
                            return Err(INPUT_FAILURE.into());
                        }
                        if contains(DEVICE_ERRORS) {
                            *fault = Some(Fault::DeviceLost);
                        } else if status.code().is_none() {
                            *fault = Some(Fault::Disconnected);
                        }
                        return Err(format!("{label} could not encode this video."));
                    }
                    Err(_) => {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err("Cannot monitor the video encoder.".into());
                    }
                }
            }
            monitor
                .join()
                .map_err(|_| "The encoder progress reader stopped.".into())
        });
        let mut complete = result.is_ok();
        for (index, mut c) in children.into_iter().enumerate().rev() {
            if !complete { let _ = c.kill(); } // Always reap a failed pipeline.
            let success = c.wait().is_ok_and(|status|status.success());
            if complete && !success && scale == Scale::Mlx && index == 1 {
                *fault = Some(Fault::Disconnected);
            }
            complete &= success;
        }
        let (count, first, delivered) = result?;
        if !complete { return Err("The MLX stream ended early.".into()); }
        if count != if sample { sample_frames } else { frames } {
            return Err(format!("{label} did not deliver every requested frame."));
        }
        let elapsed = start.elapsed().as_nanos();
        // Count startup and transfer overhead once. Multiplying a cold GPU
        // startup by every sample interval can wrongly select a slow CPU.
        let cost = if sample && frames > count {
            let (done, warmup) = first.unwrap_or((0, Duration::ZERO));
            // Driver teardown after the last frame also happens only once.
            let remaining = (delivered - warmup).as_nanos()
                .saturating_mul(u128::from(frames - count)) / u128::from(count - done);
            elapsed.saturating_add(remaining)
        } else { elapsed };
        Ok(cost.min(u128::from(u64::MAX)) as u64)
    };

    let mut selected = cpu.clone();
    if copy {
        selected = ("copy", "Original H.264", Backend::Cpu, Scale::Standard);
    } else if !candidates.is_empty() {
        progress(0, frames, Duration::ZERO, "Checking encoders");
        let measure = |index: usize, &(codec, label, ref backend, scale): &(&str, &'static str, Backend, Scale)| -> Option<Capability> {
            let sample = staging.with_file_name(format!("probe-{index}.{}", profile.container));
            let platform = if cfg!(windows) { Platform::WindowsX64 }
                else if cfg!(all(target_os="macos",target_arch="aarch64")) { Platform::MacArm64 }
                else if cfg!(target_os="macos") { Platform::MacX64 }
                else { Platform::LinuxX64 };
            let result = creator_compute::cc_132::probe_stage_profile(
                ctx, platform, Stage::Encode, backend.clone(), video, label, sample_frames,
                &budget, || {
                    let ns = run(codec, label, scale, &sample, true, &mut None)?;
                    let mut verify = Command::new(&probe);
                    verify.args([
                        "-v", "error", "-threads", "1", "-protocol_whitelist", "fd",
                        "-select_streams", "v:0", "-count_frames", "-show_entries",
                        "stream=codec_name,width,height,pix_fmt,color_space,color_transfer,color_primaries,color_range,avg_frame_rate,sample_aspect_ratio,nb_read_frames",
                        "-of", "json", "-i", "fd:",
                    ]).stdin(Stdio::from(File::open(&sample).map_err(|_| "Cannot read encoder sample.")?));
                    let bytes = capture(ctx, verify, 16384, Duration::from_secs(12), None)?;
                    let data: serde_json::Value = serde_json::from_slice(&bytes)
                        .map_err(|_| "Invalid encoder sample metadata.")?;
                    Ok((ns, data["streams"][0].clone()))
                });
            let _ = std::fs::remove_file(sample);
            result.ok().filter(|p| matches!(p.status, ProbeStatus::Measured))
        };
        let devices = || {
            let mut verified = Vec::new();
            for (i, candidate) in candidates.iter().enumerate() {
                if check().is_err() { break; }
                if verified.iter().any(|p: &Capability| p.backend == candidate.2)
                    && (mode != Mode::Auto || candidate.2 != Backend::VideoToolbox) {
                    continue;
                }
                if let Some(probe) = measure(i, candidate) {
                    verified.push(probe);
                    if mode != Mode::Auto { break; }
                } else if candidate.3 == Scale::Mlx && check().is_ok() {
                    progress(0, frames, Duration::ZERO, "MLX unavailable for this export · checking alternatives");
                }
            }
            verified
        };
        let baseline = || measure(candidates.len(), &cpu);
        let (mut probes, measured_cpu) = if independent.is_some() {
            let pool = rayon::ThreadPoolBuilder::new().num_threads(2).build();
            match pool {
                Ok(pool) => {
                    let (cpu, devices) = pool.install(|| rayon::join(baseline, devices));
                    (devices, cpu)
                }
                Err(_) => {
                    let cpu = baseline();
                    (devices(), cpu)
                }
            }
        } else {
            // CPU starts first when a shared file cursor prevents overlap.
            // Never label a listed but unexercised codec as measured.
            let cpu = baseline();
            (devices(), cpu)
        };
        check()?;
        let preferred = probes.first().map(|p| p.backend.clone());
        if let Some(probe) = measured_cpu {
            probes.push(probe);
        }
        let preference = match (mode, preferred) {
            (Mode::Accelerated, Some(device)) => {
                RoutingMode::Preferred(vec![(Stage::Encode, device)])
            }
            _ => RoutingMode::Automatic,
        };
        if let Ok(routes) =
            creator_compute::cc_133::choose_stage_routes(ctx, video, &probes, preference)
            && let Some(route) = routes.first()
            && let Some(best) = probes.iter().filter(|p| p.backend == route.selected)
                .min_by_key(|p| p.median_ns)
            && let Some(device) = candidates.into_iter().find(|c| c.2 == route.selected && c.1 == best.adapter)
        {
            selected = device;
        }
    }
    check()?;
    let mut path = staging.with_file_name(format!("stream.{}", profile.container));
    let mut label = selected.1;
    let mut cause = None;
    if let Err(error) = run(selected.0, label, selected.3, &path, false, &mut cause) {
        check()?;
        let Some(cause @ (Fault::DeviceLost | Fault::Disconnected)) = cause else {
            return Err(error);
        };
        if selected.2 == Backend::Cpu { return Err(error); }
        let media = pins.2.iter().find(|m| m.id == clip.source).ok_or("Missing original media.")?;
        let failed = StageRoute { stage: Stage::Encode, preferred: selected.2.clone(),
            selected: selected.2, reason: format!("{cause:?}") };
        progress(0, frames, Duration::ZERO, "Hardware failed · checking original for CPU retry");
        let retry = creator_compute::cc_135::resume_failed_stage(
            ctx, &failed, &media.original, clip.original, cause, &file, budget,
        ).map_err(|e| match e {
            creator_contracts::Failure::Cancelled(_) => "Export cancelled.",
            _ => "Cannot verify the original for CPU recovery. Previous exports are unchanged.",
        })?;
        creator_compute::cc_134::reserve_realtime_capacity(ctx, &budget, &[], &retry)
            .map_err(|_| "CPU recovery could not acquire the export budget.")?;
        // The staging owner cleans up the failed attempt. Never unlink
        // a path that might have existed before the encoder opened it.
        label = cpu_label;
        path = staging.with_file_name(format!("recovery.{}", profile.container));
        run(cpu.0, label, cpu.3, &path, false, &mut None)?;
    }
    progress(frames, frames, Duration::ZERO, label);
    let mut output = File::open(&path).map_err(|_| "The encoder produced no output.")?;
    let mut hash = Sha256::new();
    let mut bytes = 0;
    let mut buffer = vec![0; 256 * 1024];
    loop {
        check()?;
        let n = output
            .read(&mut buffer)
            .map_err(|_| "Cannot verify the encoded output.")?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
        bytes += n as u64;
    }
    if bytes == 0 {
        return Err("The encoder produced an empty output.".into());
    }
    Ok(Some(FileRecord {
        path,
        sha256: hash.finalize().into(),
        bytes,
    }))
}
