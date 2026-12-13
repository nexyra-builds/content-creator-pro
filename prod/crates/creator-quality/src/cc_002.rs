//! CC-02 · Bind release decisions to the requirements register
//! Assignment: planning/tickets/CC-02.md
//! Prerequisites: CC-01

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-02 · Bind release decisions to the requirements register
///
/// Keep the guide, plan, two capability matrices, production checklist and animation manifest aligned through migration.
///
/// # Intended outcome
/// An engineer can see the owning test and actual evidence behind each milestone decision.
///
/// # Implementation checklist
/// - [ ] `CC-02.01` Apply the later decisions in specs/README.md over historical prototypes.
/// - [ ] `CC-02.02` Track all 56 IDs including two standing policies, 44 workflows and 19 Manim contracts.
/// - [ ] `CC-02.03` Preserve proposed versus verified status and distinguish partial from untested work.
/// - [ ] `CC-02.04` Record the A–F checkpoints and review order for the first eight changes.
/// - [ ] `CC-02.05` Require native execution evidence before replacing a development-only finding.
/// - [ ] `CC-02.06` Verify the archive digest and record every input version.
/// - [ ] `CC-02.07` Record proposals separately from approved decisions and historical observations.
/// - [ ] `CC-02.08` Keep seven mandatory capabilities and professional scope on the same free roadmap.
/// - [ ] `CC-02.09` Fail the trace audit if a requirement or tool loses its owner during a schema or plan revision.
/// - [ ] `CC-02.10` Reconcile the final Jira export against stable CC references and block duplicate or missing keys before importing dependencies.
///
/// # Required behavior and failure handling
/// Trace a capture requirement from the matrix to the installed-app proof. Remove that proof and confirm the requirement stays open even when a mocked UI test passes. Resolve conflicting sample-state instructions and verify File → New shows only the logo. Deliberately remove one requirement mapping and fail the audit.
///
/// # Evidence to close
/// Archive the source revision, repeatable review procedure, report, failed example and reviewer. Keep unresolved findings visible.
pub fn reconcile_requirement_owners(
    ctx: &TaskContext,
    coverage: &[RequirementLink],
    evidence: &[Proof],
) -> Result<Review, Failure> {
    use serde_json::Value;
    use std::collections::{BTreeMap, BTreeSet};
    use std::io::{BufRead, BufReader, Read, Seek};
    use std::sync::atomic::Ordering;

    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-02"));
    }
    let mut issues = Vec::new();
    let mut open = Vec::new();

    // CC-02.10. Resolve the stable references in the supplied Jira CSV before
    // considering any of its dependency edges. Descriptions span many lines.
    let mut keys = BTreeSet::new();
    for line in include_str!("../../../planning/entrypoints.tsv").lines() {
        let (id, _) = line.split_once('\t').ok_or(Failure::Invalid("CC-02"))?;
        if !keys.insert(id) {
            issues.push(format!("Duplicate entry point {id}"));
        }
    }
    let mut imported = BTreeSet::new();
    for line in include_str!("../../../planning/content-creator-pro-jira-import.csv").lines() {
        let Some((summary, _)) = line.split_once("\",\"Task\",\"") else {
            continue;
        };
        let key = summary
            .strip_prefix('"')
            .and_then(|s| s.split_once(" | "))
            .map(|pair| pair.0)
            .ok_or(Failure::Invalid("CC-02"))?;
        if !keys.contains(key) || !imported.insert(key) {
            issues.push(format!("Unknown or duplicate Jira reference {key}"));
        }
    }
    for id in keys.difference(&imported) {
        issues.push(format!("Missing Jira reference {id}"));
    }
    if !issues.is_empty() {
        return Ok(Review::Blocked(issues));
    }
    // CC-02.04. Check the milestones separately from the ordered changes.
    let sequence: Vec<Value> = serde_json::from_str(include_str!(
        "../../../planning/trace/first-changes-and-checkpoints.json"
    ))
    .map_err(|_| Failure::Invalid("CC-02"))?;
    let order = ('A'..='F')
        .map(|letter| format!("Checkpoint {letter}"))
        .chain((1..=8).map(|n| format!("Change {n:02}")));
    if !order.eq(sequence
        .iter()
        .map(|row| row["id"].as_str().unwrap_or_default()))
    {
        issues.push("Checkpoint A–F or first eight changes missing or out of order".into());
    }
    for step in &sequence {
        if !step["tickets"].as_array().is_some_and(|ids| {
            !ids.is_empty()
                && ids
                    .iter()
                    .all(|id| id.as_str().is_some_and(|id| keys.contains(id)))
        }) {
            issues.push(format!("Missing Jira mapping for {}", step["id"]));
        }
    }

    // CC-02.02, .08–09. Only workflow leads own production gates. A work
    // ticket is not itself proof that its production workflow was exercised.
    let mut supplied = BTreeMap::new();
    for link in coverage {
        if supplied.insert(link.requirement.as_str(), link).is_some() {
            issues.push(format!("Duplicate requirement {}", link.requirement));
        }
    }
    let mut workflow_leads = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut required = BTreeMap::<String, Vec<String>>::new();
    let mut supporting = BTreeMap::<String, Vec<String>>::new();
    for (name, count, source) in [
        (
            "workflows",
            44,
            include_str!("../../../planning/trace/workflows.json"),
        ),
        (
            "capabilities",
            56,
            include_str!("../../../planning/trace/capabilities.json"),
        ),
        (
            "professional",
            21,
            include_str!("../../../planning/trace/professional-comparison.json"),
        ),
        (
            "Manim",
            19,
            include_str!("../../../planning/trace/manim-tools.json"),
        ),
    ] {
        let rows: Vec<Value> =
            serde_json::from_str(source).map_err(|_| Failure::Invalid("CC-02"))?;
        if rows.len() != count {
            issues.push(format!(
                "Expected {count} {name} records, found {}",
                rows.len()
            ));
        }
        for row in rows {
            if ctx.cancelled.load(Ordering::Acquire) {
                return Err(Failure::Cancelled("CC-02"));
            }
            let id = row["id"].as_str().ok_or(Failure::Invalid("CC-02"))?;
            let lead = row["lead"].as_str().unwrap_or_default();
            let mapped = row["tickets"].as_array().ok_or(Failure::Invalid("CC-02"))?;
            if !seen.insert(id.to_owned())
                || !mapped.iter().any(|key| key == lead)
                || !mapped
                    .iter()
                    .all(|key| key.as_str().is_some_and(|key| keys.contains(key)))
            {
                issues.push(format!(
                    "{id} has a duplicate ID or unresolved Jira owner or ticket"
                ));
            }
            if name == "workflows" && !workflow_leads.insert(lead.to_owned()) {
                issues.push(format!("Duplicate workflow gate {lead}"));
            }
            let Some(link) = supplied.remove(id) else {
                issues.push(format!("Missing {id} owned by {lead}"));
                continue;
            };
            if link.owner != lead {
                issues.push(format!("{id} requires owner {lead}, found {}", link.owner));
            }
            let expected: BTreeSet<_> = mapped
                .iter()
                .filter_map(Value::as_str)
                .filter(|key| workflow_leads.contains(*key))
                .collect();
            if name == "capabilities" {
                let gates = row["gates"].as_array().ok_or(Failure::Invalid("CC-02"))?;
                if row["automation"]["ID"] != id
                    || row["gap"]["ID"] != id
                    || gates.len() != expected.len()
                    || gates
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<BTreeSet<_>>()
                        != expected
                {
                    issues.push(format!(
                        "{id} differs across the capability matrices and workflow register"
                    ));
                }
            }
            // CC-02.05. A mapped installed-app run supports the requirement
            // even when its ticket differs from the workflow's gate.
            for ticket in mapped.iter().filter_map(Value::as_str) {
                if matches!(
                    ticket,
                    "CC-228" | "CC-229" | "CC-230" | "CC-231" | "CC-232" | "CC-233"
                ) {
                    supporting
                        .entry(ticket.to_owned())
                        .or_default()
                        .push(id.to_owned());
                }
            }
            let policy = matches!(id, "CCP-004" | "CCP-B07");
            if policy != expected.is_empty()
                || link.gates.len() != expected.len()
                || link
                    .gates
                    .iter()
                    .map(String::as_str)
                    .collect::<BTreeSet<_>>()
                    != expected
            {
                issues.push(format!(
                    "{id} requires gates {expected:?}, found {:?}",
                    link.gates
                ));
            }
            // CC-02.03, .07. Keep the source finding separate from the
            // current run record. A proposed behavior is never a verified one.
            let baseline = match name {
                "capabilities" => row["gap"]["Status"].as_str(),
                "workflows" => row["requirement"]["Status"].as_str(),
                "professional" => Some("proposed behavior"),
                _ => Some("tool contract"),
            }
            .unwrap_or("unreported");
            let trace = format!("{id} ({lead}, {baseline})");
            if policy {
                required
                    .entry(lead.to_owned())
                    .or_default()
                    .push(trace.clone());
            }
            for gate in expected {
                required
                    .entry(gate.to_owned())
                    .or_default()
                    .push(trace.clone());
            }
        }
    }
    for id in supplied.keys() {
        issues.push(format!("Unknown requirement {id}"));
    }
    for id in (1..=7)
        .map(|n| format!("CCP-B{n:02}"))
        .chain(["CCP-004".to_owned()])
    {
        if !seen.contains(&id) {
            issues.push(format!("Missing mandatory capability or policy {id}"));
        }
    }
    if !issues.is_empty() {
        return Ok(Review::Blocked(issues));
    }

    // CC-02.03, .05–07. Check actual bytes. An input version is distinct from
    // a run report, and a recorded platform alone cannot identify a native run.
    let versions: BTreeMap<String, String> =
        serde_json::from_str(include_str!("../../../planning/trace/input-hashes.json"))
            .map_err(|_| Failure::Invalid("CC-02"))?;
    let mut verified_inputs = BTreeSet::new();
    let mut jira = BTreeMap::<String, String>::new();
    let mut has_export = false;
    let mut reports = BTreeMap::<&str, Vec<String>>::new();
    for proof in evidence {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-02"));
        }
        let record = &proof.record;
        let name = record
            .path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        let input = versions.get(name);
        let export = proof.ticket == "CC-02"
            && record
                .path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("csv"));
        if !export
            && input.is_none()
            && !required.contains_key(&proof.ticket)
            && !supporting.contains_key(&proof.ticket)
        {
            continue;
        }
        if !record
            .path
            .metadata()
            .is_ok_and(|m| m.is_file() && m.len() == record.bytes)
            || record.bytes > u64::MAX / 8
        {
            issues.push(format!("{} missing or changed record", proof.ticket));
            continue;
        }
        let unavailable = |_| Failure::Unavailable("CC-02");
        let mut file = std::fs::File::open(&record.path).map_err(unavailable)?;
        let digest = match super::cc_001::archive_digest(
            ctx,
            file.try_clone().map_err(unavailable)?,
            record.bytes,
        ) {
            Ok(value) if value == record.sha256 => value,
            Err(Failure::Cancelled(_)) => return Err(Failure::Cancelled("CC-02")),
            _ => {
                issues.push(format!("{} record differs from its SHA-256", proof.ticket));
                continue;
            }
        };
        let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        if let Some(expected) = input {
            if *expected == hex {
                verified_inputs.insert(name);
            } else {
                issues.push(format!("Input version mismatch for {name}"));
            }
            continue;
        }
        if export {
            // CC-02.10. Jira assigns its own keys. Join the export by the CC
            // prefix in Summary. Quoted descriptions can span physical lines.
            file.rewind().map_err(unavailable)?;
            let mut current = BTreeMap::new();
            let mut assigned = BTreeSet::new();
            let mut columns = None;
            let mut row = Vec::<String>::new();
            let mut field = String::new();
            let mut quoted = false;
            for (index, line) in BufReader::new(file.take(record.bytes)).lines().enumerate() {
                if ctx.cancelled.load(Ordering::Acquire) {
                    return Err(Failure::Cancelled("CC-02"));
                }
                let line = line.map_err(unavailable)?;
                let mut chars = line.trim_start_matches('\u{feff}').chars().peekable();
                while let Some(ch) = chars.next() {
                    match ch {
                        '"' if quoted && chars.peek() == Some(&'"') => {
                            chars.next();
                            field.push('"');
                        }
                        '"' => quoted = !quoted,
                        ',' if !quoted => row.push(std::mem::take(&mut field)),
                        _ => field.push(ch),
                    }
                }
                if quoted {
                    field.push('\n');
                    continue;
                }
                row.push(std::mem::take(&mut field));
                if let Some((summary, key)) = columns {
                    let reference = row
                        .get(summary)
                        .and_then(|value: &String| value.split_once('|'))
                        .map(|(id, _)| id.trim())
                        .unwrap_or_default();
                    if reference
                        .strip_prefix("CC-")
                        .is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
                    {
                        let ticket = row.get(key).map(|v: &String| v.trim()).unwrap_or_default();
                        let valid = ticket.split_once('-').is_some_and(|(project, n)| {
                            project.starts_with(|c: char| c.is_ascii_alphabetic())
                                && project
                                    .bytes()
                                    .all(|c| c.is_ascii_alphanumeric() || c == b'_')
                                && !n.is_empty()
                                && !n.starts_with('0')
                                && n.bytes().all(|c| c.is_ascii_digit())
                        });
                        if !valid {
                            issues.push(format!("Invalid Jira key at export line {}", index + 1));
                        } else if !keys.contains(reference) {
                            issues.push(format!("Unexpected reference {reference}"));
                        } else if !assigned.insert(ticket.to_owned()) {
                            issues.push(format!("Duplicate Jira key {ticket}"));
                        } else if current
                            .insert(reference.to_owned(), ticket.to_owned())
                            .is_some()
                        {
                            issues.push(format!("Duplicate export reference {reference}"));
                        }
                    }
                } else {
                    let summary = row
                        .iter()
                        .position(|v| v.trim().eq_ignore_ascii_case("Summary"));
                    let key = ["Issue key", "Work item key", "Key"]
                        .into_iter()
                        .find_map(|label| {
                            row.iter()
                                .position(|v| v.trim().eq_ignore_ascii_case(label))
                        });
                    columns = summary.zip(key);
                    if columns.is_none() {
                        if summary.is_some() || key.is_some() || name == "jira-export.csv" {
                            issues.push(
                                "Jira export needs Summary and Issue key or Work item key".into(),
                            );
                        }
                        break;
                    }
                }
                row.clear();
            }
            if quoted || (columns.is_none() && name == "jira-export.csv") {
                issues.push("Incomplete Jira export CSV".into());
            }
            if columns.is_some() {
                for id in &keys {
                    if !current.contains_key(*id) {
                        issues.push(format!("Missing export reference {id}"));
                    }
                }
                if has_export && current != jira {
                    issues.push("Conflicting Jira key assignments in supplied exports".into());
                }
                jira = current;
                has_export = true;
            }
            continue;
        }
        let platform = match proof.platform {
            Platform::LinuxX64 => "Linux x64",
            Platform::WindowsX64 => "Windows x64",
            Platform::MacArm64 => "macOS arm64",
            Platform::MacX64 => "macOS x64",
        };
        let build: String = proof
            .build
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let description = format!("{platform} · build {build} · record {hex}");
        if let Some(ids) = supporting.get(&proof.ticket) {
            open.push(format!(
                "{} · {} · installed-app record for review · {description}",
                proof.ticket,
                ids.join(", ")
            ));
        } else {
            reports.entry(&proof.ticket).or_default().push(description);
        }
    }
    if !has_export {
        open.push("CC-02.10 Final Jira export has not been reconciled".into());
    }
    if !issues.is_empty() {
        return Ok(Review::Blocked(issues));
    }
    // Dependencies can only be resolved after the entire key set is valid.
    for line in include_str!("../../../planning/trace/dependencies.csv")
        .lines()
        .skip(1)
    {
        let (pre, next) = line
            .trim_matches('"')
            .split_once("\",\"")
            .ok_or(Failure::Invalid("CC-02"))?;
        if !keys.contains(pre)
            || !keys.contains(next)
            || (has_export && (!jira.contains_key(pre) || !jira.contains_key(next)))
        {
            issues.push(format!("Unresolved Jira dependency {pre} → {next}"));
        }
    }

    if !issues.is_empty() {
        return Ok(Review::Blocked(issues));
    }
    for (name, version) in &versions {
        if !verified_inputs.contains(name.as_str()) {
            open.push(format!("Unconfirmed input {name} SHA-256 {version}"));
        }
    }
    for (ticket, ids) in required {
        let mapped = jira
            .get(&ticket)
            .map(|v| format!(" ({v})"))
            .unwrap_or_default();
        let status = match reports.get(ticket.as_str()) {
            Some(records) => format!("native execution unconfirmed for {}", records.join(", ")),
            None => "no execution record supplied".into(),
        };
        open.push(format!("{ticket}{mapped} · {} · {status}", ids.join(", ")));
    }
    // CC-02.01, .07. Latest decisions take precedence over prototype observations.
    open.push("CCP-050 · File → New Video must show only the Nexyra logo after unsaved edits are resolved. Prototype imagery and mocked UI results do not qualify.".into());
    Ok(Review::Pending(open))
}
