# Automatic saving and independent project history

User-directed extension, 2026-12-13. Storage and safe document workflow owners:
CC-32, CC-36 and CC-50. The navigation surface is also mapped to CC-51.

## Implemented behavior

File's right-aligned Auto Save On/Off toggle defaults to enabled when no saved
choice exists and respects an explicit previous choice. Starting on 2026-12-28, the first dirty edit starts a
one-minute batch. More edits join the same batch. Clean projects have no
save timer. A held clip, foreground transaction, recording, export or open
confirmation can postpone launch. At most one automatic packet write runs.
The blocking worker handles disk and media operations independently of
the editor's foreground job. While it writes, the header shows an ellipsis.
The bottom progress bar is reserved for opening a project. Failed saves
stay visible with a manual retry. A superseded batch leaves newer edits
dirty for the next batch. A colliding manual file operation waits for
the packet receipt. Each committed timeline edit still enters the working
journal independently for Undo and recovery. The existing public `.ccpro` is atomically replaced; an unnamed
project receives `projects/project-*/Untitled project.ccpro` in the application
profile without opening a dialog. Auto-save does not create a historical
version for every edit.

The independent history scheduler starts five minutes after launch and retains
that launch-based cadence. One sleeping future supplies each deadline. Busy
work leaves a single pending snapshot; missed intervals do not accumulate
copies or shift future deadlines. Snapshot serialization and file I/O run on
the blocking executor, with the original cancellation context and a final
project/revision check before publication.

Each successful historical version is a complete CC-36 `.ccpro` packet with
every authorized original and permitted dependency. Its `version.json`
contains an operation slug, sequential `v1.0.N` identity, epoch and canonical
RFC3339 creation timestamp, project/revision, canonical authored-state digest
and packet SHA-256/size. A cached local-time label uses
`operation-name_v1.0.N — MM/DD at H:MM AM/PM`.

Canonical state identity reuses CC-30 validation and the CC-32 encoder after
portable path/device normalization. It does not depend on temporary extraction
paths or revision numbers alone. This prevents duplicate versions after normal
reopen and distinguishes different authored branches sharing a revision
number. A current working state that is unchanged from the last successful
snapshot creates no new version. An unnamed project can create a historical
snapshot while Auto-save is disabled without writing a public working packet.

A complete staged packet and its metadata publish together by renaming their
private directory. The persisted counter and committed version directories
reconcile sequence numbers after restart. Incomplete stages are excluded from
the catalog and cleaned only while the per-project history lease is held.

Retention keeps 12 historical versions and never targets the public working
project. Shared per-version leases protect open/restore access. Protected excess
copies are retried after their leases release, including during a history
refresh or an unchanged snapshot request, without creating a duplicate version.
Deletion first atomically renames an exclusively leased old version to a private
tombstone; interrupted deletion cannot leave a partially removed version in
the visible catalog.

Restore first preserves the current live state in an independent snapshot,
validates the preserved and selected packets, opens the selection into a new
owned workspace, and compares its canonical authored-state digest with the
selected version. The active project is replaced only after success. Its public
working filename and previously saved packet remain intact during restoration;
the restored session is dirty until a later Save/Auto-save. The selected version
is marked active. A real subsequent edit clears that marker.

Opening an internal retained packet directly also acquires its access lease
and makes a detached editable copy. Save/Auto-save cannot overwrite the
immutable historical input. An ordinary copied `.ccpro` outside managed history
remains an ordinary editable document.

Packet reopening also initializes the final local database through CC-32
before returning it to background jobs. The native export workflow exposed
that moving only the staged database left its writer-lock file and verified
backup under the staging name. CC-34 therefore could not inspect or submit
analysis jobs until another storage operation initialized the final path.
The final-path Open now creates those required resources and verifies the same
committed project, revision and canonical document digest. A failure after
publication is reported as pending maintenance; it does not pretend that the
published project was rejected. This follow-up is completed independently of
late cancellation because publication has already committed.

## Sources and persistence boundary

- [`session.rs`](../apps/creator-desktop/src/session.rs): named/automatic packet
  saves, unnamed live-store initialization, ownership, recovery and exact
  historical open/restore integration.
- [`session/history.rs`](../apps/creator-desktop/src/session/history.rs):
  durable version records, canonical identities, leases, publication, retention
  and restoration validation.
- [`versions.rs`](../apps/creator-desktop/src/versions.rs): independent one-shot
  cadence and safe processing coordination.
- [`main.rs`](../apps/creator-desktop/src/main.rs) and
  [`ui.rs`](../apps/creator-desktop/src/ui.rs): File/State Manager/Help
  integration, active-version indication and Auto-save status.
- [CC-32](../crates/creator-storage/src/cc_032.rs) and
  [CC-36](../crates/creator-storage/src/cc_036.rs): existing transactional and
  validated portable storage contracts.

The complete [project-state inventory](../../docs/PROJECT_STATE_PERSISTENCE.md)
records actual packet fields, required files and known omissions. In particular,
the packet restores authored project state, not all UI navigation/playhead
state, previous-session undo history, full rich probe observations or the new
export panel's session-only encoding draft.

## Scoped latency follow-up

Save, Save As, Auto-save, history refresh and snapshot jobs previously shared
the file-operation flag that silently discarded media-selection clicks. These
jobs still serialize project mutations, but media navigation now continues.
Completion matches the latest selected source by its stable ID or approved
path/content identity before installing the returned session, so the worker's
captured selection cannot undo a newer click. First-save project ownership
still rebinds preview and analysis through the existing revision fences.
Search, panel navigation and unrelated form fields were not blocked by this
file-operation guard. Timeline status now describes saving/reading history
without telling the user that all interaction is waiting.

CC-36 output identification previously read and hashed each completed packet
twice consecutively. It now uses one bounded streaming SHA-256 pass over a
pinned handle, with the same before/after handle and directory-entry identity
checks, cancellation, platform-specific change checks, and independent bundle
validation. This removes one full output-file read; it does not remove manifest
hash verification or establish a measured end-to-end latency reduction.

Replacing an existing public packet now captures its initial file identity and
size under the destination writer lease, then performs its content hash check
once immediately before publication. The final check still requires the exact
previously opened/published packet digest and unchanged file/directory identity.
Staging cannot modify the existing public packet; failure keeps it intact.

CC-32 now returns the SHA-256 digest of the exact canonical document it validated
or committed, including legacy encoding. Core edit previews have no durable
digest. History retains a 64-byte in-memory mapping from that verified authored
digest to the normalized portable digest. Repeated history/snapshot requests
still validate the live store, but skip a new scratch database, backup and sync
when the exact content key matches. Committed edits, opens and restores clear
the cached mapping; restore then earns a new mapping through fresh validation.
Revision numbers alone never identify a cache entry. The first normalization
uses the unchanged CC-30 validation and CC-32 canonical encoder, preserving
existing packet digests and restart-deduplication behavior.

Remaining source-confirmed work includes full-packet rewriting on Save and
Auto-save and first-use canonical history fingerprinting through a temporary
CC-32 SQLite store and durable backup. CC-32 Open verifies the live head and its existing recovery
backup; it does not recreate a successful backup on every open. Storage leases
use nonblocking `try_lock`, so the audited paths do not wait indefinitely on
these locks. These remaining validation and durability passes are not bypassed
by the normalized-state cache.

No storage performance benchmark has been run for this follow-up. The existing
CC-36 regression case uses a 150,123-byte primary fixture and is appropriate
for corruption/round-trip verification, not a representative large-media Save
benchmark. Native input/presentation profiling is recorded separately; a
software frame duration does not measure complete media-packet save latency.
See [native UI trace scope](UI_LATENCY.md) for the separate opt-in profiling
path and the current limits on interpreting its records.

## Verification recorded for this change

The source/index freshness check passed:

```bash
python3 tools/jira_index.py check
```

The existing storage checks were rerun after the scoped latency changes. All
three integration cases and the CC-32 doctest passed without compiler warnings
or errors:

```bash
cd prod
cargo test --locked --offline -p creator-storage --test cc_035_history --test cc_036
cargo test --locked --offline -p creator-storage --doc cc_032
```

These existing cases cover the underlying authored-state bundle round trip,
dependency/corruption handling and relink/history contracts. They do not by
themselves exercise the new five-minute UI scheduler, history menu, retention
leases or complete native restore flow. No tests or test cases were added.

These are the current storage regression results. Integrated desktop build and
native profiling evidence are recorded separately by the coordinating agent;
storage test runtimes are not media-save or interaction-latency measurements.

After the packet-open queue initialization correction, the existing CC-36
round-trip/dependency/hostile-bundle case was run again with
`cargo test --locked --offline -p creator-storage --test cc_036`: one case
passed, without compiler errors or warnings. The original failure was observed
by reopening the actual Import/Save As packet
`target/export-profile/Export-Profile.ccpro` in the isolated native workflow.
The rebuilt application then reopened that packet without the job-retry
warning and completed real source analysis successfully. The isolated Linux
workflow retained [the opened project](measurements/export-workflow-2026-12-13/reopened-queue.png)
and [completed analysis](measurements/export-workflow-2026-12-13/reopened-analysis.png).
This is agent-executed native verification, not human UAT or Windows/macOS
qualification; no comparative analysis-speed improvement is claimed.

Human UAT of timed snapshots, deferred processing, restart deduplication,
restoration and cross-platform native behavior remains outstanding. No
comparable latency, throughput or physical input-to-present benchmark was run;
no numeric performance improvement is claimed.

## Open Recent · 2026-12-28

CC-36, CC-50, CC-51 and CC-54. Startup queues the five most recent paths in
the background. The menu can display the list while refreshing it. Only the
latest database request can replace the list. When the Performance budget is
available, a single worker reads up to the smaller of 16 MiB or 1/40 of the
cache budget per eligible .ccpro in descending recency order. It uses one
64 KiB buffer. The OS controls how long the pages stay cached. A single
worker thread budget or insufficient cache skips this optional work.
Foreground file activity, playback, recording, export and closing cancel
warmup. No additional project is opened or extracted at startup.

Selecting a recent .ccpro starts the existing staged file operation directly
after any unsaved-changes prompt. The bottom white Auto Save bar displays
“Opening [filename]…” until the operation finishes, including cancellation or
error. This indicates activity without estimating a percentage. The existing
reduced-motion setting applies. The prior session remains active until
replacement succeeds.

An ordinary document's SHA-256 is computed during the private copy. Historical
and previously identified bundles retain their expected identity checks.
Fully embedded documents validate block order, size and hashes as they
extract to private files, then verify the flushed files before publication.
Creation and dependency review retain standalone payload validation.

The existing five-entry Open Recent exercise ran with a private profile and
working copies on Linux x86-64, Xvfb at 1440 × 900. An openat trace during
development showed five document reads in newest-first order before menu use.
In the final preview, opening the first 459 MiB packet showed the moving bar
with the selected filename, restored the timeline and cleared the bar.
The preview binary SHA-256 was
`b9e7281051005799fd6236673b2e976dd2f5d90f79e46e1845e696cbaf9b7850`.
The local capture is in `target/open-recent-review/opening.png`.
Both `cargo build --locked --offline --profile preview -p creator-desktop`
and `cargo test --locked --offline -p creator-storage --test cc_036` passed.
No matched before/after latency measurement, human acceptance or native
macOS or Windows verification was performed.

## Open Recent typography · 2026-12-29

CC-50. The project list pairs bold dark slate filenames (#2F414F) with
regular sans-serif paths (#52575C). The Linux preview build passed.
The existing five-entry review in an isolated Xvfb session showed both
the gray background and blue hover fill with sans-serif paths, including
abbreviated folders. Local capture at `target/open-recent-review/typography.png`.
Windows and macOS appearance remain unverified.
