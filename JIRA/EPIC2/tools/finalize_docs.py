#!/usr/bin/env python3
"""Render package navigation and dependency studies from the approved local plan."""
import json
from collections import defaultdict
from pathlib import Path
import jira_index
from render_package import STORIES

ROOT=Path(__file__).resolve().parents[1]


def save(relative, content):
    path=ROOT/relative
    path.parent.mkdir(parents=True,exist_ok=True)
    path.write_text(content,encoding='utf-8')


def main():
    progress_path=ROOT/'prod/planning/progress.tsv'
    if progress_path.exists() and any(line and line.split('\t')[-1]!='Remaining' for line in progress_path.read_text().splitlines()):
        raise SystemExit('Initial documentation renderer refuses to run after runtime progress begins. Maintain actual state/evidence explicitly.')
    issues=jira_index.issues()
    tasks=jira_index.tasks()
    order,problems=jira_index.topological(tasks)
    if problems: raise SystemExit('\n'.join(problems))
    by_id={row['id']:row for row in tasks}
    gates=[
      ('G-BASELINE-293','Global runtime start','Original279+14 tickets are code complete, working end to end and accepted against their existing production/HPC requirements.','ExternalUnverified','CCP2-158'),
      ('G-YOUTUBE-UPLOAD','Enable direct hosting','Actual creator grant, approved application/account capability, direct media route and processing reconciliation are verified.','Unverified','CCP2-108;CCP2-109'),
      ('G-PROVIDER-PUBLISH','Enable each destination','Its actual scopes, account roles, API/MCP schemas, policy and selected promotional format are verified.','Unverified','CCP2-105;CCP2-112;CCP2-113;CCP2-114;CCP2-115;CCP2-116;CCP2-117'),
      ('G-REDDIT-APPROVAL','Enable Reddit automation','Written commercial/programmatic route and allowed community behavior are established for this integration.','Unverified','CCP2-116'),
      ('G-TIKTOK-OUTBOUND','Advertise TikTok one-click acquisition','Actual approved account/format supplies the required outbound behavior; photo-upload capability alone is insufficient.','Unverified','CCP2-115'),
      ('G-PLAYER-DATA-USE','Enable conditional player analysis','Exact collection, derivation, retention, joins and exports are permitted for the intended use.','Unverified','CCP2-133;CCP2-134;CCP2-157'),
      ('G-OUTCOME-AUTHORITY','Claim verified paid outcomes','Business source authenticity, status semantics, identity/history coverage, correction reconciliation and maturation are established.','Unverified','CCP2-141;CCP2-142;CCP2-143;CCP2-145'),
      ('G-STATISTICAL-QUALIFICATION','Declare experimental adoption','Prespecified design, estimator qualification, original denominator, missingness, quality and maturity rules have real evidence.','Unverified','CCP2-127;CCP2-130;CCP2-131;CCP2-132'),
      ('G-UPSTREAM-EXPERIMENT','Claim causal social acquisition','A separately evidenced upstream assignment/exposure design exists. The agreed website-only data does not establish causal feed CTR or poster performance.','UnavailableInCurrentScope','CCP2-127;CCP2-132;CCP2-158'),
      ('G-PERSISTENCE','Claim complete recovery','Actual schema migrations, required assets, durable cloud state and applicable desktop Save/Auto-save/snapshot/restore coverage are evidenced.','Unverified','CCP2-155'),
      ('G-PRODUCTION-DEPLOY','Deploy new paid service','Reviewed environment configuration, secrets, account approvals, operations, rollback and explicit deployment authority are recorded.','Unverified','CCP2-156;CCP2-157;CCP2-158'),
      ('G-PERFORMANCE','Publish performance claims','Comparable actual measurements retain revisions, hardware, commands, workload, cache state, samples and raw results.','Unverified','CCP2-158'),
      ('G-HUMAN-UAT','Record human acceptance','A human acceptance record identifies person, time, scope and supporting evidence.','Unverified','CCP2-158'),
    ]
    gate_path=ROOT/'prod/planning/gates.json'
    if not gate_path.exists():
        save('prod/planning/gates.json',json.dumps({'schema_version':1,'gates':[{'gate_id':i,'applies_to':a,'required_evidence':e,'status':s,'owner_tasks':o.split(';'),'evidence_reference':None} for i,a,e,s,o in gates]},indent=2)+'\n')
    instructions=['# Execution order and dependency contracts','','The original 293-ticket gate is external and unverified. This order is for the new Phase 2 implementation after that gate is satisfied. Planning/scaffold preparation is already authorized. Local IDs are not remote Jira keys.','','## Dependency order','','The order below is a topological order of hard implementation prerequisites. Tutorials separately name integration partners; a handshake between components is not automatically a circular build prerequisite. Conditional provider/data gates remain applicable even after prerequisites are implemented.','','| Order | Task | Story | Prerequisites |','|---:|---|---|---|']
    for number,key in enumerate(order,1):
        row=by_id[key]
        instructions.append(f"| {number} | [{key} — {row['title']}](../{row['ticket_path']}) | {row['story_id']} | {', '.join(row['prerequisites']) or 'Declared shared contracts'} |")
    stages=[]
    pending={row['id']:set(row['prerequisites']) for row in tasks}
    completed=set()
    while pending:
        ready=sorted(key for key,deps in pending.items() if deps<=completed)
        if not ready: raise SystemExit('Dependency cycle while grouping stages')
        stages.append(ready)
        completed.update(ready)
        for key in ready: pending.pop(key)
    instructions+=['','## Parallel-ready layers','','A layer is a dependency opportunity, not a worker-count recommendation. Keep workspace, file ownership, provider budgets and resource limits intact.','']
    instructions += [f"- Layer {index}: {', '.join(layer)}" for index,layer in enumerate(stages,1)]
    instructions += ['','## Core vertical slice','','Follow the prerequisites for workspace/authorization, frozen creative, direct host upload, one supported promotional route, verified destination, installed SDK, stable assignment, authoritative payment, cohort/quality/result, evidence packet and exact desktop edit. Add optional referrals, questions and SEO through their own capability and source contracts. Do not label that first slice as completion of every destination or all 58 tasks.','']
    save('JIRA/EXECUTION_ORDER.md','\n'.join(instructions))
    save('JIRA/README.md','# Phase 2 Jira planning package\n\nStart with [the Epic](../prod/planning/epics/CCP2-1.md), [execution order](EXECUTION_ORDER.md), [catalog](../docs/jira-index/CATALOG.md) and [import guide](../docs/JIRA_IMPORT.md).\n\nThe original 293 ticket register is not supplied or modified. New local issues contain 1 Epic,12 Stories and 58 implementation Sub-tasks. The code/progress register counts only the58 leaves. The hierarchy and complete descriptions are also in `prod/planning/issues.json` and `prod/planning/jira-import.csv`.\n')
    study_index=['# Domain studies','','These studies organize the original requirements and the current implementation contracts. Read the complete linked tutorials before modifying code. Source decisions take precedence over superseded statements; archived files remain unchanged.','','| Story | Study | Leaf tasks |','|---|---|---:|']
    for number,title,benefit,flow,handoff in STORIES:
        key=f'CCP2-{number}'
        members=[row for row in tasks if row['story_id']==key]
        study_index.append(f'| {key} | [{title}]({key}.md) | {len(members)} |')
        rows=[f'# Domain study: {title}','','## Outcome and source interpretation','',benefit,'',flow,'',handoff,'','## Detailed requirement owners','','| Owner | Function | Dependencies |','|---|---|---|']
        rows += [f"| [{row['id']}](../../{row['ticket_path']}) | `{row['function']}` | {', '.join(row['prerequisites']) or 'None'} |" for row in members]
        rows += ['','## Durable-state and failure boundaries','']
        for row in members:
            records=', '.join(item['record'] for item in row['persistence'])
            rows += [f"### {row['id']}",'',f'Planned state: {records}. Actual persistence is unimplemented in this scaffold.','']
            rows += [f"- {item['condition']}: {item['behavior']}" for item in row['failure_modes'][:2]]
            rows += ['']
        refs=sorted({(item['file'],item['section'],item['note']) for row in members for item in row['source_refs']})
        rows += ['## Original sources to consult','']
        rows += [f'- `{file}` — {section}: {note}' for file,section,note in refs]
        rows += ['','## Completion boundary','','The mapped Rust function is only the primary owner. The tutorial handoff identifies actual server, browser, desktop or provider wiring. Every acceptance criterion must be satisfied with actual implementation and relevant existing-check evidence; a source stub, plan or build is not the user outcome. Keep account approvals and human qualification honest.','']
        save(f'docs/jira-study/{key}.md','\n'.join(rows))
    save('docs/jira-study/README.md','\n'.join(study_index)+'\n')
    gate_rows=['# Qualification and release gates','','The states below identify unverified evidence or capabilities unavailable in the current scope. These records are independent of feature implementation status. Optional gates apply only to their enabled capability; the original 293 gate applies to Phase 2 runtime work as a whole.','','| Gate | Applies to | Required evidence | Current status |','|---|---|---|---|']
    gate_rows += [f"| {row['gate_id']} | {row['applies_to']} | {row['required_evidence']} | {row['status']} |" for row in json.loads(gate_path.read_text())['gates']]
    save('docs/QUALIFICATION_GATES.md','\n'.join(gate_rows)+'\n')
    ac_count=sum(len(row['acceptance_criteria']) for row in tasks)
    words=[len((ROOT/row['ticket_path']).read_text().split()) for row in tasks]
    save('README.md',f'''# Nexyra Content Creator Pro — Phase 2 engineering package

**Prepared 2026-12-26.** Indexed study, local Jira tutorial hierarchy and Rust implementation scaffold for the optional paid cloud distribution / causal business-optimization service.

## What is delivered

- Original EPIC2 archive and its 3 exact extracted research/specification files.
- One Epic (`CCP2-1`),12 Stories (`CCP2-2` through `CCP2-13`) and 58 detailed implementation Sub-tasks (`CCP2-101` through `CCP2-158`).
- {ac_count} numbered leaf acceptance criteria copied exactly into their mapped Rustdoc comments.
- 58 pending primary Rust functions across cloud, desktop-bridge and browser-state crates, plus shared contracts and a local planning utility.
- Complete source/section/analytics catalog, all 90 capture definitions mapped to owners, dependency order, domain studies, persistence inventory, progress/evidence templates and import worksheet.
- Adapted `AGENTS.md`, explicit source-conflict decisions and qualification gates.

The tutorial files contain {min(words):,}–{max(words):,} words each in this delivered revision. Each specifies inputs, outputs, step-by-step logic, algorithm/state progression, failures, durable state, acceptance and actual integration handoff. These are implementation instructions, not claims that the behavior exists.

## Start here

1. Read [AGENTS.md](AGENTS.md), [analysis/evaluation](docs/ANALYSIS_AND_EVALUATION.md) and [source decisions](docs/SOURCE_DECISIONS.md).
2. Open [the complete catalog](docs/jira-index/CATALOG.md), [Epic](prod/planning/epics/CCP2-1.md) and [execution order](JIRA/EXECUTION_ORDER.md).
3. Read [architecture](docs/ARCHITECTURE.md), [integration handoff](docs/INTEGRATION_HANDOFF.md), [domain studies](docs/jira-study/README.md) and [persistence requirements](docs/PROJECT_STATE_PERSISTENCE.md).
4. Inspect [the actual verification report](docs/VERIFICATION.md) before treating any check as performed.

## Index and inspect a task

```bash
python3 tools/jira_index.py check
python3 tools/jira_index.py task CCP2-128 --workspace prod
python3 tools/jira_index.py task CCP2-117 --workspace prod --all-sources
python3 tools/jira_index.py find "outcome unknown"
```

## Rust checks when a toolchain is available

```bash
cd prod
cargo check --locked --workspace
cargo fmt --all -- --check
cargo run --locked -p creator-plan -- --write
```

The workspace declares Rust 2021 and minimum Rust 1.75 and currently uses only the standard library and local path dependencies. This is a portability choice for the scaffold, not a selection of production networking/database/crypto libraries. Those belong to the owning implementation tutorials. No test suite is authored or invoked.

The portable metadata command `python3 tools/plan_status.py --write` is available from the package root. It validates local planning state; it does not replace Rust compilation or runtime qualification.

## Current implementation status

| Status | Leaf tasks |
|---|---:|
| Code complete | 0 |
| Partial | 0 |
| Remaining | 58 |
| Human UAT | 0 |

Every runtime entrypoint returns `TaskError::NotImplemented` with its task ID. The original 293 tickets are a separate unverified external gate and are not counted here. The existing desktop source repository, production accounts and installer pipeline are not present. Do not replace that repository with this scaffold.

## Jira and artifact maintenance

Local IDs are planning identifiers; no remote Jira issues were created. See [the import guide](docs/JIRA_IMPORT.md). Preserve local-to-remote mappings and exact acceptance text if the destination server assigns new keys.

`planning/authoring/` holds the detailed authoring records. `tools/render_package.py` renders them and protects modified Rust files from overwrite. `tools/jira_index.py build` only rebuilds catalogs after a reviewed requirement change. Existing progress is never silently reset by rendering. The delivery file manifest describes this ZIP's bytes; later engineering changes naturally change those hashes.
''')
    save('prod/planning/FORMAT.md','''# Local planning formats

All TSV files use actual tab characters and UTF-8. `progress.tsv`, `entrypoints.tsv`, `manifest.tsv` and `acceptance.tsv` are headerless. The capture-coverage and remote-Jira-map tables have headers.

- progress: task ID; delivered behavior; remaining implementation; workspace-relative evidence path; status.
- entrypoints: task ID; workspace-relative source; function name; acceptance count.
- manifest: task ID; story ID; title; workspace-relative source; function name; acceptance count.
- acceptance: task ID; exact acceptance ID; exact criterion text.

Statuses are Remaining, Partial, CodeComplete and UAT. Complete/UAT require literal `None` remaining. UAT additionally requires an actual recorded human acceptance. Pending skeleton markers prevent a bookkeeping transition to complete. These structural guards cannot certify behavior.

The canonical issue hierarchy is issues.json. Initial authoring is under the package-root planning/authoring directory; update that reviewed requirement source before rendering a changed tutorial/criterion. Every source_ref names an original supplied document and section/record. Exact source bytes and sections are cataloged independently.\n''')
    print(f'Finalized navigation/studies: {len(tasks)} tasks, {ac_count} acceptance criteria, {len(stages)} dependency layers.')


if __name__=='__main__':
    main()
