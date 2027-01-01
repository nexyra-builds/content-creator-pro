//! CC-04 CC-44 CC-45 CC-119 CC-131–CC-135 CC-142 CC-144.
//! Analysis subprocess only. One authorized source, fixed memory and no network.
#![deny(unsafe_op_in_unsafe_fn)]
mod batch;
mod route;
mod streams;
use creator_analysis::{Event, MIB, Packet, Report, WIRE};
use creator_resources::{Hardware, Settings};
use std::{
    io::{Read, Write},
    process::ExitCode,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::*},
    },
    thread,
    time::Instant,
};
fn send(event: Event) -> Result<(), String> {
    let packet = Packet {
        version: WIRE.into(),
        event,
    };
    // CC-04.02. One process serves a single immutable job. Echo its
    // identity on both streams and on terminal errors, without relying
    // on mutable process state or environment variables.
    let cmd = std::env::args_os().nth(1);
    let mut line = match cmd
        .as_ref()
        .and_then(|s| s.to_str())
        .and_then(|s| s.strip_prefix("--stream="))
    {
        Some(token) => serde_json::to_vec(&(token, &packet)),
        None => serde_json::to_vec(&packet),
    }
    .map_err(|e| e.to_string())?;
    line.push(b'\n');
    let mut out = std::io::stdout().lock();
    let lost = |_| String::from("Controller closed.");
    out.write_all(&line).map_err(lost)?;
    if let Event::Finished(r) = packet.event
        && let Some(v) = r.video
    {
        out.write_all(&v.cover).map_err(lost)?;
    }
    out.flush().map_err(lost)
}
fn run() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let cmd = args.next().ok_or("Missing analysis command.")?;
    if cmd == "--self-check" {
        println!(
            "CCP-ANALYSIS/3 streaming=rgb24,f32le scenes=cpu optional=cuda,mlx speech=unavailable leased=1"
        );
        return Ok(());
    }
    let s: Settings = serde_json::from_str(
        &args
            .next()
            .ok_or("No performance settings.")?
            .to_string_lossy(),
    )
    .map_err(|_| "Invalid performance preferences.")?;
    s.validate()?;
    let hardware = Hardware::detect();
    let b = hardware.budget(&s);
    if cmd == "--device" {
        return send(Event::Runtime(route::Scorer::open(s.mode, b).route));
    }
    if cmd == "--calibrate" {
        // CC-45 / CC-132 / CC-142. The slider profiles one fixed conversion
        // batch and its 31 adjacent scene scores. No files or cached reports.
        use creator_analysis::{PROFILE_LEVELS, Profile};
        use creator_resources::Mode;
        use std::hint::black_box;
        let mut settings = PROFILE_LEVELS
            .map(|n| Settings {
                cpu_percent: n,
                ram_percent: n,
                mode: s.mode,
            })
            .to_vec();
        if !settings.contains(&s) {
            settings.push(s);
        }
        // The 32 RGB frames and corresponding float planes occupy 7.04 MiB.
        // Leave room for the conversion team and the analysis worker too.
        if settings
            .iter()
            .any(|p| hardware.budget(p).memory_bytes < 16 * MIB)
        {
            return Err("Insufficient memory to measure the full performance range.".into());
        }
        let frames: Vec<Vec<u8>> = (0..32)
            .map(|frame| {
                (0..creator_streams::VIDEO_BYTES)
                    .map(|i| (i * 31 + i / 960 + frame * 17) as u8)
                    .collect()
            })
            .collect();
        let measure = |workers, scorer: &mut route::Scorer| -> Result<u64, String> {
            let pool = batch::Pool::new(workers);
            if workers > 1 && pool.name() == "Serial CPU" {
                return Err("Cannot allocate the requested conversion team.".into());
            }
            // Warm each team once, then measure the median steady-state cost.
            // Device scoring includes copies, synchronization and readback.
            let mut samples = [0u64; 5];
            let selected = scorer.route.selected.clone();
            for pass in 0..=samples.len() {
                let start = Instant::now();
                let planes = pool.convert(black_box(&frames))?;
                let planes=planes.iter().map(Vec::as_slice).collect::<Vec<_>>();
                black_box(scorer.score(&planes));
                let elapsed = start.elapsed().as_nanos() as u64;
                if selected != scorer.route.selected {
                    // CC-135. Trigger a full, isolated CPU retry instead of
                    // combining measurements from before and after a failure.
                    return Err(format!(
                        "Analysis worker lost the device. {}",
                        scorer.route.reason
                    ));
                }
                if pass != 0 {
                    samples[pass - 1] = elapsed;
                }
            }
            samples.sort_unstable();
            Ok(samples[samples.len() / 2])
        };
        let mut cpu = route::Scorer::open(Mode::Cpu, b);
        let baseline_ns = measure(1, &mut cpu)?;
        let mut qualified = None;
        let mut points: Vec<Profile> = Vec::with_capacity(settings.len());
        for settings in settings {
            let budget = hardware.budget(&settings);
            // CC-45. Mirror the video-only path's conversion/decoder split.
            let workers = (budget.threads / 2).clamp(1, 32);
            // CC-133. Open an eligible device at most once. Each point
            // independently observes the same memory guard as scene scoring.
            let mut limited;
            let scorer = if settings.mode == Mode::Cpu {
                &mut cpu
            } else if budget.memory_bytes < 256 * MIB {
                limited = route::Scorer::open(settings.mode, budget);
                &mut limited
            } else {
                qualified.get_or_insert_with(|| route::Scorer::open(settings.mode, budget))
            };
            // Different percentages may map to exactly the same execution
            // plan. Reuse that measurement instead of graphing timing noise.
            let elapsed_ns = if workers == 1 && scorer.route.selected == "CPU" {
                baseline_ns
            } else if let Some(previous) = points.iter().find(|point| {
                point.workers == workers && point.route.selected == scorer.route.selected
            }) {
                previous.elapsed_ns
            } else {
                measure(workers, scorer)?
            };
            points.push(Profile {
                settings,
                workers,
                baseline_ns,
                elapsed_ns,
                route: scorer.route.clone(),
            });
        }
        return send(Event::Calibrated(points));
    }
    // CC-04.02, .06. Reject incompatible or incomplete job identity
    // before inspecting an original or opening a decoder.
    if let Some(token) = cmd.to_str().and_then(|s| s.strip_prefix("--stream=")) {
        let mut parts = token.split(':');
        if parts.next() != Some(WIRE)
            || parts.next().and_then(|s| s.parse::<u128>().ok()).is_none()
            || parts.next().and_then(|s| s.parse::<u64>().ok()).is_none()
            || parts.next().and_then(|s| s.parse::<u128>().ok()).is_none()
            || !parts
                .next()
                .and_then(|s| s.parse::<u64>().ok())
                .is_some_and(|n| n > 0)
            || parts.next().is_some()
        {
            return Err("Invalid analysis job identity.".into());
        }
    } else if cmd != "--stream" {
        return Err("Unsupported analysis command.".into());
    }
    let path = PathBuf::from(args.next().ok_or("Missing source.")?);
    // Read one bounded authorization frame before the cancellation watcher
    // owns stdin. Retain the resolved scope through probe and decoding.
    #[cfg(target_os = "macos")]
    let (path, _access) = if path == PathBuf::from("--granted-source") {
        let (path, access) = creator_resources::file_access::receive(std::io::stdin().lock())?;
        (path, Some(access))
    } else {
        (path, None)
    };
    let mut number = || {
        args.next()
            .and_then(|n| n.to_str()?.parse::<u64>().ok())
            .ok_or("Invalid media details.")
    };
    let d = number()?;
    let w = number()?;
    let h = number()?;
    if d == 0 || (w == 0) != (h == 0) || args.next().is_some() {
        return Err("Invalid media bounds.".into());
    }
    let cancel = Arc::new(AtomicBool::new(false));
    let closed = cancel.clone();
    thread::Builder::new()
        .name("controller-watch".into())
        .spawn(move || {
            let mut byte = [0u8; 1];
            let _ = std::io::stdin().read(&mut byte);
            closed.store(true, Release);
        })
        .map_err(|_| "Cannot monitor controller.")?;
    let start = Instant::now();
    // CC-45, CC-84. Never size the working set solely from cached dimensions
    // or IPC arguments. Reserve padding for codec-aligned storage and bound
    // the decoder itself if a stream grows or is replaced after this probe.
    let fresh = creator_probe::inspect(&path)?;
    if (
        fresh.duration_ms,
        u64::from(fresh.width),
        u64::from(fresh.height),
    ) != (d, w, h)
    {
        return Err("Source details changed. Import the current file again.".into());
    }
    if cancel.load(Acquire) {
        return Err("Analysis cancelled.".into());
    }
    let pixels = if w == 0 {
        0
    } else {
        let padded = |n: u64| (n + 128).next_multiple_of(64);
        let n = padded(w) * padded(h);
        if n > i32::MAX as u64 {
            return Err("Video exceeds the decoder pixel range.".into());
        }
        n
    };
    // One decoder surface and its reference/padding reserve are included
    // in the floor. Additional decoder threads consume additional surfaces.
    let floor = 32 * MIB + pixels * 16;
    let usable = b
        .memory_bytes
        .saturating_sub(creator_analysis::cache_limit(b) as u64);
    use creator_compute::cc_134::reserve_realtime_capacity;
    use creator_contracts::{TaskContext, domain::*};
    // CC-45 / CC-134. Issue a short-lived admission plan for the current
    // worker only. Once started, the scoped join owns its resources until
    // completion. These admission deadlines never terminate healthy media.
    let ceiling = ResourceBudget {
        threads: b.threads,
        ram_bytes: usable,
        ..Default::default()
    };
    let ctx = TaskContext::default();
    let ticket = |id: &str, threads, ram_bytes| WorkerRequest {
        version: 1,
        worker: WorkerKind::Analysis,
        job: JobHandle {
            project_id: format!("analysis-{}", std::process::id()),
            revision: Revision(0),
            job_id: id.into(),
        },
        generation: 1,
        deadline: SystemTime::now() + Duration::from_secs(10),
        stage: if id == "video" {
            Stage::SceneAnalysis
        } else {
            Stage::Decode
        },
        class: WorkClass::Visible,
        demand: ResourceBudget {
            threads,
            ram_bytes,
            ..Default::default()
        },
    };
    // CC-45.02–04 / CC-134.02–04. Plan both taps before issuing a
    // lease. An admitted decoder owns each extra padded reference surface
    // as well as its conversion team. One-slot mode uses serial conversion.
    let audio_bytes = 48 * MIB;
    let audio_slots = b.threads.min(2);
    let overlap = w > 0 && b.threads >= audio_slots + 2 && usable >= floor + audio_bytes;
    let video_slots = b.threads - if overlap { audio_slots } else { 0 };
    let convert = (video_slots / 2).clamp(1, 32);
    let spare = usable.saturating_sub(floor + if overlap { audio_bytes } else { 0 });
    let decoder_slots = video_slots
        .saturating_sub(convert)
        .max(1)
        .min((1 + spare / (pixels.max(1) * 4)).min(32) as usize);
    let video_bytes = floor + (decoder_slots - 1) as u64 * pixels * 4;
    let video_threads = (decoder_slots + convert).min(video_slots);
    let audio_request = || ticket("audio", audio_slots, audio_bytes);
    let primary = if w == 0 {
        audio_request()
    } else {
        ticket("video", video_threads, video_bytes)
    };
    let pressure = "Not enough memory for this source. Free RAM or raise the budget.";
    let primary_lease =
        reserve_realtime_capacity(&ctx, &ceiling, &[], &primary).map_err(|_| pressure)?;
    let audio_lease = overlap
        .then(|| {
            reserve_realtime_capacity(
                &ctx,
                &ceiling,
                std::slice::from_ref(&primary_lease),
                &audio_request(),
            )
        })
        .transpose()
        .map_err(|_| pressure)?;
    let parallel = audio_lease.is_some();
    let counts = streams::Counts::default();
    let mut out = Report {
        parallel,
        threads: b.threads,
        ..Default::default()
    };
    let audio = || {
        // Sequential audio reuses the released video capacity. A smaller
        // video floor is not permission to start an unbudgeted audio tap.
        let _sequential = if w > 0 && !parallel {
            Some(
                reserve_realtime_capacity(&ctx, &ceiling, &[], &audio_request())
                    .map_err(|_| pressure.to_owned())?,
            )
        } else {
            None
        };
        streams::audio(&path, d, cancel.clone(), &counts)
    };
    let video = || {
        streams::video(
            &path,
            d,
            cancel.clone(),
            &counts,
            decoder_slots,
            convert,
            pixels,
            route::Scorer::open(s.mode, b),
        )
    };
    if w == 0 {
        out.audio = Some(audio()?);
    } else {
        let (v, a, overlapped) = if parallel {
            thread::scope(|scope| {
                let handle = thread::Builder::new()
                    .name("audio-stream".into())
                    .spawn_scoped(scope, audio);
                let Ok(job) = handle else {
                    return Ok::<_, String>((video()?, audio(), false));
                };
                // CC-04. Video is mandatory here. Cancel the peer immediately
                // on failure and still join it before returning the root cause.
                let v = video();
                if v.is_err() {
                    cancel.store(true, Release);
                }
                let a = job
                    .join()
                    .unwrap_or_else(|_| Err("Audio task interrupted.".into()));
                Ok((v?, a, true))
            })?
        } else {
            (video()?, audio(), false)
        };
        out.parallel = overlapped;
        out.video = Some(v);
        match a {
            Ok(a) => out.audio = Some(a),
            Err(e) => out.notes.push(e),
        }
    }
    if cancel.load(Acquire) {
        return Err("Analysis cancelled.".into());
    }
    out.elapsed_ms = start.elapsed().as_millis() as u64;
    send(Event::Finished(out))
}
fn main() -> ExitCode {
    if let Err(e) = run() {
        let _ = send(Event::Error(e));
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
