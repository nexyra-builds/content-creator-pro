//! CC-02 · Join stable Jira references to Rust entry points and recorded progress.
//! CC-279 · Report local evidence only. This tool cannot sign off a release.
#![forbid(unsafe_code)]
mod inventory;

use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    error::Error,
    fmt::Write,
    fs,
    ops::RangeInclusive,
    path::{Component, Path, PathBuf},
    process::ExitCode,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const LAST: usize = 279;
const OUTPUT: &str = "TASK_COMPLETION_LIST.md";
const USAGE: &str = "cargo run -p creator-plan -- --write\ncargo run -p creator-plan -- CC-91";

/// CC-02 · Contiguous groups preserve the prerequisite order of the source register.
const AREAS: &[(usize, &str)] = &[
    (1, "Foundation and policy"),
    (8, "Native packages"),
    (26, "Project model and recovery"),
    (37, "Rendering and playback"),
    (47, "Desktop workspace"),
    (63, "Recording"),
    (81, "Timeline and focus"),
    (95, "Graphics and layout"),
    (106, "Speech and audio"),
    (124, "Automation"),
    (131, "CPU and optional accelerators"),
    (146, "Animation and providers"),
    (162, "Manim tools"),
    (182, "Professional editing"),
    (211, "Delivery and integration"),
    (228, "Installed builds and promotion"),
    (235, "Production workflows"),
    (279, "Release decision"),
];

/// CC-02 · Only an explicit record can change the default state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Left,
    Partial,
    CodeComplete,
    Uat,
}

// CC-02 · Keep ticket detail, backlog totals and CLI terminology in sync.
const STATUS_LABELS: [&str; 4] = [
    "Remaining",
    "Partially implemented",
    "Code completed to JIRA spec/req.",
    "Human-in-loop UAT",
];

/// CC-02 · Retain both the starting point and evidence of separate live implementations.
struct Task {
    key: String,
    original: bool,
    title: String,
    file: String,
    function: String,
    mappings: Vec<(String, String)>,
    prerequisites: Vec<String>,
    blocks: Vec<String>,
    checks: usize,
    instructions: Vec<String>,
    first: String,
    status: Status,
    pending_body: bool,
    delivered: String,
    remaining: String,
    evidence: String,
}

/// CC-02 · Validate relative artifact links before replacing the generated register.
fn file(root: &Path, name: &str) -> Result<PathBuf> {
    let path = Path::new(name);
    if path
        .components()
        .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(format!("Expected a workspace-relative path, got {name:?}").into());
    }
    let full = root.join(path);
    let metadata = full.metadata().map_err(|e| format!("{name}: {e}"))?;
    if !metadata.is_file() || metadata.len() == 0 || !full.canonicalize()?.starts_with(root) {
        return Err(format!("Missing, empty or external file {name:?}").into());
    }
    Ok(full)
}

/// CC-02 · Read headerless TSV with strict keys, refusing duplicate or malformed claims.
fn rows(
    root: &Path,
    name: &str,
    fields: RangeInclusive<usize>,
) -> Result<BTreeMap<String, Vec<String>>> {
    let mut map = BTreeMap::new();
    for (index, line) in fs::read_to_string(root.join(name))?.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let mut parts: Vec<_> = line.split('\t').map(|s| s.trim().to_owned()).collect();
        if !fields.contains(&parts.len()) || parts.iter().any(String::is_empty) {
            return Err(format!(
                "{name} line {} needs {fields:?} nonempty tab-separated fields",
                index + 1
            )
            .into());
        }
        let key = parts.remove(0);
        if map.insert(key.clone(), parts).is_some() {
            return Err(format!("Duplicate {key} in {name}").into());
        }
    }
    Ok(map)
}

/// CC-02 · Reconcile every original ticket before writing any output.
fn load(root: &Path) -> Result<Vec<Task>> {
    let mut tickets: BTreeMap<String, Value> =
        serde_json::from_slice(&fs::read(root.join("planning/trace/tickets.json"))?)?;
    let mut entries = rows(root, "planning/entrypoints.tsv", 3..=5)?;
    let mut updates = rows(root, "planning/progress.tsv", 4..=5)?;
    if tickets.len() != LAST || (1..=LAST).any(|n| !tickets.contains_key(&format!("CC-{n:02}"))) {
        return Err(format!("Expected the original {LAST} ticket identities").into());
    }
    let original_checks: usize = tickets
        .values()
        .map(|t| t["checks"].as_array().map_or(0, Vec::len))
        .sum();
    if original_checks != 1673 {
        return Err(
            format!("Expected the original 1,673 instructions, found {original_checks}").into(),
        );
    }
    let path = root.join("planning/trace/subtasks.json");
    let subtasks: BTreeMap<String, Value> = if path.exists() {
        serde_json::from_slice(&fs::read(file(root, "planning/trace/subtasks.json")?)?)?
    } else {
        BTreeMap::new()
    };
    let mut children: BTreeMap<usize, BTreeMap<usize, String>> = BTreeMap::new();
    for (key, input) in &subtasks {
        let (anchor, suffix) = key
            .split_once("-sub-")
            .ok_or_else(|| format!("Invalid subticket {key}"))?;
        let n = anchor
            .strip_prefix("CC-")
            .and_then(|n| n.parse::<usize>().ok())
            .ok_or_else(|| format!("Invalid anchor for {key}"))?;
        let ordinal = suffix
            .parse::<usize>()
            .map_err(|_| format!("Invalid ordinal for {key}"))?;
        if !(1..=LAST).contains(&n)
            || ordinal == 0
            || key != &format!("CC-{n:02}-sub-{ordinal}")
            || input["id"].as_str() != Some(key)
            || input["anchor"].as_str() != Some(anchor)
            || input["ordinal"].as_u64() != Some(ordinal as u64)
            || !input["deps"]
                .as_array()
                .is_some_and(|deps| deps.iter().any(|dep| dep.as_str() == Some(anchor)))
        {
            return Err(format!(
                "{key} has an invalid identity, anchor, ordinal or anchor dependency"
            )
            .into());
        }
        children.entry(n).or_default().insert(ordinal, key.clone());
    }
    let mut order = Vec::with_capacity(LAST + subtasks.len());
    for n in 1..=LAST {
        order.push(format!("CC-{n:02}"));
        if let Some(siblings) = children.get(&n) {
            for (expected, (ordinal, key)) in (1..).zip(siblings) {
                if expected != *ordinal {
                    return Err(
                        format!("CC-{n:02} subtask ordinals must be consecutive from 1").into(),
                    );
                }
                order.push(key.clone());
            }
        }
    }
    tickets.extend(subtasks.clone());
    if entries.len() != tickets.len() {
        return Err(format!(
            "Expected {} entry points, found {}",
            tickets.len(),
            entries.len()
        )
        .into());
    }
    let path = root.join("planning/trace/subtask-dependencies.json");
    let edges: Vec<Value> = if path.exists() {
        serde_json::from_slice(&fs::read(file(
            root,
            "planning/trace/subtask-dependencies.json",
        )?)?)?
    } else {
        Vec::new()
    };
    for edge in edges {
        let prerequisite = edge["prerequisite"]
            .as_str()
            .ok_or("Additive edge needs a prerequisite")?;
        let blocked = edge["blocked"]
            .as_str()
            .ok_or("Additive edge needs a blocked ticket")?;
        if !tickets.contains_key(prerequisite)
            || !tickets.contains_key(blocked)
            || !(subtasks.contains_key(prerequisite) || subtasks.contains_key(blocked))
        {
            return Err(format!("Invalid additive edge {prerequisite} → {blocked}").into());
        }
        let deps = tickets.get_mut(blocked).unwrap()["deps"]
            .as_array_mut()
            .ok_or("Missing dependency array")?;
        if deps.iter().any(|dep| dep.as_str() == Some(prerequisite)) {
            return Err(format!("Duplicate additive edge {prerequisite} → {blocked}").into());
        }
        deps.push(Value::String(prerequisite.to_owned()));
    }
    let positions: BTreeMap<_, _> = order
        .iter()
        .enumerate()
        .map(|(n, key)| (key.as_str(), n))
        .collect();
    let mut consumers: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (key, input) in &tickets {
        let mut seen = BTreeSet::new();
        for dep in input["deps"]
            .as_array()
            .ok_or_else(|| format!("{key} missing prerequisites"))?
        {
            let dep = dep.as_str().ok_or("Dependency must be a ticket ID")?;
            if !seen.insert(dep)
                || !positions.contains_key(dep)
                || positions[dep] >= positions[key.as_str()]
            {
                return Err(format!(
                    "{key} prerequisite {dep} violates the expanded execution order"
                )
                .into());
            }
            consumers.entry(dep).or_default().insert(key);
        }
    }
    for (key, input) in &subtasks {
        let declared: BTreeSet<_> = input["blocks"]
            .as_array()
            .ok_or_else(|| format!("{key} missing downstream list"))?
            .iter()
            .map(|value| value.as_str().ok_or("Downstream entry must be a ticket ID"))
            .collect::<std::result::Result<_, _>>()?;
        if declared != consumers.get(key.as_str()).cloned().unwrap_or_default() {
            return Err(format!("{key} blocks must match the combined dependency graph").into());
        }
    }
    let mut tasks = Vec::with_capacity(order.len());
    for key in order {
        let input = tickets.get(&key).ok_or_else(|| format!("Missing {key}"))?;
        let original = !subtasks.contains_key(&key);
        if input["id"].as_str() != Some(key.as_str()) {
            return Err(format!("{key} identity mismatch").into());
        }
        let checks = input["checks"]
            .as_array()
            .ok_or_else(|| format!("Missing checklist for {key}"))?;
        let first = checks
            .first()
            .and_then(Value::as_str)
            .ok_or_else(|| format!("Empty checklist for {key}"))?;
        let title = input["title"]
            .as_str()
            .ok_or_else(|| format!("Missing title for {key}"))?;
        file(root, &format!("planning/tickets/{key}.md"))?;
        let entry = entries
            .remove(&key)
            .ok_or_else(|| format!("Missing {key} in entrypoints.tsv"))?;
        let mut mappings: Vec<(String, String)> = if original {
            vec![(entry[0].clone(), entry[1].clone())]
        } else {
            input["entrypoints"]
                .as_array()
                .ok_or_else(|| format!("{key} needs function mappings"))?
                .iter()
                .map(|mapping| {
                    Ok((
                        mapping["file"]
                            .as_str()
                            .ok_or("Mapping needs a file")?
                            .to_owned(),
                        mapping["function"]
                            .as_str()
                            .ok_or("Mapping needs a function")?
                            .to_owned(),
                    ))
                })
                .collect::<Result<_>>()?
        };
        if mappings.first() != Some(&(entry[0].clone(), entry[1].clone())) {
            return Err(format!("{key} primary mapping differs from entrypoints.tsv").into());
        }
        // CC-214-sub-1 explicitly adds an adapter alongside the fixed primary.
        match &entry[2..] {
            [] if key != "CC-214-sub-1" => (),
            [path, name] if key == "CC-214-sub-1"
                && path == "crates/creator-delivery/src/cc_214.rs"
                && name == "encode_accelerated_mp4" => mappings.push((path.clone(), name.clone())),
            _ => return Err(format!("{key} invalid adapter mapping").into()),
        }
        let mut sources = Vec::with_capacity(mappings.len());
        let mut unique = BTreeSet::new();
        for (path, function) in &mappings {
            let source = fs::read_to_string(file(root, path)?)?;
            let symbol = function
                .trim_end_matches("()")
                .rsplit("::")
                .next()
                .unwrap_or_default();
            if !unique.insert((path, function))
                || !path.ends_with(".rs")
                || symbol.is_empty()
                // CC-02.09. Lifetime/type parameters do not change the mapped
                // function identity (the render-grant boundary is generic).
                || !(source.contains(&format!("fn {symbol}("))
                    || source.contains(&format!("fn {symbol}<")))
            {
                return Err(
                    format!("{key} missing or duplicate function {function} in {path}").into(),
                );
            }
            sources.push(source);
        }
        let symbol = entry[1]
            .trim_end_matches("()")
            .rsplit("::")
            .next()
            .unwrap_or_default();
        let mut instructions = Vec::with_capacity(checks.len());
        for (i, check) in checks.iter().enumerate() {
            let id = format!("{key}.{:02}", i + 1);
            let required = check.as_str().ok_or_else(|| format!("{id} must be text"))?;
            let needle = format!("`{id}` {required}");
            if (original || updates.contains_key(&key))
                && !sources[0]
                    .lines()
                    .any(|line| line.trim_start().starts_with("///") && line.contains(&needle))
            {
                return Err(format!(
                    "{} needs the {id} instruction in its mapped Rust documentation",
                    entry[0]
                )
                .into());
            }
            instructions.push(required.replace(['\t', '\r', '\n'], " "));
        }
        let mut item = Task {
            key: key.clone(),
            original,
            title: title.to_owned(),
            file: entry[0].clone(),
            function: symbol.to_owned(),
            mappings,
            prerequisites: input["deps"]
                .as_array()
                .unwrap()
                .iter()
                .map(|dep| dep.as_str().unwrap().to_owned())
                .collect(),
            blocks: consumers
                .get(key.as_str())
                .into_iter()
                .flatten()
                .map(|dep| (*dep).to_owned())
                .collect(),
            checks: checks.len(),
            instructions,
            first: first.to_owned(),
            status: Status::Left,
            pending_body: sources.iter().any(|source| {
                source.contains(&format!("ctx.pending(\"{key}\")"))
                    || (!original
                        && source.contains(&format!(
                            "ctx.pending(\"{}\")",
                            input["anchor"].as_str().unwrap()
                        )))
            }),
            delivered: String::new(),
            remaining: String::new(),
            evidence: String::new(),
        };
        if let Some(record) = updates.remove(&key) {
            item.status = match record.get(3).map(String::as_str) {
                None | Some("Partial") => Status::Partial,
                Some("CodeComplete") => Status::CodeComplete,
                Some("UAT" | "Working") => Status::Uat,
                Some(other) => return Err(format!("{key} unknown status {other:?}").into()),
            };
            file(root, &record[2])?;
            if matches!(item.status, Status::CodeComplete | Status::Uat) {
                if record[1] != "None" {
                    return Err(format!("{key} still has outstanding implementation work").into());
                }
                if item.pending_body {
                    return Err(
                        format!("{key} still delegates to the scaffold's pending handler").into(),
                    );
                }
            } else if record[1] == "None" {
                return Err(format!("{key} must identify its unfinished implementation").into());
            }
            if item.status == Status::Uat
                && (record[2] == OUTPUT
                    || record[2].ends_with(".rs")
                    || record[2].starts_with("planning/tickets/"))
            {
                return Err(format!("{key} needs a human UAT sign-off record").into());
            }
            item.delivered.clone_from(&record[0]);
            item.remaining.clone_from(&record[1]);
            item.evidence.clone_from(&record[2]);
        }
        tasks.push(item);
    }
    if let Some(key) = updates.keys().next() {
        return Err(format!("{key} is outside the expanded ticket register").into());
    }
    if let Some(key) = entries.keys().next() {
        return Err(format!("{key} is outside the expanded entrypoint register").into());
    }
    Ok(tasks)
}

/// CC-02 · Rebuild the checklist index after any module or symbol moves.
fn checklist(tasks: &[Task]) -> Result<String> {
    let mut text = String::from("Ticket\tChecklist item\tModule\tFunction\tRequired logic\n");
    for t in tasks {
        for (i, instruction) in t.instructions.iter().enumerate() {
            writeln!(
                text,
                "{0}\t{0}.{1:02}\t{2}\t{3}\t{4}",
                t.key,
                i + 1,
                t.file,
                t.function,
                instruction
            )?;
        }
    }
    Ok(text)
}

/// CC-02 · Keep punctuation in the original requirements from splitting Markdown cells.
fn cell(s: &str) -> String {
    s.replace('|', "\\|")
        .replace(['\r', '\n'], " ")
        .replace('<', "&lt;")
}

/// CC-02 · Format a single row with local links to the source and full scope.
fn row(out: &mut String, task: &Task) -> Result<()> {
    let id = &task.key;
    let path = format!("planning/tickets/{id}.md");
    let label = STATUS_LABELS[task.status as usize];
    let status = match task.status {
        Status::Left => label.to_owned(),
        _ => format!(
            "**{label}** · {} [Evidence](<{}>)",
            cell(&task.delivered),
            task.evidence
        ),
    };
    let next = if task.status == Status::Left {
        format!(
            "{} [+{} more]({path}#code-complete-checklist)",
            cell(&task.first),
            task.checks - 1
        )
    } else if task.status == Status::CodeComplete {
        "Awaiting human UAT.".to_owned()
    } else {
        cell(&task.remaining)
    };
    let mappings = task
        .mappings
        .iter()
        .map(|(path, function)| format!("[`{}()`](<{path}>)", cell(function)))
        .collect::<Vec<_>>()
        .join("<br>");
    writeln!(
        out,
        "| [{id}]({path}) · {} | {status} | {next} | {mappings} |",
        cell(&task.title),
    )?;
    Ok(())
}

/// CC-02 · Build the report in memory and preserve the supplied startup addendum verbatim.
fn report(root: &Path, tasks: &[Task]) -> Result<String> {
    let startup = fs::read_to_string(file(root, "docs/STARTUP_STATUS.md")?)?;
    let mut out = String::from(
        "# Content Creator Pro by Nexyra\n\nThis register tracks the Rust workspace against the 279 original Jira tickets and explicitly added subtickets. Each subticket follows its numbered anchor in execution order. Open a ticket for its complete checklist, dependencies, failure cases and closure evidence. Follow its function links to the Rust source.\n\n",
    );
    out.push_str(&startup);
    let pending = tasks
        .iter()
        .filter(|t| t.original && t.pending_body)
        .count();
    writeln!(
        out,
        "\n**{pending} of {LAST} original Rust entry points** still use the original pending handler. A cancelled call returns `Cancelled`. Other calls to those entry points return `Pending`. Planned subticket mappings do not establish implementation and are not additional runtime entry points."
    )?;
    let checks: usize = tasks.iter().map(|t| t.checks).sum();
    out.push_str("\n## Progress across the expanded backlog\n\n| Status | Original tickets | Additive subtickets | Total |\n|---|---:|---:|---:|\n");
    for state in [
        Status::Uat,
        Status::CodeComplete,
        Status::Partial,
        Status::Left,
    ] {
        let original = tasks
            .iter()
            .filter(|task| task.original && task.status == state)
            .count();
        let additive = tasks
            .iter()
            .filter(|task| !task.original && task.status == state)
            .count();
        writeln!(
            out,
            "| {} | {original} | {additive} | {} |",
            STATUS_LABELS[state as usize],
            original + additive
        )?;
    }
    writeln!(
        out,
        "| **Total** | **{LAST}** | **{}** | **{}** |\n| **Mapped checklist items** | **1673** | **{}** | **{checks}** |\n",
        tasks.len() - LAST,
        tasks.len(),
        checks - 1673
    )?;
    out.push_str(
        "Each ticket counts once.\n\n\
         - **Human-in-loop UAT** means a human reviewer has signed off the complete acceptance scenario and checklist on the required targets.\n\
         - **Code completed to JIRA spec/req.** means the mapped implementation satisfies the ticket outcome, checklist and instructions. Human UAT is still pending.\n\
         - **Partially implemented** means some functionality exists and specific implementation work remains. Pending human review alone does not make a ticket partial.\n\
         - **Remaining** means no implementation is recorded.\n\n\
         ## Keeping this file current\n\n\
         1. Review the [requirements](planning/COVERAGE.md) and run `cargo run -p creator-plan -- CC-91` with the desired key. Historical tools and acceptance procedures remain source requirements. This Rust workspace records their status separately.\n\
         2. Edit [progress.tsv](planning/progress.tsv) using one headerless row per implemented ticket. Separate the ID, delivered work, remaining implementation, relative evidence path and optional status with tabs. Omit the status or use `Partial` for unfinished code. Use `CodeComplete` with `None` for remaining implementation and link the completed source. After human sign-off, use `UAT` with `None` and cite the reviewed record with the build, platforms, observed results and reviewer. Remove the row to reset a ticket to Remaining.\n\
         3. Update [entrypoints.tsv](planning/entrypoints.tsv) after moving a file or renaming a function. Maintain startup notes in [STARTUP_STATUS.md](docs/STARTUP_STATUS.md). Run `cargo run -p creator-plan -- --write` and review the diff. The planner checks local links and records declared progress. It cannot certify evidence or update a live Jira project.\n\n\
         4. Additive subtickets are defined in [subtasks.json](planning/trace/subtasks.json), with additional downstream edges in [subtask-dependencies.json](planning/trace/subtask-dependencies.json). Their primary and supporting mappings reference existing functions. A Remaining ticket keeps its checklist in the specification; any implemented progress requires its exact numbered checklist in mapped Rust documentation. Original requirements and their validation remain intact.\n\n\
         ## Jump to a work area\n\n"
    );
    for (i, &(start, name)) in AREAS.iter().enumerate() {
        let end = AREAS.get(i + 1).map_or(LAST, |v| v.0 - 1);
        let span = if start == end {
            format!("CC-{start:02}")
        } else {
            format!("CC-{start:02}–CC-{end:02}")
        };
        writeln!(
            out,
            "- [{name}](#{}) · {span}",
            name.to_ascii_lowercase().replace(' ', "-")
        )?;
    }
    for task in tasks {
        if let Some((_, area)) = AREAS
            .iter()
            .find(|(start, _)| task.key == format!("CC-{start:02}"))
        {
            writeln!(
                out,
                "\n## {area}\n\n| Jira and scope | Status and evidence | Remaining work | Rust entry point |\n|---|---|---|---|"
            )?;
        }
        row(&mut out, task)?;
    }
    Ok(out)
}

/// CC-02 · Resolve the workspace from Cargo regardless of the caller's current directory.
fn run() -> Result<()> {
    let mut args = env::args().skip(1);
    let Some(arg) = args.next() else {
        println!("{USAGE}");
        return Ok(());
    };
    if args.next().is_some() {
        return Err(USAGE.into());
    }
    if matches!(arg.as_str(), "--help" | "-h") {
        println!("{USAGE}");
        return Ok(());
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    let tasks = load(&root)?;
    if arg == "--write" {
        let path = root.join(OUTPUT);
        let index = root.join(inventory::PATH);
        let details = root.join("planning/checklist.tsv");
        if path.is_symlink() || index.is_symlink() || details.is_symlink() {
            return Err("Refusing to overwrite a symbolic link".into());
        }
        let register = report(&root, &tasks)?;
        let instructions = checklist(&tasks)?;
        let files = inventory::report(&root, &tasks)?;
        fs::write(path, register)?;
        fs::write(details, instructions)?;
        fs::write(index, &files)?;
        println!(
            "Wrote {OUTPUT} for {} tickets and {} for {} files.",
            tasks.len(),
            inventory::PATH,
            files.lines().count() - 1
        );
    } else {
        let item = tasks
            .iter()
            .find(|t| t.key == arg)
            .ok_or_else(|| format!("Unknown key {arg}\n{USAGE}"))?;
        println!(
            "{} · {}\n{} · {}()",
            item.key, STATUS_LABELS[item.status as usize], item.file, item.function
        );
        for (path, function) in item.mappings.iter().skip(1) {
            println!("Supporting mapping · {path} · {function}()");
        }
        println!(
            "Combined prerequisites · {}\nCombined downstream impact · {}",
            item.prerequisites.join(", "),
            item.blocks.join(", ")
        );
        if item.status != Status::Left {
            println!(
                "Implemented · {}\nOutstanding · {}\nEvidence · {}",
                item.delivered,
                if item.status == Status::CodeComplete {
                    "Awaiting human UAT."
                } else {
                    &item.remaining
                },
                item.evidence
            );
        }
        println!(
            "\n{}",
            fs::read_to_string(root.join(format!("planning/tickets/{}.md", item.key)))?
        );
    }
    Ok(())
}

/// CC-02 · Invalid or incomplete source data returns a failing process status.
fn main() -> ExitCode {
    if let Err(error) = run() {
        eprintln!("creator-plan · {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
