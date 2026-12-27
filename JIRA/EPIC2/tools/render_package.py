#!/usr/bin/env python3
"""Render approved authoring records into tutorials and initial Rust skeletons.

Refuses to overwrite modified Rust. Never changes original references or runtime
progress. Requirement changes belong in reviewed authoring records first.
"""
from __future__ import annotations
import csv
import hashlib
import io
import json
import re
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PLAN = ROOT / 'prod/planning'
BLUEPRINT = 'Nexyra_Premium_Video_Research_and_Product_Blueprint.md'
ANALYTICS = 'Nexyra_Analytics_and_Causal_Measurement_Specification.md'
CAPTURES = 'Nexyra_Analytics_Capture_Catalog.csv'

STORIES = [
 (2, 'Workspace subscription, identity and authorized connections',
  'A creator or agency can use a paid workspace, separate client boundaries and revocable desktop access while the existing free editor remains available offline.',
  'Begin with the workspace/client ownership and role records. Apply subscription events through a reconciled authoritative ledger, deriving entitlements instead of trusting a browser payment return. Device credentials represent Nexyra service access; creator OAuth grants represent a different external account authority. Neither belongs in public embed configuration. Every request must resolve the relevant tenant and actor before it schedules a provider or data action.',
  'A revoked device may no longer call paid endpoints, but its local projects and local export remain usable. Subscription cancellation, provider revocation and deleted workspace data are separate states. A provider reconnect does not grant new permissions silently. Follow a customer operation through the owning endpoint, stored decision and actual enforcement; an authorization helper alone does not finish this story.'),
 (3, 'Immutable source creative, transcript mapping and direct video hosting',
  'A creator approves a frozen local revision, maps its transcript/features to exported renditions, and uploads video directly to the selected YouTube account.',
  'Treat source files, export revisions, promotional images and uploaded rendition references as different objects. Preserve source-to-export interval mapping across trims, cuts and rate changes. The direct upload flow records acknowledged progress and resumes from authoritative provider state. Upload acceptance is distinct from provider processing and actual embed availability. The cloud may hold metadata and poster assets, never the full video stream.',
  'Trace a desktop revision from approval through export metadata, resumable transfer, processing reconciliation and the hosted reference used by an experiment. Preserve earlier revisions and explicitly handle replaced, unavailable or rejected hosted assets. The source feature registry supports exact future edits without assuming any derived feature caused a sale.'),
 (4, 'Capability-aware publishing, scheduling and provider recovery',
  'A creator approves one concrete promotional batch and receives truthful per-destination status, URLs and recovery options.',
  'Freeze the exact poster, title, description, CTA, destination and account before enqueueing. Resolve current capabilities and permissions per provider rather than treating credentials as a universal publishing interface. Commit an operation intent, dispatch the documented provider/API-or-MCP request, store the returned reference, and reconcile uncertain outcomes before retry. The queue records provider-native schedule versus future cloud action versus waiting for desktop versus manual handoff.',
  'Review each adapter tutorial before coding its mapping. LinkedIn external article, X image/link, Facebook Page link, TikTok photo, approved Reddit and official Product Hunt MCP have different prerequisites. TikTok outbound behavior must be established separately from photo-upload capability. Product Hunt uses its direct primary URL and exact-change approval. A generic custom adapter is a reviewed contract, not arbitrary user-supplied executable access.'),
 (5, 'Customer destinations, shortlinks and installed website experience',
  'A prospect follows an approved placement link to the customer page, sees the intended video experience and can immediately take the existing business action.',
  'Verify destination ownership, freeze route versions and preserve original placement separately from website embed placement. The resolver returns a redirect; it does not inject scripts. Install the public-site SDK and consent-aware initialization before collecting independent events or assigning an eligible visitor. Own-DOM callbacks report configured exposures and actions, while official iframe playback remains a separate interface.',
  'Trace redirect request, served redirect, actual arrival, configuration, owned element and CTA events separately. Scanners, absent SDK, lost tokens and direct Product Hunt routes produce incomplete attribution rather than fabricated identity. Browser/WASM bindings, bounded delivery and accessible fallbacks are required integration work, not fulfilled by a Rust state function alone.'),
 (6, 'Provenance-aware ingestion and conditional player evidence',
  'The service receives bounded, attributable observations and prevents data from being reused beyond its actual collection and analysis permissions.',
  'Validate a canonical envelope before accepting a batch, deduplicate by stable event/source identities, and retain correction lineage without counting replays twice. Schema evolution requires explicit migration and quarantine, with source and consent classifications preserved. Provider-player collection additionally requires a precise approved use profile before raw capture, derivation, joining or export.',
  'Independent website observations remain lower-trust than authorized business outcomes. Store occurrence time and receipt time separately. For conditional media-position mapping, carry sample age, rate, discontinuity and alignment uncertainty into any source interval; reject unsupported precision. A matching sentence and click remain an observation that can motivate an experiment.'),
 (7, 'Original-assignment causal experiments and honest decisions',
  'A business can compare frozen treatments under declared assignment and analysis rules and make a cost-aware adoption decision with visible uncertainty.',
  'Register eligibility, unit, allocation, exact treatment change, outcome window, practical threshold, guardrails and stopping rule before exposure. Persist a stable assignment transactionally and record actual delivery independently. Assemble matured outcomes over the original assigned population, preserving pending/unknown status. Compare rates or value per assigned unit; a30/70 split cannot be judged from raw outcome totals.',
  'Run allocation, source freshness, missingness and contamination gates before a winner interpretation. Use the declared estimator and uncertainty method; do not repeatedly peek with an ordinary fixed-sample rule or quietly introduce adaptive allocation. Display inconclusive, harmful or blocked results. Website assignment does not establish the effect of an earlier social poster or a later untested campaign.'),
 (8, 'Measured sharing, referrals and optional nonblocking questions',
  'Creators can measure observable referral value and learn from an optional question without fabricating completed shares or forcing visitors through a gate.',
  'Separate share intent, copied link, browser handoff and later referred arrival. Preserve opaque root/parent link lineage and independent recipient assignment; deduplicate business credit. Referral dependence affects both the experiment design and uncertainty, so record the declared cluster/credit/window rules before claiming incremental downstream value.',
  'The one-question panel is disabled by default, adjacent to the official player, dismissible and nonblocking. Its trigger identifies page elapsed time, media position or accumulated observed playback explicitly. Capture eligible, shown, answered, skipped and suppressed states. Evaluate poll-versus-none over all assigned units, not only responders.'),
 (9, 'Verified customer outcomes, contribution and existing CRM nurture',
  'The creator sees whether interest became useful demand, collected payment and durable customer value through existing authorized business systems.',
  'Normalize authoritative source records with stable business IDs and append/correction semantics. Link existing identity only through authorized deterministic references; preserve unknown linkage and first-payer history. Keep booking, activation, deal-won, payment, renewal and refund definitions distinct. Compute receipts and contribution with explicit currency, cost, period and adjustment rules.',
  'HubSpot mappings use actual object and association access, and one deal is not counted once for every contact. Mailchimp events target existing eligible members and preserve suppression; anonymous website activity never creates subscribers. Connector reconciliation, lag and outcome maturity must remain visible in causal cohorts and reports.'),
 (10, 'Customer-site SEO health and useful next-topic evidence',
  'The creator can find discoverability problems and relevant buyer questions without confusing aggregate search evidence with a person-level causal result.',
  'Version the canonical customer page, metadata, transcript, thumbnail and rendered embed state. Keep page indexing and video indexing separate. Ingest Search Console rows using the source reporting time zone, query scope, dimensions, interval and completeness rather than joining unlike totals.',
  'Topic candidates should identify a concrete buyer question, page and content gap with evidence. Missing query rows do not prove zero demand. Aggregate search data has no visitor/session key for naming an individual buyer query, and a website video experiment does not establish a search-ranking effect.'),
 (11, 'Permission-filtered AI recommendations and reversible exact edits',
  'A creator receives a specific, evidence-labeled change that maps back to the correct local timeline and can be reviewed, applied, undone and evaluated.',
  'Build a deterministic evidence packet with source IDs, current revision, metric definitions, population, uncertainty, maturity and allowed uses. The model explains and proposes; it does not invent statistics, permissions or causal evidence. Validate the structured response against both schema and domain constraints before displaying or applying it.',
  'An accepted edit creates an immutable manifest tied to a frozen source revision. Preview before/after and preserve undo/history. Additional creator changes are recorded so the later experiment is attributed to the actual treatment. Retain accepted, rejected, harmful and inconclusive recommendations; prior wins guide hypotheses rather than guarantee the next video.'),
 (12, 'Desktop reporting, useful maps and offline cloud integration',
  'The desktop explains the next action, experiment evidence and observed business journey while showing freshness, coverage and unavailable capabilities clearly.',
  'Build versioned report projections with explicit denominators and separate value definitions. The journey branches: visitors can convert before watching, book rather than pay, share, return or remain anonymous. Owned-element maps and separately permitted interval maps retain their respective meanings and gaps. Optional referral/player/SEO data can be unavailable without disabling the core paid-outcome report.',
  'The desktop uses revocable service access and a scoped cache. Cached content is labeled with its cutoff and cannot impersonate fresh outcomes. Network or paid-entitlement failure preserves unrestricted local creation/export; mutating cloud operations retain approval and reconciliation state. UI integration must use the actual existing application when that baseline is available.'),
 (13, 'Persistence, controlled effects, governance and release evidence',
  'The service and desktop integration can preserve state, bound work, recover uncertain effects and expose honest production readiness.',
  'Inventory logical state before choosing serialization and migration boundaries. The effect executor owns durable dispatch, lease/revision checks, cancellation, retries, receipt reconciliation and per-tenant budgets. Data-access policy is enforced at collection, storage, query, export and model boundaries; tenant/client scopes and retention travel with records.',
  'Release evaluation requires external evidence for the original 293 gate and applicable provider permissions, as well as actual supported workflows, restore behavior, operational monitoring and measured budgets. Pilot value and deployment/rollback evidence are recorded rather than inferred. Original installer authorization remains separate from new cloud production deployment.'),
]


def one_line(value: str) -> str:
    return ' '.join(value.replace('\t', ' ').split())


def save(path: Path, text: str):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding='utf-8')


def table_fields(fields: list[dict]) -> list[str]:
    rows = ['| Field | Rust type | Contract |', '|---|---|---|']
    rows += [f"| `{x['name']}` | `{x['type']}` | {one_line(x['description']).replace('|','/')} |" for x in fields]
    return rows


def task_markdown(task: dict) -> str:
    key = task['id']
    rows = [f"# {key} — {task['title']}", '', f"**Issue type:** Sub-task · **Parent story:** {task['story_id']} · **Epic:** CCP2-1", '',
            '**Initial status:** Remaining. This tutorial and its skeleton are planning artifacts; no runtime acceptance criterion is implemented or verified.', '',
            '## Intended outcome', '', task['summary'], '', '## Read before implementation', '',
            f"- Primary function: `{task['source_path']}::{task['function']}`.",
            '- Read the entire tutorial and its exact matching Rustdoc acceptance criteria together.',
            '- Read `AGENTS.md`, `docs/SOURCE_DECISIONS.md`, the applicable domain study and state-persistence inventory.',
            '- Runtime implementation is behind the external original 293-ticket gate; no gate satisfaction is inferred from this package.',
            '- Do not author new tests, test cases, synthetic fixtures or harnesses. Use existing relevant checks and record unavailable evidence.', '',
            '## Prerequisites and scope', '', ', '.join(task['prerequisites']) or 'No implementation predecessor; consume the declared shared contracts.', '',
            '### Original requirement references', '']
    rows += [f"- `{x['file']}` — {x['section']}: {x['note']}" for x in task['source_refs']]
    rows += ['', '**Analytics capture coverage:** ' + (', '.join(task['capture_ids']) or 'Operational contract; no standalone capture family.'), '',
             '## Inputs', ''] + table_fields(task['input_fields'])
    rows += ['', 'The immutable `ExecutionContext` separately supplies workspace/client, actor, operation identity, supplied clock and authorization/policy references.', '',
             '## Outputs and side-effect boundary', ''] + table_fields(task['output_fields'])
    rows += ['', 'Every output also carries `writes: Vec<PlannedWrite>` and `effects: Vec<EffectCommand>`. These are proposed transitions, not committed writes or successful provider receipts. Actual endpoint, browser, desktop and effect-executor integration described below remains required.', '',
             '## Implementation tutorial', '']
    for number, step in enumerate(task['implementation_steps'], 1):
        rows += [f"### Step {number}. {step['title']}", '', step['detail'], '']
    rows += ['## Algorithm / state progression', '', '```text', task['pseudocode'].rstrip(), '```', '',
             '## Failure and recovery behavior', '', '| Condition | Required behavior |', '|---|---|']
    rows += [f"| {one_line(x['condition']).replace('|','/')} | {one_line(x['behavior']).replace('|','/')} |" for x in task['failure_modes']]
    rows += ['', '## Persistence, schema and restore work', '', 'All coverage below is required implementation work. In this scaffold, actual Save/Auto-save/snapshot/restore and durable-store behavior are unimplemented.', '']
    for store in task['persistence']:
        fields = '; '.join(store['fields']) if isinstance(store['fields'], list) else store['fields']
        rows += [f"### {store['record']}", '', f"- Fields: {fields}", f"- Schema / migration: {store['migration']}", f"- Save / restore: {store['save_restore']}", f"- Retention: {store['retention']}", '']
    rows += ['## Exact numbered acceptance criteria', '']
    rows += [f"- **{key}-AC{number:02d}** {criterion}" for number, criterion in enumerate(task['acceptance_criteria'], 1)]
    rows += ['', '## Allowed verification and required evidence', '']
    rows += [f'- {item}' for item in task['verification']]
    rows += ['- Run only relevant existing compile/format/index/planner checks. No new test code or cases are authorized.',
             '- Record commands, environment, account/capability context, actual results and limitations in the task evidence file. A successful build does not establish the behavior above.', '',
             '## End-to-end caller and handoff', '', task['handoff'], '', '## Out of scope', '']
    rows += [f'- {item}' for item in task['out_of_scope']]
    rows += ['', '## Progress update after implementation', '',
             f"Update `prod/planning/progress.tsv` and `prod/planning/evidence/{key}.md` with actual delivered/remaining behavior. `CodeComplete` requires all implementation criteria, real caller integration and `None` remaining; human UAT requires separate human sign-off. Run the local planner and retain the required status delta and honest performance report. Do not infer completion from this generated tutorial.", '']
    return '\n'.join(rows)


def rust_source(task: dict) -> str:
    key = task['id']
    name = ''.join(part.capitalize() for part in task['function'].split('_'))
    rows = [f"//! {key}: {task['title']}.", '//! Pending runtime entrypoint; see the complete tutorial before implementation.', '', 'use creator_contracts::*;', '',
            '#[derive(Clone, Debug)]', f'pub struct {name}Input {{']
    for field in task['input_fields']:
        rows += ['    /// ' + one_line(field['description']), f"    pub {field['name']}: {field['type']},"]
    rows += ['}', '', '#[derive(Clone, Debug)]', f'pub struct {name}Output {{']
    for field in task['output_fields']:
        rows += ['    /// ' + one_line(field['description']), f"    pub {field['name']}: {field['type']},"]
    rows += ['    /// Proposed writes; no persistence is performed by this skeleton.', '    pub writes: Vec<PlannedWrite>,',
             '    /// Approved effect intents; no remote action is performed by this skeleton.', '    pub effects: Vec<EffectCommand>,', '}', '',
             f'/// # Jira {key} — {task["title"]}', '///', f'/// Ticket: `prod/planning/tickets/{key}.md`.', f'/// Parent story: `{task["story_id"]}`; epic: `CCP2-1`.', '///',
             '/// ## Intended outcome', '/// ' + one_line(task['summary']), '///', '/// ## Required implementation sequence']
    rows += [f'/// {number}. {one_line(step["title"])}.' for number, step in enumerate(task['implementation_steps'], 1)]
    rows += ['///', '/// ## Exact acceptance criteria — match the complete Jira tutorial verbatim']
    rows += [f'/// {number}. [{key}-AC{number:02d}] {criterion}' for number, criterion in enumerate(task['acceptance_criteria'], 1)]
    rows += ['///', '/// ## Dependencies and end-to-end completion', '/// Prerequisites: ' + (', '.join(task['prerequisites']) or 'shared declared contracts') + '.', '/// ' + one_line(task['handoff']), '///',
             '/// ## Implementation status', '/// This function is intentionally pending. Do not return fabricated success.', '/// Do not author tests. Implement only the ticket-authorized logic and connections.',
             f'pub fn {task["function"]}(', f'    _input: {name}Input,', '    _context: &ExecutionContext,', f') -> TaskResult<{name}Output> {{',
             '    // CCP2 scaffold: runtime implementation pending.', f'    Err(TaskError::NotImplemented {{ ticket: "{key}" }})', '}', '']
    return '\n'.join(rows)


def main():
    progress_path = PLAN / 'progress.tsv'
    if progress_path.exists() and any(line and line.split('\t')[-1] != 'Remaining' for line in progress_path.read_text().splitlines()):
        raise SystemExit('Initial scaffold renderer refuses to run after runtime progress begins. Maintain reviewed requirements and mapped code explicitly.')
    seeds = json.loads((ROOT / 'planning/task_seed.json').read_text())
    schema = json.loads((ROOT / 'planning/authoring_schema.json').read_text())
    allowed = set(schema['allowed_rust_types'])
    records = []
    for seed in seeds:
        path = ROOT / 'planning/authoring' / seed['owner'] / (seed['id'] + '.json')
        if not path.exists(): raise SystemExit('Authoring incomplete: ' + str(path))
        row = json.loads(path.read_text())
        missing = set(schema['required_keys']) - set(row)
        if missing: raise SystemExit(f'{seed["id"]}: missing keys {missing}')
        for field in ['id','story_id','title','crate','module','function']:
            if row[field] != seed[field]: raise SystemExit(f'{seed["id"]}: seed mismatch for {field}')
        if len(row['implementation_steps']) < 7 or len(row['acceptance_criteria']) < 6:
            raise SystemExit(f'{seed["id"]}: insufficient tutorial detail')
        for direction in ['input_fields', 'output_fields']:
            names = []
            for field in row[direction]:
                if field['type'] not in allowed or not re.fullmatch(r'[a-z][a-z0-9_]*',field['name']):
                    raise SystemExit(f'{seed["id"]}: unsupported Rust field {field}')
                if field['name'] in {'type','match','self','ref','mod','fn','struct','enum','crate','pub','use','move','async','await','loop','return','super','where','impl','trait','const','static','let','mut','dyn','in','for','if','else','while','break','continue','extern','unsafe'}:
                    raise SystemExit(f'{seed["id"]}: Rust keyword field {field["name"]}')
                names.append(field['name'])
            if len(names) != len(set(names)) or (direction == 'output_fields' and {'writes','effects'} & set(names)):
                raise SystemExit(f'{seed["id"]}: duplicate/reserved output field')
        row['acceptance_criteria'] = [one_line(value) for value in row['acceptance_criteria']]
        row['capture_ids'] = sorted(set(row['capture_ids']))
        row['prerequisites'] = sorted(set(row['prerequisites']))
        row.update({'source_path':seed['source_path'],'issue_type':'Sub-task','parent_id':seed['story_id'],'ticket_path':f'prod/planning/tickets/{seed["id"]}.md'})
        records.append(row)
    PLAN.mkdir(parents=True,exist_ok=True)
    baseline_path = ROOT / 'planning/scaffold_hashes.json'
    prior = json.loads(baseline_path.read_text()) if baseline_path.exists() else {}
    generated = {}
    def guarded_source(relative: str, content: str):
        path = ROOT / relative
        if path.exists() and path.read_text() != content:
            existing = hashlib.sha256(path.read_bytes()).hexdigest()
            if prior.get(relative) != existing:
                raise SystemExit('Refusing to overwrite modified protected artifact: ' + relative)
        save(path,content)
        generated[relative] = hashlib.sha256(path.read_bytes()).hexdigest()
    for row in records:
        save(ROOT/row['ticket_path'],task_markdown(row))
        guarded_source(row['source_path'],rust_source(row))
    for crate in ['creator-cloud','creator-desktop-bridge','creator-web-sdk']:
        manifest = '[package]\nname = "'+crate+'"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\npublish.workspace = true\n\n[dependencies]\ncreator-contracts.workspace = true\n'
        guarded_source(f'prod/crates/{crate}/Cargo.toml',manifest)
        modules = defaultdict(list)
        for row in records:
            if row['crate'] == crate: modules[row['module']].append(row)
        guarded_source(f'prod/crates/{crate}/src/lib.rs','//! Phase 2 mapped runtime skeletons. Every entrypoint returns an explicit pending error.\n\n'+'\n'.join(f'pub mod {name};' for name in sorted(modules))+'\n')
        for module, rows in sorted(modules.items()):
            content = '//! '+module+' task ownership. Read each full Jira tutorial before implementation.\n\n'+'\n'.join('pub mod ccp2_'+row['id'].split('-')[1]+';' for row in rows)+'\n'
            guarded_source(f'prod/crates/{crate}/src/{module}/mod.rs',content)
    hierarchy = []
    epic = {'id':'CCP2-1','issue_type':'Epic','parent_id':None,'title':'Content Creator Pro — Paid Cloud Distribution and Causal Business Optimization','ticket_path':'prod/planning/epics/CCP2-1.md','source_refs':[{'file':BLUEPRINT,'section':'1. The product decision','note':'Paid cloud value and scope.'},{'file':ANALYTICS,'section':'1. The decision this measurement system must support','note':'Exact edit to business-result decision loop.'}]}
    hierarchy.append(epic)
    epic_lines = ['# CCP2-1 — '+epic['title'],'','**Local planning Epic. Runtime status: not implemented.**','','## Business outcome','','Give a business creator an approved distribution workflow and a measurable, editable next action: frozen local video → direct YouTube hosting → supported promotional image/link posts → customer website experiment → authorized paid outcomes → exact recommendation → reversible next revision. Free local creation/export remains separate.','','## Delivery boundary','','The user has authorized this planning/scaffold package. Runtime work starts only after the original 293-ticket implementation, end-to-end and human-acceptance gate is actually recorded. No prior repository, provider approvals or production credentials are supplied. The full source decisions and capability gates are part of this Epic.','','## Epic acceptance','','- Original baseline gate is recorded with authoritative evidence before Phase 2 runtime work proceeds.','- The approved first route can publish a supported promotion pointing to the installed customer page after direct video upload/processing.','- Weighted assignment is persistent; actual delivery and failure remain distinguishable; independent authoritative outcomes retain original denominators.','- Business reports distinguish observed/diagnostic/hypothesis/experimental/forecast evidence, unknown outcomes, payment/revenue/value and data freshness.','- A recommendation maps to exact local source revisions and can be reviewed, applied, undone and evaluated without fabricated causal claims.','- Existing identity and provider-data rights remain enforced; anonymous activity never creates inferred leads or subscribers.','- Durable state, bounded effects, recovery, export/deletion and applicable provider/production gates have actual implementation and qualification evidence.','- Every leaf task satisfies its full tutorial and numbered acceptance criteria; hierarchy rollups do not double-count implementation.','','## Story sequence and integration contracts','']
    for number,title,benefit,flow,integration in STORIES:
        key=f'CCP2-{number}'
        children=[row for row in records if row['story_id']==key]
        path=f'prod/planning/stories/{key}.md'
        story={'id':key,'issue_type':'Story','parent_id':'CCP2-1','title':title,'ticket_path':path,'source_refs':[{'file':BLUEPRINT,'section':'12. Where Rust and local computation earn their place','note':'Service/desktop responsibilities and durability.'},{'file':ANALYTICS,'section':'4. Capture list by stage of the customer journey','note':'Applicable source-class/event/outcome contracts.'}]}
        hierarchy.append(story)
        epic_lines.append(f'- [{key} — {title}](../stories/{key}.md): {benefit}')
        lines=[f'# {key} — {title}','','**Issue type:** Story · **Parent Epic:** CCP2-1','','## User story','',f'As a business creator or agency operator, I need this workflow so that {benefit[0].lower()+benefit[1:]}','','## Implementation walkthrough','',flow,'',integration,'','## Implementing children in context','','The following tutorials are implementation owners. Consult the global dependency order; list order here is thematic, not permission to skip prerequisites.','']
        for row in children:
            lines += [f"### [{row['id']} — {row['title']}](../tickets/{row['id']}.md)",'',row['summary'],'',f"Primary function: `{row['source_path']}::{row['function']}`. Read its input/output, algorithm, failure, persistence and acceptance sections before changing it.",'']
        lines += ['## Story-level integration acceptance','','- Each child implements its complete tutorial, numbered criteria and actual caller/effect integration; returned plans alone are insufficient.','- Ownership and source/capture relationships remain traceable in the generated catalog; no unknown data is silently filled with fabricated success or identity.','- Durable state and actual Save/Auto-save/snapshot/restore coverage are recorded in the persistence inventory; pending external capabilities remain visibly gated.','- Status and evidence are drawn from leaf records. A Story is not added to the58-task implementation count.','- Existing relevant checks and actual manual/provider evidence are recorded without authoring new tests or claiming human UAT from automatic checks.','','## Reporting and readiness','','Keep code implementation, account-specific access, measured performance and human acceptance separate. Use the source decisions when older research text conflicts with current instructions. The original 293 baseline remains external and unverified.','']
        save(ROOT/path,'\n'.join(lines))
    epic_lines += ['','## Commercial and platform limits','','The design does not host/proxy video, collect native social audience analytics, add DRM or infer visitor identity. Official provider interfaces and exact approved use govern all collection and publishing. Product Hunt uses official MCP and a direct destination. TikTok outbound support and Reddit commercial/programmatic approval remain capability gates. The optional question is adjacent and nonblocking.','','## Definition of delivery','','Complete the leaf implementation requirements and actual integrations, record source-specific qualification gaps, and obtain human acceptance where required. A compileable scaffold, successful planner or generated Jira import does not deliver this product.','']
    save(ROOT/epic['ticket_path'],'\n'.join(epic_lines))
    all_issues=hierarchy+records
    save(PLAN/'issues.json',json.dumps({'schema_version':1,'epic_id':'CCP2-1','local_ids_are_not_remote_jira_keys':True,'issues':all_issues},indent=2,ensure_ascii=False)+'\n')
    def write_tsv(name,rows):
        lines=[]
        for row in rows:
            values=[str(value) for value in row]
            if any(any(character in value for character in ['\t','\r','\n']) for value in values):
                raise SystemExit('Literal TSV field contains a tab/newline: '+name)
            lines.append('\t'.join(values))
        save(PLAN/name,'\n'.join(lines)+'\n')
    write_tsv('manifest.tsv',[[row['id'],row['story_id'],row['title'],row['source_path'].removeprefix('prod/'),row['function'],len(row['acceptance_criteria'])] for row in records])
    write_tsv('entrypoints.tsv',[[row['id'],row['source_path'].removeprefix('prod/'),row['function'],len(row['acceptance_criteria'])] for row in records])
    write_tsv('acceptance.tsv',[[row['id'],f"{row['id']}-AC{number:02d}",criterion] for row in records for number,criterion in enumerate(row['acceptance_criteria'],1)])
    if not (PLAN/'progress.tsv').exists():
        write_tsv('progress.tsv',[[row['id'],'None; pending scaffold only','All acceptance criteria and runtime integration',f"planning/evidence/{row['id']}.md",'Remaining'] for row in records])
    for row in records:
        path=PLAN/'evidence'/f"{row['id']}.md"
        if not path.exists():
            save(path,f"# {row['id']} implementation evidence\n\nStatus: Remaining\n\nDelivered runtime behavior: None.\n\nRemaining implementation: All numbered acceptance criteria and actual integration.\n\n## Verification\n\nOnly package-level structural preparation may be reported in docs/VERIFICATION.md. No runtime, provider-account, statistical qualification or performance result is asserted here. Record actual commands, revisions, environment and observations when implementation begins. No new tests are authorized.\n\n## Performance\n\nNot measured; skeleton has no implemented operation to compare.\n\n## Human acceptance\n\nHuman acceptance: pending\nAccepted by:\nAccepted at:\nEvidence reference:\n")
    if not (PLAN/'remote-jira-map.tsv').exists():
        save(PLAN/'remote-jira-map.tsv','local_id\tremote_key\tremote_url\n')
    buffer=io.StringIO(newline='')
    writer=csv.writer(buffer,lineterminator='\n')
    writer.writerow(['External ID','Parent External ID','Issue Type','Summary','Description','Initial Local Status'])
    for row in all_issues:
        writer.writerow([row['id'],row.get('parent_id') or '',row['issue_type'],row['title'],(ROOT/row['ticket_path']).read_text(),'Remaining' if row['issue_type']=='Sub-task' else 'Planned hierarchy'])
    save(PLAN/'jira-import.csv',buffer.getvalue())
    persistence=['# Project and service state persistence inventory','','**Actual implementation coverage: pending for every runtime record below.** Existing desktop project persistence is not included in this source-only package. The table distinguishes proposed requirements from delivered Save, Auto-save, historical snapshots, cloud durability and restore.','','| Task | State record | Required schema/migration | Planned save/restore | Retention | Actual coverage |','|---|---|---|---|---|---|']
    for row in records:
        for item in row['persistence']:
            vals=[row['id'],item['record'],item['migration'],item['save_restore'],item['retention'],'Unimplemented; no complete-restoration claim']
            persistence.append('| '+' | '.join(one_line(str(v)).replace('|','/') for v in vals)+' |')
    persistence += ['','## Required update after each state-changing task','','Record actual paths/collections, serialized schema versions, migration direction/rollback, asset ownership and omission behavior. Explicitly identify whether desktop Save, Auto-save and historical restore cover each authored field and referenced asset. Cloud durability and desktop snapshots are different mechanisms. Revocation, consent withdrawal, deletion and legally retained accounting records need the task-defined handling; do not silently recreate deleted identifiers from backups.','']
    guarded_source('docs/PROJECT_STATE_PERSISTENCE.md','\n'.join(persistence))
    save(baseline_path,json.dumps(generated,indent=2)+'\n')
    print(f'Rendered 1 epic, {len(STORIES)} stories, {len(records)} tutorial tasks and mapped Rust primary functions.')


if __name__=='__main__':
    main()
