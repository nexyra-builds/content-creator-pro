#!/usr/bin/env python3
"""CC-02: render authorized additive tickets without rewriting the 279 originals."""
from __future__ import annotations

import argparse
import csv
import io
import json
from pathlib import Path

from jira_index import ROOT, SOURCE, backlog, load_json


def json_text(value):
    return json.dumps(value, ensure_ascii=False, indent=2) + "\n"


def csv_text(fields, rows):
    output = io.StringIO(newline="")
    writer = csv.writer(output, lineterminator="\n")
    writer.writerow(fields)
    writer.writerows(rows)
    return output.getvalue()


def ticket_text(item):
    ticket = item["id"]
    lines = [f"# {ticket} | {item['title']}", "",
             "Authorized additive scope: hardware-acceleration parity, 2026-12-13.",
             "Initial status: **Remaining**. Current status comes from `prod/planning/progress.tsv`; this specification is not implementation evidence.", "",
             f"Insert immediately after **{item['anchor']}**, ordinal **{item['ordinal']}**, before the next original ticket.",
             "The insertion anchor is an ordering reference, not a native Jira parent key.", "",
             "## Purpose and intended outcome", "", item["what"], "", item["outcome"], "",
             "## Prerequisites and downstream work", "",
             "Prerequisites: " + ", ".join(f"[{key}]({key}.md)" for key in item["deps"]) + ".", "",
             "Blocks: " + (", ".join(f"[{key}]({key}.md)" for key in item["blocks"]) or "None") + ".", "",
             "The expanded graph includes the additive gate edges in `trace/subtask-dependencies.json`. Original ticket specifications remain unchanged.", "",
             "## Existing function mappings", "",
             "Read the complete original owner tickets and these functions' comments together with this subticket. The first mapping is the primary implementation owner. Supporting changes are authorized only for the integration described here.", "",
             "| Existing source | Function |", "| --- | --- |"]
    for entry in item["entrypoints"]:
        lines.append(f"| `prod/{entry['file']}` | `{entry['function']}` |")
    lines += ["", "At implementation, add this subticket's numbered checklist to its primary mapped function documentation without removing any original requirements. New adapter bindings/helpers are permitted only where explicitly authorized below. Do not add pending runtime stubs to represent planning work.", "",
              "## Implementation checklist", ""]
    lines += [f"- [ ] `{ticket}.{number:02}` {check}"
              for number, check in enumerate(item["checks"], 1)]
    lines += ["", "## API and integration direction", ""]
    lines += [f"- {note}" for note in item["api_notes"]]
    lines += ["", "## Scope boundaries", ""]
    lines += [f"- {note}" for note in item["scope_boundaries"]]
    lines += ["", "## Verification and evidence", "", item["validation"], "", item["evidence"], "",
              "Never write new tests or add test cases. Use only directly relevant existing checks and native manual runs. Installer development remains deferred. Do not claim performance, native qualification, implementation completion or human UAT from this planning record.", "",
              "## Official API references", "",
              "These references describe candidate capabilities, not application support. Pin compatible versions when implementing; a rolling `latest` URL is not a dependency lock.", ""]
    for ref in item["references"]:
        lines += [f"- [{ref['title']}]({ref['url']}) — consulted {ref['accessed']}. {ref['scope']}"]
    return "\n".join(lines) + "\n"


def outputs():
    tickets = backlog()
    subtasks = load_json(SOURCE / "trace/subtasks.json")
    edges = load_json(SOURCE / "trace/subtask-dependencies.json")
    work = ROOT / "prod"
    results = {
        work / "planning/trace/subtasks.json": json_text(subtasks),
        work / "planning/trace/subtask-dependencies.json": json_text(edges),
    }
    for ticket in subtasks:
        # Both copies share byte-identical requirements. Source mappings use
        # repository-relative plain text so they remain correct in both trees.
        text = ticket_text(tickets[ticket])
        results[SOURCE / f"tickets/{ticket}.md"] = text
        results[work / f"planning/tickets/{ticket}.md"] = text

    entries = {}
    for line in (work / "planning/entrypoints.tsv").read_text().splitlines():
        ticket, path, function, *adapter = line.split("\t")
        if adapter and (ticket != "CC-214-sub-1" or adapter != ["crates/creator-delivery/src/cc_214.rs", "encode_accelerated_mp4"]):
            raise ValueError(f"Invalid adapter mapping: {ticket}")
        if ticket not in tickets:
            raise ValueError(f"Unknown entrypoint: {ticket}")
        if ticket in entries:
            raise ValueError(f"Duplicate entrypoint: {ticket}")
        entries[ticket] = (path, function, *adapter)
    for ticket, item in subtasks.items():
        first = item["entrypoints"][0]
        entries[ticket] = (first["file"], first["function"], *entries.get(ticket, ())[2:])
    results[work / "planning/entrypoints.tsv"] = "".join(
        "\t".join((ticket, *entries[ticket])) + "\n" for ticket in tickets)

    order = [{"position": index, "id": ticket, "title": item["title"],
              "kind": "additive" if ticket in subtasks else "original",
              "prerequisites": item["deps"]}
             for index, (ticket, item) in enumerate(tickets.items(), 1)]
    results[SOURCE / "trace/execution-order.json"] = json_text(order)
    results[work / "planning/trace/execution-order.json"] = json_text(order)
    lines = ["# Integrated JIRA execution order", "",
             "Generated from the original ticket manifest plus authorized subtickets and additive dependency edges.", "",
             f"**{len(tickets)} tickets = 279 original + {len(subtasks)} additive.** All prerequisites precede their dependents. Original ticket numbers and requirements are preserved.", "",
             "Subtickets follow their anchor in numeric ordinal order. Sequence positions are navigation only, never replacement ticket IDs. Installer tasks retain their historical position but remain deferred under the current execution directive.", "",
             "See [the additive scope guide](ACCELERATOR_SUBTASKS.md) for research, import instructions and scope. Current implementation status is in [the live register](../prod/TASK_COMPLETION_LIST.md).", "",
             "| Position | Ticket | Scope | Prerequisites |", "| ---: | --- | --- | --- |"]
    for row in order:
        ticket = row["id"]
        title = row["title"].replace("|", "\\|")
        lines.append(f"| {row['position']} | [{ticket}](tickets/{ticket}.md) | {title} | {', '.join(row['prerequisites']) or '—'} |")
    results[SOURCE / "EXECUTION_ORDER.md"] = "\n".join(lines) + "\n"
    results[SOURCE / "trace/expanded-dependencies.csv"] = csv_text(
        ["Prerequisite", "Blocked ticket", "Origin"],
        [(dep, ticket, "additive" if ticket in subtasks or dep in subtasks else "original")
         for ticket, item in tickets.items() for dep in item["deps"]])
    results[SOURCE / "accelerator-subtasks-import.csv"] = csv_text(
        ["Summary", "Issue Type", "Description", "Labels"],
        [(f"{ticket} | {item['title']}", "Task", ticket_text(item), "ccp-accelerator-parity")
         for ticket, item in tickets.items() if ticket in subtasks])
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=("build", "check"))
    args = parser.parse_args()
    generated = outputs()
    stale = []
    for path, text in generated.items():
        if args.command == "build":
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        elif not path.exists() or path.read_text(encoding="utf-8") != text:
            stale.append(str(path.relative_to(ROOT)))
    if stale:
        raise ValueError("Stale additive outputs; review manifests then run build: " + ", ".join(stale))
    print(f"{'Wrote' if args.command == 'build' else 'Verified'} {len(generated)} additive outputs; original ticket specifications unchanged.")


if __name__ == "__main__":
    main()
