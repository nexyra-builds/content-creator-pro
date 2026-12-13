//! CC-05 · Reproduce the HD and UHD timing fixtures
//! Assignment: planning/tickets/CC-05.md
//! Prerequisites: CC-01

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-05 · Reproduce the HD and UHD timing fixtures
///
/// Keep a standalone reference for comparing timeline output against known frame and sample positions.
///
/// The development harness checks the included timing pairs and rejects outputs that contain the wrong edit.
///
/// # Implementation checklist
/// - [ ] `CC-05.01` Use Python 3.10 or later and trusted FFmpeg and ffprobe with lavfi, libx264 and AAC in the developer environment.
/// - [ ] `CC-05.02` Run tools/timing_lab.py build for HD and with --uhd for 4K in empty output folders.
/// - [ ] `CC-05.03` Check both included references and record manifests, version and decoded onsets.
/// - [ ] `CC-05.04` Run tools/test_inventory.py separately and retain the nine structural test results.
/// - [ ] `CC-05.05` Keep media test dependencies outside the customer environment.
///
/// # Required behavior and failure handling
/// Both reference clips must yield 540 decoded frames. Pass each unedited source to check and require failure, then verify that build refuses a nonempty destination.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// CC-05.03 · Verify the actual bundled files with their measured stream clocks.
/// ```rust
/// use creator_contracts::{TaskContext, domain::*};
/// use creator_quality::cc_005::review_timing_fixtures;
/// let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
/// let lab: serde_json::Value = serde_json::from_slice(
///     &std::fs::read(root.join("measurements/CC-05.json")).unwrap()
/// ).unwrap();
/// let clock = |hz: u32| Rate { numerator: hz.try_into().unwrap(), denominator: 1.try_into().unwrap() };
/// let fixture = |size: &str, file: &str| {
///     let record = &lab["fixtures"][size]["included"];
///     let path = root.join("media").join(file);
///     let digest = record["decoded"]["sha256"].as_str().unwrap();
///     let mut sha256 = [0;32];
///     for (n,b) in sha256.iter_mut().enumerate() {
///         *b = u8::from_str_radix(&digest[2*n..2*n+2],16).unwrap();
///     }
///     let mut onsets = Vec::new();
///     for sample in record["tone_samples"].as_array().unwrap() {
///         onsets.push(Timestamp{ticks:sample.as_i64().unwrap(),rate:clock(48000)});
///     }
///     for frame in [30,225,450] { onsets.push(Timestamp{ticks:frame, rate:clock(60)}); }
///     TimingReport {
///         artifact: FileRecord { bytes:path.metadata().unwrap().len(),path,sha256 },
///         frames:540, frame_rate:clock(60),sample_rate:48000.try_into().unwrap(),onsets,
///     }
/// };
/// let mut hd = fixture("hd","hd.mp4");
/// let uhd = fixture("4k","uhd.mp4");
/// let ctx = TaskContext::default();
/// let check = |left: &TimingReport,right: &TimingReport| review_timing_fixtures(&ctx,left,right).unwrap();
/// assert!(matches!(check(&hd,&uhd),Review::Accepted(p) if p.len()==2));
/// assert!(matches!(check(&uhd,&hd),Review::Blocked(_)));
/// assert!(matches!(check(&hd,&hd),Review::Blocked(_)));
/// hd.onsets[0].ticks+=1;
/// assert!(matches!(check(&hd,&uhd),Review::Blocked(_)));
/// hd.onsets[0].ticks-=1;
/// hd.onsets[4].ticks+=1;
/// assert!(matches!(check(&hd,&uhd),Review::Blocked(_)));
/// hd.onsets[4].ticks-=1;
/// hd.artifact.sha256[0]^=1;
/// assert!(matches!(check(&hd,&uhd),Review::Blocked(_)));
/// ```
pub fn review_timing_fixtures(
    ctx: &TaskContext,
    hd: &TimingReport,
    uhd: &TimingReport,
) -> Result<Review, Failure> {
    use std::sync::atomic::Ordering;

    // CC-05.03 / .05. Only review existing records. Do not spawn developer
    // tools, decode user files or populate an output folder from this path.
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-05"));
    }
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../../../planning/trace/archive-members.json"))
            .map_err(|_| Failure::Invalid("CC-05"))?;
    let kit = &manifest["kit"];
    let mut issues = Vec::new();
    let mut findings = Vec::new();
    // CC-05.01–05. Retain the developer run with the source. There is no
    // executable path, command or sidecar selected by either input report.
    let lab: serde_json::Value =
        serde_json::from_slice(include_bytes!("../../../docs/measurements/CC-05.json"))
            .map_err(|_| Failure::Invalid("CC-05"))?;
    let tools = &lab["tools"];
    let python = tools["python3"]["version"]
        .as_str()
        .and_then(|s| s.strip_prefix("Python "))
        .and_then(|s| s.split_once('.'))
        .and_then(|(a, b)| {
            Some((
                a.parse::<u32>().ok()?,
                b.split('.').next()?.parse::<u32>().ok()?,
            ))
        });
    let caps = lab["capability_output"]
        .as_array()
        .ok_or(Failure::Invalid("CC-05"))?;
    if lab["ticket"] != "CC-05"
        || lab["platform"] != "Linux x86_64"
        || python < Some((3, 10))
        || !["python3", "ffmpeg", "ffprobe"].iter().all(|name| {
            tools[*name]["sha256"].as_str().is_some_and(|s| {
                s.len() == 64
                    && s.bytes().all(|b| b.is_ascii_hexdigit())
                    && s.bytes().any(|b| b != b'0')
            })
        })
        || !["ffmpeg", "ffprobe"].iter().all(|name| {
            tools[*name]["version"]
                .as_str()
                .is_some_and(|s| s.starts_with(&format!("{name} version ")))
        })
        || !["lavfi", "libx264", "aac"].iter().all(|name| {
            caps.iter().any(|v| {
                v.as_str()
                    .is_some_and(|s| s.split_whitespace().any(|word| word == *name))
            })
        })
    {
        issues.push(
            "CC-05.01 The recorded developer environment lacks required tool evidence.".into(),
        );
    }
    for tool in [
        "tools/timing_lab.py",
        "tools/test_inventory.py",
        "tools/release_inventory.py",
    ] {
        if !kit[tool]["sha256"].is_string() || lab["kit_sha256"][tool] != kit[tool]["sha256"] {
            issues.push(format!("CC-05.01 {tool} differs from the engineering kit."));
        }
    }
    let inventory = &lab["inventory"];
    let output = inventory["output"]
        .as_array()
        .ok_or(Failure::Invalid("CC-05"))?;
    let cases = [
        "duplicate",
        "empty",
        "extra",
        "missing",
        "missing_proof",
        "stale",
        "structure_only",
        "tamper",
        "wrong_target",
    ];
    if inventory["exit"] != 0
        || inventory["command"] != "python3 tools/test_inventory.py -v"
        || !output.last().is_some_and(|line| line == "OK")
        || !output.iter().any(|line| {
            line.as_str()
                .is_some_and(|s| s.starts_with("Ran 9 tests in "))
        })
        || !cases.iter().all(|name| {
            let passed = format!("test_{name} (__main__.InventoryTests.test_{name}) ... ok");
            output.iter().filter(|line| **line == passed).count() == 1
        })
    {
        issues
            .push("CC-05.04 The separate nine-case structural inventory run is incomplete.".into());
    }
    let mut matched_pair = true;
    if hd.artifact.sha256 == uhd.artifact.sha256 {
        issues.push("CC-05.03 HD and UHD refer to the same media bytes.".into());
    }

    for (label, reference, other, report) in [
        (
            "HD",
            "fixtures/hd/reference.mp4",
            "fixtures/4k/reference.mp4",
            hd,
        ),
        (
            "UHD",
            "fixtures/4k/reference.mp4",
            "fixtures/hd/reference.mp4",
            uhd,
        ),
    ] {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-05"));
        }
        let (size, width, height) = if label == "HD" {
            ("hd", 1920, 1080)
        } else {
            ("4k", 3840, 2160)
        };
        let run = &lab["fixtures"][size];
        let build = &run["build"];
        let fresh = &build["manifest"];
        let source = format!("fixtures/{size}/source.mp4");
        let included = &run["included"];
        let decoded = &included["decoded"];
        let tones = &included["tone_samples"];
        let flag = if size == "4k" { " --uhd" } else { "" };
        // Compare the rebuilt pair by its decoded content. Encoder builds
        // may vary, so only the included checks use the kit's media hashes.
        let rebuilt = &fresh["reference"];
        if build["exit"] != 0
            || !build["command"].as_str().is_some_and(|s| {
                s.starts_with("python3 tools/timing_lab.py build ")
                    && s.ends_with(&format!("/{size}{flag}"))
            })
            || included["exit"] != 0
            || included["command"] != format!("python3 tools/timing_lab.py check {reference}{flag}")
            || fresh["ffmpeg"] != tools["ffmpeg"]["version"]
            || fresh["input"]["frames"] != 720
            || fresh["input"]["width"] != width
            || fresh["input"]["height"] != height
            || fresh["input"]["flash_frames"] != serde_json::json!([30, 390, 630])
            || fresh["input"]["result"] != "Timing fixture passed"
            || fresh["input"]["sha256"] == rebuilt["sha256"]
            || rebuilt["width"] != width
            || rebuilt["height"] != height
            || rebuilt["frames"] != 540
            || rebuilt["flash_frames"] != decoded["flash_frames"]
            || rebuilt["result"] != "Timing fixture passed"
            || !rebuilt["decoded_samples"]
                .as_u64()
                .is_some_and(|n| n.abs_diff(432_000) <= 1024)
            || !rebuilt["beep_seconds"].as_array().is_some_and(|v| {
                v.len() == 3
                    && v.iter()
                        .zip([24_000, 180_000, 360_000])
                        .all(|(onset, expected)| {
                            onset.as_f64().is_some_and(|s| {
                                ((s * 48_000.0).round() - f64::from(expected)).abs() <= 960.0
                            })
                        })
            })
            || lab["kit_sha256"][&source] != kit[&source]["sha256"]
            || lab["kit_sha256"][reference] != kit[reference]["sha256"]
            || decoded["sha256"] != kit[reference]["sha256"]
            || decoded["result"] != "Timing fixture passed"
            || decoded["width"] != width
            || decoded["height"] != height
            || decoded["frames"] != 540
            || decoded["flash_frames"] != serde_json::json!([30, 225, 450])
            || !decoded["decoded_samples"]
                .as_u64()
                .is_some_and(|n| n.abs_diff(432_000) <= 1024)
            || !tones.as_array().is_some_and(|v| v.len() == 3)
            || !decoded["beep_seconds"]
                .as_array()
                .is_some_and(|v| v.len() == 3)
        {
            issues.push(format!(
                "CC-05.02–03 {label} build and decoded reference records disagree."
            ));
        }
        let rejected = &run["source_rejection"];
        let refused = &run["nonempty_rejection"];
        if rejected["exit"] != 1
            || rejected["command"] != format!("python3 tools/timing_lab.py check {source}{flag}")
            || rejected["stderr"] != "FAIL: Expected exact 60 fps and decoded frame count"
            || refused["exit"] != 1
            || refused["stderr"] != "FAIL: Use a fresh, empty output directory"
            || refused["command"] != build["command"]
            || refused["before"] != refused["after"]
            || refused["before"]["reference.mp4"] != rebuilt["sha256"]
            || refused["before"]["source.mp4"] != fresh["input"]["sha256"]
            || !["reference.mp4", "source.mp4", "timing.json"]
                .iter()
                .all(|name| {
                    refused["before"][*name]
                        .as_str()
                        .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
                })
        {
            issues.push(format!(
                "CC-05.02–03 {label} source rejection or nonempty-directory protection failed."
            ));
        }
        let record = &report.artifact;
        if record.bytes == 0
            || record.bytes > u64::MAX / 8
            || !record
                .path
                .metadata()
                .is_ok_and(|m| m.is_file() && m.len() == record.bytes)
        {
            issues.push(format!(
                "CC-05.03 {label} artifact is missing, empty or has changed length."
            ));
            continue;
        }
        let file = std::fs::File::open(&record.path).map_err(|_| Failure::Unavailable("CC-05"))?;
        match super::cc_001::archive_digest(ctx, file, record.bytes) {
            Ok(hash) if hash == record.sha256 => {}
            Err(Failure::Cancelled(_)) => return Err(Failure::Cancelled("CC-05")),
            Err(Failure::Unavailable(_)) => return Err(Failure::Unavailable("CC-05")),
            _ => {
                issues.push(format!(
                    "CC-05.03 {label} bytes differ from the reported SHA-256."
                ));
                continue;
            }
        }
        let digest: String = record
            .sha256
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        // Encoder versions can change a regenerated file's digest. A known
        // original or the opposite resolution is never the requested edit.
        if ["fixtures/hd/source.mp4", "fixtures/4k/source.mp4"]
            .iter()
            .any(|name| kit[*name]["sha256"] == digest)
        {
            issues.push(format!("CC-05.03 {label} is an unedited source."));
        } else if kit[other]["sha256"] == digest {
            issues.push(format!(
                "CC-05.03 {label} matches the other resolution's reference."
            ));
        } else if kit[reference]["sha256"] != digest {
            matched_pair = false;
            findings.push(format!("CC-05.03 {label} is outside the bundled pair. Confirm its dimensions from the build manifest."));
        }

        // Lesson 00, lines 104–115. Compare rational clock rates without
        // rounding. Multiplication by 48,000 fits u64 for every u32 divisor.
        let rate =
            |r: Rate, hz: u64| u64::from(r.numerator.get()) == hz * u64::from(r.denominator.get());
        if report.frames != 540
            || !rate(report.frame_rate, 60)
            || report.sample_rate.get() != 48_000
        {
            issues.push(format!(
                "CC-05.03 {label} requires 540 frames at 60 fps with 48 kHz audio."
            ));
        }

        // TimingReport carries frame and sample positions in one collection.
        // Only the native clocks identify the two streams unambiguously.
        if report.onsets.len() != 6 {
            issues.push(format!(
                "CC-05.03 {label} requires three flash and three tone onsets."
            ));
            continue;
        }
        // Check the three disjoint windows independently of collection
        // order. Each needs an exact flash plus a distinct tone within
        // 1/50 s inclusive (960 samples). Even an untagged clock cannot
        // excuse a missing marker or a time outside all three windows.
        let mut unclassified = false;
        for (i, frame) in [30_i128, 225, 450].into_iter().enumerate() {
            let measured = tones[i].as_i64().ok_or(Failure::Invalid("CC-05"))?;
            if !decoded["beep_seconds"][i]
                .as_f64()
                .is_some_and(|s| (s * 48_000.0 - measured as f64).abs() < 0.5)
                || (i128::from(measured) - frame * 800).abs() > 960
            {
                issues.push(format!(
                    "CC-05.03 {label} recorded tone at frame {frame} is inconsistent."
                ));
            }
            let mut count = 0;
            let mut frame_ticks = 0;
            let mut possible_flash = false;
            for onset in &report.onsets {
                // The difference in seconds is delta / (60 * numerator).
                // i64 ticks × u32 denominator × 60 × 50 fits in i128.
                let numerator = i128::from(onset.rate.numerator.get());
                let delta = i128::from(onset.ticks) * i128::from(onset.rate.denominator.get()) * 60
                    - frame * numerator;
                if delta.abs() * 50 > 60 * numerator {
                    continue;
                }
                count += 1;
                let video = rate(onset.rate, 60);
                let audio = rate(onset.rate, 48_000);
                unclassified |= !video && !audio;
                if audio && kit[reference]["sha256"] == digest && onset.ticks != measured {
                    issues.push(format!(
                        "CC-05.03 {label} reported tone differs from decoded sample {measured}."
                    ));
                }
                if video {
                    frame_ticks += 1;
                    if delta != 0 {
                        issues.push(format!(
                            "CC-05.03 {label} flash at frame {} must occur at {frame}.",
                            onset.ticks
                        ));
                    }
                }
                possible_flash |= !audio && delta == 0;
            }
            if count != 2 || frame_ticks > 1 || !possible_flash {
                issues.push(format!(
                    "CC-05.03 {label} requires one flash at frame {frame} and one tone within 20 ms of sample {}.",
                    frame * 800
                ));
            }
        }
        if unclassified {
            matched_pair = false;
            findings.push(format!("CC-05.03 {label} has unclassified onset clocks. Frame and sample identities remain unconfirmed."));
        }
        let onsets = report
            .onsets
            .iter()
            .map(|t| {
                format!(
                    "{} ticks at {}/{} Hz",
                    t.ticks, t.rate.numerator, t.rate.denominator
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        findings.push(format!(
            "CC-05.03 {label} SHA-256 {digest}, {} bytes, {} frames, onsets [{}].",
            record.bytes, report.frames, onsets
        ));
    }

    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-05"));
    }
    if !issues.is_empty() {
        return Ok(Review::Blocked(issues));
    }
    if !matched_pair {
        findings.push("CC-05.03 Supply a matching developer measurement for each reference and both native clocks.".into());
        return Ok(Review::Pending(findings));
    }
    // This proof identifies the measured FFmpeg build and each verified
    // fixture. It confers no editor, package or installed-build acceptance.
    let hex = tools["ffmpeg"]["sha256"]
        .as_str()
        .filter(|s| s.len() == 64 && s.is_ascii())
        .ok_or(Failure::Invalid("CC-05"))?;
    let mut build = [0_u8; 32];
    for (i, byte) in build.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)
            .map_err(|_| Failure::Invalid("CC-05"))?;
    }
    let reviewer = lab["reviewer"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or(Failure::Invalid("CC-05"))?;
    Ok(Review::Accepted(
        [hd, uhd]
            .into_iter()
            .map(|report| Proof {
                ticket: "CC-05".into(),
                build,
                platform: Platform::LinuxX64,
                record: report.artifact.clone(),
                reviewer: reviewer.to_owned(),
            })
            .collect(),
    ))
}
