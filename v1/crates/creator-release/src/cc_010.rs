//! CC-10 · Audit distributable media runtimes and publish corresponding source
//! Assignment: planning/tickets/CC-10.md
//! Prerequisites: CC-01

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-10 · Audit distributable media runtimes and publish corresponding source
///
/// Verify licensing and provenance for the actual binary and asset set so a free application can be rebuilt from declared inputs.
///
/// Each published release has matching GPL-3.0-or-later application source, notices and audited third-party components.
///
/// # Implementation checklist
/// - [ ] `CC-10.01` Record source URLs, licenses, versions, flags, digests and recipes for Rust, native adapters, FFmpeg, engine modules, encoders and optional CUDA helpers.
/// - [ ] `CC-10.02` Separately inventory model weights, fonts, icons, sounds, music, templates, LUTs and permitted test assets.
/// - [ ] `CC-10.03` Reject --enable-nonfree FFmpeg builds and unresolved redistribution rights.
/// - [ ] `CC-10.04` Keep proprietary host drivers and frameworks separate from open components.
/// - [ ] `CC-10.05` Publish source, schemas, native adapters, effect definitions, build and packaging instructions, dependency notices and SBOM for the candidate.
///
/// # Required behavior and failure handling
/// Build the CPU distribution without a proprietary driver and compare its manifest with staged files. A nonfree FFmpeg build or missing asset permission must stop packaging of the affected payload.
///
/// # Evidence to close
/// Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.
pub fn audit_distribution_rights(
    ctx: &TaskContext,
    payload: &Payload,
    notices: &[Credit],
) -> Result<Review, Failure> {
    use std::{
        collections::{BTreeMap, BTreeSet},
        fs,
        io::{Read, Seek},
        path::Component,
        process::Command,
        sync::atomic::Ordering,
    };

    let check_cancel = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-10"))
        } else {
            Ok(())
        }
    };
    let unavailable = |_| Failure::Unavailable("CC-10");
    let blocked = |message: &str| Ok(Review::Blocked(vec![message.to_owned()]));
    check_cancel()?;

    // CC-10.01–02. Match each manifest entry exactly once during the staged walk.
    let build = &payload.build;
    if build.version.trim().is_empty()
        || build.commit.trim().is_empty()
        || build.toolchain.trim().is_empty()
    {
        return blocked("CC-10.01 Missing candidate version, source revision or Rust toolchain.");
    }
    let root = &payload.root;
    if !root.is_absolute()
        || root.components().any(|c| c == Component::ParentDir)
        || !root.symlink_metadata().is_ok_and(|m| m.is_dir())
        || payload.files.is_empty()
    {
        return blocked("CC-10.01 Missing or invalid staging root or empty inventory.");
    }
    let mut remaining = BTreeMap::new();
    let mut works = BTreeSet::new();
    for (index, file) in payload.files.iter().enumerate() {
        check_cancel()?;
        let path = file.path.strip_prefix(root).unwrap_or(&file.path);
        if path.as_os_str().is_empty()
            || !path
                .components()
                .all(|part| matches!(part, Component::Normal(_)))
            || remaining.insert(path, (index + 1, file)).is_some()
        {
            return blocked("CC-10.01 Duplicate or unsafe inventory path.");
        }
        works.insert(file.sha256);
    }

    // CC-10.03. Each attribution must identify a shipped work. A repository
    // license alone cannot establish rights to a model, font or media asset.
    let mut credited = BTreeSet::new();
    let mut findings = Vec::new();
    for (index, credit) in notices.iter().enumerate() {
        check_cancel()?;
        let fields = [
            &credit.author,
            &credit.license,
            &credit.notice,
            &credit.source,
        ];
        let unresolved = fields.iter().any(|field| {
            matches!(
                field.trim().to_ascii_lowercase().as_str(),
                "" | "-"
                    | "n/a"
                    | "unknown"
                    | "unresolved"
                    | "pending"
                    | "tbd"
                    | "none"
                    | "noassertion"
                    | "unlicensed"
                    | "nonfree"
                    | "non-free"
                    | "no redistribution"
                    | "not redistributable"
            )
        });
        let url = credit.source.trim();
        let has_source = !url.chars().any(char::is_whitespace)
            && url.split_once("://").is_some_and(|(scheme, rest)| {
                scheme.starts_with(|c: char| c.is_ascii_alphabetic())
                    && scheme
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))
                    && !rest.is_empty()
                    && !rest.starts_with(['/', '?', '#'])
            });
        if !works.contains(&credit.work) || unresolved || !has_source {
            findings.push(format!(
                "CC-10.03 Unmatched or unresolved credit {}.",
                index + 1
            ));
        } else {
            credited.insert(credit.work);
        }
        if fields
            .iter()
            .any(|field| field.contains("--enable-nonfree"))
        {
            findings.push(format!(
                "CC-10.03 Nonfree FFmpeg flag in credit {}.",
                index + 1
            ));
        }
    }
    let root = root.canonicalize().map_err(unavailable)?;
    let mut directories = vec![root.clone()];
    let mut inventory = BTreeMap::new();
    let mut buffer = vec![0_u8; 64 * 1024];
    while let Some(dir) = directories.pop() {
        check_cancel()?;
        for entry in fs::read_dir(&dir).map_err(unavailable)? {
            check_cancel()?;
            let path = entry.map_err(unavailable)?.path();
            let metadata = path.symlink_metadata().map_err(unavailable)?;
            if metadata.is_symlink() || path.canonicalize().map_err(unavailable)? != path {
                return blocked("CC-10.01 Linked or redirected staging entry.");
            }
            let relative = path
                .strip_prefix(&root)
                .map_err(|_| Failure::Invalid("CC-10"))?;
            let name = path
                .file_name()
                .ok_or(Failure::Invalid("CC-10"))?
                .to_string_lossy()
                .to_ascii_lowercase();

            // CC-10.04. Optional redistributable CUDA helpers have separate credits.
            if matches!(
                name.as_str(),
                "nvcuda.dll"
                    | "nvapi.dll"
                    | "nvapi64.dll"
                    | "nvencodeapi.dll"
                    | "nvencodeapi64.dll"
                    | "nvcuvid.dll"
                    | "libcuda.dylib"
                    | "nvlddmkm.sys"
                    | "metal.framework"
                    | "videotoolbox.framework"
                    | "avfoundation.framework"
                    | "coremedia.framework"
                    | "corevideo.framework"
                    | "screencapturekit.framework"
                    | "accelerate.framework"
                    | "metalperformanceshaders.framework"
            ) || name.starts_with("libnvidia-")
                || name.starts_with("libcuda.so")
                || name.starts_with("libnvcuvid.so")
            {
                return blocked("CC-10.04 A host driver or system framework is staged.");
            }
            if metadata.is_dir() {
                directories.push(path);
                continue;
            }
            let Some((number, record)) = remaining.remove(relative) else {
                return blocked("CC-10.01 Undeclared file in the staged payload.");
            };
            if !metadata.is_file() || metadata.len() != record.bytes {
                findings.push(format!(
                    "CC-10.01 Invalid file type or size for entry {number}."
                ));
                continue;
            }
            if !credited.contains(&record.sha256) {
                findings.push(format!(
                    "CC-10.03 Missing distribution rights for entry {number}."
                ));
            }

            // CC-10.03. Inspect embedded configure strings without running staged code.
            // Preserve a partial match at each read boundary.
            let mut file = fs::File::open(&path).map_err(unavailable)?;
            let library = name.strip_prefix("lib").unwrap_or(&name);
            if [
                "ffmpeg",
                "ffprobe",
                "ffplay",
                "avcodec",
                "avformat",
                "avutil",
                "avfilter",
                "avdevice",
                "swscale",
                "swresample",
                "postproc",
            ]
            .iter()
            .any(|&prefix| library.starts_with(prefix))
            {
                let flag = b"--enable-nonfree";
                let mut carried = 0;
                loop {
                    check_cancel()?;
                    let read = file.read(&mut buffer[carried..]).map_err(unavailable)?;
                    if read == 0 {
                        break;
                    }
                    let end = carried + read;
                    if buffer[..end].windows(flag.len()).any(|w| w == flag) {
                        findings.push(format!("CC-10.03 Nonfree FFmpeg build in entry {number}."));
                        break;
                    }
                    carried = end.min(flag.len() - 1);
                    buffer.copy_within(end - carried..end, 0);
                }
                file.rewind().map_err(unavailable)?;
            }

            // CC-10.01. Use native host digest tools without shell or PATH lookup.
            let mut command = match std::env::consts::OS {
                "linux" | "macos" => {
                    let mut command = if cfg!(target_os = "macos") {
                        let mut shasum = Command::new("/usr/bin/shasum");
                        shasum.args(["-a", "256"]);
                        shasum
                    } else {
                        Command::new("/usr/bin/sha256sum")
                    };
                    command.env_clear().stdin(file);
                    command
                }
                "windows" => {
                    let system = std::env::var_os("SystemRoot")
                        .map(PathBuf::from)
                        .filter(|p| p.is_absolute())
                        .ok_or(Failure::Unavailable("CC-10"))?;
                    let mut command = Command::new(system.join("System32/certutil.exe"));
                    command.arg("-hashfile").arg(&path).arg("SHA256");
                    command
                }
                _ => return Err(Failure::Unavailable("CC-10")),
            };
            let result = command.output().map_err(unavailable)?;
            check_cancel()?;
            if !result.status.success() {
                return Err(Failure::Unavailable("CC-10"));
            }
            let output = String::from_utf8_lossy(&result.stdout);
            let mut digests = output
                .split_ascii_whitespace()
                .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()));
            let hex = digests.next().ok_or(Failure::Unavailable("CC-10"))?;
            if digests.next().is_some()
                || record.sha256.iter().enumerate().any(|(i, byte)| {
                    u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok() != Some(*byte)
                })
            {
                findings.push(format!("CC-10.01 SHA-256 mismatch for entry {number}."));
                continue;
            }

            // CC-10.02. These groups describe the inventory only. The digest
            // and individual credits determine whether each file is accounted for.
            let extension = name.rsplit_once('.').map_or("", |(_, ext)| ext);
            let category = if relative.iter().any(|s| s == "tests" || s == "fixtures") {
                "test assets"
            } else if relative.iter().any(|s| s == "models" || s == "weights") {
                "model weights"
            } else if relative.iter().any(|s| s == "music") {
                "music"
            } else if relative.iter().any(|s| s == "templates") {
                "templates"
            } else {
                match extension {
                    "gguf" | "onnx" | "safetensors" | "pt" | "pth" => "model weights",
                    "ttf" | "otf" | "woff" | "woff2" => "fonts",
                    "svg" | "ico" | "icns" | "png" => "icons and images",
                    "wav" | "flac" | "ogg" | "mp3" | "aac" | "m4a" => "sounds",
                    "cube" | "3dl" | "lut" => "LUTs",
                    _ => "software and other files",
                }
            };
            *inventory.entry(category).or_insert(0_usize) += 1;
        }
    }
    check_cancel()?;
    for (number, _) in remaining.into_values() {
        findings.push(format!("CC-10.01 Missing staged entry {number}."));
    }
    if !findings.is_empty() {
        return Ok(Review::Blocked(findings));
    }
    // CC-10.01, .03, .05. Payload and Credit cannot attest to build recipes,
    // actual redistribution grants or publication of corresponding source.
    let mut report: Vec<_> = inventory
        .into_iter()
        .map(|(category, count)| format!("CC-10.02 {count} staged files in {category}."))
        .collect();
    report.push(
        "CC-10.01 Verify component versions, recipes and build flags against the candidate.".into(),
    );
    report.push(
        "CC-10.03 Confirm redistribution terms and FFmpeg configuration for the exact builds."
            .into(),
    );
    report.push("CC-10.05 Confirm publication of matching GPL-3.0-or-later source, schemas, native adapters, effects, build and packaging instructions, dependency notices and SBOM.".into());
    Ok(Review::Pending(report))
}
