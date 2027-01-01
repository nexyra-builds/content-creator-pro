"""Build the offline source atlas from a Git worktree without executing its contents.

Run from the repository root. See docs/code-index/README.md for dependencies,
scope and interpretation. Generated products are excluded to avoid self-indexing.
"""
import argparse
import ast
import base64
import csv
import dis
import gzip
import hashlib
import importlib
import importlib.util
import io
import json
import marshal
import re
import subprocess
import tarfile
import tomllib
import types
import xml.etree.ElementTree as ET
import zipfile
from collections import Counter, defaultdict
from functools import cache
from pathlib import Path

import yaml
from tree_sitter import Language, Parser

ROOT = Path(__file__).resolve().parents[1]
OUT = "docs/code-index/"
PRODUCTS = {"files.tsv", "functions.tsv", "tickets.tsv", "index.html"}
LANGS = {
    ".rs": "rust", ".m": "objc", ".py": "python", ".ps1": "powershell",
    ".js": "javascript", ".html": "html", ".sh": "bash", ".toml": "toml",
    ".wxs": "wix", ".yaml": "yaml", ".yml": "yaml", ".cmake": "cmake",
    ".nsi": "nsis", ".desktop": "desktop", ".patch": "patch", ".css": "css",
}
# Definitions are distinct from closures, UI dispatch arms, and declarations.
DEFS = {
    "function_item": "function", "function_signature_item": "declaration",
    "function_definition": "function", "function_statement": "function",
    "function_declaration": "function", "generator_function_declaration": "function",
    "method_definition": "method", "method_declaration": "declaration",
    "macro_definition": "macro", "function_expression": "function",
    "arrow_function": "function",
}
CONTAINERS = {"impl_item", "trait_item", "mod_item", "class_definition",
              "class_declaration", "class_implementation", "protocol_declaration"}
CALLS = {"call_expression", "call", "macro_invocation", "command", "message_expression"}
FLOW = {"if_expression", "if_statement", "while_expression", "for_expression",
        "loop_expression", "match_expression", "for_statement", "while_statement",
        "case_statement", "except_clause", "switch_statement", "try_expression",
        "return_expression", "return_statement", "raise_statement", "throw_statement"}
EFFECTS = {
    "concurrency": r"spawn|thread::|par_iter|rayon|into_par|try_join|Task::perform|pool\.|asyncio\.|concurrent\.",
    "sync/IPC": r"\.(?:send|recv|try_recv|lock|notify|wait|join|try_send|block_on)$|channel$|Mutex::",
    "files": r"(?:File|OpenOptions)::|fs::|\.read_bytes|\.write_bytes|\.write_text|\.read_text|^open$|\.open$|mmap|\.unlink$",
    "process": r"Command::|subprocess\.|execv|Popen|\.output$|\.kill$",
    "network": r"urlopen|requests\.|reqwest::|ureq::|TcpStream|HTTPConnection",
    "cache": r"cache|Cache::",
    "UI": r"\.on_(?:press|input|select)|^button$|^container$|\.push_message",
    "failures": r"^Err$|\.map_err$|\.ok_or|panic!|raise$|\.expect$",
    "unsafe": r"^unsafe$",
}

def short(value, limit=155):
    value = " ".join(value.split())
    return value if len(value) <= limit else value[:limit-1] + "…"


def inventory():
    paths = subprocess.check_output(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"], cwd=ROOT)
    for path in sorted(set(paths.decode().split("\0")) - {""} - {OUT + p for p in PRODUCTS}):
        src = ROOT / path
        if not src.is_file() or src.is_symlink():
            raise ValueError(f"Inspect missing file or link first: {path}")
        yield from unpack(path, src.read_bytes())


def unpack(path, data):
    """Stream one file at a time. Preserve duplicate snapshots and member paths."""
    if path.endswith(".zip"):
        yield path, data, "archive"
        with zipfile.ZipFile(io.BytesIO(data)) as archive:
            for item in archive.infolist():
                if not item.is_dir():
                    yield from unpack(path + "!/" + item.filename, archive.read(item))
    elif path.endswith(".tar.gz"):
        yield path, data, "archive"
        with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as archive:
            for item in archive:
                if item.isfile():
                    yield from unpack(path + "!/" + item.name, archive.extractfile(item).read())
    else:
        ext = Path(path).suffix
        lang = LANGS.get(ext)
        if path.endswith(".sh.txt") or data.startswith(b"#!") and not lang:
            lang = "python" if b"python" in data.split(b"\n", 1)[0] else "bash"
        if ext == ".svg" and re.search(rb"<script\b|\bon\w+\s*=", data, re.I):
            raise ValueError("Review scripted SVG: " + path)
        if not lang:
            if ext == ".md" and re.search(
                    rb"(?m)^[ \t]*(?:pub )?(?:async )?(?:def|fn) \w+\s*[<(]", data):
                lang = "listing"
            elif path.endswith("animation-broker-0.1.0.json"):
                lang = "fixture"
            elif ext == ".pyc":
                lang = "bytecode"
            elif ext in (".md", ".txt", ".pdf") or "LICENSE" in path:
                lang = "documentation"
            elif ext in (".svg", ".png", ".jpg", ".webp", ".ico", ".icns", ".mp4", ".rgba"):
                lang = "asset"
            else:
                lang = "data"
        yield path, data, lang


def scope(path):
    if "!/" in path:
        return "archive"
    if path == "MANIM_TEST_SCRIPT.md" or path.startswith("prod/planning/"):
        return "reference"
    for prefix, group in [("prod/vendor/", "vendor"), ("prod/apps/", "application"),
                          ("prod/workers/", "worker"), ("prod/crates/", "crate"),
                          ("JIRA/EPIC2/", "EPIC2"), ("JIRA/", "reference"),
                          ("assets/", "assets"), ("prod/docs/", "evidence"),
                          ("tools/ci/", "delivery"), (".github/", "delivery"),
                          ("app_stores/", "delivery"), ("snap", "delivery"),
                          ("tools/", "tooling"), ("prod/", "workspace")]:
        if path.startswith(prefix):
            return group
    return "other"


@cache
def parser(lang):
    return Parser(Language(importlib.import_module("tree_sitter_" + lang).language()))


def text(node):
    return node.text.decode() if node is not None else ""


def field(node, key):
    return text(node.child_by_field_name(key))


def name_of(node, lang):
    if node.type == "impl_item":
        trait = field(node, "trait")
        return field(node, "type") + (" as " + trait if trait else "")
    if node.type in ("method_definition", "method_declaration", "message_expression") and lang == "objc":
        parts = [text(c) for c in node.named_children if c.type == "identifier"]
        return ":".join(parts) + (":" if ":" in text(node).split("{")[0] else "")
    if node.type == "function_definition" and lang == "objc":
        return field(node, "declarator").split("(")[0].strip()
    if node.type in ("function_expression", "arrow_function") and not field(node, "name"):
        if node.parent.type in ("variable_declarator", "pair", "assignment_expression"):
            return field(node.parent, "name") or field(node.parent, "key") or field(node.parent, "left")
        return ""
    return field(node, "name") or next((text(c) for c in node.named_children if
        c.type in {"identifier", "function_name", "type_identifier"}), "")


def record(lang, kind, name, start, end, signature=""):
    return dict(lang=lang, kind=kind, name=name, start=start, end=end,
                signature=short(signature, 255), calls={}, flow=[], writes=[], result="",
                flags=[], tickets=[])


def call_name(node, lang):
    if node.type == "macro_invocation":
        return field(node, "macro") + "!"
    if node.type == "command":
        return field(node, "name") or next((text(c) for c in node.named_children
            if c.type == "command_name"), "")
    if node.type == "message_expression":
        return name_of(node, lang)
    f = node.child_by_field_name("function")
    if f is not None and f.type in ("field_expression", "attribute", "member_expression"):
        receiver = field(f, "value") or field(f, "object")
        if "(" in receiver or "\n" in receiver or len(receiver) > 70:
            return "." + (field(f, "field") or field(f, "attribute") or field(f, "property"))
    return short(text(f), 110)


def analyze(path, lang, source, records, offset=0, label=""):
    """Attribute syntax to its innermost named body and dispatch branch."""
    raw = source.encode()
    if lang == "rust" and path.endswith("/acoustic_mask.rs"):
        raw += b";"  # included as a Rust expression
    if lang == "rust" and b"declare_class!(" in raw:
        # The Objective-C delegate contains regular impl blocks inside the macro.
        raw = re.sub(rb"(?ms)^declare_class!\((.*?)^\);", rb"\1", raw)
    # Normalize grammar limitations in the parse buffer only. Keep all
    # physical line positions and display the original bytes in the reader.
    if lang == "powershell":
        raw = raw.replace(b"}, FullName)", b"}, 'FullName')")
        raw = raw.replace(b"@CcpArguments -- --locked", b"@CcpArguments '--' '--locked'")
        raw = re.sub(rb"\bEnv:CCPRO_WINDOWS_\w+\b", rb"'\g<0>'", raw)
    if lang == "bash" and path.endswith("/cc_149.rs"):
        raw = raw.replace(b"[ ! -w / ]", b'[ ! -w "/" ]')
    if lang == "html" and path.endswith("engineering-guide.html"):
        raw = raw.replace(b" & ", b" &amp; ")
    root = parser(lang).parse(raw).root_node
    top = record(lang, "unit", label or "<file>", 1 + offset,
                 max(1, len(source.splitlines())) + offset)
    records.append(top)
    errors = []
    stack = [(root, (), top, None, None)]
    while stack:
        node, chain, owner, arm, callback = stack.pop()
        ty = node.type
        line = node.start_point.row + 1 + offset
        end = node.end_point.row + 1 + offset
        if node.is_error or node.is_missing:
            errors.append(f"{line} {ty} {short(text(node), 80)}")
        if ty in ("struct_item", "enum_item", "trait_item", "type_item", "union_item",
                  "mod_item", "class_declaration", "class_definition", "const_item",
                  "static_item", "use_declaration", "import_statement", "import_from_statement"):
            value = field(node, "name") or short(text(node), 85)
            top.setdefault("declares", []).append(f"{line} {value}")
        if ty in CONTAINERS:
            name = name_of(node, lang)
            if name:
                chain = (*chain, name)
        if ty in ("closure_expression", "lambda") or (
                ty in ("function_expression", "arrow_function") and not name_of(node, lang)):
            name = ""
            if node.parent.type == "let_declaration":
                name = field(node.parent, "pattern").removeprefix("mut ")
            elif node.parent.type == "assignment":
                name = field(node.parent, "left")
            kind = "closure" if name else "callback"
            name = name or f"<{lang} L{line}.{node.start_point.column+1}>"
            callback = record(lang, kind, "::".join((*chain, name)), line, end,
                              text(node).split("{")[0])
            records.append(callback)
        if ty in DEFS:
            name = name_of(node, lang)
            if name:
                chain = (*chain, name)
                body = node.child_by_field_name("body")
                sig = raw[node.start_byte:body.start_byte].decode() if body else text(node).split("{")[0]
                owner = record(lang, DEFS[ty], "::".join(chain), line, end, sig)
                records.append(owner)
                arm = callback = None
                if body is not None and body.named_child_count:
                    last = body.named_children[-1]
                    if lang == "rust" and last.type not in ("line_comment", "block_comment"):
                        owner["result"] = short(text(last))
                        if sum(c.type not in ("line_comment", "block_comment")
                               for c in body.named_children) == 1 and re.fullmatch(
                                r'(?:\w+\.pending\("[^"]+"\)|Err\(TaskError::NotImplemented\s*\{[^}]*\}\))',
                                owner["result"]):
                            owner["flags"].append("placeholder body")
                if lang == "rust":
                    attr = node.prev_named_sibling
                    while attr and attr.type in ("attribute_item", "line_comment", "block_comment"):
                        if attr.type == "attribute_item" and text(attr).startswith(("#[cfg", "#[test")):
                            owner["flags"].append(short(text(attr), 100))
                        attr = attr.prev_named_sibling
            elif ty not in ("function_expression", "arrow_function"):
                errors.append(f"{line} unnamed {ty}")
        elif ty == "match_arm":
            pattern = field(node, "pattern")
            subject = field(node.parent.parent, "value").lstrip("&")
            if subject in {"message", "msg", "action", "job", "event", "request"} or re.search(
                    r"\b(?:Message|Job|Reply|Intent|SceneAction|Command|Event|Action|Request|Shortcut|Panel|Operation)::",
                    pattern):
                arm = record(lang, "dispatch", owner["name"] + " → " + short(pattern, 105),
                             line, end, pattern)
                arm["result"] = short(field(node, "value"))
                records.append(arm)
        targets = [r for r in (owner, arm, callback) if r is not None]
        if ty in CALLS:
            call = call_name(node, lang)
            if call:
                for item in targets:
                    item["calls"].setdefault(call, []).append(line)
            if ty == "macro_invocation" and call == "table!" and "/creator-accelerate/" in path:
                receiver = "Api" if path.endswith("mlx.rs") else re.search(r"table!\s*\{\s*(\w+)", text(node))[1]
                template = next(r for r in records if r["kind"] == "macro" and r["name"] == "table")
                generated = record(lang, "generated", receiver + "::load", line, end,
                                   f"table! expansion from line {template['start']}")
                generated["result"] = "Loads native symbols from the table and retains the library"
                records.append(generated)
        if ty == "unsafe_block":
            for item in targets:
                if "unsafe" not in item["flags"]:
                    item["flags"].append("unsafe")
        if ty in FLOW:
            for item in targets:
                if len(item["flow"]) < 5:
                    fragment = field(node, "condition") or field(node, "value")
                    if ty.startswith(("if_", "while_")) and fragment:
                        fragment = ty.split("_")[0] + " " + fragment
                    else:
                        fragment = text(node).split("\n")[0]
                    item["flow"].append(f"{line} {short(fragment, 95)}")
        if ty in ("assignment_expression", "compound_assignment_expr", "assignment", "augmented_assignment"):
            lhs = field(node, "left")
            for item in targets:
                if lhs and len(item["writes"]) < 8 and lhs not in item["writes"]:
                    item["writes"].append(short(lhs, 70))
        if ty in ("string_literal", "raw_string_literal") and lang == "rust":
            value = text(node)
            if value.startswith('r#"'):
                code = value[3:-2]
                sublang = "python" if code.lstrip().startswith("import ") else (
                    "bash" if code.lstrip().startswith(('"$@"', "/usr/bin/ffmpeg")) or
                    path.endswith("/cc_149.rs") else None)
                if sublang:
                    analyze(path, sublang, code, records, line-1, f"<embedded {sublang} L{line}>")
            elif value.startswith('"from manimlib import *\\n') and "class " in value:
                # Escaped templates occupy one physical Rust line.
                code = ast.literal_eval(value)
                for m in re.finditer(r"\bdef (\w+)\([^\n]+", code):
                    records.append(record("python", "template", re.search(r"class (.*?)\(", code)[1]
                                          + "::" + m[1], line, end, m[0]))
        if ty == "script_element" and lang == "html":
            content = next((c for c in node.named_children if c.type == "raw_text"), None)
            if content and not re.search(r'application/(?:json|octet-stream)', text(node.named_children[0])):
                pos = content.start_point.row
                analyze(path, "javascript", text(content), records, pos, f"<script L{pos+1}>")
        stack.extend((child, chain, owner, arm, callback) for child in reversed(node.children)
                     if child.is_named or child.is_missing)
    if errors or root.has_error:
        raise ValueError(f"{path} ({lang}) parser diagnostics: {errors[:8]}")


def bytecode(data, records):
    # Never unmarshal an unknown cache. This tracked file predates the .py
    # revision and has a different source size. Do not import or execute it.
    if hashlib.sha256(data).hexdigest() != "4bb29b02a98adc34959c49a4d67f7900320802613605b55a4590a022ac266534":
        raise ValueError("Unexpected bytecode. Review the artifact before decoding.")
    if data[:4] != importlib.util.MAGIC_NUMBER:
        raise ValueError("Use CPython 3.14 for the tracked CPython cache.")
    queue = [marshal.loads(data[16:])]
    listing = []
    while queue:
        code = queue.pop()
        first = len(listing) + 1
        listing.append(f"{code.co_qualname} (original line {code.co_firstlineno})")
        kind = "bytecode" if code.co_flags & 2 else "unit"
        for inst in dis.get_instructions(code):
            arg = inst.argval
            if isinstance(arg, types.CodeType):
                queue.append(arg)
                value = arg.co_qualname
            else:
                value = inst.argrepr
            listing.append(f"  {inst.offset:5} {inst.opname:24} {value}")
        records.append(record("bytecode", kind, code.co_qualname, first, len(listing),
                              listing[first-1]))
    return "\n".join(listing)


def config(path, lang, source, records):
    lines = source.splitlines()
    unit = record(lang, "unit", "<file>", 1, max(1, len(lines)))
    records.append(unit)
    if lang == "toml":
        doc = tomllib.loads(source)
        unit["signature"] = " · ".join(doc.keys())
        unit["writes"] = list(doc.get("dependencies", {}))
        unit["result"] = doc.get("package", {}).get("name", "")
    elif lang == "yaml":
        def mapping(node):
            return {key.value: value for key, value in node.value}

        root = mapping(yaml.compose(source, Loader=yaml.BaseLoader))
        group = "jobs" if "jobs" in root else "parts"
        unit["signature"] = " · ".join(root)
        for name, block in mapping(root[group]).items():
            params = mapping(block)
            item = record(lang, "job" if group == "jobs" else "part", name,
                          block.start_mark.line+1, block.end_mark.line, " · ".join(params))
            records.append(item)
            if "uses" in params:
                item["calls"][params["uses"].value] = [params["uses"].start_mark.line+1]
            if "steps" in params:
                blocks = [(mapping(step), step) for step in params["steps"].value]
            else:
                blocks = [({"name": yaml.ScalarNode("", key), "run": val}, val)
                          for key, val in params.items() if key.startswith("override-")]
            for step, node in blocks:
                run = step.get("run")
                action = step.get("uses") or run
                if action is None:
                    continue
                title = (step.get("name") or action).value.splitlines()[0]
                first = node.start_mark.line + 1
                entry = record(lang, "step", name + " → " + short(title), first,
                               max(first, node.end_mark.line), action.value)
                records.append(entry)
                item["calls"].setdefault(short(title), []).append(first)
                if not run:
                    entry["calls"][action.value] = [first]
                    continue
                start = run.start_mark.line + (run.style in ("|", ">"))
                for i, line in enumerate(run.value.splitlines(), start+1):
                    cmd = line.strip().split(" ", 1)[0]
                    if cmd and not cmd.startswith("#"):
                        entry["calls"].setdefault(cmd, []).append(i)
                for match in re.finditer(r"<<['\"]?PY['\"]?\n(.*?)^PY$", run.value, re.M | re.S):
                    pos = start + run.value[:match.start(1)].count("\n")
                    analyze(path, "python", match[1], records, pos, "<workflow Python>")
    elif lang == "wix":
        for node in ET.fromstring(source).iter():
            tag = node.tag.split("}")[-1]
            unit["calls"].setdefault(tag, [])
            if "Id" in node.attrib:
                unit["writes"].append(node.attrib["Id"])
    else:
        current = unit
        for i, line in enumerate(lines, 1):
            s = line.strip()
            if not s or s.startswith(("#", ";")):
                continue
            if lang == "nsis":
                op, _, name = s.partition(" ")
                if op.lower() in ("!macro", "section", "function"):
                    current = record(lang, op.lower().strip("!"), name.split(" PATH")[0],
                                     i, i, s)
                    records.append(current)
                elif op.lower() in ("!macroend", "sectionend", "functionend"):
                    current["end"] = i
                    current = unit
                elif not op.endswith(":"):
                    current["calls"].setdefault(op, []).append(i)
            elif lang in ("cmake", "patch"):
                m = re.match(r"^\+?(\w+)\s*\(", s)
                if m:
                    unit["calls"].setdefault(m[1], []).append(i)
            elif lang == "desktop" and s.startswith("Exec="):
                unit["calls"][s[5:]] = [i]
            elif lang == "css" and "{" in s:
                unit["writes"].append(short(s.split("{", 1)[0]))
        if lang == "nsis" and current is not unit:
            raise ValueError("Unclosed NSIS block in " + path)


def read_table(path):
    return list(csv.reader((ROOT / path).read_text().splitlines(), delimiter="\t",
                           quoting=csv.QUOTE_NONE))


def mappings():
    by_path = defaultdict(list)
    for base in ("prod", "JIRA/EPIC2/prod"):
        plan = base + "/planning/"
        progress = {row[0]: row for row in read_table(plan+"progress.tsv")}
        for ticket, *pairs in read_table(plan+"entrypoints.tsv"):
            row = progress.get(ticket, [])
            status = row[4] if len(row) >= 5 else ("Partial" if row else "Remaining")
            doc = plan + "tickets/" + ticket + ".md"
            title = (ROOT / doc).read_text().splitlines()[0].lstrip("# ")
            if base != "prod":
                pairs = pairs[:2]  # EPIC2's fourth field counts criteria.
            outcome = re.search(r"(?ims)^## (?:Purpose and )?intended outcome\s+(.+?)(?:\n#|\Z)",
                                (ROOT / doc).read_text())
            for path, name in zip(pairs[::2], pairs[1::2], strict=True):
                by_path[base + "/" + path].append((ticket, name, status, title, doc,
                    " ".join(outcome[1].split()) if outcome else ""))
    return by_path


def describe(item):
    calls = item["calls"]
    flags = item["flags"]
    if any(c.endswith(".pending") or c in ("todo!", "unimplemented!") for c in calls):
        flags.append("pending call")
    if "NotImplemented" in item["result"]:
        flags.append("NotImplemented")
    for label, pattern in EFFECTS.items():
        if any(re.search(pattern, name) for name in calls):
            flags.append(label)
    if item["kind"] == "declaration":
        flags.append("no body")
    parts = []
    if item.get("declares"):
        parts.append("Defines or imports " + ", ".join(item["declares"][:6]))
    if calls:
        parts.append("Calls " + ", ".join(list(calls)[:7]))
    if item["writes"]:
        label = "Dependencies " if item["lang"] == "toml" else "Targets "
        parts.append(label + ", ".join(item["writes"][:5]))
    if item["flow"]:
        parts.append("Flow " + " · ".join(item["flow"][:2]))
    if item["result"]:
        parts.append("Tail " + item["result"])
    item["logic"] = " | ".join(parts) or item["signature"] or "See source"


def collect():
    assigned = mappings()
    owners = {"prod/" + path: (ids, purpose) for path, ids, purpose in
              read_table("prod/planning/file-to-ticket.tsv")[1:]}
    files, entries, links, sources = {}, [], [], {}
    for path, data, lang in inventory():
        records = []
        lines = 0
        if lang not in ("data", "archive", "documentation", "asset"):
            if lang == "bytecode":
                source = bytecode(data, records)
            else:
                source = data.decode("utf-8-sig")
                if lang in ("listing", "fixture"):
                    records.append(record(lang, "unit", "<file>", 1, len(source.splitlines()),
                                          "Embedded code examples"))
                if lang == "listing":
                    for block in re.finditer(r"(?ms)^[ \t]*`{3}([^\n]*)\n(.*?)^[ \t]*`{3}", source):
                        if not re.search(r"(?m)^[ \t]*(?:pub )?(?:async )?(?:def|fn) \w+\s*[<(]", block[2]):
                            continue
                        pos = source[:block.start(2)].count("\n")
                        language = "python" if "from manimlib" in block[2] else block[1].strip()
                        analyze(path, language, block[2], records, pos, f"<example L{pos+1}>")
                elif lang == "fixture":
                    for i, line in enumerate(source.splitlines(), 1):
                        if '"text":' in line and "def " in line:
                            code = json.loads(line.split(":", 1)[1].rstrip(","))
                            for node in ast.walk(ast.parse(code)):
                                if isinstance(node, ast.FunctionDef):
                                    row = record("python", "template", node.name, i, i, code)
                                    row["flags"].append("embedded fixture")
                                    records.append(row)
                elif lang in ("toml", "nsis", "wix", "cmake", "css", "patch", "desktop", "yaml"):
                    config(path, lang, source, records)
                else:
                    analyze(path, lang, source, records)
            if not records:
                raise ValueError("No entries for source file " + path)
            sources[path] = source
            lines = len(source.splitlines())
            for r in records:
                r["path"] = path
                if lang == "listing":
                    r["flags"].append("documentation example")
                describe(r)
            for ticket, name, status, title, doc, outcome in assigned.pop(path, []):
                matches = [r for r in records if r["kind"] in ("function", "method")
                           and (r["name"] == name or r["name"].endswith("::" + name))]
                if len(matches) != 1:
                    raise ValueError(f"{ticket} {path} {name}: {len(matches)} matches")
                item = matches[0]
                item["tickets"].append(ticket)
                links.append(dict(ticket=ticket, status=status, name=item["name"], path=path,
                                  line=item["start"], signals=item["flags"], title=title, spec=doc,
                                  intended=outcome))
            entries.extend(records)
        ids, purpose = owners.get(path, ("", ""))
        if path in files:
            raise ValueError(f"Duplicate path in inventory: {path}")
        files[path] = dict(path=path, scope=scope(path), lang=lang, bytes=len(data), lines=lines,
                           bodies=sum(r["kind"] in ("function", "method") for r in records),
                           entries=len(records), owners=ids, purpose=purpose,
                           sha256=hashlib.sha256(data).hexdigest())
    if assigned:
        raise ValueError("Unmatched files: " + str(list(assigned)))
    return dict(files=files, entries=entries, links=links, sources=sources)


def tabulate(rows):
    stream = io.StringIO()
    header = list(dict.fromkeys(key for row in rows for key in row))
    if "logic" in header:
        header = ["path"] + [k for k in header if k not in ("path", "logic")] + ["logic"]
    stream.write("\t".join(header) + "\n")
    for row in rows:
        cells = []
        for key in header:
            val = row.get(key, "")
            if isinstance(val, dict):
                val = json.dumps(val, ensure_ascii=False, separators=(",", ":"))
            if isinstance(val, list):
                val = " | ".join(val)
            cells.append(str(val).replace("\t", " ").replace("\r", " ").replace("\n", " "))
        stream.write("\t".join(cells) + "\n")
    return stream.getvalue()


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--check", action="store_true", help="Compare with the saved atlas")
    args = cli.parse_args()
    dataset = collect()
    payload = json.dumps(dataset, ensure_ascii=False, separators=(",", ":")).encode()
    template = (ROOT / "tools/code_index.html").read_text()
    page = template.replace("__PAYLOAD__", base64.b64encode(gzip.compress(
        payload, compresslevel=6, mtime=0)).decode())
    folder = ROOT / OUT
    products = {"files.tsv": tabulate(list(dataset["files"].values())),
                "functions.tsv": tabulate(dataset["entries"]),
                "tickets.tsv": tabulate(dataset["links"]), "index.html": page}
    stale = []
    for name, content in products.items():
        dest = folder / name
        if args.check:
            if not dest.is_file() or dest.read_bytes() != content.encode():
                stale.append(name)
        else:
            folder.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(content.encode())
    if stale:
        raise SystemExit("Stale products: " + ", ".join(stale))
    print("Checked" if args.check else "Wrote", len(dataset["files"]), "inventory records,",
          len(dataset["sources"]), "source units,", len(dataset["links"]), "ticket mappings")
    print(Counter(r["kind"] for r in dataset["entries"]))
