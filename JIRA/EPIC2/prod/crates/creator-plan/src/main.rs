//! Local planning metadata utility; not a Phase 2 runtime implementation.
//! It neither runs tests nor connects to Jira, providers or production systems.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::error::Error;
use std::fs;
use std::path::{Component, Path, PathBuf};

type ToolResult<T> = Result<T, Box<dyn Error>>;

fn read_rows(path: &Path, expected: usize) -> ToolResult<Vec<Vec<String>>> {
    let content = fs::read_to_string(path)?;
    let mut rows = Vec::new();
    for (index, line) in content.lines().enumerate() {
        if line.is_empty() {
            continue;
        }
        let fields: Vec<String> = line.split('\t').map(str::to_owned).collect();
        if fields.len() != expected {
            return Err(format!("{}:{} requires {expected} tab-separated fields", path.display(), index + 1).into());
        }
        rows.push(fields);
    }
    Ok(rows)
}

fn local_path(workspace: &Path, relative: &str) -> ToolResult<PathBuf> {
    let path = Path::new(relative);
    if path.is_absolute() || path.components().any(|part| matches!(part, Component::ParentDir)) {
        return Err(format!("Invalid workspace-relative path: {relative}").into());
    }
    let canonical_workspace = fs::canonicalize(workspace)?;
    let canonical_target = fs::canonicalize(workspace.join(path))?;
    if !canonical_target.starts_with(&canonical_workspace) {
        return Err(format!("Path escapes workspace: {relative}").into());
    }
    Ok(canonical_target)
}

fn has_nonempty_field(text: &str, prefix: &str) -> bool {
    text.lines().any(|line| line.strip_prefix(prefix).is_some_and(|value| !value.trim().is_empty()))
}

fn write_changed(path: &Path, content: &str) -> ToolResult<()> {
    if fs::read_to_string(path).ok().as_deref() == Some(content) {
        return Ok(());
    }
    let temporary = path.with_extension("pending");
    fs::write(&temporary, content)?;
    fs::rename(temporary, path)?;
    Ok(())
}

fn run() -> ToolResult<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("creator-plan [--write] [--workspace PATH]\nValidates local leaf-task records and optionally writes register/checklist/ownership reports. No runtime certification or remote Jira updates.");
        return Ok(());
    }
    let mut workspace = if Path::new("planning/manifest.tsv").is_file() { PathBuf::from(".") } else { PathBuf::from("prod") };
    let mut write = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--write" => write = true,
            "--workspace" => {
                index += 1;
                workspace = PathBuf::from(args.get(index).ok_or("--workspace requires a path")?);
            }
            value => return Err(format!("Unknown argument: {value}").into()),
        }
        index += 1;
    }
    let planning = local_path(&workspace, "planning")?;
    let manifest = read_rows(&planning.join("manifest.tsv"), 6)?;
    let progress = read_rows(&planning.join("progress.tsv"), 5)?;
    let entries = read_rows(&planning.join("entrypoints.tsv"), 4)?;
    let acceptance = read_rows(&planning.join("acceptance.tsv"), 3)?;
    let mut states: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in progress {
        if states.insert(row[0].clone(), row.clone()).is_some() {
            return Err(format!("Duplicate progress ID: {}", row[0]).into());
        }
    }
    let mut mappings: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in entries {
        if mappings.insert(row[0].clone(), row.clone()).is_some() {
            return Err(format!("Duplicate mapping ID: {}", row[0]).into());
        }
    }
    let ids: BTreeSet<String> = manifest.iter().map(|row| row[0].clone()).collect();
    if ids.len() != manifest.len() || ids != states.keys().cloned().collect() || ids != mappings.keys().cloned().collect() {
        return Err("Manifest, progress and mapping IDs must match exactly".into());
    }
    let mut acceptance_ids = BTreeSet::new();
    for criterion in &acceptance {
        if !ids.contains(&criterion[0]) || !acceptance_ids.insert(criterion[1].clone()) {
            return Err("Acceptance records require known owners and unique criterion IDs".into());
        }
    }
    let mut counts: BTreeMap<String, usize> = ["CodeComplete", "Partial", "Remaining", "UAT"].into_iter().map(|value| (value.to_owned(), 0)).collect();
    let mut register = String::from("# Phase 2 implementation register\n\nGenerated from local progress metadata. Original293 tickets and hierarchy issues are excluded. This is not a behavior certification.\n\n| ID | Story | Title | Status | Delivered | Remaining | Evidence |\n|---|---|---|---|---|---|---|\n");
    let mut ownership = String::from("# Primary function ownership\n\n| Task | Workspace-relative source | Function | Acceptance count |\n|---|---|---|---:|\n");
    for issue in &manifest {
        let key = &issue[0];
        let state = states.get(key).ok_or("Missing state")?;
        let mapping = mappings.get(key).ok_or("Missing mapping")?;
        if mapping[1] != issue[3] || mapping[2] != issue[4] || mapping[3] != issue[5] {
            return Err(format!("{key}: mapping differs from manifest").into());
        }
        let count = counts.get_mut(&state[4]).ok_or("Unknown status")?;
        *count += 1;
        let source_path = local_path(&workspace, &mapping[1])?;
        let source = fs::read_to_string(&source_path)?;
        if !source.contains(&format!("pub fn {}(", mapping[2])) {
            return Err(format!("{key}: mapped function absent").into());
        }
        let evidence_path = local_path(&workspace, &state[3])?;
        let evidence = fs::read_to_string(&evidence_path)?;
        if matches!(state[4].as_str(), "CodeComplete" | "UAT") {
            if state[2] != "None" || source.contains("CCP2 scaffold: runtime implementation pending.") {
                return Err(format!("{key}: completion conflicts with remaining work or pending skeleton").into());
            }
        }
        if state[4] == "UAT" && (!evidence.contains("Human acceptance: accepted") || !has_nonempty_field(&evidence, "Accepted by:") || !has_nonempty_field(&evidence, "Accepted at:")) {
            return Err(format!("{key}: missing human acceptance record").into());
        }
        let criteria: Vec<&Vec<String>> = acceptance.iter().filter(|row| &row[0] == key).collect();
        let expected: usize = mapping[3].parse()?;
        if criteria.len() != expected {
            return Err(format!("{key}: acceptance count mismatch").into());
        }
        for criterion in criteria {
            if !source.contains(&criterion[1]) || !source.contains(&criterion[2]) {
                return Err(format!("{key}: acceptance text missing from Rustdoc").into());
            }
        }
        let clean = |text: &str| text.replace('|', "\\|");
        register.push_str(&format!("| [{}](tickets/{}.md) | {} | {} | {} | {} | {} | [{}]({}) |\n", key, key, issue[1], clean(&issue[2]), state[4], clean(&state[1]), clean(&state[2]), state[3], state[3].trim_start_matches("planning/")));
        ownership.push_str(&format!("| {key} | [{}](../{}) | `{}` | {} |\n", mapping[1], mapping[1], mapping[2], mapping[3]));
    }
    register.push_str("\n## Counts\n\n| Status | Count |\n|---|---:|\n");
    for status in ["CodeComplete", "Partial", "Remaining", "UAT"] {
        register.push_str(&format!("| {status} | {} |\n", counts[status]));
    }
    register.push_str(&format!("| Total leaf tasks | {} |\n", manifest.len()));
    let mut checklist = String::from("# Requirement checklist\n\nItems reflect local task status, not independent behavioral certification. Human UAT requires its own evidence.\n\n");
    for row in &acceptance {
        let complete = matches!(states[&row[0]][4].as_str(), "CodeComplete" | "UAT");
        checklist.push_str(&format!("- [{}] **{}** {}\n", if complete { "x" } else { " " }, row[1], row[2]));
    }
    if write {
        write_changed(&planning.join("REGISTER.md"), &register)?;
        write_changed(&planning.join("CHECKLIST.md"), &checklist)?;
        write_changed(&planning.join("OWNERSHIP.md"), &ownership)?;
    }
    println!("Valid local metadata: {} leaf tasks; CodeComplete={}, Partial={}, Remaining={}, UAT={}", manifest.len(), counts["CodeComplete"], counts["Partial"], counts["Remaining"], counts["UAT"]);
    println!("No runtime behavior, performance, live provider access or human acceptance is certified by this command.");
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("creator-plan: {error}");
        std::process::exit(1);
    }
}
