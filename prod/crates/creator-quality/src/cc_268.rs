//! CC-268 · Verify PROD-34 — Complete CPU operation and optional NVIDIA/Apple/MLX acceleration
//! Assignment: planning/tickets/CC-268.md
//! Prerequisites: CC-06, CC-10, CC-11, CC-19, CC-22, CC-37, CC-45, CC-107, CC-131, CC-132, CC-133, CC-134, CC-135, CC-136, CC-137, CC-138, CC-139, CC-140, CC-141, CC-142, CC-143, CC-144, CC-145, CC-153, CC-226, CC-228, CC-230, CC-231, CC-232, CC-233, CC-234

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-268 · Verify PROD-34 — Complete CPU operation and optional NVIDIA/Apple/MLX acceleration
///
/// Baseline (Partial. Hardware acceptance unverified). CPU encoding works for the implemented subset. NVENC/VideoToolbox export adapters and small probes exist. Recording uses software libx264.  Gap to close. GPU capture/decode/composition, inference workers including MLX, per-stage Auto selection, memory/resource scheduling and robust CPU fallback are missing or unqualified. Export encoder support does not establish those other stages.
///
/// Run every released feature on the qualified CPU baseline, then qualify optional acceleration per stage on real hardware. Handle low memory or backend failure without changing the requested result or blocking recording/playback.
///
/// # Implementation checklist
/// - [ ] `CC-268.01` Force CPU and simulate a missing or failed accelerator on physical NVIDIA and Apple hardware.
/// - [ ] `CC-268.02` Run every released feature on the qualified CPU baseline, then qualify optional acceleration per stage on real hardware.
/// - [ ] `CC-268.03` Handle low memory or backend failure without changing the requested result or blocking recording/playback.
/// - [ ] `CC-268.04` Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
/// - [ ] `CC-268.05` Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.
///
/// # CC-268-sub-1 implementation checklist
/// - [ ] `CC-268-sub-1.01` Extend the existing stage/device evidence matrix to qualified Windows/Linux AMD, Windows/Linux NVIDIA and Apple silicon M1 onward, with CPU baseline results on all supported OSs and exact model/OS/runtime/driver identifiers.
/// - [ ] `CC-268-sub-1.02` Keep video decode, encode, graphics/composition, scene analysis, speech and any admitted heavy audio operation separate. GPU UI rendering, CUDA/HIP presence and MLX availability cannot stand in for another stage.
/// - [ ] `CC-268-sub-1.03` For the same candidate and project/profile, review CPU-only, Auto and explicit Performance choices, no-accelerator startup, incompatible profile/model, cancellation and backend/device failure observations using existing checks and manual qualification.
/// - [ ] `CC-268-sub-1.04` Require recorded actual backend, correctness and full-operation transfer/warm-up/memory costs for each claimed supported route; keep untested tuples unqualified rather than promising every M-series model or Radeon architecture behaves identically.
/// - [ ] `CC-268-sub-1.05` Verify that background acceleration respects resource budgets and does not alter required recording/playback/audio delivery, committed edits or selected export quality; preserve the existing one-retry recovery contract.
/// - [ ] `CC-268-sub-1.06` Retain the original CC-268 prerequisites and release evidence requirements. Local source builds and developer human UAT can supply implementation evidence now, while deferred package/release qualification and human sign-off remain explicitly outstanding.
///
/// # Required behavior and failure handling
/// Exercise the linked implementation tests on the same installed candidate. Force CPU and simulate a missing or failed accelerator on physical NVIDIA and Apple hardware. Repeat after a restart. Omit a required proof and verify that release qualification fails.
///
/// # Evidence to close
/// Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.
pub fn review_accelerator_matrix(
    ctx: &TaskContext,
    stages: &[Capability],
    devices: &[Proof],
) -> Result<Review, Failure> {
    use serde_json::Value;
    use sha2::{Digest as _, Sha256};
    use std::{
        collections::{BTreeMap, BTreeSet},
        fs::File,
        io::Read,
        sync::atomic::Ordering,
    };

    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-268"))
        } else {
            Ok(())
        }
    };
    check()?;
    let mut missing = BTreeSet::new();
    let mut failed = BTreeSet::new();
    let mut accepted = Vec::new();
    let mut builds = BTreeMap::new();
    let mut revision = None;
    let mut environments = BTreeSet::new();
    let mut covered = BTreeSet::new();
    let mut cpu = BTreeSet::new();
    let mut requested = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let text = |v: &Value| v.as_str().is_some_and(|s| !s.trim().is_empty());
    let digest = |v: &Value| {
        v.as_str().is_some_and(|s| {
            s.len() == 64
                && s.bytes().all(|b| b.is_ascii_hexdigit())
                && s.bytes().any(|b| b != b'0')
        })
    };
    // The caller supplies the released operations, including CPU baselines.
    // Ephemeral performance samples and mere driver detection cannot pass QA.
    for (i, c) in stages.iter().enumerate() {
        check()?;
        let operation = (
            format!("{:?}", c.stage),
            serde_json::to_string(&c.profile).map_err(|_| Failure::Invalid("CC-268"))?,
        );
        requested.insert(operation);
        if c.adapter.trim().is_empty()
            || c.profile.width == 0
            || c.profile.height == 0
            || c.profile.codec.trim().is_empty()
            || !c.headroom_ok
            || c.median_ns.is_none_or(|n| n == 0)
            || !matches!(c.status, ProbeStatus::Verified(hash) if hash != [0;32])
        {
            missing.insert(format!(
                "CC-268.02 Operation {i} ({:?}) lacks verified device and timing evidence.",
                c.stage
            ));
        }
    }
    if requested.is_empty() {
        missing.insert("CC-268.02 No released operation inventory.".into());
    }

    for proof in devices {
        check()?;
        if !matches!(proof.ticket.as_str(), "CC-268" | "CC-268-sub-1") {
            continue;
        }
        let r = &proof.record;
        if proof.build == [0; 32] || proof.reviewer.trim().is_empty() {
            missing.insert("CC-268.05 Missing signed candidate identity or reviewer.".into());
            continue;
        }
        if !seen.insert(r.sha256) {
            failed.insert("CC-268.05 Reused evidence record.".into());
            continue;
        }
        // Read the same bytes that are hashed. Never follow a report's file
        // references or load arbitrary paths from inside a JSON record.
        if r.bytes == 0
            || r.bytes > 32 << 20
            || !r
                .path
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() == r.bytes)
        {
            failed.insert("CC-268.05 Missing or invalid evidence file.".into());
            continue;
        }
        let Ok(mut file) = File::open(&r.path) else {
            missing.insert("CC-268.05 Cannot read evidence file.".into());
            continue;
        };
        let mut bytes = Vec::with_capacity(r.bytes as usize);
        let mut block = [0u8; 65536];
        while bytes.len() <= r.bytes as usize {
            check()?;
            let n = file
                .read(&mut block)
                .map_err(|_| Failure::Unavailable("CC-268"))?;
            if n == 0 {
                break;
            }
            bytes.extend_from_slice(&block[..n]);
        }
        if bytes.len() as u64 != r.bytes || <[u8; 32]>::from(Sha256::digest(&bytes)) != r.sha256 {
            failed.insert("CC-268.05 Evidence digest or size changed.".into());
            continue;
        }
        let Ok(report) = serde_json::from_slice::<Value>(&bytes) else {
            failed.insert("CC-268.05 Invalid native evidence JSON.".into());
            continue;
        };
        let os = report["os"].as_str().unwrap_or_default();
        let vendor = report["vendor"].as_str().unwrap_or_default();
        let (platform, target) = match (&proof.platform, os, vendor) {
            (Platform::LinuxX64, "ubuntu-22.04" | "ubuntu-26.04", "amd" | "nvidia" | "cpu")
                if report["os_version"].as_str().is_some_and(|v| {
                    let baseline = os.trim_start_matches("ubuntu-");
                    v == baseline
                        || v.strip_prefix(baseline)
                            .is_some_and(|tail| tail.starts_with('.'))
                }) =>
            {
                (Platform::LinuxX64, "linux-x86_64")
            }
            (Platform::WindowsX64, "windows-10" | "windows-11", "amd" | "nvidia" | "cpu") => {
                (Platform::WindowsX64, "windows-x86_64")
            }
            (Platform::MacArm64, "macos", "apple" | "cpu")
                if report["os_version"]
                    .as_str()
                    .and_then(|v| v.split('.').next()?.parse::<u32>().ok())
                    .is_some_and(|v| v >= 14) =>
            {
                (Platform::MacArm64, "macos-aarch64")
            }
            _ => {
                failed.insert("CC-268-sub-1.01 Incompatible native platform, OS or vendor.".into());
                continue;
            }
        };
        let build = proof
            .build
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        if report["candidate_sha256"] != build
            || report["target"] != target
            || builds
                .insert(target, proof.build)
                .is_some_and(|b| b != proof.build)
            || revision
                .replace(report["revision"].clone())
                .is_some_and(|rev| rev != report["revision"])
        {
            failed.insert("CC-268.04 Mismatched candidate, target or revision.".into());
            continue;
        }
        if ![
            "revision",
            "os_version",
            "hardware",
            "driver",
            "runtime",
            "adapter",
            "test_id",
            "steps",
            "expected",
            "observed",
            "failure_trace",
        ]
        .iter()
        .all(|k| text(&report[k]))
            || !digest(&report["input_sha256"])
            || !digest(&report["artifact_sha256"])
            || report["physical_device"] != true
            || report["signed_candidate"] != true
            || report["regressions_passed"] != true
            || report["restarted"] != true
        {
            missing.insert(format!(
                "CC-268.04–05 Incomplete native run on {os} ({vendor})."
            ));
            continue;
        }
        let Some(routes) = report["routes"].as_array().filter(|v| !v.is_empty()) else {
            missing.insert(format!(
                "CC-268.02 Missing operation results on {os} ({vendor})."
            ));
            continue;
        };
        for route in routes {
            check()?;
            let Some((index, c)) = stages.iter().enumerate().find(|(_, c)| {
                matches!(c.status,ProbeStatus::Verified(h) if h==r.sha256)
                    && report["adapter"] == c.adapter
                    && serde_json::to_value(c.stage).is_ok_and(|v| route["stage"] == v)
                    && serde_json::to_value(&c.backend).is_ok_and(|v| route["backend"] == v)
                    && serde_json::to_value(&c.profile).is_ok_and(|v| route["profile"] == v)
            }) else {
                failed.insert(format!(
                    "CC-268.02 Unmatched capability on {os} ({vendor})."
                ));
                continue;
            };
            let label = format!("{os} {vendor} {:?}", c.stage);
            let applicable = match &c.backend {
                Backend::Cpu => true,
                Backend::Nvenc => vendor == "nvidia" && c.stage == Stage::Encode,
                Backend::Nvdec => vendor == "nvidia" && c.stage == Stage::Decode,
                Backend::Cuda => {
                    vendor == "nvidia"
                        && !matches!(c.stage, Stage::Encode | Stage::Decode | Stage::Publish)
                }
                Backend::VideoToolbox => {
                    vendor == "apple" && matches!(c.stage, Stage::Encode | Stage::Decode)
                }
                Backend::Metal | Backend::Mlx => {
                    vendor == "apple"
                        && !matches!(c.stage, Stage::Encode | Stage::Decode | Stage::Publish)
                }
                Backend::Graphics(id) => {
                    vendor != "cpu"
                        && !id.trim().is_empty()
                        && match c.stage {
                            Stage::Encode => {
                                // The encoder id names both the codec and its
                                // platform binding. An AVC observation cannot
                                // qualify HEVC on the same adapter.
                                let suffix = if os.starts_with("ubuntu-") {
                                    "vaapi"
                                } else {
                                    "amf"
                                };
                                vendor == "amd"
                                    && matches!(c.profile.codec.as_str(), "h264" | "hevc")
                                    && id == &format!("{}_{suffix}", c.profile.codec)
                            }
                            Stage::Decode => {
                                vendor == "amd"
                                    && if os.starts_with("ubuntu-") {
                                        id == "vaapi"
                                    } else {
                                        matches!(id.as_str(), "d3d11va" | "dxva2")
                                    }
                            }
                            Stage::Draw | Stage::Compose | Stage::Animate => true,
                            Stage::SceneAnalysis | Stage::Speech | Stage::Mix => {
                                vendor == "amd" && matches!(id.as_str(), "hip" | "rocm")
                            }
                            _ => false,
                        }
                }
            };
            if !applicable || !covered.insert(index) {
                failed.insert(format!(
                    "CC-268-sub-1.02 Duplicate or incompatible route for {label}."
                ));
                continue;
            }
            let Some(runs) = route["runs"].as_array() else {
                missing.insert(format!("CC-268-sub-1.03 Missing observations for {label}."));
                continue;
            };
            let mut scenarios = BTreeSet::new();
            for run in runs {
                check()?;
                let scenario = run["case"].as_str().unwrap_or("");
                let actual = &run["actual_backend"];
                let retries = run["retries"].as_u64();
                // Only compare observations for the same declared input.
                // An individual run may inherit the report's input digest.
                if run
                    .get("input_sha256")
                    .is_some_and(|v| v != &report["input_sha256"])
                    || run
                        .get("candidate_sha256")
                        .is_some_and(|v| v != &report["candidate_sha256"])
                    || run.get("profile").is_some_and(|v| v != &route["profile"])
                {
                    failed.insert(format!(
                        "CC-268-sub-1.03 Mixed candidate, input or profile for {label}."
                    ));
                }
                let valid = match scenario {
                    "cpu_only" | "no_accelerator" => actual == "Cpu" && retries == Some(0),
                    "auto" => {
                        (actual == "Cpu" || actual == &route["backend"])
                            && retries == Some(0)
                            && (actual == "Cpu"
                                || run["cpu_total_ns"]
                                    .as_u64()
                                    .zip(run["total_ns"].as_u64())
                                    .is_some_and(|(baseline, total)| total < baseline))
                    }
                    "preferred" => actual == &route["backend"] && retries == Some(0),
                    "device_failure" | "incompatible" | "low_memory" => {
                        actual == "Cpu"
                            && retries.is_some_and(|n| n <= 1)
                            && run["recovered"] == true
                    }
                    "cancel" => {
                        run["cancelled"] == true
                            && retries == Some(0)
                            && (actual == "Cpu" || actual == &route["backend"])
                    }
                    _ => false,
                };
                if !valid
                    || [
                        "correct",
                        "within_budget",
                        "recording_preserved",
                        "playback_preserved",
                        "audio_preserved",
                        "edits_preserved",
                        "quality_preserved",
                    ]
                    .iter()
                    .any(|k| run[k] != true)
                {
                    failed.insert(format!(
                        "CC-268-sub-1.05 Failed route, delivery or recovery check for {label}."
                    ));
                }
                if run["total_ns"].as_u64().is_none_or(|t| {
                    t == 0
                        || run["warmup_ns"].as_u64().is_none_or(|v| v > t)
                        || run["transfer_ns"].as_u64().is_none_or(|v| v > t)
                }) || run["peak_bytes"].as_u64().is_none()
                    || (scenario == "preferred" && run["total_ns"].as_u64() != c.median_ns)
                {
                    missing.insert(format!(
                        "CC-268-sub-1.04 Incomplete operation costs for {label}."
                    ));
                }
                scenarios.insert(scenario);
            }
            for case in [
                "cpu_only",
                "auto",
                "preferred",
                "no_accelerator",
                "cancel",
                "low_memory",
                "incompatible",
                "device_failure",
            ] {
                if !scenarios.contains(case)
                    && (c.backend != Backend::Cpu
                        || !matches!(case, "incompatible" | "device_failure"))
                {
                    missing.insert(format!("CC-268-sub-1.03 Missing {case} for {label}."));
                }
            }
            if c.backend == Backend::Cpu {
                cpu.insert((
                    os.to_owned(),
                    format!("{:?}", c.stage),
                    serde_json::to_string(&c.profile).map_err(|_| Failure::Invalid("CC-268"))?,
                ));
            } else {
                environments.insert((os.to_owned(), vendor.to_owned()));
            }
        }
        accepted.push(Proof {
            ticket: proof.ticket.clone(),
            build: proof.build,
            platform,
            record: r.clone(),
            reviewer: proof.reviewer.clone(),
        });
    }
    for os in [
        "ubuntu-22.04",
        "ubuntu-26.04",
        "windows-10",
        "windows-11",
        "macos",
    ] {
        for (stage, profile) in &requested {
            if !cpu.contains(&(os.to_owned(), stage.clone(), profile.clone())) {
                missing.insert(format!(
                    "CC-268.02 Missing CPU baseline for {stage} on {os}."
                ));
            }
        }
        let vendors: &[&str] = if os == "macos" {
            &["apple"]
        } else {
            &["amd", "nvidia"]
        };
        for vendor in vendors {
            if !environments.contains(&(os.to_owned(), vendor.to_string())) {
                missing.insert(format!(
                    "CC-268-sub-1.01 Missing native {vendor} evidence on {os}."
                ));
            }
        }
    }
    if covered.len() != stages.len() {
        missing.insert(
            "CC-268.05 Every claimed device, profile and operation requires matching evidence."
                .into(),
        );
    }
    check()?;
    Ok(if !failed.is_empty() {
        failed.extend(missing);
        Review::Blocked(failed.into_iter().collect())
    } else if !missing.is_empty() {
        Review::Pending(missing.into_iter().collect())
    } else {
        Review::Accepted(accepted)
    })
}
