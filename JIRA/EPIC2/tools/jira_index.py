#!/usr/bin/env python3
"""Index immutable requirements and current Jira tutorials; validate traceability.

Preparation tooling only. No network, product effects, tests or remote Jira writes.
"""
from __future__ import annotations
import argparse
import csv
import hashlib
import io
import json
import re
import sys
import zipfile
from collections import Counter, defaultdict, deque
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[1]
INDEX = ROOT / 'docs/jira-index/index.json'
MAX_MEMBER_BYTES = 32 * 1024 * 1024
MAX_ARCHIVE_DEPTH = 8


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def text_bytes(data: bytes) -> str | None:
    try:
        value = data.decode('utf-8-sig')
        return value if '\x00' not in value else None
    except UnicodeDecodeError:
        return None


def source_record(path: str, data: bytes, kind: str) -> dict:
    text = text_bytes(data)
    headings = []
    analytics = []
    if text is not None:
        for number, line in enumerate(text.splitlines(), 1):
            match = re.match(r'^(#{1,6})\s+(.+)', line)
            if match:
                headings.append({'line': number, 'depth': len(match[1]), 'title': match[2]})
        if path.endswith('.csv'):
            for row in csv.DictReader(io.StringIO(text)):
                if row.get('analytics_id'):
                    analytics.append({'analytics_id': row['analytics_id'], 'category': row.get('category', ''), 'record_or_event': row.get('record_or_event', '')})
    return {'source_id': 'SRC-' + digest(path.encode())[:12], 'path': path, 'kind': kind,
            'sha256': digest(data), 'size_bytes': len(data), 'line_count': len(text.splitlines()) if text is not None else None,
            'headings': headings, 'analytics': analytics}


def archive_records(path: str, data: bytes, depth: int = 0) -> list[dict]:
    if depth >= MAX_ARCHIVE_DEPTH:
        raise ValueError(f'Archive depth exceeds supported limit: {path}')
    result = []
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        for info in sorted(archive.infolist(), key=lambda x: x.filename):
            if info.is_dir():
                continue
            name = PurePosixPath(info.filename)
            if name.is_absolute() or '..' in name.parts or ((info.external_attr >> 16) & 0o170000) == 0o120000:
                raise ValueError(f'Unsafe archive member: {path}!{info.filename}')
            if info.file_size > MAX_MEMBER_BYTES:
                raise ValueError(f'Archive member too large for this catalog: {info.filename}')
            content = archive.read(info)
            member = f'{path}!{info.filename}'
            result.append(source_record(member, content, 'archive-member'))
            if info.filename.lower().endswith('.zip'):
                result.extend(archive_records(member, content, depth + 1))
    return result


def inventory() -> list[dict]:
    paths = []
    for relative in ['reference', 'planning/authoring', 'prod/planning/tickets', 'prod/planning/stories', 'prod/planning/epics']:
        folder = ROOT / relative
        if folder.exists():
            paths.extend(p for p in folder.rglob('*') if p.is_file())
    for relative in ['AGENTS.md', 'planning/task_seed.json', 'planning/authoring_schema.json', 'prod/planning/issues.json', 'prod/planning/gates.json', 'docs/SOURCE_DECISIONS.md']:
        p = ROOT / relative
        if p.exists():
            paths.append(p)
    records = []
    for path in sorted(set(paths)):
        relative = path.relative_to(ROOT).as_posix()
        content = path.read_bytes()
        records.append(source_record(relative, content, 'archive' if path.suffix.lower() == '.zip' else 'file'))
        if path.suffix.lower() == '.zip':
            records.extend(archive_records(relative, content))
    return records


def read_source(path: str) -> str:
    parts = path.split('!')
    initial = (ROOT / parts[0]).resolve()
    if not initial.is_relative_to(ROOT):
        raise ValueError('Source path must remain inside this package')
    data = initial.read_bytes()
    for member in parts[1:]:
        with zipfile.ZipFile(io.BytesIO(data)) as archive:
            data = archive.read(member)
    result = text_bytes(data)
    if result is None:
        raise ValueError('This source is binary; use its indexed member or metadata')
    return result


def issues() -> list[dict]:
    path = ROOT / 'prod/planning/issues.json'
    return json.loads(path.read_text())['issues'] if path.exists() else []


def tasks() -> list[dict]:
    return [row for row in issues() if row['issue_type'] == 'Sub-task']


def resolve_workspace(value: str) -> Path:
    path = (ROOT / value).resolve()
    if not path.is_relative_to(ROOT):
        raise ValueError('Workspace must be within package')
    return path


def literal_tsv(path: Path, columns: int) -> list[list[str]]:
    rows = []
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if not line:
            continue
        row = line.split('\t')
        if len(row) != columns:
            raise ValueError(f'{path}:{number} requires {columns} literal tab-separated fields')
        rows.append(row)
    return rows


def progress(workspace: Path) -> dict[str, list[str]]:
    path = workspace / 'planning/progress.tsv'
    if not path.exists():
        return {}
    rows = literal_tsv(path, 5)
    result = {}
    for row in rows:
        if row[0] in result:
            raise ValueError('Duplicate progress ID: ' + row[0])
        result[row[0]] = row
    return result


def topological(rows: list[dict]) -> tuple[list[str], list[str]]:
    known = {row['id'] for row in rows}
    remaining = {row['id']: set(row.get('prerequisites', [])) for row in rows}
    unknown = sorted({dep for deps in remaining.values() for dep in deps if dep not in known})
    if unknown:
        return [], ['Unknown prerequisites: ' + ', '.join(unknown)]
    order = []
    ready = sorted(key for key, deps in remaining.items() if not deps)
    while ready:
        key = ready.pop(0)
        order.append(key)
        remaining.pop(key)
        for candidate, deps in remaining.items():
            deps.discard(key)
        ready = sorted(key for key, deps in remaining.items() if not deps)
    return order, ['Dependency cycle: ' + ', '.join(sorted(remaining))] if remaining else []


def capture_rows() -> list[dict]:
    path = ROOT / 'reference/source/Nexyra_Analytics_Capture_Catalog.csv'
    with path.open(newline='') as stream:
        return list(csv.DictReader(stream))


def validate_plan() -> list[str]:
    problems = []
    all_issues = issues()
    leaf = tasks()
    if not all_issues:
        return ['No canonical issues.json exists']
    ids = [x['id'] for x in all_issues]
    if len(ids) != len(set(ids)):
        problems.append('Duplicate issue IDs')
    known = set(ids)
    for issue in all_issues:
        if issue.get('parent_id') and issue['parent_id'] not in known:
            problems.append(f"{issue['id']}: missing parent")
        path = ROOT / issue['ticket_path']
        if not path.exists():
            problems.append(f"{issue['id']}: missing tutorial file")
    order, dependency_problems = topological(leaf)
    problems.extend(dependency_problems)
    captures = {x['analytics_id'] for x in capture_rows()}
    covered = set()
    manifest = ROOT / 'prod/planning/entrypoints.tsv'
    mapped = {}
    if manifest.exists():
        for row in literal_tsv(manifest, 4):
            if row[0] in mapped:
                problems.append(f'Duplicate mapping: {row[0]}')
            else:
                mapped[row[0]] = row
    manifest_path = ROOT / 'prod/planning/manifest.tsv'
    acceptance_path = ROOT / 'prod/planning/acceptance.tsv'
    expected_manifest = [[row['id'], row['story_id'], row['title'], row['source_path'].removeprefix('prod/'), row['function'], str(len(row['acceptance_criteria']))] for row in leaf]
    expected_acceptance = [[row['id'], f"{row['id']}-AC{index:02d}", criterion] for row in leaf for index, criterion in enumerate(row['acceptance_criteria'], 1)]
    if not manifest_path.exists() or literal_tsv(manifest_path, 6) != expected_manifest:
        problems.append('manifest.tsv diverges from canonical issues.json')
    if not acceptance_path.exists() or literal_tsv(acceptance_path, 3) != expected_acceptance:
        problems.append('acceptance.tsv diverges from canonical issues.json')
    seeds = {row['id']: row for row in json.loads((ROOT / 'planning/task_seed.json').read_text())}
    required_keys = json.loads((ROOT / 'planning/authoring_schema.json').read_text())['required_keys']
    records = progress(ROOT / 'prod')
    if set(records) != {row['id'] for row in leaf}:
        problems.append('Progress keys differ from leaf task keys')
    if set(mapped) != {row['id'] for row in leaf}:
        problems.append('Entrypoint keys differ from leaf task keys')
    for row in leaf:
        key = row['id']
        expected_mapping = [key, row['source_path'].removeprefix('prod/'), row['function'], str(len(row['acceptance_criteria']))]
        if mapped.get(key) != expected_mapping:
            problems.append(f'{key}: entrypoint mapping diverges from canonical issue')
        seed = seeds.get(key)
        if seed is None:
            problems.append(f'{key}: absent from reviewed task seed')
        else:
            authored = json.loads((ROOT / 'planning/authoring' / seed['owner'] / (key + '.json')).read_text())
            for field in required_keys:
                value = authored.get(field)
                if field == 'acceptance_criteria' and isinstance(value, list):
                    value = [' '.join(item.replace('\t', ' ').split()) for item in value]
                if field in {'prerequisites', 'capture_ids'} and isinstance(value, list):
                    value = sorted(set(value))
                if value != row.get(field):
                    problems.append(f'{key}: authoring field {field} differs from canonical issue; review and render')
        source = ROOT / row['source_path']
        code = source.read_text() if source.exists() else ''
        tutorial = (ROOT / row['ticket_path']).read_text() if (ROOT / row['ticket_path']).exists() else ''
        if not re.search(r'pub\s+fn\s+' + re.escape(row['function']) + r'\s*\(', code):
            problems.append(f'{key}: missing mapped Rust function')
        for index, criterion in enumerate(row['acceptance_criteria'], 1):
            token = f'{key}-AC{index:02d}'
            if token not in code or criterion not in code:
                problems.append(f'{key}: Rustdoc mismatch for {token}')
            if token not in tutorial or criterion not in tutorial:
                problems.append(f'{key}: tutorial mismatch for {token}')
        for ref in row['source_refs']:
            if not (ROOT / 'reference/source' / ref['file']).is_file():
                problems.append(f"{key}: unknown source file {ref['file']}")
        row_captures = set(row.get('capture_ids', []))
        if not row_captures <= captures:
            problems.append(f'{key}: unknown analytics capture IDs')
        covered.update(row_captures)
        record = records.get(key, [])
        if len(record) != 5:
            problems.append(f'{key}: progress must contain 5 fields')
        else:
            status = record[4]
            if status not in {'Remaining', 'Partial', 'CodeComplete', 'UAT'}:
                problems.append(f'{key}: unknown progress status')
            if status in {'CodeComplete', 'UAT'} and record[2] != 'None':
                problems.append(f'{key}: complete status has remaining implementation')
            if status in {'CodeComplete', 'UAT'} and 'CCP2 scaffold: runtime implementation pending.' in code:
                problems.append(f'{key}: pending scaffold cannot be complete')
            evidence = (ROOT / 'prod' / record[3]).resolve()
            if not evidence.is_relative_to(ROOT / 'prod') or not evidence.is_file():
                problems.append(f'{key}: invalid evidence path')
            elif status == 'UAT':
                content = evidence.read_text()
                if 'Human acceptance: accepted' not in content or not re.search(r'Accepted by:\s+\S+', content) or not re.search(r'Accepted at:\s+\S+', content):
                    problems.append(f'{key}: UAT lacks human acceptance record')
    for missing in sorted(captures - covered):
        problems.append(f'Unmapped analytics capture: {missing}')
    return problems


def build() -> int:
    records = inventory()
    payload = {'schema_version': 1, 'scope': 'reference files and all nested ZIP members; current epic/story/tutorial/issue/gate sources', 'records': records}
    INDEX.parent.mkdir(parents=True, exist_ok=True)
    INDEX.write_text(json.dumps(payload, indent=2, ensure_ascii=False) + '\n')
    rows = ['# Complete source and Jira catalog', '', 'Generated by `python3 tools/jira_index.py build`. Source hashes establish exact indexed bytes, not runtime completion.', '',
            '## Start here', '', '[Evaluation](../ANALYSIS_AND_EVALUATION.md) · [Domain studies](../jira-study/README.md) · [Execution order](../../JIRA/EXECUTION_ORDER.md) · [Source decisions](../SOURCE_DECISIONS.md)', '',
            '## Indexed sources', '', '| Source ID | Path / archive member | Bytes | Lines | SHA-256 |', '|---|---|---:|---:|---|']
    for item in records:
        path = item['path']
        label = f'`{path}`' if '!' in path else f'[{path}](../../{path})'
        rows.append(f"| {item['source_id']} | {label} | {item['size_bytes']} | {item['line_count'] if item['line_count'] is not None else 'binary'} | `{item['sha256']}` |")
    rows += ['', '## Source section index', '']
    for item in records:
        if not item['path'].startswith('reference/source/'):
            continue
        rows += [f"### {Path(item['path']).name}", '', f"Source ID: `{item['source_id']}`. Use `read` to inspect full original text.", '']
        for heading in item['headings']:
            rows.append(f"- Line {heading['line']}: {heading['title']}")
        for capture in item['analytics']:
            rows.append(f"- {capture['analytics_id']}: {capture['category']} — {capture['record_or_event']}")
        rows.append('')
    all_issues = issues()
    rows += ['## Current Jira hierarchy', '', '| Local ID | Type | Parent | Title |', '|---|---|---|---|']
    for item in all_issues:
        rows.append(f"| [{item['id']}](../../{item['ticket_path']}) | {item['issue_type']} | {item.get('parent_id') or '—'} | {item['title']} |")
    rows += ['', '## Analytics capture coverage', '', '| Capture | Record family | Owning / contributing task IDs |', '|---|---|---|']
    coverage = defaultdict(list)
    for task in tasks():
        for capture in task.get('capture_ids', []):
            coverage[capture].append(task['id'])
    coverage_path = ROOT / 'prod/planning/capture-coverage.tsv'
    coverage_path.parent.mkdir(parents=True, exist_ok=True)
    with coverage_path.open('w', newline='') as stream:
        writer = csv.writer(stream, delimiter='\t')
        writer.writerow(['analytics_id', 'category', 'record_or_event', 'task_ids'])
        for capture in capture_rows():
            owners = ', '.join(sorted(coverage[capture['analytics_id']]))
            writer.writerow([capture['analytics_id'], capture['category'], capture['record_or_event'], owners])
            rows.append(f"| {capture['analytics_id']} | {capture['record_or_event']} | {owners or '**UNMAPPED**'} |")
    (INDEX.parent / 'CATALOG.md').write_text('\n'.join(rows) + '\n')
    print(f'Indexed {len(records)} source records, {len(all_issues)} issues and {len(capture_rows())} analytics definitions.')
    return 0


def check() -> int:
    if not INDEX.exists():
        print('Index missing; run build after reviewing sources.', file=sys.stderr)
        return 1
    stored = {row['source_id']: row for row in json.loads(INDEX.read_text())['records']}
    current = {row['source_id']: row for row in inventory()}
    problems = []
    for key in sorted(set(current) - set(stored)):
        problems.append('Added source: ' + current[key]['path'])
    for key in sorted(set(stored) - set(current)):
        problems.append('Missing source: ' + stored[key]['path'])
    for key in sorted(set(stored) & set(current)):
        if stored[key]['sha256'] != current[key]['sha256']:
            problems.append('Changed source: ' + current[key]['path'])
    problems.extend(validate_plan())
    if problems:
        print('\n'.join(problems), file=sys.stderr)
        return 1
    print(f'PASS: {len(current)} sources current; {len(tasks())} mapped leaf tasks; all 90 capture definitions covered; exact acceptance text and local progress structurally consistent.')
    print('This check does not compile Rust, certify runtime behavior, verify live provider access or grant human UAT.')
    return 0


def section_excerpt(file: str, section: str) -> str:
    content = read_source('reference/source/' + file)
    if file.endswith('.csv'):
        matches = [row for row in csv.DictReader(io.StringIO(content)) if row.get('analytics_id') in section]
        return '\n'.join(json.dumps(row, indent=2, ensure_ascii=False) for row in matches) if matches else content
    lines = content.splitlines()
    normalize = lambda text: re.sub(r'[^a-z0-9]+', ' ', text.lower()).strip()
    query = normalize(section)
    headers = [(i, len(match[1]), match[2]) for i, line in enumerate(lines) if (match := re.match(r'^(#{1,6})\s+(.+)', line))]
    matches = [row for row in headers if query in normalize(row[2]) or normalize(row[2]) in query]
    if not matches:
        number = re.search(r'(?:section\s*|§\s*|^)(\d+)(?:\.|\b)', section.lower())
        if number:
            matches = [row for row in headers if re.match(re.escape(number[1]) + r'\.', row[2])]
    if not matches:
        return f'Exact subsection unresolved; full original source follows for review.\n\n{content}'
    start, depth, _ = matches[0]
    end = next((i for i, d, title in headers if i > start and d <= depth), len(lines))
    return '\n'.join(f'{i+1:04d}: {lines[i]}' for i in range(start, end))


def show_task(key: str, workspace: str, all_sources: bool) -> int:
    row = next((item for item in issues() if item['id'] == key), None)
    if not row:
        print('Unknown issue ID: ' + key, file=sys.stderr)
        return 1
    print((ROOT / row['ticket_path']).read_text())
    print('\n## Live local status\n')
    print('\t'.join(progress(resolve_workspace(workspace)).get(key, [key, 'Hierarchy record; no separate leaf count'])))
    downstream = [task['id'] for task in tasks() if key in task.get('prerequisites', [])]
    print('\nDownstream prerequisites: ' + (', '.join(downstream) or 'None'))
    if row.get('source_path'):
        print(f"Mapped entrypoint: {row['source_path']}::{row['function']}")
    if all_sources:
        for ref in row.get('source_refs', []):
            print(f"\n## Original source: {ref['file']} / {ref['section']}\n")
            print(section_excerpt(ref['file'], ref['section']))
    return 0


def find(query: str) -> int:
    terms = [x.lower() for x in query.split()]
    results = []
    for record in inventory():
        if record['line_count'] is None:
            continue
        content = read_source(record['path'])
        for number, line in enumerate(content.splitlines(), 1):
            if all(term in line.lower() for term in terms):
                results.append((record['source_id'], record['path'], number, line))
    for source_id, path, number, line in results[:100]:
        print(f'{source_id}\t{path}:{number}\t{line[:600]}')
    print(f'{len(results)} matching lines; displayed {min(100,len(results))}. Read the full owning ticket before implementation.')
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='command', required=True)
    sub.add_parser('build')
    sub.add_parser('check')
    task_parser = sub.add_parser('task')
    task_parser.add_argument('id')
    task_parser.add_argument('--workspace', default='prod')
    task_parser.add_argument('--all-sources', action='store_true')
    search = sub.add_parser('find')
    search.add_argument('query')
    read = sub.add_parser('read')
    read.add_argument('source')
    read.add_argument('--start', type=int, default=1)
    read.add_argument('--end', type=int)
    args = parser.parse_args()
    try:
        if args.command == 'build': return build()
        if args.command == 'check': return check()
        if args.command == 'task': return show_task(args.id, args.workspace, args.all_sources)
        if args.command == 'find': return find(args.query)
        source = args.source
        if source.startswith('SRC-'):
            record = next((x for x in inventory() if x['source_id'] == source), None)
            if record is None: raise ValueError('Unknown source ID')
            source = record['path']
        lines = read_source(source).splitlines()
        if args.start < 1 or (args.end is not None and args.end < args.start):
            raise ValueError('Invalid line bounds')
        for index in range(args.start - 1, min(args.end or len(lines), len(lines))):
            print(f'{index+1:04d}: {lines[index]}')
        return 0
    except (ValueError, OSError, KeyError, zipfile.BadZipFile) as error:
        print(f'Index error: {error}', file=sys.stderr)
        return 1


if __name__ == '__main__':
    raise SystemExit(main())
