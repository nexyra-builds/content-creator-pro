//! CC-46 · Measure long-project behavior and offline cache recovery
//! Assignment: planning/tickets/CC-46.md
//! Prerequisites: CC-40, CC-43, CC-44, CC-45

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-46 · Measure long-project behavior and offline cache recovery
///
/// Turn the reference scale scenario into a repeatable instrumented workload across desktop and software paths.
///
/// A release report quantifies cold and warm behavior at and above the stated fixture scale.
///
/// # Implementation checklist
/// - [ ] `CC-46.01` Create a 30-minute recording with 1000 clip and effect objects and a larger run.
/// - [ ] `CC-46.02` Run concurrent navigation, transcription, proxy analysis and delivery.
/// - [ ] `CC-46.03` Record peak and steady RSS, GPU memory, disk growth, hit rate, latency and underruns.
/// - [ ] `CC-46.04` Measure time to the first correct frame separately for cold and cached seeks.
/// - [ ] `CC-46.05` Purge rebuildable caches and regenerate offline.
/// - [ ] `CC-46.06` Check that no fixed object-count gate blocks growth.
///
/// # Required behavior and failure handling
/// Repeat workloads with and without caches on named hardware. Capture budget misses, corrupted tile recovery and resource trends rather than passing an unmeasured run.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
///
/// Review the supplied snapshot and immutable records on the qualification
/// worker. Never purge a user's live caches or synthesize observations here.
/// Read run summaries from measurement JSON. Opaque attachments remain
/// available for review and cannot establish a measured pass by themselves.
pub fn review_long_project_recovery(
    ctx: &TaskContext,
    workload: &ProjectSnapshot,
    evidence: &[Proof],
) -> Result<Review, Failure> {
    use std::{
        collections::{BTreeMap, BTreeSet},
        fs::File,
        io::{BufReader, Read, Seek},
        sync::atomic::Ordering,
    };
    const INVALID: Failure = Failure::Invalid("CC-46");
    const CANCEL: Failure = Failure::Cancelled("CC-46");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(CANCEL)
        } else {
            Ok(())
        }
    };
    check()?;
    if workload.project_id.is_empty()
        || ctx
            .project
            .is_some_and(|id| id.to_string() != workload.project_id)
        || ctx.revision.is_some_and(|r| r != workload.revision.0)
    {
        return Err(INVALID);
    }

    // CC-46.01/.06. Count the active representation once. Do not use
    // source duration, sum overlapping tracks or round fractional frames.
    let intent = &workload.settings.intent;
    let mut end_us = 0_i128;
    let mut placements = BTreeSet::new();
    let mut sources = BTreeMap::new();
    let mut inputs = BTreeSet::new();
    for media in &workload.media {
        check()?;
        if sources.insert(media.id.0, media.original.sha256).is_some() {
            return Err(INVALID);
        }
    }
    if let Some(pieces) = &intent.splices {
        for piece in pieces {
            check()?;
            if piece.start < 0 || piece.len <= 0 || !placements.insert(u128::from(piece.id)) {
                return Err(INVALID);
            }
            inputs.insert(*sources.get(&piece.source).ok_or(INVALID)?);
            let end = piece.start.checked_add(piece.len).ok_or(INVALID)?;
            end_us = end_us.max(i128::from(end) * 1_000_000 / 48_000);
        }
    } else {
        for clip in &workload.clips {
            check()?;
            inputs.insert(*sources.get(&clip.source.0).ok_or(INVALID)?);
            let span = clip.sequence;
            let end = span.end_exclusive;
            if span.start.rate != end.rate
                || span.start.ticks < 0
                || span.start.ticks >= end.ticks
                || !placements.insert(clip.id.0)
            {
                return Err(INVALID);
            }
            end_us = end_us.max(
                i128::from(end.ticks) * i128::from(end.rate.denominator.get()) * 1_000_000
                    / i128::from(end.rate.numerator.get()),
            );
        }
    }
    let count = placements
        .len()
        .checked_add(intent.effects.len())
        .ok_or(INVALID)?;
    let mut open = Vec::new();
    let mut failures = Vec::new();
    if count < 1000 || end_us < 1_800_000_000 {
        open.push(format!("CC-46.01 Supplied timeline has {count} clip/effect objects and {} ms. Reference scale is 30 minutes and 1,000 objects.", end_us / 1000));
    }
    let inputs: BTreeSet<String> = inputs
        .iter()
        .map(|digest| digest.iter().map(|byte| format!("{byte:02x}")).collect())
        .collect();
    let mut verified = Vec::new();
    for proof in evidence {
        check()?;
        if proof.ticket != "CC-46" {
            continue;
        }
        let record = &proof.record;
        let platform = match proof.platform {
            Platform::LinuxX64 => Platform::LinuxX64,
            Platform::WindowsX64 => Platform::WindowsX64,
            Platform::MacArm64 => Platform::MacArm64,
            Platform::MacX64 => Platform::MacX64,
        };
        if proof.build == [0; 32] || proof.reviewer.trim().is_empty() {
            open.push("CC-46 Build identity or reviewer missing.".into());
            continue;
        }
        if record.bytes == 0
            || record.bytes > u64::MAX / 8
            || !record
                .path
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() == record.bytes)
        {
            failures.push("CC-46 Missing or changed measurement record.".into());
            continue;
        }
        let unavailable = |_| Failure::Unavailable("CC-46");
        let mut file = File::open(&record.path).map_err(unavailable)?;
        let before = file.metadata().map_err(unavailable)?;
        match super::cc_001::archive_digest(
            ctx,
            file.try_clone().map_err(unavailable)?,
            record.bytes,
        ) {
            Ok(hash) if hash == record.sha256 => (),
            Err(Failure::Cancelled(_)) => return Err(CANCEL),
            _ => {
                failures.push("CC-46 Measurement record failed its SHA-256 check.".into());
                continue;
            }
        }
        file.rewind().map_err(unavailable)?;
        let Ok(report) = serde_json::from_reader::<_, serde_json::Value>(BufReader::new(
            (&file).take(record.bytes),
        )) else {
            open.push(
                "CC-46 Measurement attachment requires review. No readable run summary.".into(),
            );
            continue;
        };
        check()?;
        let after = file.metadata().map_err(unavailable)?;
        if before.len() != after.len()
            || before.modified().ok() != after.modified().ok()
            || after.len() != record.bytes
        {
            failures.push("CC-46 Measurement record changed during review.".into());
            continue;
        }
        if report["project_id"].as_str() != Some(workload.project_id.as_str())
            || report["revision"].as_u64() != Some(workload.revision.0)
            || !report["input_sha256"]
                .as_str()
                .is_some_and(|id| inputs.contains(id))
        {
            open.push("CC-46 Record does not identify this workload revision and input.".into());
            continue;
        }
        // Compare runs only within one host, build, input and forced backend.
        // In particular, never pool one machine's cold run with another's hit.
        if ["hardware", "driver", "backend", "command", "fallback"]
            .iter()
            .any(|key| !report[*key].as_str().is_some_and(|s| !s.trim().is_empty()))
        {
            open.push(
                "CC-46 Incomplete hardware, driver, backend, command or fallback record.".into(),
            );
        }
        let Some(runs) = report["runs"].as_array() else {
            open.push("CC-46 Missing raw run measurements.".into());
            continue;
        };
        let mut scales = [false; 2];
        let mut matched = false;
        for run in runs {
            check()?;
            let Some(objects) = run["objects"].as_u64() else {
                continue;
            };
            if objects < 1000
                || run["duration_us"]
                    .as_u64()
                    .is_none_or(|v| v < 1_800_000_000)
            {
                continue;
            }
            matched |= objects == count as u64
                && run["duration_us"].as_u64().map(i128::from) == Some(end_us);
            scales[usize::from(objects > 1000)] = true;
            for (field, reason) in [
                (
                    "concurrent_navigation_transcription_proxy_delivery",
                    "CC-46.02 concurrent workload",
                ),
                (
                    "offline_rebuild",
                    "CC-46.05 offline cache regeneration after purge",
                ),
                ("corrupt_tile_recovered", "CC-46.05 corrupted tile recovery"),
                ("growth_unrestricted", "CC-46.06 unrestricted object growth"),
            ] {
                match run[field].as_bool() {
                    Some(true) => (),
                    Some(false) => failures.push(format!("{reason} failed at {objects} objects.")),
                    None => open.push(format!("{reason} unmeasured at {objects} objects.")),
                }
            }
            let (Some(peak), Some(steady), Some(hits), Some(requests)) = (
                run["peak_rss_bytes"].as_u64(),
                run["steady_rss_bytes"].as_u64(),
                run["cache_hits"].as_u64(),
                run["cache_requests"].as_u64(),
            ) else {
                open.push("CC-46.03 Missing RSS or cache counters.".into());
                continue;
            };
            if steady > peak || hits > requests || requests == 0 {
                failures.push("CC-46.03 Inconsistent RSS or cache counters.".into());
            }
            if run["budget_misses"].as_u64().is_some_and(|n| n > 0)
                || run["audio_underruns"].as_u64().is_some_and(|n| n > 0)
            {
                open.push(format!(
                    "CC-46.03 Review budget misses and audio underruns at {objects} objects."
                ));
            }
            if ["gpu_bytes", "audio_underruns", "budget_misses"]
                .iter()
                .any(|k| run[*k].as_u64().is_none())
                || run["disk_growth_bytes"].as_i64().is_none()
            {
                open.push(format!(
                    "CC-46.03 Missing resource measurements at {objects} objects."
                ));
            }
            for (field, budget) in [
                ("cold_first_correct_frame_us", 300_000),
                ("cached_first_correct_frame_us", 100_000),
            ] {
                match run[field].as_u64() {
                    None => open.push(format!("CC-46.04 {field} unmeasured at {objects} objects.")),
                    Some(us) if us > budget => open.push(format!(
                        "CC-46.04 {field} took {us} µs at {objects} objects, exceeding {budget} µs."
                    )),
                    _ => (),
                }
            }
        }
        if !matched || scales != [true, true] {
            open.push("CC-46.01 Missing matching snapshot, 1,000-object or larger run.".into());
        }
        verified.push(Proof {
            ticket: proof.ticket.clone(),
            build: proof.build,
            platform,
            record: record.clone(),
            reviewer: proof.reviewer.clone(),
        });
    }
    check()?;
    if !failures.is_empty() {
        return Ok(Review::Blocked(failures));
    }
    if verified.is_empty() {
        open.push("CC-46 No verified long-project measurements for this revision.".into());
    }
    if open.is_empty() {
        Ok(Review::Accepted(verified))
    } else {
        Ok(Review::Pending(open))
    }
}
