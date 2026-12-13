//! CC-01 · Freeze and reproduce the 0.1.0 development baseline
//! Assignment: planning/tickets/CC-01.md
//! Prerequisites: None

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-01 · Freeze and reproduce the 0.1.0 development baseline
///
/// Preserve the delivered source and its historical evidence before any native migration changes.
///
/// # Intended outcome
/// A contributor can reproduce the baseline tests and distinguish development evidence from release qualification.
///
/// # Implementation checklist
/// - [ ] `CC-01.01` Verify the source SHA-256 against the specified digest and keep an immutable copy.
/// - [ ] `CC-01.02` Branch before editing and inspect the pinned toolchain with rustup.
/// - [ ] `CC-01.03` Run locked Cargo metadata and creator-core tests and record FFmpeg and ffprobe versions.
/// - [ ] `CC-01.04` Preserve split, delete, save, cancellation, capture argument and FFmpeg regression cases.
/// - [ ] `CC-01.05` Flag a broken toolchain pin for reviewed resolution and keep the old DEB and RPM identified as development packages.
///
/// # Required behavior and failure handling
/// Produce the baseline report from a clean checkout. Changing one source archive byte or losing the lockfile must block the run.
/// Supply the 0.1.0 checkout's root `Cargo.lock` as a CC-01 `Proof.record`.
/// The caller identifies the checkout. This review checks the record and the file itself.
///
/// # Evidence to close
/// Archive the source revision, repeatable review procedure, report, failed example and reviewer. Keep unresolved findings visible.
pub fn review_baseline_snapshot(
    ctx: &TaskContext,
    archive: &FileRecord,
    evidence: &[Proof],
) -> Result<Review, Failure> {
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-01"));
    }
    if archive.bytes != ARCHIVE_BYTES || archive.sha256 != ARCHIVE_SHA256 {
        return Ok(Review::Blocked(vec![
            "CC-01.01 The archive record differs from the frozen 0.1.0 manifest.".into(),
        ]));
    }
    let changed = || {
        Review::Blocked(vec![
            "CC-01.01 The source archive differs from the frozen 0.1.0 bytes.".into(),
        ])
    };
    if !archive.path.is_file() {
        return Ok(Review::Blocked(vec![
            "CC-01.01 The original source archive is missing or inaccessible.".into(),
        ]));
    }
    let file = std::fs::File::open(&archive.path).map_err(|_| Failure::Unavailable("CC-01"))?;
    let metadata = file.metadata().map_err(|_| Failure::Unavailable("CC-01"))?;
    if !metadata.is_file() || metadata.len() != ARCHIVE_BYTES {
        return Ok(changed());
    }
    // CC-01.01. Keep the reference in immutable program data. The
    // developer-supplied archive must match both this image and the
    // separately pinned digest. Never extract or execute that supplied ZIP.
    static FROZEN: &[u8; ARCHIVE_BYTES as usize] =
        include_bytes!("../../../planning/trace/content-creator-pro-0.1.0-source.zip");
    let mut reader = file
        .try_clone()
        .map_err(|_| Failure::Unavailable("CC-01"))?;
    if archive_digest(ctx, file, ARCHIVE_BYTES)? != ARCHIVE_SHA256 {
        return Ok(changed());
    }
    std::io::Seek::rewind(&mut reader).map_err(|_| Failure::Unavailable("CC-01"))?;
    let mut block = [0u8; 32 * 1024];
    for frozen in FROZEN.chunks(block.len()) {
        if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-01"));
        }
        let actual = &mut block[..frozen.len()];
        if std::io::Read::read_exact(&mut reader, actual).is_err() || actual != frozen {
            return Ok(changed());
        }
    }

    // CC-01.03. Only the frozen workspace lockfile can support locked metadata.
    // The source ZIP also contains a separate plugin notice with its own lockfile.
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../../../planning/trace/archive-members.json"))
            .map_err(|_| Failure::Invalid("CC-01"))?;
    let members = manifest["nested"]
        .as_object()
        .filter(|files| {
            files.contains_key("Cargo.lock") && files.contains_key("rust-toolchain.toml")
        })
        .ok_or(Failure::Invalid("CC-01"))?;
    let mut findings = Vec::new();
    for proof in evidence {
        if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-01"));
        }
        let record = &proof.record;
        if proof.ticket != "CC-01"
            || !record.path.ends_with("Cargo.lock")
            || record
                .path
                .ends_with("packaging/notices/tauri-gstreamer-plugin/Cargo.lock")
            || record.bytes != LOCKFILE_BYTES
            || record.sha256 != LOCKFILE_SHA256
            || !record.path.is_file()
        {
            continue;
        }
        let Ok(file) = std::fs::File::open(&record.path) else {
            continue;
        };
        if !file
            .metadata()
            .is_ok_and(|m| m.is_file() && m.len() == LOCKFILE_BYTES)
        {
            continue;
        }
        match archive_digest(ctx, file, LOCKFILE_BYTES) {
            Ok(LOCKFILE_SHA256) => {}
            Ok(_) | Err(Failure::Unavailable(_) | Failure::Invalid(_)) => continue,
            Err(error) => return Err(error),
        }

        // CC-01.02–05. The root lockfile locates the original checkout.
        // Include the pinned toolchain, historical cases and packaging records.
        let Some(root) = record.path.parent().and_then(|dir| {
            if dir.as_os_str().is_empty() {
                Path::new(".")
            } else {
                dir
            }
            .canonicalize()
            .ok()
        }) else {
            continue;
        };
        // CC-01.02–04. Never build in the supplied tree. Cargo auto-discovers
        // build.rs, tests and configuration even when Cargo.lock is unchanged.
        // Stage only manifest entries in a fresh private directory and hash
        // the actual copies before any tool sees them, including Cargo.lock.
        use std::io::Read;
        let unavailable = Failure::Unavailable("CC-01");
        let scratch = std::env::temp_dir()
            .canonicalize()
            .map_err(|_| unavailable.clone())?
            .join(format!(
                "cc-01-{:016x}",
                std::hash::BuildHasher::hash_one(
                    &std::collections::hash_map::RandomState::new(),
                    std::process::id()
                )
            ));
        if scratch.starts_with(&root) {
            return Err(unavailable);
        }
        let mut directory = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut directory, 0o700);
        directory
            .create(&scratch)
            .map_err(|_| unavailable.clone())?;
        let result = (|| -> Result<Option<Review>, Failure> {
            findings.clear();
            for (relative, entry) in members {
                if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
                    return Err(Failure::Cancelled("CC-01"));
                }
                if !Path::new(relative)
                    .components()
                    .all(|part| matches!(part, std::path::Component::Normal(_)))
                {
                    return Err(Failure::Invalid("CC-01"));
                }
                let path = root.join(relative);
                let copy = scratch.join(relative);
                let bytes = entry["bytes"].as_u64().ok_or(Failure::Invalid("CC-01"))?;
                let hex = entry["sha256"]
                    .as_str()
                    .filter(|s| s.len() == 64 && s.is_ascii())
                    .ok_or(Failure::Invalid("CC-01"))?;
                let mut expected = [0u8; 32];
                for (i, byte) in expected.iter_mut().enumerate() {
                    *byte = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)
                        .map_err(|_| Failure::Invalid("CC-01"))?;
                }
                let original = path.canonicalize().is_ok_and(|p| p == path)
                    && path
                        .metadata()
                        .is_ok_and(|m| m.is_file() && m.len() == bytes);
                let matches = if !original {
                    false
                } else if let Ok(input) = std::fs::File::open(&path) {
                    std::fs::create_dir_all(copy.parent().ok_or(Failure::Invalid("CC-01"))?)
                        .map_err(|_| unavailable.clone())?;
                    let mut output =
                        std::fs::File::create_new(&copy).map_err(|_| unavailable.clone())?;
                    let count = std::io::copy(&mut input.take(bytes + 1), &mut output)
                        .map_err(|_| unavailable.clone())?;
                    drop(output);
                    count == bytes
                        && archive_digest(
                            ctx,
                            std::fs::File::open(&copy).map_err(|_| unavailable.clone())?,
                            bytes,
                        )? == expected
                } else {
                    false
                };
                if !matches {
                    findings.push(if relative == "rust-toolchain.toml" {
                        "CC-01.05 Missing or changed toolchain pin. Resolve in a reviewed change."
                            .into()
                    } else {
                        format!("CC-01 Missing or changed baseline file {relative}")
                    });
                }
            }
            if !findings.is_empty() {
                return Ok(None);
            }
            let toolchain = std::fs::read_to_string(scratch.join("rust-toolchain.toml"))
                .map_err(|_| unavailable.clone())?;
            let pin = toolchain
                .lines()
                .find_map(|line| {
                    let (key, value) = line.split_once('=')?;
                    (key.trim() == "channel").then(|| value.trim().trim_matches('"'))
                })
                .filter(|pin| !pin.is_empty())
                .ok_or(Failure::Invalid("CC-01"))?;
            let mut report = vec![
                format!("CC-01.01 Original ZIP, root lockfile and {} frozen files match. Only verified files were staged.", members.len()),
                "CC-01.04 Retained split, delete, save, cancellation, capture argument and FFmpeg regression records. Historical UI and capture evidence was not rerun.".into(),
                "CC-01.05 Historical DEB and RPM files are development packages only.".into(),
            ];
            let path = std::env::var_os("PATH").unwrap_or_default();
            let trusted = std::env::split_paths(&path).filter(|dir| {
                dir.is_absolute() && dir.canonicalize().is_ok_and(|p| !p.starts_with(&root))
            });
            let path = std::env::join_paths(trusted).map_err(|_| unavailable.clone())?;
            let mut pinned = false;
            let mut blocked = false;
            for (tool, args) in [
                ("rustup", &["show", "active-toolchain"][..]),
                ("ffmpeg", &["-version"][..]),
                ("ffprobe", &["-version"][..]),
                (
                    "cargo",
                    &["metadata", "--locked", "--no-deps", "--format-version", "1"][..],
                ),
                ("cargo", &["test", "--locked", "-p", "creator-core"][..]),
            ] {
                if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
                    return Err(Failure::Cancelled("CC-01"));
                }
                if tool == "cargo" && (!pinned || blocked) {
                    report.push(format!(
                        "CC-01.03 Skipped cargo {} because a prerequisite failed.",
                        args.join(" ")
                    ));
                    continue;
                }
                // Use rustup for both Cargo calls so the reported pin actually
                // controls execution. Never install or substitute a toolchain.
                let executable = if tool == "cargo" { "rustup" } else { tool };
                let program = std::env::split_paths(&path)
                    .map(|dir| dir.join(format!("{executable}{}", std::env::consts::EXE_SUFFIX)))
                    .find(|p| p.is_file() && p.canonicalize().is_ok_and(|p| !p.starts_with(&root)));
                let result = program.and_then(|program| {
                    let mut command = std::process::Command::new(program);
                    command
                        .current_dir(&scratch)
                        .env("PATH", &path)
                        .env("RUSTUP_AUTO_INSTALL", "0")
                        .env_remove("RUSTUP_TOOLCHAIN");
                    if tool == "cargo" {
                        command
                            .args(["run", pin, "cargo"])
                            .env("CARGO_TARGET_DIR", scratch.join("target"))
                            .env_remove("CARGO_BUILD_BUILD_DIR")
                            .env_remove("RUSTC")
                            .env_remove("RUSTC_WRAPPER")
                            .env_remove("RUSTC_WORKSPACE_WRAPPER");
                    }
                    command.args(args).output().ok()
                });
                if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
                    return Err(Failure::Cancelled("CC-01"));
                }
                let Some(output) = result.filter(|o| o.status.success()) else {
                    report.push(if tool == "rustup" {
                        format!("CC-01.05 Unable to confirm toolchain {pin}. Review the pin before changing it.")
                    } else {
                        blocked |= tool == "cargo";
                        format!("CC-01.03 Failed to run {tool} {}", args.join(" "))
                    });
                    continue;
                };
                let stdout = String::from_utf8_lossy(&output.stdout);
                let line = stdout.lines().next().unwrap_or_default().trim();
                match tool {
                    "rustup" => {
                        let active = line.split_whitespace().next().unwrap_or_default();
                        pinned = active == pin || active.starts_with(&format!("{pin}-"));
                        if pinned {
                            report.push(format!("CC-01.02 Active toolchain {active}"));
                        } else {
                            report.push(format!("CC-01.05 Active toolchain {active} differs from {pin}. Review the pin."));
                        }
                    }
                    "cargo" if args[0] == "metadata" => {
                        let data: serde_json::Value = serde_json::from_slice(&output.stdout)
                            .map_err(|_| Failure::Invalid("CC-01"))?;
                        let packages = data["packages"]
                            .as_array()
                            .ok_or(Failure::Invalid("CC-01"))?;
                        let mut versions = Vec::new();
                        for package in packages {
                            let name = package["name"].as_str().ok_or(Failure::Invalid("CC-01"))?;
                            let version = package["version"]
                                .as_str()
                                .ok_or(Failure::Invalid("CC-01"))?;
                            versions.push(format!("{name} {version}"));
                        }
                        if !versions.iter().any(|entry| entry == "creator-core 0.1.0") {
                            blocked = true;
                            report.push(
                                "CC-01.03 Missing creator-core 0.1.0 from locked metadata.".into(),
                            );
                        }
                        report.push(format!(
                            "CC-01.03 Locked metadata · {}",
                            versions.join(", ")
                        ));
                    }
                    "cargo" => {
                        // The first summary belongs to the unit suite. A
                        // zero-test doctest summary cannot replace that run.
                        let summary = stdout.lines().find(|line| line.starts_with("test result:"));
                        if let Some(summary) = summary.filter(|line| {
                            line.strip_prefix("test result: ok. ")
                                .and_then(|s| s.split_once(" passed; 0 failed;"))
                                .is_some_and(|(count, _)| {
                                    count.parse::<usize>().is_ok_and(|n| n > 0)
                                })
                        }) {
                            report.push(format!("CC-01.03 cargo {} · {summary}", args.join(" ")));
                        } else {
                            blocked = true;
                            report.push(
                                "CC-01.03 No successful creator-core unit test summary.".into(),
                            );
                        }
                    }
                    _ if line.is_empty() => {
                        report.push(format!("CC-01.03 Missing version response from {tool}"))
                    }
                    _ => report.push(format!("CC-01.03 {line}")),
                }
            }
            report.push("CC-01.01–02 The embedded archive matches. Branch history and human review are separate from the automated run.".into());
            Ok(Some(if blocked {
                Review::Blocked(report)
            } else {
                Review::Pending(report)
            }))
        })();
        let cleaned = std::fs::remove_dir_all(&scratch);
        let review = result?;
        cleaned.map_err(|_| unavailable)?;
        if let Some(review) = review {
            return Ok(review);
        }
    }
    if !findings.is_empty() {
        return Ok(Review::Blocked(findings));
    }
    Ok(Review::Blocked(vec![
        "CC-01.03 Supply CC-01 evidence for a readable root Cargo.lock whose record and contents match the frozen 0.1.0 manifest.".into(),
    ]))
}

/// CC-01.01. Pin the delivered 0.1.0 ZIP, independently of the caller's
/// FileRecord. Source: planning/trace/archive-members.json, kit section.
const ARCHIVE_BYTES: u64 = 763_309;
const ARCHIVE_SHA256: Digest = [
    0xec, 0x3f, 0x5d, 0x75, 0x61, 0x08, 0x61, 0x7c, 0x91, 0x81, 0xee, 0x39, 0xcf, 0xe4, 0xe1, 0xd5,
    0x87, 0xc1, 0x22, 0x0a, 0x5a, 0x1a, 0x19, 0xcb, 0x93, 0x94, 0x0c, 0x2f, 0xf9, 0xa7, 0xb5, 0xca,
];

/// CC-01.03. Frozen root entry from planning/trace/archive-members.json,
/// nested → Cargo.lock. The native workspace has a different lockfile.
const LOCKFILE_BYTES: u64 = 120_806;
const LOCKFILE_SHA256: Digest = [
    0xed, 0xac, 0x56, 0xf2, 0x20, 0xc2, 0x63, 0x26, 0xbe, 0xa7, 0xb8, 0xcd, 0xd6, 0xa0, 0xf3, 0xd3,
    0x7a, 0x50, 0x4f, 0x06, 0x6b, 0xd8, 0xa3, 0x7f, 0x6a, 0x4a, 0x67, 0xd7, 0xb2, 0x8e, 0x42, 0x22,
];

/// CC-01.01, CC-01.03. Hash the opened baseline file in bounded blocks. A stale digest
/// in a FileRecord must never hide a changed file of the same length.
/// SHA-256 padding and compression follow FIPS 180-4 §§4–6.
/// https://doi.org/10.6028/NIST.FIPS.180-4
pub(super) fn archive_digest(
    ctx: &TaskContext,
    file: std::fs::File,
    expected_bytes: u64,
) -> Result<Digest, Failure> {
    use std::io::{BufRead, BufReader, Read};
    use std::sync::atomic::Ordering;

    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut input = BufReader::new(file);
    let mut remaining = expected_bytes;
    let mut length_only = false;
    loop {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-01"));
        }
        let mut block = [0u8; 64];
        let count = remaining.min(64) as usize;
        input
            .read_exact(&mut block[..count])
            .map_err(|_| Failure::Unavailable("CC-01"))?;
        remaining -= count as u64;
        let last = count < 56;
        if count < 64 && !length_only {
            block[count] = 0x80;
            length_only = !last;
        }
        if last {
            // Reject trailing bytes even if the file grew after metadata().
            if !input
                .fill_buf()
                .map_err(|_| Failure::Unavailable("CC-01"))?
                .is_empty()
            {
                return Err(Failure::Invalid("CC-01"));
            }
            block[56..].copy_from_slice(&(expected_bytes * 8).to_be_bytes());
        }

        let mut w = [0u32; 64];
        for (slot, word) in w.iter_mut().zip(block.as_chunks::<4>().0) {
            *slot = u32::from_be_bytes(*word);
        }
        for t in 16..64 {
            let x = w[t - 15];
            let y = w[t - 2];
            let s0 = x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3);
            let s1 = y.rotate_right(17) ^ y.rotate_right(19) ^ (y >> 10);
            w[t] = w[t - 16]
                .wrapping_add(s0)
                .wrapping_add(w[t - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for (k, word) in K.into_iter().zip(w) {
            let sum1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choose = (e & f) ^ (!e & g);
            let t1 = h
                .wrapping_add(sum1)
                .wrapping_add(choose)
                .wrapping_add(k)
                .wrapping_add(word);
            let sum0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority = (a & b) ^ (a & c) ^ (b & c);
            let t2 = sum0.wrapping_add(majority);
            [a, b, c, d, e, f, g, h] = [t1.wrapping_add(t2), a, b, c, d.wrapping_add(t1), e, f, g];
        }
        for (slot, word) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *slot = slot.wrapping_add(word);
        }
        if last {
            break;
        }
    }
    let mut digest = [0u8; 32];
    for (out, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(state) {
        *out = word.to_be_bytes();
    }
    Ok(digest)
}
