//! CC-221 · Validate and atomically publish each destination
//! Assignment: planning/tickets/CC-221.md
//! Prerequisites: CC-42, CC-214

use creator_contracts::{TaskContext, domain::*};

/// CC-221 · Validate and atomically publish each destination
///
/// Protect approved work from failed, cancelled or corrupted media writes.
///
/// Only independently validated output replaces the destination, and an unsuccessful job leaves the last good file intact.
///
/// # Implementation checklist
/// - [ ] `CC-221.01` Freeze the revision, source digests, layout, settings and dependencies per export.
/// - [ ] `CC-221.02` Allocate unique staging paths on the destination volume and keep workers outside the UI process.
/// - [ ] `CC-221.03` Validate decoded duration, frames, PTS, color metadata, audio and caption timing as applicable.
/// - [ ] `CC-221.04` Run independent playback checks and use platform-safe atomic replacement only on success.
/// - [ ] `CC-221.05` Provide cancellation, retry, finished playback and Open folder actions.
/// - [ ] `CC-221.06` Keep failure diagnostics available without exposing private media.
///
/// # Required behavior and failure handling
/// Inject disk loss, invalid timestamps and cancellation into separate exports targeting an existing file. Its original checksum must survive each failure. After success the new file must open from both actions.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn publish_verified_output(
    ctx: &TaskContext,
    staged: &FileRecord,
    expected: &DeliveryProfile,
    destination: &Path,
    duration: Duration,
    channels: u16,
    previous: Option<([u8;32], u64)>,
    threads: usize,
) -> Result<PublishedOutput, String> {
    use crate::cc_214::{capture, tool};
    use sha2::{Digest as _,Sha256};
    use std::{fs::{self,File,OpenOptions},io::{BufRead,Read,Write},process::{Command,Stdio},sync::atomic::Ordering,time::Instant};
    let check=||if ctx.cancelled.load(Ordering::Acquire){Err("Export cancelled.".to_owned())}else{Ok(())};
    let record=|path:&Path|->Result<FileRecord,String>{
        check()?;let meta=path.symlink_metadata().map_err(|_|"An export file is missing.")?;
        if !meta.is_file()||meta.len()==0{return Err("An export file is empty or is not a regular file.".into());}
        #[cfg(unix)] {use std::os::unix::fs::MetadataExt;if meta.nlink()!=1{return Err("Linked export destinations are not supported.".into());}}
        #[cfg(windows)] {use std::os::windows::fs::MetadataExt;if meta.file_attributes()&0x400!=0{return Err("Redirected export destinations are not supported.".into());}}
        let mut file=File::open(path).map_err(|_|"Cannot read the export file.")?;
        let opened=file.metadata().map_err(|_|"Cannot inspect the export file.")?;
        if opened.len()!=meta.len()||opened.modified().ok()!=meta.modified().ok(){return Err("The export file changed while opening.".into());}
        #[cfg(unix)]{use std::os::unix::fs::MetadataExt;if opened.dev()!=meta.dev()||opened.ino()!=meta.ino(){return Err("The export file changed while opening.".into());}}
        let mut hash=Sha256::new();let mut buffer=[0u8;65_536];let mut bytes=0;
        loop{check()?;let n=file.read(&mut buffer).map_err(|_|"Cannot validate the export file.")?;if n==0{break;}hash.update(&buffer[..n]);bytes+=n as u64;}
        let after=path.symlink_metadata().map_err(|_|"The export file disappeared.")?;
        if bytes!=meta.len()||after.len()!=meta.len()||after.modified().ok()!=meta.modified().ok(){return Err("The export file changed during validation.".into());}
        #[cfg(unix)]{use std::os::unix::fs::MetadataExt;if after.dev()!=meta.dev()||after.ino()!=meta.ino()||after.ctime()!=meta.ctime()||after.ctime_nsec()!=meta.ctime_nsec(){return Err("The export file changed during validation.".into());}}
        Ok(FileRecord{path:path.to_owned(),sha256:hash.finalize().into(),bytes})
    };
    let verified=record(&staged.path)?;
    if verified.sha256!=staged.sha256||verified.bytes!=staged.bytes{return Err("The staged output no longer matches the encoded file.".into());}
    let parent=destination.parent().ok_or("Choose an output directory.")?.canonicalize().map_err(|_|"Cannot access the output directory.")?;
    let destination=parent.join(destination.file_name().ok_or("Choose an output filename.")?);
    if staged.path==destination{return Err("The staged export must be separate from the destination.".into());}
    let parent_before=parent.symlink_metadata().map_err(|_|"Cannot inspect the output directory.")?;
    let mut lock_name=destination.as_os_str().to_owned();lock_name.push(".writer");
    let lock_path=Path::new(&lock_name);
    let exists=match lock_path.symlink_metadata(){Ok(m) if m.is_file()&&m.len()==0=>true,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>false,_=>return Err("The output writer lock is invalid.".into())};
    let mut options=OpenOptions::new();options.read(true).write(true).create_new(!exists);
    #[cfg(unix)]{use std::os::unix::fs::OpenOptionsExt;options.custom_flags(libc::O_NOFOLLOW);}
    #[cfg(windows)]{use std::os::windows::fs::OpenOptionsExt;options.custom_flags(0x0020_0000);}
    let writer=options.open(lock_path).map_err(|_|"Cannot reserve this output filename.")?;
    writer.try_lock().map_err(|_|"Another export is publishing this destination.")?;
    let locked=writer.metadata().map_err(|_|"Cannot inspect the output writer.")?;
    if !locked.is_file()||locked.len()!=0{return Err("The output writer lock is invalid.".into());}
    #[cfg(unix)]{use std::os::unix::fs::MetadataExt;let named=lock_path.symlink_metadata().map_err(|_|"The output lock disappeared.")?;if locked.nlink()!=1||locked.dev()!=named.dev()||locked.ino()!=named.ino(){return Err("The output writer lock changed.".into());}}
    let current=match destination.symlink_metadata(){Ok(_)=>{let r=record(&destination)?;Some((r.sha256,r.bytes))},Err(e) if e.kind()==std::io::ErrorKind::NotFound=>None,Err(_)=>return Err("Cannot inspect the existing destination.".into())};
    if current!=previous{return Err("The destination changed since the export began. Its current contents were kept.".into());}

    // CC-221. Reuse only this process's last independent playback result
    // for byte-identical media with exactly the same delivery contract.
    // Never trust a report on disk. Both file checks, cancellation, locking
    // and guarded publication still run for every destination.
    type Checked = ([u8;32], u64, DeliveryProfile, Duration, u16, Vec<u8>);
    static LAST: std::sync::Mutex<Option<Checked>> = std::sync::Mutex::new(None);
    let prior=LAST.lock().ok().and_then(|slot|{
        slot.as_ref().filter(|(sha,bytes,profile,time,count,_)|
            sha==&verified.sha256 && *bytes==verified.bytes && profile==expected && *time==duration && *count==channels
        ).map(|(_,_,_,_,_,report)|report.clone())
    });
    let inspection=if let Some(report)=prior { report } else {
    // Independently decode the completed file. Container headers alone do
    // not establish frame count, sound decodability or timeline duration.
    let mut probe=Command::new(tool("ffprobe")?);
    probe.args(["-v","error","-show_entries","stream=codec_type,codec_name,width,height,avg_frame_rate,sample_rate,channels,time_base,duration:format=duration","-of","json","-protocol_whitelist","fd","-i","fd:"])
        .stdin(Stdio::from(File::open(&staged.path).map_err(|_|"Cannot inspect the staged output.")?));
    let inspection=capture(ctx,probe,256*1024,Duration::from_secs(3600))?;
    let mut json:serde_json::Value=serde_json::from_slice(&inspection).map_err(|_|"The output inspection is unreadable.")?;
    let streams=json["streams"].as_array().ok_or("The output has no decodable streams.")?;
    let video=expected.video.as_ref().ok_or("Select a video profile.")?;
    let actual=streams.iter().filter(|s|s["codec_type"]=="video").collect::<Vec<_>>();
    if actual.len()!=1{return Err("The output has an unexpected video-stream inventory.".into());}
    let actual=actual[0];
    let rate=actual["avg_frame_rate"].as_str().and_then(|s|s.split_once('/')).and_then(|(n,d)|Some((n.parse::<u64>().ok()?,d.parse::<u64>().ok()?))).ok_or("The output frame rate is unreadable.")?;

    let planned_frames=(duration.as_secs_f64()*f64::from(video.fps.numerator.get())/f64::from(video.fps.denominator.get())).ceil() as u64;
    if actual["width"].as_u64()!=Some(u64::from(video.width))||actual["height"].as_u64()!=Some(u64::from(video.height))
        ||rate.0*u64::from(video.fps.denominator.get())!=rate.1*u64::from(video.fps.numerator.get())
        ||actual["codec_name"]!=video.codec
    {return Err(format!("Output verification mismatch: decoded {}×{}, {}, {}/{} FPS, requested {}×{}, {}, {}/{} FPS, {} frames. The previous destination was kept.",actual["width"],actual["height"],actual["codec_name"],rate.0,rate.1,video.width,video.height,video.codec,video.fps.numerator,video.fps.denominator,planned_frames));}
    let seconds=json["format"]["duration"].as_str().and_then(|s|s.parse::<f64>().ok()).ok_or("The output duration is unreadable.")?;
    let tolerance=(2.*f64::from(video.fps.denominator.get())/f64::from(video.fps.numerator.get())).max(0.10);
    if !seconds.is_finite()||(seconds-duration.as_secs_f64()).abs()>tolerance{return Err("The encoded duration differs from the approved project interval.".into());}
    let audio=streams.iter().filter(|s|s["codec_type"]=="audio").collect::<Vec<_>>();
    if let Some(codec)=&expected.audio_codec {
        if audio.len()!=1||audio[0]["codec_name"]!=*codec||audio[0]["channels"].as_u64()!=Some(u64::from(channels))
            ||audio[0]["sample_rate"].as_str().and_then(|s|s.parse::<u32>().ok())!=expected.audio_rate.map(NonZeroU32::get)
        {return Err("The decoded audio does not match the requested codec, sample rate or channels.".into());}
    } else if !audio.is_empty(){return Err("The output unexpectedly contains audio.".into());}
    // CC-221.03–04. Header duration can conceal truncated audio. Decode all
    // selected samples with strict error handling, then measure actual audio
    // frames as a bounded stream instead of trusting the container endpoint.
    // CC-221.03. Count frames from the strict passthrough decode itself.
    // A separate header count can miss decoder failures and doubles video work.
    let parallel=threads>=3 && expected.audio_codec.is_some();
    let video_check=||->Result<u64,String>{
        let team=threads.saturating_sub(usize::from(parallel)).clamp(1,8).to_string();
        let mut decode=Command::new(tool("ffmpeg")?);
        decode.env("OMP_THREAD_LIMIT",&team).env("OMP_NUM_THREADS",&team)
            .env("OMP_SCHEDULE","static").env("OMP_MAX_ACTIVE_LEVELS","1")
            .args(["-nostdin","-v","error","-xerror","-err_detect","explode","-threads",&team,
                "-filter_threads","1","-nostats","-stats_period","3600","-progress","pipe:1",
                "-protocol_whitelist","fd","-i","fd:","-map","0:v:0","-map","0:a:0?","-threads","1","-fps_mode","passthrough","-f","null","-"])
            .stdin(Stdio::from(File::open(&staged.path).map_err(|_|"Cannot decode the staged output.")?));
        let decoded=capture(ctx,decode,65536,Duration::from_secs(3600)).map_err(|error|format!("Strict output decoding failed: {error}"))?;
        String::from_utf8_lossy(&decoded).lines().rev().find_map(|line|line.strip_prefix("frame=")?.trim().parse().ok())
            .ok_or_else(||"The decoded frame count is unavailable.".into())
    };
    let audio_check=||->Result<(),String>{
    if expected.audio_codec.is_some(){
        let sample_rate=f64::from(expected.audio_rate.ok_or("Missing expected audio rate.")?.get());
        let clock_tick=audio[0]["time_base"].as_str().and_then(|value|value.split_once('/')).and_then(|(n,d)|{
            let n=n.parse::<f64>().ok()?;let d=d.parse::<f64>().ok()?;
            (n.is_finite()&&d.is_finite()&&n>0.&&d>0.).then_some(n/d)
        }).ok_or("The decoded audio clock is invalid.")?;
        let rounding=clock_tick+2./sample_rate;
        let mut command=Command::new(tool("ffprobe")?);
        command.args(["-v","error","-threads","1","-protocol_whitelist","fd","-select_streams","a:0","-show_frames","-show_entries","frame=best_effort_timestamp_time,nb_samples","-of","compact=p=0:nk=0","-i","fd:"])
            .stdin(Stdio::from(File::open(&staged.path).map_err(|_|"Cannot inspect decoded audio.")?))
            .stdout(Stdio::piped()).stderr(Stdio::null()).env_remove("FFREPORT");
        #[cfg(windows)]{use std::os::windows::process::CommandExt;command.creation_flags(0x0800_0000);}
        let mut child=command.spawn().map_err(|_|"Cannot start decoded audio inspection.")?;
        let pipe=child.stdout.take().ok_or("The audio inspector returned no stream.")?;
        let began=Instant::now();
        let (first,last,samples,largest)=std::thread::scope(|scope|->Result<(f64,f64,u64,u64),String>{
            let reader=scope.spawn(move||->Result<(f64,f64,u64,u64),String>{
                let mut reader=std::io::BufReader::new(pipe);let mut first=None;let mut last=None;let mut samples=0u64;let mut largest=0u64;
                loop{
                    check()?;let mut line=String::new();
                    if Read::take(&mut reader,4097).read_line(&mut line).map_err(|_|"Cannot read decoded audio timing.")?==0{break;}
                    if line.len()>4096{return Err("The decoded audio response exceeds its bound.".into());}
                    if line.trim().is_empty(){continue;}
                    let field=|name:&str|line.trim().split('|').find_map(|part|part.strip_prefix(name));
                    let pts=field("best_effort_timestamp_time=").and_then(|value|value.parse::<f64>().ok()).filter(|value|value.is_finite()).ok_or("A decoded audio frame has no valid timestamp.")?;
                    let count=field("nb_samples=").and_then(|value|value.parse::<u64>().ok()).filter(|count|*count>0).ok_or("A decoded audio frame has no samples.")?;
                    let end=pts+count as f64/sample_rate;
                    if !end.is_finite()||last.is_some_and(|previous:f64|(pts-previous).abs()>rounding){return Err("The decoded audio contains a discontinuity or invalid timing.".into());}
                    first.get_or_insert(pts);last=Some(end);samples=samples.checked_add(count).ok_or("Decoded audio length overflow.")?;largest=largest.max(count);
                }
                Ok((first.ok_or("The output has no decoded audio.")?,last.ok_or("The output has no decoded audio.")?,samples,largest))
            });
            let status=loop{
                if ctx.cancelled.load(Ordering::Acquire)||began.elapsed()>Duration::from_secs(3600){let _=child.kill();let _=child.wait();break Err("Audio validation cancelled or exceeded its time limit.".to_owned());}
                match child.try_wait(){Ok(Some(status))=>break if status.success(){Ok(())}else{Err("Independent decoded audio inspection failed.".into())},Ok(None)=>std::thread::sleep(Duration::from_millis(20)),Err(_)=>{let _=child.kill();let _=child.wait();break Err("Cannot monitor decoded audio inspection.".into());}}
            };
            let coverage=reader.join().map_err(|_|"Decoded audio inspection stopped.")??;status?;Ok(coverage)
        })?;
        let padding=(2.*largest as f64/sample_rate+rounding).max(0.002);
        if first.abs()>padding||(last-duration.as_secs_f64()).abs()>padding
            ||(samples as f64/sample_rate-duration.as_secs_f64()).abs()>padding*2.
        {return Err("Decoded audio does not cover the approved project interval. The previous destination was kept.".into());}
    }
        Ok(())
    };
    let frame_count=if parallel {
        let pool=rayon::ThreadPoolBuilder::new().num_threads(2).build().map_err(|_|"Cannot reserve validation workers.")?;
        let (video_result,audio_result)=pool.install(||rayon::join(video_check,audio_check));
        audio_result?;
        video_result?
    }else{
        let count=video_check()?;
        audio_check()?;
        count
    };
    if frame_count.abs_diff(planned_frames)>1 {
        return Err(format!("Decoded {frame_count} frames, expected {planned_frames}. The previous destination was kept."));
    }
    json["streams"].as_array_mut().unwrap().iter_mut().find(|s|s["codec_type"]=="video").unwrap()["nb_read_frames"]=frame_count.to_string().into();
    serde_json::to_vec_pretty(&json).map_err(|_|"Cannot serialize the independent inspection.")?
    };
    let final_record=record(&staged.path)?;
    if final_record.sha256!=staged.sha256{return Err("The output changed after independent decoding.".into());}
    check()?;
    let after=parent.symlink_metadata().map_err(|_|"The output directory disappeared.")?;
    #[cfg(unix)]{use std::os::unix::fs::MetadataExt;if parent_before.dev()!=after.dev()||parent_before.ino()!=after.ino(){return Err("The output directory changed.".into());}}
    #[cfg(windows)]{use std::os::windows::fs::MetadataExt;if parent_before.creation_time()!=after.creation_time()||after.file_attributes()&0x400!=0{return Err("The output directory changed.".into());}}
    let current=match destination.symlink_metadata(){Ok(_)=>{let r=record(&destination)?;Some((r.sha256,r.bytes))},Err(e) if e.kind()==std::io::ErrorKind::NotFound=>None,Err(_)=>return Err("Cannot inspect the existing destination.".into())};
    if current!=previous{return Err("The destination changed during validation. Nothing was replaced.".into());}
    let reports=parent.join(".ccpro-export-inspections");fs::create_dir_all(&reports).map_err(|_|"Cannot preserve the output inspection record.")?;
    if !reports.symlink_metadata().map_err(|_|"Cannot inspect the report folder.")?.is_dir(){return Err("The report directory is not a regular directory.".into());}
    let report_path=reports.join(format!("{}.json",staged.sha256.iter().map(|b|format!("{b:02x}")).collect::<String>()));
    let mut report=tempfile::NamedTempFile::new_in(&reports).map_err(|_|"Cannot stage the inspection record.")?;
    report.write_all(&inspection).map_err(|_|"Cannot write the inspection record.")?;report.as_file().sync_all().map_err(|_|"Cannot flush the inspection record.")?;
    report.persist(&report_path).map_err(|_|"Cannot preserve the inspection record.")?;
    let inspection_record=record(&report_path)?;
    File::open(&staged.path).and_then(|f|f.sync_all()).map_err(|_|"Cannot flush the approved output.")?;
    check()?;
    let staged_path=tempfile::TempPath::try_from_path(&staged.path).map_err(|_|"Cannot publish the approved output.")?;
    if previous.is_some(){staged_path.persist(&destination).map_err(|_|"Cannot replace the output. The previous file was kept.")?;}else{staged_path.persist_noclobber(&destination).map_err(|_|"The output filename is now in use. Nothing was overwritten.")?;}
    // Publication is the commit point: a late cancellation cannot undo a valid file.
    #[cfg(unix)] {let _=File::open(&parent).and_then(|dir|dir.sync_all());}
    if let Ok(mut slot)=LAST.lock() {
        *slot=Some((verified.sha256, verified.bytes, expected.clone(), duration, channels, inspection));
    }
    Ok(PublishedOutput{file:FileRecord{path:destination,sha256:staged.sha256,bytes:staged.bytes},profile:expected.clone(),inspection:inspection_record})
}
