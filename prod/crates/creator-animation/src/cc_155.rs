//! CC-155 · Verify rendered scene artifacts before timeline use
//! Assignment: planning/tickets/CC-155.md
//! Prerequisites: CC-39, CC-146, CC-152, CC-153

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-155 · Verify rendered scene artifacts before timeline use
///
/// A clean exit can hide wrong duration, missing frames, wrong alpha or a mismatched project.
///
/// Only an independently decoded matching artifact receives a verification receipt bound to its source.
///
/// # Implementation checklist
/// - [ ] `CC-155.01` Key caches by revision, assets, parameters, pins, renderer, profile, dimensions, color and rate.
/// - [ ] `CC-155.02` Decode and inspect presentation stamps and exact delivered frame count.
/// - [ ] `CC-155.03` Verify duration equals count divided by rational rate.
/// - [ ] `CC-155.04` Test straight and premultiplied edges over black and white.
/// - [ ] `CC-155.05` Keep draft and final receipts distinct.
/// - [ ] `CC-155.06` Quarantine failed output and retain previous verified media.
///
/// # Required behavior and failure handling
/// At 60 fps decode a three-second arrow and label, require 180 frames, inspect frames 0, 90 and 179, then reject truncation, mismatched alpha and stale digests.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn verify_scene_output(
    ctx: &TaskContext,
    request: &SceneRequest,
    artifact: &SceneArtifact,
    policy: &IsolationPolicy,
    staging: &std::path::Path,
) -> Result<(VerifiedScene, u64, u64, u32, u32), Failure> {
    use crate::cc_152::{Invocation, run};
    use sha2::{Digest as _, Sha256};
    use std::{fs, io::Read, sync::atomic::Ordering};
    let invalid = Failure::Invalid(
        "Scene verification failed. Check duration, frame rate, alpha and resolution.",
    );
    let io = |_| Failure::Unavailable("Cannot read scene output.");
    let hash = |path: &std::path::Path| -> Result<[u8; 32], Failure> {
        let mut file = fs::File::open(path).map_err(io)?;
        let mut block = vec![0; 262144];
        let mut sha = Sha256::new();
        loop {
            if ctx.cancelled.load(Ordering::Acquire) || policy.abort_group.load(Ordering::Acquire) {
                return Err(Failure::Cancelled("Verification stopped."));
            }
            let n = file.read(&mut block).map_err(io)?;
            if n == 0 {
                break;
            }
            sha.update(&block[..n]);
        }
        Ok(sha.finalize().into())
    };
    if ctx.cancelled.load(Ordering::Acquire) || policy.abort_group.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("Verification stopped."));
    }
    if ctx.project.is_none_or(|id| id.to_string()!=request.source.project_id)
        || Some(request.source.revision.0) != ctx.revision
        || request.target.color_space != "bt709"
        || request.target.alpha_mode != "straight" || request.target.codec != "qtrle"
        || artifact.media.bytes == 0 || artifact.media.bytes > policy.budget.scratch_bytes
        || !artifact.media.path.symlink_metadata().is_ok_and(|m|m.is_file() && m.len()==artifact.media.bytes)
        || hash(&artifact.media.path)? != artifact.media.sha256
    {
        return Err(invalid);
    }
    let canonical = staging.join("scene.mov");
    let mut count = 0u64;
    let rate = request.target.fps;
    let n = u64::from(rate.numerator.get());
    let d = u64::from(rate.denominator.get());
    let native = (n as f64 / d as f64).round() as u64;
    if !(1..=240).contains(&native)
        || d != 1 && !request.timing.allow_frame_resampling_preserving_duration
    {
        return Err(invalid);
    }
    // Decode submitted bytes and re-encode in a clean namespace without Python
    // or access to any sources. Only the canonical movie ever leaves staging.
    let mut cadence = String::new();
    for (stage, path) in [("inspect", &artifact.media.path), ("verify", &canonical)] {
        if stage == "verify" {
            let authored = if policy.segment.is_some() { count } else { count.checked_mul(n).and_then(|v|v.checked_add(native*d/2))
                .ok_or(invalid.clone())? / (native * d) };
            let target = if policy.segment.is_some() || request.frames == 0 {
                authored
            } else {
                request.frames
            };
            if target == 0 || target > (policy.budget.ram_bytes / 64).min(16 << 20) / 64 {
                return Err(invalid);
            }
            let mut filter = String::from("null");
            if target != authored {
                match request.timing.length {
                    LengthPolicy::RequireExact => {
                        return Err(Failure::Invalid(
                            "The authored duration differs from the selected range.",
                        ));
                    }
                    LengthPolicy::TrimEnd if target > authored => {
                        return Err(Failure::Invalid(
                            "The scene is shorter. Choose Hold or Retime.",
                        ));
                    }
                    LengthPolicy::HoldLastFrame if target < authored => {
                        return Err(Failure::Invalid(
                            "The scene is longer. Choose Trim or Retime.",
                        ));
                    }
                    LengthPolicy::Retime => {
                        filter = format!(
                            "settb=1/1000000,setpts=(PTS-STARTPTS)*{target}*{native}*{d}/({count}*{n})"
                        )
                    }
                    _ => {}
                }
            }
            if policy.segment.is_none() && (d != 1 || target != authored) {
                filter.push_str(&format!(",fps={n}/{d}:round=near,tpad=stop_mode=clone:stop={target},trim=end_frame={target}"));
            }
            filter.push_str(",setparams=color_primaries=bt709:color_trc=bt709:colorspace=bt709");
            cadence.clone_from(&filter);
            count = target;
            run(
                ctx,
                policy,
                &Invocation {
                    stage: "normalize",
                    runtime: None,
                    input: Some(&artifact.media.path),
                    output: &canonical,
                    max_output: policy.budget.scratch_bytes,
                    args: &[
                        "/bin/sh",
                        "-c",
                        r#"/usr/bin/ffmpeg -v error -nostdin -xerror -threads 1 -f mov -i /src -an -map_metadata -1 -map_chapters -1 -map 0:v:0 -filter_threads 1 -vf "$1" -fps_mode passthrough -c:v qtrle -threads 1 -pix_fmt argb -color_primaries bt709 -color_trc bt709 -colorspace bt709 -movflags +write_colr /work/verified.mov && exec /usr/bin/cat /work/verified.mov"#,
                        "normalize",
                        &filter,
                    ],
                    failure: "Cannot decode the full animation.",
                },
            )?;
        }
        let report = staging.join(stage);
        run(
            ctx,
            policy,
            &Invocation {
                stage,
                runtime: None,
                input: Some(path),
                output: &report,
                max_output: (policy.budget.ram_bytes / 64).min(16 << 20),
                args: &[
                    "/usr/bin/ffprobe",
                    "-v",
                    "error",
                    "-threads",
                    "1",
                    "-f",
                    "mov",
                    "-show_streams",
                    "-show_frames",
                    "-show_entries",
                    "stream=codec_name,pix_fmt,alpha_mode,color_primaries,color_transfer,color_space,width,height,time_base,duration_ts,avg_frame_rate,nb_frames:frame=pts,duration",
                    "-of",
                    "json",
                    "/src",
                ],
                failure: "Cannot inspect scene frames.",
            },
        )?;
        let report: serde_json::Value =
            serde_json::from_slice(&fs::read(report).map_err(io)?).map_err(|_| invalid.clone())?;
        let streams = report["streams"].as_array().ok_or(invalid.clone())?;
        let [s] = streams.as_slice() else {
            return Err(invalid);
        };
        let frames = report["frames"].as_array().ok_or(invalid.clone())?;
        let (numerator, denominator) = if stage == "inspect" || policy.segment.is_some() {
            (native, 1)
        } else {
            (n, d)
        };
        let (num, den) = s["time_base"]
            .as_str()
            .and_then(|s| s.split_once('/'))
            .and_then(|(a, b)| Some((a.parse::<u32>().ok()?, b.parse::<u32>().ok()?)))
            .ok_or(invalid.clone())?;
        let ticks = u64::from(den) * denominator;
        let divisor = u64::from(num) * numerator;
        if divisor == 0 || ticks == 0 || ticks % divisor != 0 {
            return Err(invalid);
        }
        let step = ticks / divisor;
        if count == 0 {
            count = frames.len() as u64;
        }
        if stage == "inspect" && policy.segment.is_none() {
            let progress = policy.progress.lock().map_err(|_|invalid.clone())?;
            if !progress.segments.is_empty() && (progress.segments.iter().any(|s|s.media.is_none())
                || progress.segments.iter().try_fold(0u64, |total,s|total.checked_add(s.frames)) != Some(count)) {
                return Err(invalid);
            }
        }
        {
            // Reject a tagged source with conflicting intent instead of relabelling
            // it. The pinned RGB adapter defines BT.709 for an untagged source.
            for field in ["color_primaries","color_transfer"] {
                match s[field].as_str() {
                    Some("bt709") => {},
                    None|Some("unknown"|"unspecified") if stage=="inspect"=>{},
                    _ => return Err(invalid),
                }
            }
            if !matches!(s["color_space"].as_str(),None|Some("unknown"|"unspecified"|"bt709"|"gbr"|"rgb")){return Err(invalid);}
        }
        if count == 0
            || count != frames.len() as u64
            || !s["avg_frame_rate"].as_str().and_then(|r|r.split_once('/'))
                .and_then(|(a,b)| Some((a.parse::<u64>().ok()?, b.parse::<u64>().ok()?)))
                .is_some_and(|(a,b)| b>0 && u128::from(a)*u128::from(denominator)==u128::from(b)*u128::from(numerator))
            || s["nb_frames"] != count.to_string()
            || s["codec_name"] != "qtrle"
            || s["pix_fmt"] != "argb"
            || !matches!(s["alpha_mode"].as_str(),None|Some("unknown"|"unspecified"|"straight"))
            || s["width"] != request.target.width
            || s["height"] != request.target.height
            || s["duration_ts"].as_u64() != Some(count.checked_mul(step).ok_or(invalid.clone())?)
            || frames
                .iter()
                .enumerate()
                .any(|(i, f)| f["pts"] != step * i as u64 || f["duration"] != step)
        {
            return Err(invalid);
        }
    }
    // Reserve at most one sixteenth of this job's RAM for interactive
    // samples. Prefer smooth motion over resolution on longer recordings.
    // Pass the actual layout back so the viewer cannot infer a different stride.
    let allowance = (policy.budget.ram_bytes / 16).min(128 << 20);
    let mut width = 320u32;
    let mut height = 180u32;
    if policy.budget.threads >= 2 && request.target.width >= 640
        && request.target.height >= 360 && count <= allowance / (640 * 360 * 4)
    {
        width = 640;
        height = 360;
    }
    // CC-172/175. Arbitrary zero-based frame access uses disk, not the RAM cache.
    if request.broker_pass == Some(BrokerPass::Sequence) {
        width=request.target.width;
        height=request.target.height;
    }
    let bytes = u64::from(width) * u64::from(height) * 4;
    if allowance < bytes {
        return Err(Failure::Unavailable("Insufficient memory for animation preview."));
    }
    let step = if request.broker_pass.is_some() {
        let size=count.checked_mul(bytes).ok_or(invalid.clone())?;
        if size>policy.budget.scratch_bytes {return Err(Failure::Unavailable("Insufficient scratch for decoded frames."));}
        1
    } else {count.div_ceil(allowance / bytes)};
    let filter_threads = policy.budget.threads.clamp(1, 4).to_string();
    let scale = format!("scale={width}:{height}:force_original_aspect_ratio=decrease,format=rgba,pad={width}:{height}:(ow-iw)/2:(oh-ih)/2:color=black@0");
    let filter = format!(r"select=not(mod(n\,{step})),{scale}");
    // Segment playback uses the shared decoder directly. Only the final
    // assembled movie needs a scaled sample bank for overlay composition.
    if policy.segment.is_none() {
    run(
        ctx,
        policy,
        &Invocation {
            stage: "preview",
            runtime: None,
            input: Some(&canonical),
            output: &staging.join("preview.rgba"),
            max_output: count.div_ceil(step) * bytes,
            args: &[
                "/usr/bin/ffmpeg",
                "-v",
                "error",
                "-nostdin",
                "-xerror",
                "-threads",
                "1",
                "-f",
                "mov",
                "-i",
                "/src",
                "-filter_threads",
                &filter_threads,
                "-vf",
                &filter,
                "-fps_mode",
                "passthrough",
                "-threads",
                "1",
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgba",
                "pipe:1",
            ],
            failure: "Cannot prepare animation preview.",
        },
    )?;
        let preview = staging.join("preview.rgba");
        if fs::metadata(&preview).map_err(io)?.len()!=count.div_ceil(step)*bytes {
            return Err(invalid);
        }
        // Independently decode the authored frames at the same cadence. Compare
        // the actual viewer samples with straight and associated edge math on
        // both mattes. Never infer alpha semantics from the RGB range alone.
        use std::io::{Seek, SeekFrom};
        let last = (count - 1) / step;
        let samples = std::collections::BTreeSet::from([0, last / 2, last]);
        let indices = samples.iter().map(|i|format!(r"eq(n\,{})",i*step))
            .collect::<Vec<_>>().join("+");
        let reference_filter = format!("{cadence},select={indices},{scale}");
        let reference = staging.join("edges.rgba");
        let length = bytes.checked_mul(samples.len() as u64).ok_or(invalid.clone())?;
        run(ctx,policy,&Invocation {
            stage:"edges", runtime:None, input:Some(&artifact.media.path),
            output:&reference, max_output:length,
            args:&["/usr/bin/ffmpeg","-v","error","-nostdin","-xerror","-threads","1",
                "-f","mov","-i","/src","-filter_threads",&filter_threads,"-vf",&reference_filter,
                "-fps_mode","passthrough","-threads","1","-f","rawvideo","-pix_fmt","rgba","pipe:1"],
            failure:"Cannot verify the animation transparency against its source.",
        })?;
        let mut source = fs::File::open(&reference).map_err(io)?;
        let mut viewer = fs::File::open(preview).map_err(io)?;
        let mut input = [0; 32768];
        let mut output = [0; 32768];
        for index in samples {
            viewer.seek(SeekFrom::Start(index*bytes)).map_err(io)?;
            let mut left = bytes;
            while left>0 {
                if ctx.cancelled.load(Ordering::Acquire) || policy.abort_group.load(Ordering::Acquire) {
                    return Err(Failure::Cancelled("Verification stopped."));
                }
                let len = left.min(input.len() as u64) as usize;
                source.read_exact(&mut input[..len]).map_err(io)?;
                viewer.read_exact(&mut output[..len]).map_err(io)?;
                for (a,b) in input[..len].chunks_exact(4).zip(output[..len].chunks_exact(4)) {
                    if a[3]!=b[3] {return Err(invalid);}
                    let alpha = u32::from(a[3]);
                    for channel in 0..3 {
                        let associated = (u32::from(b[channel])*alpha+127)/255;
                        for bg in [0,255] {
                            let straight = (u32::from(a[channel])*alpha+bg*(255-alpha)+127)/255;
                            if straight != associated + bg*(255-alpha)/255 {return Err(invalid);}
                        }
                    }
                }
                left-=len as u64;
            }
        }
        drop(source);
        fs::remove_file(reference).map_err(io)?;
    }
    let digest = hash(&canonical)?;
    let verification_id = format!(
        "{:x}",
        Sha256::digest(
            serde_json::json!([
                "scene-verification-v2",
                request.pin.digest,
                request.source.revision.0,
                request.target.width,
                request.target.height,
                n, d, native,
                match request.timing.length {
                    LengthPolicy::RequireExact => "Authored duration",
                    LengthPolicy::Retime => "Retime to range",
                    LengthPolicy::TrimEnd => "Trim end to range",
                    LengthPolicy::HoldLastFrame => "Hold last frame",
                },
                artifact.output_id,
                artifact.source_digest,
                digest,
                count,
                matches!(request.quality, SceneQuality::Final)
            ])
            .to_string()
        )
    );
    Ok((
        VerifiedScene {
            verification_id,
            output_id: artifact.output_id.clone(),
            expected_source_digest: artifact.source_digest,
            output_digest: digest,
        },
        count,
        step,
        width,
        height,
    ))
}
