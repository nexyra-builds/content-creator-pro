//! CC-80 · Run real-device capture, drift and recovery acceptance
//! Assignment: planning/tickets/CC-80.md
//! Prerequisites: CC-67, CC-68, CC-70, CC-72, CC-74, CC-75, CC-76, CC-77, CC-78, CC-79

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-80 · Run real-device capture, drift and recovery acceptance
///
/// Exercise the installed recorder on physical desktops under sustained load and recoverable faults.
///
/// Evidence shows which OS, source, device and rate combinations genuinely stay synchronized and recover correctly.
///
/// # Implementation checklist
/// - [ ] `CC-80.01` Cover 30 and 60 fps for displays and windows with every mic, system and camera combination.
/// - [ ] `CC-80.02` Run GNOME and KDE Wayland, X11, Windows, M1 and Intel sessions.
/// - [ ] `CC-80.03` Capture two-hour and overnight runs with flash and tone markers at start, every minute and end.
/// - [ ] `CC-80.04` Interrupt devices and permissions, suspend, resize, pause twice, exhaust test storage and terminate the recorder.
/// - [ ] `CC-80.05` Measure marker residuals, frame loss, gaps, recovered duration and missing tail.
/// - [ ] `CC-80.06` Report against the proposed 40 ms long-take target independently from the 20 ms edit fixture.
/// - [ ] `CC-80.07` Archive host and actual capability records.
///
/// # Required behavior and failure handling
/// Review first and last sync plus all intermediate markers. A missed device interruption or unreported drop must fail acceptance even when the file decodes.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
pub fn review_device_drift(
    ctx: &TaskContext,
    take: &TakeManifest,
    observations: &[ClockObservation],
    evidence: &[Proof],
) -> Result<Review, Failure> {
    use sha2::{Digest as _, Sha256};
    use std::{collections::BTreeSet, io::Read, sync::atomic::Ordering};
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-80"))
        } else {
            Ok(())
        }
    };
    check()?;
    let bad = Failure::Invalid("CC-80");
    let mut pending = Vec::new();
    let mut blocked = Vec::new();
    let mut verified = Vec::new();
    let mut covered = BTreeSet::new();
    let mut builds = std::collections::BTreeMap::new();

    // Compare marker pairs on the same pause-adjusted interval. Subtract
    // each clock origin before comparing rates to avoid loss at large epochs.
    let streams: BTreeSet<_> = take.streams.iter().map(|s| s.index).collect();
    if take.take_id.trim().is_empty() || streams.len() != take.streams.len() {
        return Err(bad);
    }
    if streams.is_empty() || take.fragments.is_empty() {
        pending.push("Missing recorded streams or fragments.".into())
    }
    let mut clocks = std::collections::BTreeMap::new();
    let ns = |t: Timestamp| {
        i128::from(t.ticks) * 1_000_000_000 * i128::from(t.rate.denominator.get())
            / i128::from(t.rate.numerator.get())
    };
    let mut worst = 0i128;
    for pair in observations {
        check()?;
        if !streams.contains(&pair.stream) {
            return Err(bad);
        }
        let (host, device) = (ns(pair.host), ns(pair.device));
        let state = clocks.entry(pair.stream).or_insert((host, device, None));
        if state.2.is_some_and(|(h, d)| host <= h || device <= d) {
            return Err(bad);
        }
        state.2 = Some((host, device));
        worst = worst.max(((host - state.0) - (device - state.1)).abs());
    }
    if worst > 40_000_000 {
        blocked.push(format!(
            "Maximum long-take clock residual {worst} ns exceeds 40 ms."
        ))
    }
    for id in streams {
        if !clocks
            .get(&id)
            .is_some_and(|(first, _, last)| last.is_some_and(|(h, _)| h > *first))
        {
            pending.push(format!("Stream {id} needs start and end observations."))
        }
    }
    let mut attached = false;
    let mut long = BTreeSet::new();
    let mut faults = BTreeSet::new();

    for proof in evidence.iter().filter(|p| p.ticket == "CC-80") {
        check()?;
        let record = &proof.record;
        if proof.build == [0; 32] || proof.reviewer.trim().is_empty() {
            pending.push("CC-80 Evidence needs a build and reviewer.".into());
            continue;
        }
        let platform = match proof.platform {
            Platform::LinuxX64 => Platform::LinuxX64,
            Platform::WindowsX64 => Platform::WindowsX64,
            Platform::MacArm64 => Platform::MacArm64,
            Platform::MacX64 => Platform::MacX64,
        };
        if builds
            .insert(
                match platform {
                    Platform::LinuxX64 => 0,
                    Platform::WindowsX64 => 1,
                    Platform::MacArm64 => 2,
                    Platform::MacX64 => 3,
                },
                proof.build,
            )
            .is_some_and(|prev| prev != proof.build)
        {
            blocked.push("CC-80 Conflicting builds for one platform.".into());
            continue;
        }
        if record.bytes == 0
            || record.bytes > 16 << 20
            || !record
                .path
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() == record.bytes)
        {
            blocked.push("CC-80 Missing, oversized or changed evidence.".into());
            continue;
        }
        let mut bytes = Vec::new();
        std::fs::File::open(&record.path)
            .and_then(|f| f.take(record.bytes + 1).read_to_end(&mut bytes))
            .map_err(|_| Failure::Unavailable("CC-80"))?;
        if bytes.len() as u64 != record.bytes || Sha256::digest(&bytes)[..] != record.sha256 {
            blocked.push("CC-80 Evidence digest mismatch.".into());
            continue;
        }
        let Ok(run) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
            pending.push("CC-80 Missing readable measurement report.".into());
            continue;
        };

        let session = run["session"].as_str().ok_or(bad.clone())?;
        if !matches!(
            (&platform, session),
            (Platform::LinuxX64, "gnome-wayland" | "kde-wayland" | "x11")
                | (Platform::WindowsX64, "windows")
                | (Platform::MacArm64, "m1")
                | (Platform::MacX64, "intel-mac")
        ) {
            blocked.push(format!("Platform mismatch for {session}."));
            continue;
        }
        let value = |key: &str| run[key].as_u64().ok_or(bad.clone());
        let fps = value("fps")?;
        let source = run["source"].as_str().ok_or(bad.clone())?;
        let mut inputs = 0u8;
        for (i, k) in ["microphone", "system", "camera"].into_iter().enumerate() {
            inputs |= u8::from(run[k].as_bool().ok_or(bad.clone())?) << i;
        }
        let label = format!("{session} {source} {fps} fps inputs {inputs:03b}");
        if !matches!(fps, 30 | 60) || !matches!(source, "display" | "window") {
            return Err(bad);
        }
        if run["physical"] != true
            || [
                "host",
                "driver",
                "capabilities",
                "backend",
                "fallback",
                "command",
                "input_sha256",
                "take_id",
            ]
            .iter()
            .any(|k| !run[*k].as_str().is_some_and(|s| !s.trim().is_empty()))
        {
            pending.push(format!(
                "{label} · missing host, device or reproduction data."
            ));
            continue;
        }
        let digest = run["input_sha256"].as_str().ok_or(bad.clone())?;
        if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(bad);
        }
        if run["take_id"] == take.take_id
            && take.fragments.iter().any(|f| {
                f.bytes > 0
                    && f.sha256 != [0; 32]
                    && f.sha256
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect::<String>()
                        == digest
            })
        {
            attached = true;
        }
        let duration = value("duration_ms")?;
        let recovered = value("recovered_ms")?;
        let lost = value("lost_frames")?;
        let gaps = value("gap_ms")?;
        if duration == 0
            || recovered == 0
            || recovered.checked_add(value("missing_tail_ms")?) != Some(duration)
            || lost != value("reported_lost_frames")?
            || gaps != value("reported_gap_ms")?
        {
            blocked.push(format!(
                "{label} · recovery duration, missing tail, gap or drop accounting failed."
            ))
        }
        for event in run["interruptions"].as_array().ok_or(bad.clone())? {
            let name = event["kind"].as_str().ok_or(bad.clone())?;
            if event["detected"] != true || event["reported"] != true {
                blocked.push(format!("{label} · missed {name} interruption."));
            } else if name != "pause" || event["count"].as_u64().is_some_and(|n| n >= 2) {
                faults.insert((session.to_owned(), name.to_owned()));
            }
        }
        // Raw marker times are elapsed microseconds on the recovered
        // timeline. Check every flash and tone, including the first pair.
        let markers = run["markers"].as_array().ok_or(bad.clone())?;
        let mut previous = None;
        let mut max_us = 0;
        let mut complete = markers.len() >= 2;
        for marker in markers {
            check()?;
            let ms = marker["at_ms"].as_u64().ok_or(bad.clone())?;
            let flash = marker["flash_us"].as_u64().ok_or(bad.clone())?;
            let tone = marker["tone_us"].as_u64().ok_or(bad.clone())?;
            let reference = ms.checked_mul(1000).ok_or(bad.clone())?;
            max_us = max_us
                .max(flash.abs_diff(tone))
                .max(reference.abs_diff(flash))
                .max(reference.abs_diff(tone));
            if previous.map_or(ms != 0, |last| ms <= last || ms - last > 60_000) {
                complete = false
            }
            previous = Some(ms);
        }
        if !complete || previous != Some(recovered) {
            pending.push(format!("{label} · missing start, minute or end marker."));
            continue;
        }
        if max_us > 40_000 {
            blocked.push(format!(
                "{label} · peak sync residual {max_us} µs exceeds the 40 ms long-take target."
            ));
            continue;
        }
        if recovered >= 7_200_000 {
            long.insert((session.to_owned(), run["overnight"] == true));
        }
        covered.insert((session.to_owned(), source.to_owned(), fps, inputs));
        verified.push(Proof {
            ticket: proof.ticket.clone(),
            build: proof.build,
            platform,
            record: record.clone(),
            reviewer: proof.reviewer.clone(),
        });
    }

    if !attached {
        pending.push("No reviewed run matches this take and fragment digest.".into())
    }
    for session in [
        "gnome-wayland",
        "kde-wayland",
        "x11",
        "windows",
        "m1",
        "intel-mac",
    ] {
        for source in ["display", "window"] {
            for fps in [30, 60] {
                let missing = (0..8u8)
                    .filter(|i| !covered.contains(&(session.into(), source.into(), fps, *i)))
                    .count();
                if missing > 0 {
                    pending.push(format!(
                        "{session} {source} {fps} fps · {missing} missing input combinations."
                    ))
                }
            }
        }
        for overnight in [false, true] {
            if !long.contains(&(session.into(), overnight)) {
                pending.push(format!(
                    "{session} · missing {} record.",
                    if overnight { "overnight" } else { "two-hour" }
                ))
            }
        }
        let missing = [
            "device",
            "permission",
            "suspend",
            "resize",
            "pause",
            "storage",
            "termination",
        ]
        .into_iter()
        .filter(|k| !faults.contains(&(session.into(), (*k).into())))
        .collect::<Vec<_>>();
        if !missing.is_empty() {
            pending.push(format!("{session} · missing {}", missing.join(", ")))
        }
    }
    check()?;
    Ok(if !blocked.is_empty() {
        blocked.extend(pending);
        Review::Blocked(blocked)
    } else if !pending.is_empty() {
        Review::Pending(pending)
    } else {
        Review::Accepted(verified)
    })
}
