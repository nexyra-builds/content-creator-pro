//! CC-02 · Join stable Jira references to Rust entry points and recorded progress.
//! CC-279 · Report local evidence only. This tool cannot sign off a release.
#![forbid(unsafe_code)]
mod inventory;

use serde_json::Value;
use std::{
    collections::BTreeMap,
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
    title: String,
    file: String,
    function: String,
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
    let tickets: BTreeMap<String, Value> =
        serde_json::from_slice(&fs::read(root.join("planning/trace/tickets.json"))?)?;
    let mut entries = rows(root, "planning/entrypoints.tsv", 3..=3)?;
    let mut updates = rows(root, "planning/progress.tsv", 4..=5)?;
    if tickets.len() != LAST || entries.len() != LAST {
        return Err(format!(
            "Expected {LAST} tickets and {LAST} entry points, found {} and {}",
            tickets.len(),
            entries.len()
        )
        .into());
    }
    let mut tasks = Vec::with_capacity(LAST);
    for n in 1..=LAST {
        let key = format!("CC-{n:02}");
        let input = tickets.get(&key).ok_or_else(|| format!("Missing {key}"))?;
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
        let source = fs::read_to_string(file(root, &entry[0])?)?;
        let symbol = entry[1]
            .trim_end_matches("()")
            .rsplit("::")
            .next()
            .unwrap_or_default();
        if !entry[0].ends_with(".rs") || !source.contains(&format!("fn {symbol}(")) {
            return Err(format!("{key} missing function {symbol} in {}", entry[0]).into());
        }
        let mut instructions = Vec::with_capacity(checks.len());
        for (i, check) in checks.iter().enumerate() {
            let id = format!("{key}.{:02}", i + 1);
            let required = check.as_str().ok_or_else(|| format!("{id} must be text"))?;
            let needle = format!("`{id}` {required}");
            if !source
                .lines()
                .any(|line| line.trim_start().starts_with("///") && line.contains(&needle))
            {
                return Err(format!(
                    "{} needs the original {id} instruction in its Rust documentation",
                    entry[0]
                )
                .into());
            }
            instructions.push(required.replace(['\t', '\r', '\n'], " "));
        }
        let mut item = Task {
            key: key.clone(),
            title: title.to_owned(),
            file: entry[0].clone(),
            function: symbol.to_owned(),
            checks: checks.len(),
            instructions,
            first: first.to_owned(),
            status: Status::Left,
            pending_body: source.contains(&format!("ctx.pending(\"{key}\")")),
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
        return Err(format!("{key} is outside the original ticket register").into());
    }
    let count: usize = tasks.iter().map(|t| t.checks).sum();
    if count != 1673 {
        return Err(format!("Expected the original 1,673 instructions, found {count}").into());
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
    writeln!(
        out,
        "| [{id}]({path}) · {} | {status} | {next} | [`{}()`](<{}>) |",
        cell(&task.title),
        task.function,
        task.file
    )?;
    Ok(())
}

/// CC-02 · Build the report in memory and preserve the supplied startup addendum verbatim.
fn report(root: &Path, tasks: &[Task]) -> Result<String> {
    let startup = fs::read_to_string(file(root, "docs/STARTUP_STATUS.md")?)?;
    let mut out = String::from(
        "# Content Creator Pro by Nexyra\n\nThis register tracks the Rust workspace against the 279 original Jira tickets. Open a ticket for its complete checklist, dependencies, failure cases and closure evidence. Follow its function link to the Rust source.\n\n",
    );
    out.push_str(&startup);
    let pending = tasks.iter().filter(|t| t.pending_body).count();
    writeln!(
        out,
        "\n**{pending} of {} Rust entry points** still use the original pending handler. A cancelled call returns `Cancelled`. Other calls to those entry points return `Pending`. The supporting implementations listed above are tracked independently.",
        tasks.len()
    )?;
    let checks: usize = tasks.iter().map(|t| t.checks).sum();
    out.push_str("\n## Progress across the original backlog\n\n| Status | Tickets |\n|---|---:|\n");
    for state in [
        Status::Uat,
        Status::CodeComplete,
        Status::Partial,
        Status::Left,
    ] {
        let count = tasks.iter().filter(|task| task.status == state).count();
        writeln!(out, "| {} | {count} |", STATUS_LABELS[state as usize])?;
    }
    writeln!(
        out,
        "| **Total** | **{}** |\n| **Mapped checklist items** | **{},{:03}** |\n",
        tasks.len(),
        checks / 1000,
        checks % 1000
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
    for (index, task) in tasks.iter().enumerate() {
        if let Some((_, area)) = AREAS.iter().find(|(start, _)| *start == index + 1) {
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
