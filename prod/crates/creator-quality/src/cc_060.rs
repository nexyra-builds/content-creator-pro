//! CC-60 · Create deterministic upright visual regression checks
//! Assignment: planning/tickets/CC-60.md
//! Prerequisites: CC-49, CC-50, CC-51, CC-53, CC-58

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-60 · Create deterministic upright visual regression checks
///
/// Tilted screenshots require aligned reference regions and explicit comparison conditions.
///
/// A new native build can be compared consistently at both approved desktop sizes.
///
/// # Implementation checklist
/// - [ ] `CC-60.01` Capture 1440×900 and 1920×1080 with fixed scale, Tools tab, settled motion, no hover and deterministic playhead.
/// - [ ] `CC-60.02` Exercise both logo-only and explicitly loaded owned test footage.
/// - [ ] `CC-60.03` Compare header, rail, asset cards, viewer rim, inspector, timeline, gradients and borders separately.
/// - [ ] `CC-60.04` Record deviations and approve upright baselines before applying proposed 2 logical px edge tolerance.
/// - [ ] `CC-60.05` Repeat at 1024 px, compact drawers, 200% scaling and forced software rendering.
///
/// # Required behavior and failure handling
/// Shift a major panel beyond the proposed tolerance and confirm the review reports it. Exclude surrounding chat chrome and never substitute sample art into the default viewer.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn review_visual_baselines(
    ctx: &TaskContext,
    layout: &WorkspaceLayout,
    captures: &[Proof],
) -> Result<Review, Failure> {
    use sha2::{Digest as _, Sha256};
    use std::{collections::BTreeSet, io::Read, sync::atomic::Ordering};
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-60"))
        } else {
            Ok(())
        }
    };
    check()?;
    let bad = Failure::Invalid("CC-60");
    let mut pending = Vec::new();
    let mut blocked = Vec::new();
    let mut verified = Vec::new();
    let mut covered = BTreeSet::new();
    let mut builds = std::collections::BTreeMap::new();

    for r in [
        &layout.header,
        &layout.rail,
        &layout.viewer,
        &layout.timeline,
    ]
    .into_iter()
    .chain(layout.assets.iter())
    .chain(layout.inspector.iter())
    {
        if r.width <= 0.
            || r.height <= 0.
            || ![r.origin.x, r.origin.y, r.width, r.height]
                .into_iter()
                .all(f32::is_finite)
        {
            return Err(bad);
        }
    }
    let mut playhead = None;

    for proof in captures.iter().filter(|p| p.ticket == "CC-60") {
        check()?;
        let record = &proof.record;
        if proof.build == [0; 32] || proof.reviewer.trim().is_empty() {
            pending.push("CC-60 Evidence needs a build and reviewer.".into());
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
            blocked.push("CC-60 Conflicting builds for one platform.".into());
            continue;
        }
        if record.bytes == 0
            || record.bytes > 16 << 20
            || !record
                .path
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() == record.bytes)
        {
            blocked.push("CC-60 Missing, oversized or changed evidence.".into());
            continue;
        }
        let mut bytes = Vec::new();
        std::fs::File::open(&record.path)
            .and_then(|f| f.take(record.bytes + 1).read_to_end(&mut bytes))
            .map_err(|_| Failure::Unavailable("CC-60"))?;
        if bytes.len() as u64 != record.bytes || Sha256::digest(&bytes)[..] != record.sha256 {
            blocked.push("CC-60 Evidence digest mismatch.".into());
            continue;
        }
        let Ok(run) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
            pending.push("CC-60 Missing readable measurement report.".into());
            continue;
        };

        // Each report binds two sibling PNGs to the reviewed digest. Bounds
        // are [left, top, right, bottom] in upright client pixels.
        let [w, h]: [u32; 2] =
            serde_json::from_value(run["size"].clone()).map_err(|_| bad.clone())?;
        let scale = run["scale"].as_u64().ok_or(bad.clone())?;
        let mode = run["viewer"].as_str().ok_or(bad.clone())?;
        let software = run["software"].as_bool().ok_or(bad.clone())?;
        let compact = run["compact"].as_bool().ok_or(bad.clone())?;
        let at = run["playhead"].as_u64().ok_or(bad.clone())?;
        if !matches!(scale, 1 | 2)
            || !matches!(mode, "logo" | "owned")
            || w == 0
            || h == 0
            || u64::from(w) * u64::from(h) > 16_777_216
            || run["tab"] != "Tools"
            || run["settled"] != true
            || run["hover"] != false
            || run["upright_client"] != true
            || playhead.replace(at).is_some_and(|v| v != at)
        {
            blocked.push(format!(
                "{w}×{h} {mode} · capture state differs from reference conditions."
            ));
            continue;
        }
        // CC-60.02. An owned capture must refer to the same inspected
        // bytes on both sides. Logo-only evidence must contain no source.
        let source = &run["source_sha256"];
        if (mode == "owned" && !source.as_str().is_some_and(|hash| {
            hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit())
        })) || (mode == "logo" && !source.is_null()) {
            pending.push(format!("{w}×{h} {mode} · capture source is unconfirmed."));
            continue;
        }
        if !run["baseline"].is_object() || !run["capture"].is_object() {
            pending.push(format!("{w}×{h} {mode} · pair the reference with a capture."));
            continue;
        }
        if ["baseline", "capture"].iter().any(|side| &run[*side]["source_sha256"] != source) {
            blocked.push(format!("{w}×{h} {mode} · footage differs from the reference."));
            continue;
        }
        if run["approved"] != true {
            pending.push(format!(
                "{w}×{h} {mode} · upright reference needs approval."
            ));
            continue;
        }
        let load = |key: &str| -> Result<image::RgbaImage, Failure> {
            check()?;
            let name = run[key]["file"].as_str().ok_or(bad.clone())?;
            if std::path::Path::new(name).file_name() != Some(std::ffi::OsStr::new(name)) {
                return Err(bad.clone());
            }
            let path = record.path.with_file_name(name);
            if !path
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() <= 96 << 20)
            {
                return Err(bad.clone());
            }
            let mut png = Vec::new();
            std::fs::File::open(path)
                .and_then(|f| f.take((96 << 20) + 1).read_to_end(&mut png))
                .map_err(|_| Failure::Unavailable("CC-60"))?;
            if run[key]["sha256"] != format!("{:x}", Sha256::digest(&png))
                || image::io::Reader::with_format(
                    std::io::Cursor::new(&png),
                    image::ImageFormat::Png,
                )
                .into_dimensions()
                .ok()
                    != Some((w, h))
            {
                return Err(bad.clone());
            }
            Ok(
                image::load_from_memory_with_format(&png, image::ImageFormat::Png)
                    .map_err(|_| bad.clone())?
                    .into_rgba8(),
            )
        };
        if run["baseline"]["file"] == run["capture"]["file"] {
            blocked.push("Baseline and measured image must be distinct files.".into());
            continue;
        }
        let reference = load("baseline")?;
        let current = load("capture")?;
        for region in [
            "header",
            "rail",
            "asset_cards",
            "viewer_rim",
            "inspector",
            "timeline",
            "gradients",
            "borders",
        ] {
            let bounds = |key: &str| -> Result<[u32; 4], Failure> {
                let rect: [u32; 4] = serde_json::from_value(run[key]["regions"][region].clone())
                    .map_err(|_| bad.clone())?;
                let [l, t, r, b] = rect;
                if l >= r || t >= b || r > w || b > h {
                    return Err(bad.clone());
                }
                Ok(rect)
            };
            let before = bounds("baseline")?;
            let after = bounds("capture")?;
            let delta = before
                .iter()
                .zip(after)
                .map(|(a, b)| a.abs_diff(b))
                .max()
                .unwrap_or(0);
            let label = format!("{w}×{h} {mode} {region}");
            if u64::from(delta) > 2 * scale {
                blocked.push(format!(
                    "{label} · edge moved {delta} physical px at {scale}×."
                ));
                continue;
            }
            let [x, y, right, bottom] = before;
            let [u, v, end, row_end] = after;
            let mut changes = 0u64;
            for dy in 0..(bottom - y).min(row_end - v) {
                check()?;
                for dx in 0..(right - x).min(end - u) {
                    changes += u64::from(
                        reference.get_pixel(x + dx, y + dy) != current.get_pixel(u + dx, v + dy),
                    );
                }
            }
            if changes != 0 {
                pending.push(format!(
                    "{label} · review {changes} changed pixels in aligned overlap."
                ))
            }
        }
        covered.insert((w, h, mode.to_owned(), scale, software, compact));
        verified.push(Proof {
            ticket: proof.ticket.clone(),
            build: proof.build,
            platform,
            record: record.clone(),
            reviewer: proof.reviewer.clone(),
        });
    }

    if builds.len()>1 { pending.push("Review each platform separately to check all capture conditions.".into()); }
    for mode in ["logo", "owned"] {
        for (width, height) in [(1440, 900), (1920, 1080)] {
            if !covered
                .iter()
                .any(|(w, h, m, s, _, _)| (*w, *h) == (width, height) && m == mode && *s == 1)
            {
                pending.push(format!("Missing {width}×{height} {mode} capture."))
            }
        }
        for (i, case) in ["1024 px", "compact drawers", "200%", "software renderer"]
            .into_iter()
            .enumerate()
        {
            if !covered.iter().any(|(w, _, m, s, soft, compact)| {
                m == mode && [*w == 1024, *compact, *s == 2, *soft][i]
            }) {
                pending.push(format!("Missing {case} {mode} capture."))
            }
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
