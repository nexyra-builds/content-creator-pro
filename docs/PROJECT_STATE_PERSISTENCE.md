# Project state and restore inventory

Updated 2026-12-13. Owners: CC-30, CC-32, CC-33, CC-36 and CC-50, with the
feature-specific owners named below. This records the current implementation,
including known omissions. It is not a claim that every planned editor feature
or every item of application UI state already round-trips.

## Project data that currently round-trips

The authoritative authored state is [`ProjectSnapshot`](../prod/crates/creator-contracts/src/domain.rs),
encoded by [CC-32](../prod/crates/creator-storage/src/cc_032.rs) and packaged by
[CC-36](../prod/crates/creator-storage/src/cc_036.rs). Save, Auto-save and
historical snapshots use this same model, rather than rebuilding an existing
project from the desktop's reduced media list.

| State or file | Durable representation | Current restore behavior |
| --- | --- | --- |
| Project identity and revision | `project_id`, `revision`; SQLite project/revision/journal records | Restored and validated. The public filename is separate from the project identity. |
| Timeline and audio time bases | `ProjectSettings.timeline_rate`, `audio_rate` | Restored with exact rational timing. |
| Project intent | `delivery`, working color, preferred stage/backend choices, ducking, captions, burn-in/style, words, effects, automation decisions, locked clips/audio and angle synchronization | These contract fields are serialized and restored when authored. Their presence in the format does not imply every corresponding editing UI is implemented. |
| Layout and composition | Layout variants, aspect/crop, background/style, layers and motion data | Stored in the authored model and restored. |
| Video/image/audio originals | `MediaSource` identity, original SHA-256/byte count, optional sampled fingerprint and metadata; complete original bytes in packet blocks | All authorized originals are embedded for normal `.ccpro` Save and historical snapshots. Open validates hashes and extracts owned local files. |
| Original media display names | Optional `MediaSource.display_name`, copied into the desktop asset label | New imports preserve the original basename independently of packet paths such as `media/<SHA256>`. Save, Auto-save, historical snapshots, reopen and verified relinking retain the label; labels never authorize filesystem access. Missing legacy labels remain omitted from canonical serialization to preserve old digests/undo records. Packets already created without a label cannot reconstruct the discarded original filename from a digest. |
| Stream inventory | Stream index, codec, rational time base and geometry | Stored in the model. Host recording-device choices are removed from portable packets. Additional probe-only fields are listed as a gap below. |
| Clips and relationships | Occurrences, source/stream IDs, original/sequence spans and attachments | Restored with stable IDs and timing. |
| Retiming and graphics | Time maps, overlays, ranges, layer ordering, geometry, source references and motion curves | Stored in the authored model. |
| Audio edits | Audio source/stream, scope, role/subrole, gain envelope and mute state | Stored in the authored model. |
| Required external assets | `ProjectDependency` files for subtitles, source graphics, fonts and animation sources; logical paths, credits, redistribution permission and version | Permitted dependencies are included and validated. Missing, unapproved or non-redistributable dependencies prevent a complete packet from being published. |
| Runtime/effect version pins | `dependency_versions` and dependency version metadata | Stored; availability/compatibility of a required runtime remains a separate execution qualification. |

The `.ccpro` SQLite packet contains the current revision plus a digest-bound
manifest and bounded blocks of embedded files. It excludes regenerated caches,
credentials and host-specific media/device paths. An independently copied
historical `.ccpro` can restore its authored project and assets without other
historical packets; its descriptive version label lives in the version metadata
alongside that packet.

## Files needed by each persistence mechanism

The application profile is the parent directory of
`creator_resources::Settings::path()`: the per-user Nexyra/Content Creator Pro
location on each platform. Paths below are relative to that profile unless
identified as a user-selected file.

| Mechanism | Files and metadata | Lifetime and restoration |
| --- | --- | --- |
| Public working project | User-selected `{project_name}.ccpro`; cooperating `.writer` lock | Save and Auto-save stage, validate and atomically replace this file. The title comes from its basename; it is not an embedded user-defined title field. |
| Unnamed Auto-save | `projects/project-*/Untitled project.ccpro` | A unique durable directory is allocated without a picker. Save As can assign a user-selected location/name later. |
| Live authored store | `project-workspaces/ccpro-workspace-*/project.ccp`, SQLite WAL/checkpoint sidecars when present, revision backup snapshots and writer locks | Keeps committed edits and the live undo history. Workers retain the workspace lease. Successful normal release cleans the private workspace. |
| Crash recovery binding | `workspace.lock`, `recovery.json` | Binds canonical public document path, packet digest/size and project ID; also records a restored revision floor and active historical version when needed. Only an abandoned unlocked matching workspace may recover. Ambiguous/invalid matching recovery preserves files and stops replacement. |
| Materialized packet files | Private `ccp-assets-*/media/…` and `ccp-assets-*/dependencies/…` inside a workspace | Revalidated extracted files can regain access after recovery. External original paths stored in a recovered database do not themselves grant read permission; explicit reauthorization may be required. |
| Independent historical version | `project-history/<project_id>/v1.0.<N>/project.ccpro` and `version.json` | Complete packet and metadata publish as one directory. The metadata includes operation slug, sequential number, epoch time, canonical RFC3339 UTC timestamp, project/revision, canonical authored-state digest and packet SHA-256/size. |
| Historical catalog coordination | Per-project `history.lock`, `counter.json`, and each version's `version.lock` | Counter and committed directories reconcile numbering after restart. Shared access leases prevent deletion during open/restore. The latest 12 versions are displayed; cleanup retries leased excess entries after access ends. |
| Interrupted history work | Private `.pending-version-*`, `.state-*`, `.retired-version-*` directories | Excluded from the catalog. Cleanup holds the project-history lease. Old versions are renamed out of the catalog atomically before their files are removed. |
| Active historical selection | `Session.active_version`; recovery binding for an interrupted restored session | Shown in State Manager and reconciled using the canonical authored-state digest. A real new edit clears the active-version marker. Restoring keeps the public working file and preserves the previous live state as an independent historical packet. |
| Reusable media library | Library-owned durable media copies and index | Separate from project packet ownership. Explicitly added extracted media is preserved before the originating workspace can be cleaned. |
| Global preferences | `performance.json`, `editor.json` (Auto-save), shortcuts and accessibility preferences | Application-level settings, outside project packets. A saved explicit Auto-save choice is respected; absence of a choice defaults to enabled. |

Live undo history is preserved through Save and Save As, but the current
CC-36 packet format is deliberately a current-revision format. Opening a normal
packet or historical packet starts a new live history from that saved state.
Previous-session undo stacks and job queues are not embedded in `.ccpro`.

## Known persistence gaps and intentional transient state

| State | Current location | Restore coverage / owner |
| --- | --- | --- |
| Full rich probe metadata | `Asset.streams` / `creator_probe::StreamInfo` | Actual FPS, channel count, sample rate, rotation and alpha observations are not all represented by `StreamDescriptor` in the project model. Base index/codec/time-base/geometry persist. Expanded metadata serialization and compatibility handling remain needed under the owning import/model work (CC-27/CC-30/CC-32/CC-84). |
| Export optimization panel draft | Desktop `export::State` and `EncodingOptions` | Preset selection, rate-control mode, quality/compression, audio bitrate/channels/complexity, target size and still-duration draft are session-only. `ProjectIntent.delivery` already supports a durable delivery profile, but the new panel draft is not automatically persisted into it. Owning work: CC-213/CC-214 and project settings integration. |
| UI navigation and viewing position | Desktop view state | Page, selected asset/clip, playhead, viewer zoom/pan, panel state, focus, open menus/dialogs and transient form contents do not round-trip as project state. Persistent workspace/view-state requirements need explicit owning serialization before claiming coverage. |
| In-flight work | Task handles, cancellation tokens, progress and temporary output | Not a completed authored state. Historical scheduling defers until operations finish; exports remain separate output artifacts. Job recovery in the live store is not an embedded portable-job guarantee. |
| Playback/analysis/proxy caches | Cache files and in-memory state | Intentionally regenerated rather than bundled. Cache presence is not required to reopen authored work. |
| History fingerprint cache | Session-only pair of validated authored-document and normalized portable SHA-256 digests | Derived optimization, excluded from packets. Exact verified content keys prevent revision-only reuse; edits/open/restore invalidate the mapping. Rebuilt through the existing canonical encoder when absent. |
| UI timing traces and modal backdrop | Opt-in local JSONL trace; in-memory screenshot/blur and renderer damage history | Diagnostic/derived data, excluded from project packets and version snapshots. Trace stages contain durations/window IDs, not authored content. Modal image retention does not persist workspace state or establish display timing. |
| Hardware/device/account state | Global settings and current machine/runtime | Device identifiers and detected hardware are independent of the project. The desktop reporting credential is embedded in the application build. Save, Auto Save, historical snapshots and project restore do not carry it. |

The inventory therefore does **not** currently establish restoration of 100%
of all application state. New feature work must identify every authored field,
required source/dependency file and relevant metadata, then document its actual
save, Auto-save, historical snapshot, migration and restore path here. Any
omission must remain explicit until the owning implementation closes it.

See [version-history implementation and evidence](../prod/docs/PROJECT_VERSION_HISTORY.md)
and [packet integration](../prod/docs/CCPRO_PROJECTS.md).
