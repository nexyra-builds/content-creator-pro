//! CC-03 · Keep the engineering acceptance guide usable and auditable
//! Assignment: planning/tickets/CC-03.md
//! Prerequisites: CC-02

use creator_contracts::{Failure, TaskContext, domain::*};
use serde_json::Value;
use std::{
    fs::File,
    io::{BufReader, Read, Seek},
    sync::atomic::Ordering,
};

/// CC-03 · Keep the engineering acceptance guide usable and auditable
///
/// The supplied guide is a developer reference with a local status register that needs a real browser review.
///
/// # Intended outcome
/// A reviewer can locate an item, enter evidence and transport notes without losing a record.
///
/// # Implementation checklist
/// - [ ] `CC-03.01` Validate 13 lesson links, 44 workflow links and cited references.
/// - [ ] `CC-03.02` Verify text, lesson and status filters together.
/// - [ ] `CC-03.03` Require an evidence reference before counting a row as verified.
/// - [ ] `CC-03.04` Exercise JSON save and load, cancellation and local storage failure.
/// - [ ] `CC-03.05` Preserve data on invalid JSON and inspect print and narrow layouts.
///
/// # Required behavior and failure handling
/// In a browser mark one row verified without evidence, then add proof, export and reload. Confirm the original spreadsheet remains byte-identical. Treat saved notes as review input only.
///
/// # Evidence to close
/// Archive the source revision, repeatable review procedure, report, failed example and reviewer. Keep unresolved findings visible.
pub fn review_guide_usability(
    ctx: &TaskContext,
    browser_sessions: &[Proof],
) -> Result<Review, Failure> {
    let check_cancel = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-03"))
        } else {
            Ok(())
        }
    };
    check_cancel()?;
    let mut issues = Vec::new();
    // CC-03.01. Follow the indexed references into the matching plan.
    let anchors: Value =
        serde_json::from_str(include_str!("../../../planning/trace/guide-anchors.json"))
            .map_err(|_| Failure::Invalid("CC-03 invalid guide anchors"))?;
    let urls: Value = serde_json::from_str(include_str!("../../../planning/trace/guide-urls.json"))
        .map_err(|_| Failure::Invalid("CC-03 invalid guide citations"))?;
    let plan = include_str!("../../../planning/content-creator-pro-engineering-plan.md");
    let lines: Vec<_> = plan.lines().collect();
    let line = |n: &Value| {
        let number = usize::try_from(n.as_u64()?).ok()?;
        lines.get(number.checked_sub(1)?).copied()
    };
    for number in 0..13 {
        let id = format!("#l{number:02}");
        let anchor = &anchors[&id];
        let title = anchor["title"].as_str().unwrap_or_default();
        if title.is_empty()
            || !plan.contains(&format!("[{title}]({id})"))
            || !plan.contains(&format!(r#"<a id="l{number:02}"></a>"#))
            || line(&anchor["planStart"]).and_then(|s| s.strip_prefix("## ")) != Some(title)
        {
            issues.push(format!("Broken lesson reference {id}"));
        }
    }
    for number in 1..=44 {
        let id = format!("PROD-{number:02}");
        if anchors[format!("#{id}")]["title"] != "details"
            || !plan.contains(&format!("\n### {id} · "))
        {
            issues.push(format!("Broken workflow reference {id}"));
        }
    }
    let citations = urls
        .as_object()
        .filter(|index| !index.is_empty())
        .ok_or(Failure::Invalid("CC-03 invalid citation index"))?;
    for (url, citation) in citations {
        let link = format!("]({url})");
        if !citation["planLines"].as_array().is_some_and(|refs| {
            !refs.is_empty()
                && refs
                    .iter()
                    .all(|n| line(n).is_some_and(|s| s.contains(&link)))
        }) {
            issues.push(format!("Broken plan citation {url}"));
        }
    }
    let manifest: Value =
        serde_json::from_str(include_str!("../../../planning/trace/archive-members.json"))
            .map_err(|_| Failure::Invalid("CC-03"))?;
    let mut pending = Vec::new();
    let mut found = false;
    let mut checklist = false;
    let mut guide = false;
    for (index, proof) in browser_sessions.iter().enumerate() {
        check_cancel()?;
        if proof.ticket != "CC-03" {
            continue;
        }
        let session = index + 1;
        let record = &proof.record;
        if !record
            .path
            .metadata()
            .is_ok_and(|m| m.is_file() && m.len() == record.bytes)
            || record.bytes > u64::MAX / 8
        {
            issues.push(format!("Session {session} missing or changed record"));
            continue;
        }
        let unavailable = |_| Failure::Unavailable("CC-03");
        let mut file = File::open(&record.path).map_err(unavailable)?;
        match super::cc_001::archive_digest(
            ctx,
            file.try_clone().map_err(unavailable)?,
            record.bytes,
        ) {
            Ok(digest) if digest == record.sha256 => {}
            Err(Failure::Cancelled(_)) => return Err(Failure::Cancelled("CC-03")),
            _ => {
                issues.push(format!("Session {session} record differs from its SHA-256"));
                continue;
            }
        }
        file.rewind().map_err(unavailable)?;
        let name = record
            .path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        // The original guide and checklist can be copied under different names.
        let hex: String = record.sha256.iter().map(|b| format!("{b:02x}")).collect();
        let kit = &manifest["kit"];
        let sheet_hash = &kit["inputs/content-creator-pro-production-checklist.csv"]["sha256"];
        let guide_hash = &kit["content-creator-pro-engineering-guide.html"]["sha256"];
        if (name == "content-creator-pro-production-checklist.csv" && sheet_hash != &hex)
            || (name == "content-creator-pro-engineering-guide.html" && guide_hash != &hex)
        {
            issues.push(format!(
                "Session {session} differs from the original {name}"
            ));
            continue;
        }
        if sheet_hash == &hex {
            checklist = true;
            continue;
        }
        if guide_hash == &hex {
            let mut html = String::new();
            file.take(record.bytes)
                .read_to_string(&mut html)
                .map_err(unavailable)?;
            for n in 0..13 {
                if !html.contains(&format!(r##"href="#l{n:02}""##))
                    || !html.contains(&format!(r#"id="l{n:02}""#))
                {
                    issues.push(format!("Broken guide lesson {n:02}"));
                }
            }
            for n in 1..=44 {
                if !html.contains(&format!(r#"id="PROD-{n:02}""#)) {
                    issues.push(format!("Missing guide workflow PROD-{n:02}"));
                }
            }
            for url in citations.keys() {
                if !html.contains(&format!(r#"href="{}""#, url.replace('&', "&amp;"))) {
                    issues.push(format!("Missing guide citation {url}"));
                }
            }
            guide = true;
            continue;
        }

        // Browser captures and printouts do not contain saved notes.
        if !record
            .path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        {
            continue;
        }
        // CC-03.03–05. Read the saved register without overwriting any notes.
        let Ok(notes) =
            serde_json::from_reader::<_, Value>(BufReader::new(file.take(record.bytes)))
        else {
            issues.push(format!("Session {session} cannot load guide notes JSON"));
            continue;
        };
        check_cancel()?;
        if notes["version"].as_u64() != Some(1) || !notes["rows"].is_object() {
            issues.push(format!(
                "Session {session} expected a version 1 guide register"
            ));
            continue;
        }
        found = true;
        let mut verified = 0;
        for number in 1..=44 {
            let id = format!("PROD-{number:02}");
            let row = &notes["rows"][&id];
            match (row["status"].as_str(), row["note"].as_str()) {
                (Some("Verified"), Some(note)) if note.trim().is_empty() => {
                    pending.push(format!("Session {session} {id} needs evidence"));
                }
                (Some("Verified"), Some(_)) => verified += 1,
                (Some("Open" | "In progress" | "Blocked"), Some(_)) => {}
                _ => issues.push(format!(
                    "Session {session} {id} missing row or invalid status or note"
                )),
            }
        }
        pending.push(format!(
            "Session {session} · {verified} of 44 marked verified with notes"
        ));
    }
    check_cancel()?;
    if !issues.is_empty() {
        return Ok(Review::Blocked(issues));
    }
    if !found {
        pending.push("No saved guide register supplied".into());
    }
    if !guide {
        pending.push("Guide HTML links remain unchecked".into());
    }
    if !checklist {
        pending.push("Original production spreadsheet byte identity remains unchecked".into());
    }
    // Saved notes alone cannot certify the browser interactions.
    pending.push(
        "Review combined filters, verified-row feedback, print and narrow layouts in a browser"
            .into(),
    );
    pending.push(
        "Confirm save and reload, cancellation, storage failure and invalid JSON preserve notes"
            .into(),
    );
    Ok(Review::Pending(pending))
}
