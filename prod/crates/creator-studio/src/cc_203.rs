//! CC-203 · Maintain a versioned professional feature comparison
//! Assignment: planning/tickets/CC-203.md
//! Prerequisites: CC-02

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-203 · Maintain a versioned professional feature comparison
///
/// The retained audit defines 21 Final Cut comparison categories plus release-specific and companion application additions.
///
/// A reviewer can distinguish a tested equivalent from a documented gap, platform limit or separate ecosystem proposal.
///
/// # Implementation checklist
/// - [ ] `CC-203.01` Bind FCP-01 through FCP-21 to tests and shipped versions.
/// - [ ] `CC-203.02` Track finer easing, natural motion blur, independent placement and XML 1.15.
/// - [ ] `CC-203.03` Record capability differences by OS and hardware.
/// - [ ] `CC-203.04` Keep assumptions about language expansion explicit.
/// - [ ] `CC-203.05` Maintain separate Motion, Compressor, iPad and Creator Studio rows.
/// - [ ] `CC-203.06` Reference current legal formats and original licensed assets only.
///
/// # Required behavior and failure handling
/// Sample all 21 IDs and every delta against build evidence. Refuse an exhaustive parity claim for any untested or unsupported item.
///
/// # Evidence to close
/// Archive the source revision, repeatable review procedure, report, failed example and reviewer. Keep unresolved findings visible.
///
/// Evidence consists of SHA-256 bound CC-203 JSON reports, one per installed build.
/// Each report names version, build (hex), platform, reviewer, source_revision,
/// reference_version and rows. Each row names id, hardware, test, result,
/// differences and licensed_sources. Results other than passed stay visible.
/// Scope is limited to these rows, never an exhaustive parity statement.
pub fn reconcile_professional_scope(
    ctx: &TaskContext,
    version: &str,
    crosswalk: &[RequirementLink],
    evidence: &[Proof],
) -> Result<Review, Failure> {
    use serde_json::Value;
    use sha2::{Digest as _, Sha256};
    use std::collections::{BTreeMap, BTreeSet};
    use std::io::Read;
    use std::sync::atomic::Ordering;
    let invalid = Failure::Invalid("CC-203");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-203"))
        } else {
            Ok(())
        }
    };
    check()?;
    if version.trim().is_empty() || version.trim() != version {
        return Err(invalid);
    }
    let reference: Vec<Value> = serde_json::from_str(include_str!(
        "../../../planning/trace/professional-comparison.json"
    ))
    .map_err(|_| invalid.clone())?;
    let workflows: Vec<Value> =
        serde_json::from_str(include_str!("../../../planning/trace/workflows.json"))
            .map_err(|_| invalid.clone())?;
    let mut issues = Vec::new();
    let mut missing = Vec::new();
    let mut expected = BTreeSet::new();
    for index in 1..=21 {
        let id = format!("FCP-{index:02}");
        let row = reference
            .iter()
            .find(|r| r["id"] == id)
            .ok_or(invalid.clone())?;
        let gates = workflows
            .iter()
            .filter(|w| {
                row["tickets"]
                    .as_array()
                    .is_some_and(|a| a.contains(&w["lead"]))
            })
            .filter_map(|w| w["lead"].as_str())
            .collect::<BTreeSet<_>>();
        let mut links = crosswalk.iter().filter(|l| l.requirement == id);
        if !links.next().is_some_and(|l| {
            l.owner == "CC-203"
                && l.gates.len() == gates.len()
                && l.gates.iter().map(String::as_str).collect::<BTreeSet<_>>() == gates
        }) || links.next().is_some()
        {
            issues.push(format!(
                "{id} · missing or conflicting ownership or workflow gates"
            ));
        }
        expected.insert(id);
    }
    expected.extend(
        [
            "finer-easing",
            "natural-motion-blur",
            "independent-placement",
            "fcpxml-1.15",
            "language-expansion",
            "Motion",
            "Compressor",
            "iPad",
            "Creator Studio",
        ]
        .into_iter()
        .map(str::to_owned),
    );
    let mut builds = BTreeMap::new();
    let mut revisions = BTreeSet::new();
    let mut observed = BTreeSet::new();
    let mut accepted = Vec::new();
    for proof in evidence.iter().filter(|p| p.ticket == "CC-203") {
        check()?;
        let (os, platform) = match proof.platform {
            Platform::MacArm64 => ("macos-arm64", Platform::MacArm64),
            Platform::LinuxX64 => ("linux-x64", Platform::LinuxX64),
            Platform::WindowsX64 => ("windows-x64", Platform::WindowsX64),
            Platform::MacX64 => continue,
        };
        let record = &proof.record;
        let read = || -> Option<Value> {
            let file = std::fs::File::open(&record.path).ok()?;
            if !file.metadata().ok()?.is_file() || record.bytes > 16 * 1024 * 1024 {
                return None;
            }
            let mut data = Vec::new();
            file.take(record.bytes + 1).read_to_end(&mut data).ok()?;
            if data.len() as u64 != record.bytes
                || <[u8; 32]>::from(Sha256::digest(&data)) != record.sha256
            {
                return None;
            }
            serde_json::from_slice(&data).ok()
        };
        let Some(report) = read() else {
            issues.push(format!("{os} · unreadable or altered comparison report"));
            continue;
        };
        let build = proof
            .build
            .iter()
            .map(|n| format!("{n:02x}"))
            .collect::<String>();
        let named = |v: &Value| v.as_str().is_some_and(|s| !s.trim().is_empty());
        if report["version"] != version
            || report["platform"] != os
            || report["build"] != build
            || proof.build == [0; 32]
            || report["reviewer"] != proof.reviewer
            || proof.reviewer.trim().is_empty()
            || !named(&report["source_revision"])
            || !named(&report["reference_version"])
            || builds.insert(os, build).is_some()
            || !report["rows"].is_array()
        {
            issues.push(format!(
                "{os} · inconsistent or duplicate build evidence for {version}"
            ));
            continue;
        }
        revisions.insert((
            report["source_revision"].to_string(),
            report["reference_version"].to_string(),
        ));
        for row in report["rows"].as_array().ok_or(invalid.clone())? {
            check()?;
            let id = row["id"].as_str().unwrap_or_default();
            let hw = row["hardware"].as_str().unwrap_or_default();
            let label = format!("{version} · {os} · {hw} · {id}");
            if !expected.contains(id)
                || !matches!(hw, "cpu" | "cuda" | "mlx")
                || hw == "cuda" && os == "macos-arm64"
                || hw == "mlx" && os != "macos-arm64"
                || !observed.insert((os, hw.to_owned(), id.to_owned()))
                || !named(&row["test"])
                || !named(&row["differences"])
                || !named(&row["licensed_sources"])
                || row["original_or_licensed"] != true
                || row["current_legal_formats"] != true
                || id == "language-expansion" && !named(&row["assumptions"])
            {
                issues.push(format!(
                    "{label} · invalid scope, provenance or test binding"
                ));
            } else if row["result"] != "passed" {
                issues.push(format!(
                    "{label} · {} · {}",
                    row["result"], row["differences"]
                ));
            }
        }
        accepted.push(Proof {
            ticket: proof.ticket.clone(),
            build: proof.build,
            platform,
            record: proof.record.clone(),
            reviewer: proof.reviewer.clone(),
        });
    }
    if revisions.len() > 1 {
        issues.push("Different source or reference versions".into());
    }
    for (os, accelerator) in [
        ("linux-x64", "cuda"),
        ("windows-x64", "cuda"),
        ("macos-arm64", "mlx"),
    ] {
        for hw in ["cpu", accelerator] {
            for id in &expected {
                if !observed.contains(&(os, hw.to_owned(), id.clone())) {
                    missing.push(format!("{version} · {os} · {hw} · {id} · unverified"));
                }
            }
        }
    }
    check()?;
    Ok(if !issues.is_empty() {
        issues.extend(missing);
        Review::Blocked(issues)
    } else if !missing.is_empty() {
        Review::Pending(missing)
    } else {
        Review::Accepted(accepted)
    })
}
