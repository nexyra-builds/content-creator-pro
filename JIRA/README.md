# Content Creator Pro by Nexyra
## Jira engineering backlog · 10 December 2026

This package defines 279 tasks for the supplied Rust desktop recorder and editor. All 1,673 checklist items start unchecked. A source status such as “Partial” or “Implemented policy” describes the supplied development baseline. It never closes a Jira issue.

Open **content-creator-pro-ticket-register.html** to search by ticket, requirement, technology, lesson or production workflow. The six navigation options cover tickets, requirements, installers, build order, source lines and import instructions. Select a prerequisite to open its ticket. Use the print button for a single ticket. The register is read-only and self-contained. If scripts are disabled use the ticket list supplied inside the page or open **BACKLOG.md**.

## Import a new backlog

1. Run `python3 verify.py` in this extracted directory using Python 3.10 or newer. On Windows use `py -3 verify.py`. The validator needs only the standard library.
2. Review the destination with its Jira administrator. Check for earlier imports by summary prefix. Choose one Jira space and its Task work type. Stage a trial in a separate test space if possible. These files contain no credentials or live Jira assignments.
3. Choose **content-creator-pro-jira-import.csv** once. Set UTF-8, comma delimiter and double quotes. Use a CSV parser that supports multiline quoted fields. Open the untouched file directly in the importer to preserve Unicode and checklist line breaks.
4. Map the four fields below. The CC number is a permanent external reference. Never map it to Work Item Key. An existing key can update an existing record.
5. Check the preview for 279 new tasks, ending in CC-279. Inspect CC-01, CC-91, one Manim command, a workflow gate and CC-279. Confirm the checklist, role, source lines and prerequisites survived. Reject truncation or unplanned updates. Check the import log before any retry.
6. Export the imported tasks with **Summary** and **Issue key** or **Work item key** columns as UTF-8 CSV. Keep the summary prefix including the vertical bar unchanged. Run `python3 reconcile.py jira-export.csv mapped`. The command expects a new destination directory. On Windows substitute `py -3` for `python3`.
7. Inspect **mapped/jira-keys.csv** and **mapped/jira-dependencies.csv**. The first column of each dependency row is the prerequisite. It blocks the task in the second column. A pair in this report is a proposed link to review. Configure the actual relationship in the destination using the reconciled native keys. No included script changes Jira. The sheets in trace/ are reference data and must never be imported as new tasks.

| CSV field | Jira mapping | Meaning |
|---|---|---|
| Summary | Summary | Stable CC reference followed by the work title |
| Issue Type | Work type or Issue Type | Task or your equivalent standard work type |
| Description | Description | Scope, result, text checklist, test, evidence, dependencies and citations |
| Labels | Labels | One label per row from ccp-l00 to ccp-l12 |

Jira decides the native issue keys. The importer uses a flat Task structure so it does not need custom fields, apps, epics, user accounts or pre-existing parent keys. Roles are proposed disciplines. No people, dates, points or priorities are assigned. Checklist entries are text in the descriptions. Native checkboxes and live links require separate Jira configuration. Do not reimport the creation CSV to update records.

[Atlassian’s CSV import instructions](https://support.atlassian.com/jira-cloud-administration/docs/import-data-from-a-csv-file) describe field mapping, UTF-8 encoding, updating existing work items and how the destination assigns keys.

## Begin with a working vertical slice

Read the six checkpoints and eight reviewable changes under **Build order**. Ticket numbers follow a valid dependency order. Multiple independent tickets can proceed at once. Start with CC-01, CC-02 and the timing fixtures in CC-05. Run native packaging, hardware procurement and signing preparation early. CC-25 verifies development shells. Repackage the editor and perform the nine-second test again after the native edit path works.

| Platform and architecture | Build tasks | Installed candidate tests |
|---|---|---|
| Linux x86-64 | CC-13 DEB, CC-14 RPM, CC-15 AppImage | CC-230 on actual desktops |
| Windows x64 | CC-17 EXE, CC-18 MSI | CC-231 including clean install and upgrade |
| macOS Apple silicon | CC-20 DMG, CC-21 PKG | CC-232 including M1 |
| macOS Intel | CC-22 DMG, CC-23 PKG | CC-233 without MLX |

CC-131 covers the complete CPU path. Qualify NVIDIA independently on Windows and Linux. Keep Metal, VideoToolbox and optional Apple silicon MLX distinct. CC-143 through CC-145 address the MLX helper, scene analysis and transcription. The shared installed-app suite is CC-228. CC-234 verifies the exact candidate set, signatures and evidence. CC-235 through CC-278 are one-to-one gates for PROD-01 through PROD-44. CC-279 depends on all of them.

## How to read a mapping

- **COVERAGE.md** lists lead and supporting tickets for 56 capabilities, 44 production workflows, 21 professional comparisons, 19 Manim contracts and nine installers. The 56 rows in each capability CSV describe the same IDs. The 44 production rows are a second view of the work. They are verified independently.
- **tickets/** contains one Markdown issue per reference. **BACKLOG.md** combines the same issues in order.
- **trace/requirements.csv** and **trace/ticket-to-source.csv** support lookups in both directions. **trace/source-to-ticket.csv** contains all 7,837 trace entries. It indexes 2,751 nonblank document lines, 156 original CSV records, 114 guide identifiers, 78 distinct guide references, 109 archive entries, 4,620 terminal JSON paths and nine installer targets. These counts include mirrored text, schema metadata and historical evidence. They do not represent 7,837 different product features. Treat the source text as plain text if opening it in a spreadsheet.
- **trace/tickets.json** is keyed by the CC reference, with direct prerequisite and reverse dependency lists. **trace/dependencies.csv** contains the 1,177 directed pairs. These are proposed planning dependencies or evidence prerequisites. Their direction is significant.
- **trace/capabilities.json** retains both source rows in full, including the exact original action, acceptance test and baseline gap. **trace/workflows.json** retains the production gate wording, original IDs, baseline evidence and mapped tickets. **trace/professional-comparison.json** records the 21 scoped reference categories. These categories cannot establish feature parity for unlisted or later versions.
- **trace/manim-schema.json** uses zero-based JSON Pointers, including empty containers. **trace/manim-tools.json** assigns each command a dedicated ticket. Schema references inherit the owning tool’s validators. The contract covers both manual authoring and opt-in model use.
- **trace/source-lines.json** indexes nonblank lines, including headings and code blocks. Line and CSV row numbers start at one. Row one is the CSV header. Locate the guide and plan in the original kit root. Locate the specifications in its inputs folder. The kit README in this index is inputs/README.md. The plan and guide share lessons and workflow IDs. Guide controls are assigned to CC-03. Anchors and reference URLs have separate indexes.
- **trace/archive-members.json** records path, size, SHA-256 and review tickets. Files in the source ZIP are mapped by file and engineering responsibility. Individual statements of Rust, dependencies, license clauses and binary bytes are outside the line-level specification index. Identical copies of design and product specifications use their canonical mappings. Broader file links indicate context, migration or preservation work.
- **inputs/** contains the original engineering ZIP, its license copy and the supplied pasted overview. The original source ZIP remains inside the engineering kit. The source references the December development build. Keep the embedded ZIP unchanged when validating. The original kit retains its licenses and attribution.

## Closure rules

Apply the latest explicit decisions in the original kit’s inputs/README.md when older design text conflicts. The empty viewer uses the Nexyra logo and no sample character. The timeline opens a chooser and closable nested panels. Webcam capture remains optional and independently editable. Preserve CPU operation, unrestricted features, no watermark, no invented quotas, and free local manual animation even when external services are unavailable.

Use one reviewed candidate and identify the hardware and processing route. Record expected and observed behavior, test data, revision, artifact hashes, failures and recovery. Attach usable evidence before closing a task. A passing reference video or before-and-after mockup cannot certify an installer. Keep assumptions such as preliminary performance budgets, framework selection and unavailable proprietary format support visible until qualified. Optional runtime and hardware paths must degrade transparently when absent.

A lead ticket starts investigation. It does not accept the entire capability by itself. Each release gate requires the linked implementation results and its own test. No ticket count grants permission to publish. A missing installer, failing CPU path, lost project, leaked protected frame or incomplete required workflow blocks release.

## Validation boundaries

Run `python3 verify.py` for trace integrity and `python3 test_reconcile.py` for the six export-reconciliation tests. See VALIDATION.txt for recorded results. Validation covers the stated input inventory and structured references. It does not establish a live Jira import, native application behavior, release readiness or universal equivalence to Final Cut Pro. The supplied JavaScript was exercised with a simulated document. Browser rendering, print layout and target Jira configuration need verification in those environments.

