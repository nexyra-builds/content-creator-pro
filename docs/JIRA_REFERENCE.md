# JIRA study and reference guide

Study date: 2026-12-12. The user's instruction is to understand this material thoughtfully and consult it before every task. This guide explains the relationships and review points; the complete catalogs preserve every file address. It complements [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md), which maps the current native source, and [AGENTS.md](../AGENTS.md), which governs task reporting.

Authorized extension, 2026-12-13: [14 researched accelerator subtickets](../JIRA/ACCELERATOR_SUBTASKS.md)
are now inserted into the [complete execution order](../JIRA/EXECUTION_ORDER.md).
The live plan has **293 tickets and 1,763 checklist items**: the unchanged 279
originals/1,673 checks plus 14 additions/90 checks. All additions start Remaining,
so the expanded recorded baseline is **32 CodeComplete / 36 Partial / 225 Remaining / 0 UAT**.
Use `jira_index.py task CC-139-sub-1 --workspace prod` for a subticket's full
requirements, existing function mappings, official references and combined
dependencies. The original package and historical study below remain preserved.

## Original study coverage

These figures describe the 2026-12-12 corpus. The current expanded file counts
and hashes are generated in [CATALOG.md](jira-index/CATALOG.md); the catalog
covers every added ticket, manifest and import/order artifact as well as the
original files and both archive levels.

| Corpus | Indexed coverage | What was established |
| --- | ---: | --- |
| Files physically under `JIRA/` | **322 / 322** | Every file read for hashing/classification; no hidden-file or extension exclusions. |
| Original engineering ZIP | **27 / 27 members** | Each member read and CRC/digest/size checked against the retained archive crosswalk. |
| Nested 0.1.0 source ZIP | **82 / 82 members** | Every source, configuration, notice, asset and historical validation file cataloged independently. |
| Combined file/address records | **431** | 322 physical files plus 109 archived files. Archives are counted as files and their members as separate addresses. |
| Searchable UTF-8 records | **415** | Literal full-text search includes nested archives, structured data and source text. |
| Binary/container records | **16** | Identity, size, type, archive membership and available image metadata; no claim of runtime/media qualification. |
| Ticket documents read in full | **279 / 279** | Outcomes, all 1,673 checklist items, failure tests, evidence requirements and references reviewed across three domain studies. |
| Dependency edges | **1,177** | Consistent, acyclic prerequisite graph; every ticket reaches CC-279. |
| Original provenance crosswalk | **7,837 records** | Indexed by ticket and exact CSV record number; repeated representations are not distinct product features. |

The physical files consist of 279 tickets, 17 trace files, 13 branding files, three retained inputs and ten root documents/scripts. All 308 files listed in the original checksum manifest match. That manifest omits itself and the 13 branding files; the new catalog hashes all 322, including those 14 additional entries. All 109 archive members match their recorded digests and sizes.

Start with the [complete file catalog](jira-index/CATALOG.md). The [machine-readable catalog](jira-index/catalog.json) records full SHA-256 values, sizes, purposes, headings/line counts, structured-data dimensions, code definitions, HTML anchors and applicable ticket associations. [The ticket index](jira-index/tickets.json) connects each ticket to prerequisites, downstream dependents, requirement/workflow IDs, exact crosswalk records and explicitly mapped files. Mentioning a ticket in prose is recorded separately from an ownership mapping.

The generated catalog remains outside `JIRA/`, preserving original source material and checksums. Authorized additive ticket/import/order files now live under `JIRA/` and are cataloged too. This is a local reference system; it does not write to a remote Jira service.

## Consult before every task

1. Check the catalog against disk with `python3 tools/jira_index.py check`. Added, changed or missing files invalidate the snapshot. Read the changes, then regenerate with `python3 tools/jira_index.py build`; do not silently rely on an old index.
2. For a ticket, run `python3 tools/jira_index.py task CC-188 --workspace prod`, substituting the actual ticket. The active workspace and tool default are `prod/`. The command also checks freshness. It prints the full original specification, direct prerequisites with current recorded status, downstream consumers, transitive prerequisites, actual mapped Rust function, recorded implementation/evidence and exact source locators. It checks whether the workspace copy of the ticket matches `JIRA`.
3. Read the relevant domain study below, then the ticket's actual prerequisite contracts and affected production gate. A dependency's CodeComplete label is an existing claim to assess, not permission to skip its contract. Review downstream callers when changing shared types, timing, identity, routing or persistence.
4. Add `--all-sources` to print the full mapped source statements. Follow a source location with the `read` command. Read conflicting requirements in context and apply the hierarchy below. For work without a ticket ID, search the topic first and identify the owning tickets before editing.
5. Inspect the selected workspace's current implementation, actual callers, numbered Rustdoc requirements and evidence. Form a concrete expected success and failure result before changing code. Preserve baseline measurements when the task affects performance.
6. After implementation, follow the status/evidence/reporting process in [AGENTS.md](../AGENTS.md). Update the study notes when new evidence changes an understanding; never replace detailed requirements with this summary.

For additive scope, consult `JIRA/trace/subtasks.json` and
`JIRA/trace/subtask-dependencies.json` along with the original owners. Their
backlinks and gate prerequisites are merged in the index and planner without
altering original specifications. Run `python3 tools/jira_subtasks.py check` to
confirm the mirrored Markdown, import records and complete order remain current.
Before implementation progress is recorded, the exact new numbered checklist
must also be added to its primary mapped function documentation.

Useful commands, from the repository root:

```bash
python3 tools/jira_index.py check
python3 tools/jira_index.py task CC-188 --workspace prod --all-sources
python3 tools/jira_index.py find "protected screen" --limit 30
python3 tools/jira_index.py find "manim_apply_files" --limit 30
python3 tools/jira_index.py read "JIRA/tickets/CC-43.md"
python3 tools/jira_index.py read "JIRA/inputs/content-creator-pro-engineering-kit.zip::content-creator-pro-engineering/inputs/README.md"
```

`read` accepts exact catalog addresses, including both archive levels, and supports `--start` and `--lines`. Text output uses one-based physical line numbers; CSV provenance record numbers count parsed CSV rows, including the header, and can differ from physical line numbers because quoted fields span lines. JSON Pointer locators are zero-based and preserve empty containers. `find` searches original contents case-insensitively and reports the number of matches beyond its display limit. Binary reads show metadata. Nothing is extracted, imported or executed from the archives.

## How the information fits together

The information has different roles. The **original specifications** define the required result. **Ticket and trace mappings** divide that result into implementation and acceptance work. **Historical observations** describe a particular old candidate. **Current Rust source/progress records** describe the checked-out implementation and its declared status. **New test and human evidence** can establish what the current candidate actually does. Moving information between those categories requires evidence.

| Source family | Consult it for | Interpretation |
| --- | --- | --- |
| [JIRA README](../JIRA/README.md) | Reading/import rules, hierarchy and closure | CC references are permanent external IDs; a native Jira key is separate. |
| [Tickets](../JIRA/tickets), [BACKLOG](../JIRA/BACKLOG.md), [ticket JSON](../JIRA/trace/tickets.json), [import CSV](../JIRA/content-creator-pro-jira-import.csv), [HTML register](../JIRA/content-creator-pro-ticket-register.html) | One original backlog in different usable forms | All describe the same 279 tickets. Unchecked source checklists do not report current implementation. |
| [COVERAGE](../JIRA/COVERAGE.md), [requirements](../JIRA/trace/requirements.csv) | Capability ownership and complete acceptance reach | A lead ticket starts work; supporting implementations and a production gate finish the capability. |
| [Capabilities](../JIRA/trace/capabilities.json) | 56 original IDs with beginner actions, automation and gaps | The two 56-row matrices describe the same IDs, not 112 capabilities. Historical gap labels do not reduce scope. |
| [Workflows](../JIRA/trace/workflows.json) | 44 end-to-end production contracts | Each maps to CC-235–278 and its own candidate-level evidence. |
| [Professional comparisons](../JIRA/trace/professional-comparison.json) | 21 bounded reference-workflow categories | Neither full product parity nor a current external-product feature audit. |
| [Manim tools](../JIRA/trace/manim-tools.json), [schema](../JIRA/trace/manim-schema.json) | 19 tool boundaries and 4,620 exact schema leaves | Proposed contracts and validators are not an installed working runtime. |
| [Dependencies](../JIRA/trace/dependencies.csv), [reverse ticket sources](../JIRA/trace/ticket-to-source.csv) | Prerequisites, consumers and source trace | Edge direction matters: prerequisite → blocked ticket. |
| [Source-to-ticket](../JIRA/trace/source-to-ticket.csv), [source lines](../JIRA/trace/source-lines.json) | Original statements and precise locators | 2,751 nonblank document lines and other representations are deliberately retained. |
| [Guide anchors](../JIRA/trace/guide-anchors.json), [guide references](../JIRA/trace/guide-urls.json) | 114 local navigation targets and 78 historical citations | Links are indexed, not revalidated external technical advice. Recheck current APIs when implementing against them. |
| [Build order](../JIRA/trace/first-changes-and-checkpoints.json) | Six checkpoints and eight initial reviewable changes | These connect isolated functions into usable installed workflows. Current user scope can defer a workstream. |
| [Artifact matrix](../JIRA/trace/release-artifacts.json) | Nine planned distributions and evidence bindings | Packaging, signing, native execution and release approval are distinct. Installer work remains deferred. |
| [Archive members](../JIRA/trace/archive-members.json), [input hashes](../JIRA/trace/input-hashes.json), [checksums](../JIRA/SHA256SUMS.txt) | Provenance and exact source identity | Identity checks establish which bytes were supplied, not functional correctness. |
| [Retained inputs](../JIRA/inputs) | Original decisions, full engineering kit and 0.1.0 baseline | Old Tauri/frontend code is migration evidence, not the active native UI. |
| [Branding](../JIRA/branding/concept-04/README.md) | Exact original wordmark/icon usage and font attribution | UI branding is not media and must not enter exports. |
| [verify.py](../JIRA/verify.py), [reconcile.py](../JIRA/reconcile.py), [test_reconcile.py](../JIRA/test_reconcile.py), [VALIDATION](../JIRA/VALIDATION.txt) | Structural validation and native Jira-key reconciliation | Local validation cannot certify a live import, hardware behavior, UAT or a release. |

The retained kit contains 13 engineering lessons, product/design/automation/Manim specifications, historical gap and validation reports, HD/4K timing fixtures, and three lab tools. The nested baseline contains 82 files covering Rust core/capture/commands/jobs, the historical web UI, build/packaging files, notices/icons and recorded tests. The catalog gives each one a separate address; the exact original documents can be read without copying or modifying them.

## Detailed domain studies

| Study | Full ticket reading | Checklist coverage | Main concerns |
| --- | --- | ---: | --- |
| [Foundation, media, UI, recording and timeline](jira-study/01-foundation-media.md) | CC-01–94: 94 files | 575 | Exact clocks, source/occurrence identity, durable transactions, shared render semantics, independent recording streams, scope and responsive input. |
| [Graphics, speech/audio, automation, compute and Manim](jira-study/02-creative-compute.md) | CC-95–181: 87 files | 542 | Editable child objects, immutable words, repeatable automation, per-stage hardware qualification, explicit authoring/execution boundaries. |
| [Professional workflows, delivery and acceptance gates](jira-study/03-professional-gates.md) | CC-182–279: 98 files | 556 | Color/privacy correctness, advanced format declarations, revision-bound delivery, independent output validation and candidate-level evidence. |

These studies explain why requirements interact, list easy-to-miss failure cases and identify what to read before implementation. Their statements about current code are qualified observations; original requirement coverage is not a newly completed ticket.

## Working understanding

**The central model is an immutable edit interpretation with durable user intent.** Source identity, clip occurrence, source time, sequence time, device time and layout are separate. Retiming, captions, pointer paths, masks, automation and exported sidecars must resolve the same interpretation. A correct isolated effect can still be wrong if it attaches to the wrong occurrence or survives an undo incorrectly.

**Responsiveness depends on ownership and scheduling, not just faster kernels.** UI feedback, audio delivery, recording data, playback and background analysis have different timing obligations. Latest-request replacement is appropriate for obsolete scrubs and previews; it cannot discard committed edits, required capture packets or export frames. CPU/GPU comparisons must include synchronization and transfer costs. A worker finishing quickly does not show when the user saw the correct result.

**Automation must produce ordinary editable objects and preserve manual decisions.** A stable recipe identity is separate from changing input revisions/parameters. Reruns update managed children, retain corrections/rejections/muted cues, and create no history for a no-op. ASR text cannot stand in for acoustic hesitation detection, and a detected pause cannot authorize deleting necessary demonstration time.

**Preview and delivery must agree without sharing every optimization.** They share frozen scene semantics, effect order, time maps and sound intent. Preview may use verified proxies and coalesce obsolete work; final delivery must use verified originals and retain all required frames. Typed buffer ownership, independent output decoding and atomic publication are part of correctness.

**Protection has to survive the whole image path.** Camera grading must preserve software/brand colors. Privacy masks must cover every contributing image through tracking uncertainty, retiming, transitions and output layouts. An encoder's 10-bit flag cannot repair earlier precision loss. A mask applied after an unsafe blend cannot retroactively protect earlier samples.

**Capability claims are specific.** GPU UI drawing, hardware decode, encode, composition, transcription and MLX scoring are separate paths. Support for one file/container does not establish every camera/RAW/HDR/stereo profile. Native platform evidence, current candidate evidence and human acceptance remain distinct from successful compilation or a synthetic fixture.

**Release gates are their own work.** CC-279 has 46 direct prerequisites: CC-02, CC-234 and all 44 production gates. A leaf implementation or a manifest containing plausible hashes cannot substitute for the linked acceptance evidence. Installer deferral changes current work order, not the original release obligations.

## Precedence and concrete review findings

1. Current explicit user instructions govern ongoing work. The preserved kit's `inputs/README.md` records later decisions that override older mockups: empty viewer uses the logo, nested timeline chooser replaces the permanent action strip, webcam is optional/off by default, no artificial quotas/watermark, and manual animation works without a model. Historical implementation/audit files cannot narrow those requirements.
2. The current user direction defers installer development even though the historical guide recommends packaging first. Preserve the nine-artifact obligations in the catalog without treating the old guide as a new instruction to build or publish installers.
3. The source-study register baseline was **32 CodeComplete / 36 Partial / 211 Remaining / 0 UAT**. Consult `prod/planning/progress.tsv` for current counts. Original web-shell baseline statements and unchecked JIRA templates do not override these records. Equally, a recorded CodeComplete label is not a fresh acceptance audit.
4. [CC-43](../JIRA/tickets/CC-43.md) explicitly requires cancellable chunks and publication of verified ranges. The prior source study found publication only after the complete derivative is verified. This deserves a focused requirement-versus-implementation review before relying on that ticket as fully satisfied; no status was changed during this learning exercise.
5. Shared render/proxy/tile code, source-viewer playback and a full edited-sequence desktop workflow are separate integration boundaries. CC-37 engine qualification, CC-42 parity, CC-44 viewport integration, CC-52 native viewer evidence and CC-59 actual presentation traces must not be inferred from one another.
6. The [branding README](../JIRA/branding/concept-04/README.md) references `type/Montserrat-Medium.otf`, but that file is absent from the supplied JIRA branding directory. Notices and license files are present. Treat this as a missing referenced asset to resolve when typography/build work requires it; the index includes every file actually present and does not invent the missing font.
7. The supplied archive contains documented historical measurements and generated media fixtures. Their hashes are verified, but their applications, media behavior and claimed native/GPU results were not rerun in this study. The 78 external URLs were cataloged as historical references, not browsed or asserted current.

## Validation performed for this learning pass

Ran the original `JIRA/verify.py`: all 279 tickets, 1,673 checklist items, 1,177 dependency pairs, 56 capability records, 44 workflows, 109 archive files, 2,751 source lines, 114 anchors, 78 URLs, 19 Manim tools, 4,620 schema leaves and 7,837 crosswalk records reconciled. Ran the original six `JIRA/test_reconcile.py` success/failure cases; all passed.

The new helper checks coverage and hashes before consultation, searches archive text without execution, reads exact source addresses and joins original specifications to live workspace records. Independent checks in a temporary copy confirmed rejection of changed, added hidden and removed source files, altered generated metadata, invalid ticket IDs and out-of-catalog paths. Restoring the files restored a passing check. Physical/nested text reads, binary metadata reads and search were exercised.

Validated every one of the 2,751 source-line locators against the exact canonical archive/input text. At the historical source-study revision `9103e24`, rendered reference reports for all 279 tickets in the then-existing `v1` workspace and a full-source report in `v2`. Checked 621 local Markdown links across the seven reference/instruction documents. No archived application or lab code was executed. None of these validations grants application, benchmark, human-UAT or release credit. Original JIRA files and implementation statuses remained unchanged by that study. Current navigation uses `prod/`.
