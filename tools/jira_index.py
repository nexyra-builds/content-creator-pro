#!/usr/bin/env python3
"""Catalog and consult all JIRA files, including nested ZIP members, without extraction.

Standard library only. Generated files live outside JIRA; original inputs are read-only.
"""
from __future__ import annotations

import argparse
import ast
import csv
import hashlib
import io
import json
import re
import struct
import sys
import zipfile
from collections import Counter, defaultdict
from html.parser import HTMLParser
from pathlib import Path, PurePosixPath
from urllib.parse import quote
from xml.etree import ElementTree

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "JIRA"
OUTPUT = ROOT / "docs/jira-index"
REF = re.compile(r"\bCC-(\d{1,3})(?:-sub-([1-9]\d*))?\b(?![-\w])", re.I)
MAX_ARCHIVE_BYTES = 512 * 1024 * 1024
PURPOSES = {
    "README.md": "Backlog reading order, requirement hierarchy, import/reconciliation and closure rules",
    "BACKLOG.md": "Combined full text of all 279 original ticket specifications",
    "COVERAGE.md": "Capability, workflow, professional comparison, Manim and artifact ownership crosswalk",
    "SHA256SUMS.txt": "Original package checksums; coverage is narrower than the current folder",
    "VALIDATION.txt": "Historical mapping-validation results, not application acceptance",
    "content-creator-pro-jira-import.csv": "279 creation/import records; not live Jira status",
    "content-creator-pro-ticket-register.html": "Self-contained searchable original backlog and traceability browser",
    "verify.py": "Read-only original specification, crosswalk, archive and checklist validator",
    "reconcile.py": "Validate a Jira export and create local native-key/dependency crosswalks",
    "test_reconcile.py": "Six simulated-export checks of the reconciliation contract",
    "trace/archive-members.json": "Original ownership, bytes and SHA-256 for 27 kit and 82 source members",
    "trace/capabilities.json": "56 original capability records with paired automation/gap requirements",
    "trace/dependencies.csv": "1,177 prerequisite-to-blocked-ticket edges",
    "trace/first-changes-and-checkpoints.json": "Six checkpoints and eight initial implementation changes",
    "trace/guide-anchors.json": "114 engineering-guide anchors and ticket associations",
    "trace/guide-urls.json": "78 historical external references and their local source/ticket associations",
    "trace/input-hashes.json": "Five named original-input digests",
    "trace/manim-schema.json": "4,620 terminal JSON Pointer/value mappings, including empty containers",
    "trace/manim-tools.json": "19 Manim tool contracts and their owning tickets",
    "trace/professional-comparison.json": "21 scoped professional workflow comparisons; not universal product parity",
    "trace/release-artifacts.json": "Nine planned artifacts, build/qualification tickets and required proof types",
    "trace/requirements.csv": "140 capability/workflow/comparison/Manim ownership records",
    "trace/source-lines.json": "2,751 nonblank source lines across 11 documents with exact ticket associations",
    "trace/source-to-ticket.csv": "7,837 provenance records; locators include lines, rows, pointers and members",
    "trace/ticket-to-source.csv": "279 reverse lookups for requirements, workflows, plan and dependencies",
    "trace/tickets.json": "Canonical original 279-ticket specification, checklists and dependency graph",
    "trace/subtasks.json": "Additive, ordered implementation tickets; preserves the original 279 specifications",
    "trace/subtask-dependencies.json": "Additional prerequisite edges for the expanded backlog; original edges remain intact",
    "inputs/content-creator-pro-engineering-kit.zip": "Original engineering guide/specifications/fixtures and nested 0.1.0 source",
    "inputs/Pasted text(20261210-121540).txt": "Historical engineering overview; distinguish proposals and past observations",
    "inputs/LICENSE": "Retained original engineering-kit license",
    "branding/concept-04/README.md": "Authoritative usage of original header artwork, native icon and font",
}


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def load_json(path: Path):
    return json.loads(path.read_text(encoding="utf-8-sig"))


def csv_rows(path: Path):
    with path.open(encoding="utf-8-sig", newline="") as stream:
        return list(csv.DictReader(stream))


def text_of(data: bytes) -> str | None:
    if b"\0" in data:
        return None
    try:
        return data.decode("utf-8-sig")
    except UnicodeDecodeError:
        return None


def key(number: str | int) -> str:
    return f"CC-{int(number):02d}"


def refs(text: str) -> list[str]:
    found = {(int(number), int(ordinal or 0)) for number, ordinal in REF.findall(text)
             if 1 <= int(number) <= 279}
    return [key(number) + (f"-sub-{ordinal}" if ordinal else "")
            for number, ordinal in sorted(found)]


def backlog():
    """CC-02: merge additive scope without rewriting original specifications."""
    original = load_json(SOURCE / "trace/tickets.json")
    if set(original) != {key(n) for n in range(1, 280)} or sum(len(t["checks"]) for t in original.values()) != 1673:
        raise ValueError("The original 279 tickets and 1,673 checklist items must remain intact")
    path = SOURCE / "trace/subtasks.json"
    subtasks = load_json(path) if path.exists() else {}
    if not isinstance(subtasks, dict):
        raise ValueError("trace/subtasks.json must be an object keyed by subticket ID")
    children = defaultdict(dict)
    for ticket, item in subtasks.items():
        match = re.fullmatch(r"CC-(\d{2,3})-sub-([1-9]\d*)", ticket)
        if not match or ticket != key(match[1]) + "-sub-" + match[2]:
            raise ValueError(f"Invalid subticket ID: {ticket}")
        anchor, ordinal = key(match[1]), int(match[2])
        if anchor not in original or item.get("id") != ticket or item.get("anchor") != anchor or type(item.get("ordinal")) is not int or item["ordinal"] != ordinal:
            raise ValueError(f"{ticket} has an invalid identity, anchor or ordinal")
        if not item.get("checks") or any(not isinstance(c, str) or not c.strip() for c in item["checks"]):
            raise ValueError(f"{ticket} needs a nonempty checklist")
        if anchor not in item.get("deps", []):
            raise ValueError(f"{ticket} must depend on its anchor {anchor}")
        mappings = item.get("entrypoints")
        if not isinstance(mappings, list) or not mappings or any(not isinstance(m, dict) or not m.get("file") or not m.get("function") for m in mappings):
            raise ValueError(f"{ticket} needs explicit existing function mappings")
        children[anchor][ordinal] = ticket
    tickets = {}
    for number in range(1, 280):
        anchor = key(number)
        tickets[anchor] = original[anchor]
        siblings = children[anchor]
        if set(siblings) != set(range(1, len(siblings) + 1)):
            raise ValueError(f"{anchor} subtask ordinals must be consecutive from 1")
        for ordinal in sorted(siblings):
            ticket = siblings[ordinal]
            tickets[ticket] = subtasks[ticket]
    positions = {ticket: n for n, ticket in enumerate(tickets)}
    path = SOURCE / "trace/subtask-dependencies.json"
    extra = load_json(path) if path.exists() else []
    if not isinstance(extra, list):
        raise ValueError("trace/subtask-dependencies.json must be an edge array")
    for edge in extra:
        prerequisite, blocked = edge["prerequisite"], edge["blocked"]
        if prerequisite not in tickets or blocked not in tickets or not (prerequisite in subtasks or blocked in subtasks):
            raise ValueError(f"Invalid additive dependency: {edge}")
        if prerequisite in tickets[blocked]["deps"]:
            raise ValueError(f"Duplicate additive dependency: {edge}")
        tickets[blocked]["deps"].append(prerequisite)
    inverse = defaultdict(list)
    for ticket, item in tickets.items():
        if len(item["deps"]) != len(set(item["deps"])):
            raise ValueError(f"{ticket} has duplicate prerequisites")
        for dep in item["deps"]:
            if dep not in positions or positions[dep] >= positions[ticket]:
                raise ValueError(f"{ticket} prerequisite {dep} violates the expanded execution order")
            inverse[dep].append(ticket)
    for ticket, item in tickets.items():
        if ticket in subtasks and set(item.get("blocks", [])) != set(inverse[ticket]):
            raise ValueError(f"{ticket} blocks must match the combined dependency graph")
        item["blocks"] = inverse[ticket]
    return tickets


class Markup(HTMLParser):
    def __init__(self):
        super().__init__()
        self.ids, self.links, self.headings = [], [], []
        self.current = None
        self.parts = []
        self.scripts = 0

    def handle_starttag(self, tag, attrs):
        values = dict(attrs)
        if values.get("id"):
            self.ids.append(values["id"])
        if tag == "a" and values.get("href"):
            self.links.append(values["href"])
        if tag == "script":
            self.scripts += 1
        if tag in ("title", "h1", "h2", "h3", "h4", "h5", "h6"):
            self.current, self.parts = tag, []

    def handle_data(self, data):
        if self.current:
            self.parts.append(data)

    def handle_endtag(self, tag):
        if tag == self.current:
            self.headings.append({"tag": tag, "text": " ".join("".join(self.parts).split())})
            self.current = None


def describe(path: str, tickets: dict) -> str:
    if path in PURPOSES:
        return PURPOSES[path]
    name = PurePosixPath(path).name
    if path.startswith("tickets/") and name[:-3] in tickets:
        return tickets[name[:-3]]["title"]
    if "branding/" in path:
        if "/type/" in path:
            return "Font provenance/license notice; does not supply a missing font binary"
        if "original-header-on-dark" in name:
            return "Original transparent wordmark required for launch/header/menu/empty viewer"
        if "cc-pro-v7" in name:
            return "Revision 7 clapperboard artwork for native app/window/launcher identity"
        return "Reference brand artwork; preserve source identity and intended background"
    if name.endswith(".zip"):
        return "Preserved archive; members recursively indexed, never executed or extracted"
    if "fixtures/" in path:
        return "Historical timing fixture or observation; source/reference media are distinct"
    if "/inputs/" in path or "/specs/" in path:
        return "Original product/design/animation specification or historical gap assessment"
    if "validation/" in path or name.endswith(".log"):
        return "Historical baseline validation observation; not current native acceptance"
    if "LICENSE" in name.upper() or "NOTICE" in name.upper() or name == "OFL.txt":
        return "Retained license, attribution or dependency notice"
    if "/frontend/" in path or "/src-tauri/" in path:
        return "Historical 0.1.0 web-shell/source baseline; not the current native Rust desktop"
    if name.endswith((".rs", ".toml", ".lock", ".yml", ".json", ".py", ".sh", ".ps1")):
        return "Historical implementation, build configuration or engineering tool; inspect before reuse"
    return "Original engineering documentation or baseline asset; consult its archive/ticket provenance"


def entries():
    """Yield every physical entry and every archive member with bytes; ignore no files."""
    expanded = 0

    def archive(container, data, depth):
        nonlocal expanded
        if depth > 4:
            raise ValueError(f"Archive nesting exceeds inspection limit: {container}")
        with zipfile.ZipFile(io.BytesIO(data)) as bundle:
            names = set()
            for item in sorted(bundle.infolist(), key=lambda x: x.filename):
                if item.filename in names:
                    raise ValueError(f"Duplicate ZIP member: {container}::{item.filename}")
                names.add(item.filename)
                if item.is_dir():
                    continue
                expanded += item.file_size
                if expanded > MAX_ARCHIVE_BYTES:
                    raise ValueError("Expanded archives exceed the inspection byte limit")
                payload = bundle.read(item)  # Includes CRC verification; never extract.
                location = f"{container}::{item.filename}"
                yield location, payload, "archive_member", depth
                if zipfile.is_zipfile(io.BytesIO(payload)):
                    yield from archive(location, payload, depth + 1)

    for path in sorted(SOURCE.rglob("*")):
        if path.is_symlink():
            raise ValueError(f"Symlink needs explicit catalog policy: {path.relative_to(ROOT)}")
        if path.is_dir():
            continue
        if not path.is_file():
            raise ValueError(f"Non-regular entry needs explicit catalog policy: {path}")
        location = path.relative_to(ROOT).as_posix()
        payload = path.read_bytes()
        yield location, payload, "file", 0
        if zipfile.is_zipfile(io.BytesIO(payload)):
            yield from archive(location, payload, 1)


def inspect(location, data, kind, depth, tickets, archive_map):
    rel = location.removeprefix("JIRA/")
    name = location.rsplit("::", 1)[-1]
    suffix = PurePosixPath(name).suffix.lower()
    text = text_of(data)
    record = {"path": location, "kind": kind, "archive_depth": depth,
              "bytes": len(data), "sha256": digest(data), "extension": suffix,
              "purpose": describe(rel, tickets), "text_indexable": text is not None}
    if text is not None:
        record["lines"] = len(text.splitlines())
        record["mentioned_tickets"] = refs(text)
    if kind == "archive_member":
        relative = name.split("/", 1)[-1]
        association = archive_map.get("kit" if depth == 1 else "nested", {}).get(relative)
        if association:
            record["mapped_tickets"] = association["tickets"]
            record["mapping_basis"] = "JIRA/trace/archive-members.json"
            record["original_digest_matches"] = association["sha256"] == record["sha256"]
            record["original_size_matches"] = association["bytes"] == len(data)
    elif rel.startswith("tickets/"):
        record["mapped_tickets"] = [PurePosixPath(rel).stem]
        record["mapping_basis"] = "JIRA/trace/subtasks.json" if "-sub-" in PurePosixPath(rel).stem else "JIRA/trace/tickets.json"
    elif rel.startswith("branding/"):
        record["mapped_tickets"] = ["CC-08", "CC-48", "CC-50", "CC-51"]
        record["mapping_basis"] = "JIRA/branding/concept-04/README.md (shared asset context)"
    if text is not None and suffix == ".md":
        record["headings"] = [{"line": n, "text": line.lstrip("# ")}
                              for n, line in enumerate(text.splitlines(), 1) if re.match(r"^#{1,6} ", line)]
        record["checklist_items"] = len(re.findall(r"^\s*- \[[ xX]\] ", text, re.M))
    elif text is not None and suffix == ".json":
        obj = json.loads(text)
        record["structure"] = {"type": type(obj).__name__, "records": len(obj) if isinstance(obj, (dict, list)) else 1}
        if isinstance(obj, dict):
            record["structure"]["keys"] = list(obj)
    elif text is not None and suffix == ".csv":
        rows = list(csv.reader(io.StringIO(text, newline="")))
        record["structure"] = {"columns": rows[0] if rows else [], "data_rows": max(0, len(rows) - 1)}
    elif text is not None and suffix == ".py":
        tree = ast.parse(text)
        record["module_docstring"] = ast.get_docstring(tree)
        record["definitions"] = [{"name": node.name, "line": node.lineno}
                                 for node in ast.walk(tree) if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef))]
    elif text is not None and suffix == ".html":
        parsed = Markup()
        parsed.feed(text)
        record["structure"] = {"headings": parsed.headings, "anchors": sorted(set(parsed.ids)),
                               "links": sorted(set(parsed.links)), "script_tags": parsed.scripts}
    elif text is not None and suffix == ".svg":
        svg = ElementTree.fromstring(text)
        record["structure"] = {"attributes": svg.attrib, "embedded_raster": "data:image/" in text}
    elif data.startswith(b"\x89PNG\r\n\x1a\n"):
        width, height = struct.unpack(">II", data[16:24])
        record["structure"] = {"width": width, "height": height}
    return record


def collect():
    tickets = backlog()
    archive_map = load_json(SOURCE / "trace/archive-members.json")
    records = [inspect(*entry, tickets, archive_map) for entry in entries()]
    physical = [r for r in records if r["kind"] == "file"]
    archived = [r for r in records if r["kind"] == "archive_member"]
    fingerprint = digest("\n".join(f'{r["path"]}\t{r["sha256"]}' for r in physical).encode())
    listed = {}
    for line in (SOURCE / "SHA256SUMS.txt").read_text().splitlines():
        checksum, path = line.split(maxsplit=1)
        listed["JIRA/" + path.lstrip("*")] = checksum
    actual = {r["path"]: r["sha256"] for r in physical}
    checksums = {"listed": len(listed), "matched": sum(actual.get(p) == h for p, h in listed.items()),
                 "mismatched": [p for p, h in listed.items() if p in actual and actual[p] != h],
                 "missing": sorted(set(listed) - set(actual)), "unlisted": sorted(set(actual) - set(listed))}
    counts = {"physical_files": len(physical), "archive_members": len(archived),
              "total_records": len(records), "physical_bytes": sum(r["bytes"] for r in physical),
              "text_records": sum(r["text_indexable"] for r in records),
              "archive_depth_counts": {str(k): v for k, v in sorted(Counter(r["archive_depth"] for r in archived).items())},
              "tickets": len(tickets), "original_tickets": 279, "additive_tickets": len(tickets) - 279,
              "original_checklist_items": 1673,
              "checklist_items": sum(len(t["checks"]) for t in tickets.values()),
              "dependency_edges": sum(len(t["deps"]) for t in tickets.values())}
    return {"schema_version": 1, "source_root": "JIRA", "source_fingerprint": fingerprint,
            "coverage": counts, "original_checksum_manifest": checksums, "files": records}


def ticket_index(catalog):
    rows_by_ticket = defaultdict(list)
    for number, row in enumerate(csv_rows(SOURCE / "trace/source-to-ticket.csv"), 2):
        for ticket in row["CC references"].split(", "):
            rows_by_ticket[ticket].append(number)
    result = {}
    for position, (ticket, item) in enumerate(backlog().items(), 1):
        result[ticket] = {"title": item["title"], "file": f"JIRA/tickets/{ticket}.md",
                          "execution_position": position, "anchor": item.get("anchor"),
                          "prerequisites": item["deps"], "blocks": item["blocks"],
                          "capabilities": item["ccp"], "workflows": item["prod"], "comparisons": item["fcp"],
                          "source_trace_csv_rows": rows_by_ticket[ticket],
                          "references": item.get("references", []),
                          "planned_entrypoints": item.get("entrypoints", []),
                          "mapped_files": [r["path"] for r in catalog["files"] if ticket in r.get("mapped_tickets", [])]}
    return {"source_fingerprint": catalog["source_fingerprint"], "tickets": result}


def markdown(catalog):
    c = catalog["coverage"]
    lines = ["# Complete JIRA file catalog", "", "Generated by `python3 tools/jira_index.py build`. Do not edit generated rows.", "",
             f'Coverage: **{c["physical_files"]} physical files + {c["archive_members"]} archive members = {c["total_records"]} records**.', "",
             f'Execution scope: **{c["original_tickets"]} original tickets + {c["additive_tickets"]} additive subtickets = {c["tickets"]} tickets**; the original 1,673 checklist items are preserved.', "",
             "Every record includes a full SHA-256, byte count, purpose, text availability and applicable structural metadata in [catalog.json](catalog.json). [tickets.json](tickets.json) indexes prerequisites, downstream tickets, requirements, exact CSV provenance rows and mapped files for every ticket.", "",
             "Consult [the study guide](../JIRA_REFERENCE.md) before implementation. Search uses actual UTF-8 contents, including nested archives. Binary files have identity/metadata coverage; cataloging does not certify their runtime behavior.", "",
             "```bash", "python3 tools/jira_index.py check", "python3 tools/jira_index.py task CC-188 --workspace prod",
             'python3 tools/jira_index.py find "protected"', 'python3 tools/jira_index.py read "JIRA/tickets/CC-188.md"', "```", ""]
    for kind, heading in (("file", "Every physical file"), ("archive_member", "Every archived file")):
        lines += [f"## {heading}", "", "| File / exact archive address | Bytes | SHA-256 prefix | Purpose |", "| --- | ---: | --- | --- |"]
        for r in catalog["files"]:
            if r["kind"] != kind:
                continue
            path = r["path"]
            label = path.replace("|", "&#124;")
            target = "../../" + quote(path, safe="/")
            link = f"[{label}]({target})" if kind == "file" else f"`{label}`"
            lines.append(f'| {link} | {r["bytes"]} | `{r["sha256"][:12]}` | {r["purpose"].replace("|", "&#124;")} |')
        lines.append("")
    return "\n".join(lines)


def write_index():
    catalog = collect()
    OUTPUT.mkdir(parents=True, exist_ok=True)
    for name, value in (("catalog.json", catalog), ("tickets.json", ticket_index(catalog))):
        (OUTPUT / name).write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    (OUTPUT / "CATALOG.md").write_text(markdown(catalog), encoding="utf-8")
    print(json.dumps(catalog["coverage"], indent=2))
    print(f"Wrote {OUTPUT.relative_to(ROOT)}; JIRA originals unchanged.")


def checked():
    if not (OUTPUT / "catalog.json").exists():
        raise ValueError("Index missing. Run: python3 tools/jira_index.py build")
    saved = load_json(OUTPUT / "catalog.json")
    actual = collect()
    before = {r["path"]: r["sha256"] for r in saved["files"]}
    after = {r["path"]: r["sha256"] for r in actual["files"]}
    changes = {"added": sorted(after.keys() - before.keys()), "removed": sorted(before.keys() - after.keys()),
               "changed": sorted(p for p in before.keys() & after.keys() if before[p] != after[p])}
    if any(changes.values()) or saved != actual:
        raise ValueError("Stale index; review source changes then rebuild: " + json.dumps(changes))
    if load_json(OUTPUT / "tickets.json") != ticket_index(actual) or (OUTPUT / "CATALOG.md").read_text() != markdown(actual):
        raise ValueError("Generated lookup/catalog is stale or altered; run build after review")
    return actual


def source_locations(source, catalog):
    if source in ("kit", "nested"):
        return [f"archive depth {1 if source == 'kit' else 2}; Locator is the member path"]
    records = [r for r in catalog["files"] if PurePosixPath(r["path"].split("::")[-1]).name == source]
    # The source crosswalk uses the reading copies in the outer engineering kit.
    # E.g. SHA256SUMS.txt is the kit's manifest, not the outer JIRA manifest.
    canonical = [r for r in records if r["archive_depth"] == 1]
    candidates = [r["path"] for r in canonical or records]
    # source-lines.json's README means kit inputs/README.md, not a root README.
    if source == "README.md":
        candidates = [p for p in candidates if p.endswith("/inputs/README.md")]
    return candidates


def task_report(ticket, workspace, catalog, all_sources):
    match = re.fullmatch(r"(?:CC-)?(\d{1,3})(?:-sub-([1-9]\d*))?", ticket, re.I)
    if not match:
        raise ValueError("Use a ticket reference such as CC-188 or CC-133-sub-1")
    ticket = key(match[1]) + (f"-sub-{match[2]}" if match[2] else "")
    tickets = backlog()
    if ticket not in tickets:
        raise ValueError(f"Unknown ticket: {ticket}")
    work = ROOT / workspace
    progress = {r[0]: r for line in (work / "planning/progress.tsv").read_text().splitlines() if (r := line.split("\t")) and line.strip()}
    mappings = {r[0]: r[1:] for line in (work / "planning/entrypoints.tsv").read_text().splitlines() if (r := line.split("\t")) and line.strip()}

    def status(k):
        row = progress.get(k)
        return "Remaining" if row is None else row[4] if len(row) > 4 else "Partial"

    item = tickets[ticket]
    print(f"{ticket}: {item['title']}\nWorkspace: {workspace}; recorded status: {status(ticket)} (not a fresh acceptance audit)")
    original = (SOURCE / "tickets" / f"{ticket}.md").read_bytes()
    mirror = (work / "planning/tickets" / f"{ticket}.md").read_bytes()
    print("Workspace specification matches JIRA:", original == mirror)
    path, function, *adapter = mappings[ticket]
    print(f"Implementation: {workspace}/{path} :: {function}()")
    if adapter:
        if ticket != "CC-214-sub-1" or adapter != ["crates/creator-delivery/src/cc_214.rs", "encode_accelerated_mp4"]:
            raise ValueError(f"{ticket} invalid adapter mapping")
        print(f"Delivery adapter: {workspace}/{adapter[0]} :: {adapter[1]}()")
    if "anchor" in item:
        print(f"Additive scope after {item['anchor']}; planned mappings do not establish implementation.")
        if item["entrypoints"][0] != {"file": path, "function": function}:
            raise ValueError(f"{ticket} primary mapping differs from entrypoints.tsv")
        for mapping in item["entrypoints"][1:]:
            print(f"Supporting implementation: {workspace}/{mapping['file']} :: {mapping['function']}()")
        for name in ("subtasks.json", "subtask-dependencies.json"):
            source, target = SOURCE / "trace" / name, work / "planning/trace" / name
            if source.exists() and (not target.exists() or source.read_bytes() != target.read_bytes()):
                raise ValueError(f"Workspace {name} differs from the canonical JIRA manifest")
    if ticket in progress:
        row = progress[ticket]
        print(f"Recorded delivered: {row[1]}\nRecorded outstanding: {row[2]}\nEvidence: {workspace}/{row[3]}")
    print("\nDirect prerequisites:")
    for dep in item["deps"]:
        print(f"  {dep} [{status(dep)}] {tickets[dep]['title']} — JIRA/tickets/{dep}.md")
    print("\nDirect downstream impact:")
    for dep in item["blocks"]:
        print(f"  {dep} [{status(dep)}] {tickets[dep]['title']}")
    ancestors = set()

    def visit(k):
        for dep in tickets[k]["deps"]:
            if dep not in ancestors:
                ancestors.add(dep)
                visit(dep)

    visit(ticket)
    print("\nTransitive prerequisites:", ", ".join(sorted(ancestors)) or "None")
    print("\nFull ticket specification:\n" + original.decode("utf-8-sig"))
    if "anchor" in item:
        print(f"Additive provenance: JIRA/trace/subtasks.json → {ticket}; original crosswalk rows are not assigned to this new scope.")
        for reference in item.get("references", []):
            print(f"  {reference['title']} — {reference['url']} (accessed {reference['accessed']})\n    {reference['scope']}")
    else:
        print("Exact provenance in JIRA/trace/source-to-ticket.csv (CSV record numbers include the header):")
    groups = defaultdict(list)
    for number, row in enumerate(csv_rows(SOURCE / "trace/source-to-ticket.csv"), 2):
        if ticket in row["CC references"].split(", "):
            groups[row["Source"]].append((number, row))
    for source, rows in groups.items():
        print(f"\n{source}: {len(rows)} mapped records")
        for location in source_locations(source, catalog):
            print("  Read:", location)
        if all_sources:
            for number, row in rows:
                print(f"  CSV record {number} / {row['Locator']}: {row['Requirement or role']}")
        else:
            print("  CSV records:", ", ".join(str(n) for n, _ in rows))
            print("  Locators:", ", ".join(r["Locator"] for _, r in rows))
    print("\nRead current callers, mapped Rustdoc, evidence and relevant study notes before editing. Dependencies are declared requirements, not proof of acceptance. Use --all-sources for full mapped source text.")


def find(query, catalog, limit):
    if not query.strip():
        raise ValueError("Search text must not be empty")
    needle, shown, total = query.casefold(), 0, 0
    metadata = {r["path"]: r for r in catalog["files"]}
    for location, data, _, _ in entries():
        text = text_of(data)
        hits = [(n, line) for n, line in enumerate((text or "").splitlines(), 1) if needle in line.casefold()]
        if not hits and needle in json.dumps(metadata[location], ensure_ascii=False).casefold():
            hits = [(0, metadata[location]["purpose"])]
        for number, line in hits:
            total += 1
            if shown >= limit:
                continue
            at = max(0, line.casefold().find(needle) - 60)
            snippet = line[at:at + 240]
            print(f"{location}:{number or 'metadata'}: {snippet}")
            shown += 1
    print(f"\n{total} matching lines/metadata records; showed {shown}. Increase --limit for more.")


def read(location, catalog, start, count):
    known = {r["path"]: r for r in catalog["files"]}
    if location not in known:
        raise ValueError("Use an exact path/archive address from the catalog")
    for candidate, data, _, _ in entries():
        if candidate == location:
            text = text_of(data)
            if text is None:
                print(json.dumps(known[location], ensure_ascii=False, indent=2))
            else:
                lines = text.splitlines()
                for n in range(start - 1, min(len(lines), start - 1 + count)):
                    print(f"{n + 1}: {lines[n]}")
                print(f"\n{len(lines)} total lines; requested {start}–{start + count - 1}.")
            return
    raise ValueError("Source changed while reading; rerun check")


def positive(value):
    parsed = int(value)
    if parsed < 1:
        raise argparse.ArgumentTypeError("Must be positive")
    return parsed


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("build", help="Regenerate all catalog outputs outside JIRA")
    commands.add_parser("check", help="Verify exact coverage, digests and all generated outputs")
    task = commands.add_parser("task", help="Read a ticket, dependencies, live local status and provenance")
    task.add_argument("ticket")
    task.add_argument("--workspace", choices=("prod",), default="prod")
    task.add_argument("--all-sources", action="store_true")
    search = commands.add_parser("find", help="Literal case-insensitive search through all text/archive content and metadata")
    search.add_argument("query")
    search.add_argument("--limit", type=positive, default=30)
    reader = commands.add_parser("read", help="Read physical or nested-archive text without extraction")
    reader.add_argument("path")
    reader.add_argument("--start", type=positive, default=1)
    reader.add_argument("--lines", type=positive, default=100)
    args = parser.parse_args()
    try:
        if args.command == "build":
            write_index()
            return
        catalog = checked()
        if args.command == "check":
            print("PASS: exact file/member coverage, contents and generated references match.")
            print(json.dumps(catalog["coverage"], indent=2))
        elif args.command == "task":
            task_report(args.ticket, args.workspace, catalog, args.all_sources)
        elif args.command == "find":
            find(args.query, catalog, args.limit)
        else:
            read(args.path, catalog, args.start, args.lines)
    except (OSError, ValueError, KeyError, zipfile.BadZipFile, ElementTree.ParseError) as error:
        parser.exit(1, f"jira_index: {error}\n")


if __name__ == "__main__":
    main()
