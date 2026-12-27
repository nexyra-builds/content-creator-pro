#!/usr/bin/env python3
"""Portable local metadata report writer when Rust tooling is unavailable.

This does not substitute for cargo checks or certify feature behavior.
"""
import argparse
import csv
from pathlib import Path
from collections import Counter
import jira_index

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--write', action='store_true')
    args = parser.parse_args()
    problems = jira_index.validate_plan()
    if problems:
        raise SystemExit('\n'.join(problems))
    tasks = jira_index.tasks()
    progress = jira_index.progress(ROOT / 'prod')
    counts = Counter(row[4] for row in progress.values())
    register = ['# Phase 2 implementation register', '', 'Generated from local progress metadata. Original293 tickets and hierarchy issues are excluded. This is not a behavior certification.', '', '| ID | Story | Title | Status | Delivered | Remaining | Evidence |', '|---|---|---|---|---|---|---|']
    ownership = ['# Primary function ownership', '', '| Task | Workspace-relative source | Function | Acceptance count |', '|---|---|---|---:|']
    checklist = ['# Requirement checklist', '', 'Items reflect local task status, not independent behavioral certification. Human UAT requires its own evidence.', '']
    clean = lambda value: value.replace('|', '\\|')
    for task in tasks:
        key = task['id']
        row = progress[key]
        source = task['source_path'].removeprefix('prod/')
        register.append(f"| [{key}](tickets/{key}.md) | {task['story_id']} | {clean(task['title'])} | {row[4]} | {clean(row[1])} | {clean(row[2])} | [{row[3]}]({row[3].removeprefix('planning/')}) |")
        ownership.append(f"| {key} | [{source}](../{source}) | `{task['function']}` | {len(task['acceptance_criteria'])} |")
        for number, criterion in enumerate(task['acceptance_criteria'], 1):
            checked = 'x' if row[4] in {'CodeComplete', 'UAT'} else ' '
            checklist.append(f'- [{checked}] **{key}-AC{number:02d}** {criterion}')
    register.extend(['', '## Counts', '', '| Status | Count |', '|---|---:|'])
    for status in ['CodeComplete', 'Partial', 'Remaining', 'UAT']:
        register.append(f'| {status} | {counts[status]} |')
    register.append(f'| Total leaf tasks | {len(tasks)} |')
    if args.write:
        for name, lines in [('REGISTER.md', register), ('OWNERSHIP.md', ownership), ('CHECKLIST.md', checklist)]:
            (ROOT / 'prod/planning' / name).write_text('\n'.join(lines) + '\n')
    print({'leaf_tasks':len(tasks), **{status:counts[status] for status in ['CodeComplete','Partial','Remaining','UAT']}})
    print('Metadata only; no Rust compilation or runtime verification is implied.')


if __name__ == '__main__':
    main()
