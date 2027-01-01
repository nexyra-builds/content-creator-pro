# Project state and restore inventory

Updated 2027-01-01. Owners include CC-30, CC-31, CC-32, CC-33, CC-36 and CC-50, with the
feature-specific owners named below. This records the current implementation,
including known omissions. It is not a claim that every planned editor feature
or every item of application UI state already round-trips.

## Local file permissions (CC-32, CC-35, CC-36, CC-50, CC-51, CC-84)

The [shared file access module](../prod/crates/creator-resources/src/file_access.rs)
keeps operating-system permissions separate from project content. The [platform
notes](../prod/docs/FILE_ACCESS.md) describe the worker and export boundaries.

| Data | Lifetime and restoration |
| --- | --- |
| macOS app-scoped bookmarks | Opaque Foundation data in the signed app container under `Library/Application Support/Nexyra/Content Creator Pro/File Access/<sha256>.bookmark`. The key hashes one byte for document (0), read-only media (1), approved project folder (2) or read-only relink folder (3), then the path bytes. Each file is bounded to 1 MiB and replaced atomically. Stale bookmarks at the same path are renewed on resolution. Records can outlive a session or the recent list. |
| Open scopes | The session, pending relink or portable review and in-flight session clones share access. The final owner releases each resolved scope. Scope handles and one-job analysis bookmarks are transient. |
| Save and Auto-save | Refresh the document bookmark after successful atomic replacement. An explicit save may need approval of the same parent directory for safe staging. Automatic saves never request permission interactively. Use Save to grant missing folder access. A failed bookmark refresh after publication leaves the saved packet intact. |
| Historical versions and restore | Historical packets include their own project media. Restore carries forward the current session's file grants. A historical path or a linked original still requires the existing application approval and content validation. |
| Migration and sharing | No new project fields, database changes or portable assets. No permissions in project packets, undo history, exported video or the recent-projects database. Previously selected external files without usable bookmarks can require Open or Locate again. Another Mac, a different signing identity or moved originals may need a fresh selection. Linux and Windows use native permissions. |

## Media cards and narration captions (CC-33, CC-51, CC-57, CC-112, CC-157, CC-158)

Importing to Project stores the original media records and stream metadata
without placing clips. An explicit empty `settings.intent.splices` list
distinguishes an empty edit from a legacy source-only project. Placing or
removing occurrences changes the timeline. Removing from the timeline
retains the original media record. Save, Auto-save and revision snapshots
use the existing v2 media and timeline fields. Restore still requires access
to the originals or their verified portable copies. Card groups, thumbnails,
scroll position and open menus are derived or transient.

Apply captions writes a reversible settings edit into
`settings.intent.captions`. The track format is `Nexyra caption band`.
Language is `und` for original speech or the selected target language tag.
Cues store edited text and an inclusive start and exclusive end on the
48,000-tick timeline clock. They start with no word IDs. A timing edit
that requires realignment excludes the affected cue from playback and
export until resolved. There is one applied band per revision. Replacing
it replaces its language and text together. Other subtitle formats are
preserved. No new database schema, subtitle sidecar or migration is required.
Projects without this format have no band. The timeline inverse includes
captions. Save, Auto-save and historical snapshots carry the committed
settings. On reopen or restore, the editor derives the visible cues from
the selected revision. Native round trips have not been verified.

Unapplied transcript edits, request approval, the selected translation
target, processing progress, PCM buffers and rendered text images are
transient. Save and history cannot recover a discarded draft. OpenAI keys
remain in the device credential store. The interface language is a separate
device preference. European Portuguese appends index 17 without renumbering
saved choices.

## Version 1 project copies

CC-31. File → Open reads v1 JSON without changing it. Approval covers the
reviewed file's SHA-256 and the proposed settings for one copy. The user
selects each distinct original media file. The new project references
verified media and stores stream details. The original JSON is not embedded.
The editor validates, saves and reopens a separate v2 working copy before
switching projects. Cancelled and failed imports leave the active project alone.

The timeline uses 60 fps and 48 kHz audio. The import rounds seconds to
nanoseconds and then rounds absolute splice endpoints to samples. Source and
timeline lengths encode speed (0.25× to 4×). Audible gain uses whole percent
up to 200%. Audio occurrences retain their role and duration-limited fades.
Automatic ducking and caption burn-in start off. Background, dimensions and
encoder remain undecided.

The optional revision field `settings.intent.legacy_import_v1` stores the
name, original SHA-256, approved assumptions, titles and unlinked words.
Titles retain text, timing, placement, style and transition settings. Preview
omits these titles and export is blocked while they are present. Manual
captions retain text and nanosecond intervals. Partial cuts without word
timings mark `captions[].cues[].needs_alignment` without deleting text.
The editor derives the first review timestamp on load. Older revisions
default to no import record and no warning. False flags are omitted.

The first Save requires a new document name. Save As, subsequent Save,
Auto Save of a named project, historical snapshots and restore share the
CC-32 revision encoding. Timeline undo retains the cue flags in
`timeline_inverse_v1`. Media must remain available separately. The import
dialog and pending approval are session-only. Native migration, partial-cut
review and historical restore with a v1 fixture still need qualification.

## First edit tips and sample

CC-61. The local profile's `editor.json` schema 1 stores the Boolean
`first_edit_dismissed` alongside `auto_save`. Missing dismissal defaults to
false. Dismiss tips and Help → First edit tips write the preference through
the same atomic replacement. The one-time Undo hint lasts for the current
guide session. Guidance is independent of project Save, Auto Save,
historical snapshots and restore.

Try the sample opens an unnamed project. The bundled `prod/docs/media/hd.mp4`
is materialized only on request as `Sample-<SHA-256>.mp4` beside the profile
preferences. Import verifies the digest and size. The cached media may remain
after cancellation. An accepted sample uses ordinary project media references
and history. Save As gives it a public document name. Subsequent saves,
Auto Save and snapshots use the same source identity as any other video.
Restoring a reference-only copy still requires the matching media file.

## Open Recent and concurrent preview

CC-50/51/64/214. Open Recent stores up to five distinct absolute UTF-8 document
paths per local profile in `recent-projects-v1.sqlite3` alongside
`performance.json`. The SQLite table `recent(id INTEGER PRIMARY KEY, path TEXT
UNIQUE NOT NULL)` orders newest first by descending ID. Successful opens,
Save, Save As and Auto Save update it. First use creates an empty list with
no migration or filesystem search. Snapshot creation and historical restore
do not promote their internal files. Opening a recent path uses normal project
validation and the unsaved-changes prompt. The list does not travel in project
packets, historical revisions or portable archives.

CC-36/50/51/54. Startup reads this same five-entry list in the background.
Eligible local .ccpro files can have their first pages warmed in the OS cache
under the existing Performance budget. No cache files, project data, open
handles or permissions are saved by warmup. Selecting a document still
validates its current contents before switching projects. The bottom opening
indicator belongs to the active file job only. Save, Auto Save, snapshot and
restore formats are unchanged and require no migration.

Live previews, the temporary pending take path, encoder timings and delivery
progress are session state. A finalized take waiting for a file operation
remains local until import and project save. Reopening a project does not
resume that queue. No change to authored media schemas.

## Legacy timeline Trade show speech processing

CC-118. The editor now offers Acoustic Signal Tracing as the only cleanup
tool. The old checkbox, button and command have been removed. Existing
projects still render their saved preset in preview and export. Opening,
saving or restoring an older revision does not convert the preset into
tracing edits. The existing schema and save paths are unchanged. The
checkbox observations below are historical.

CC-30/32/33/36/38/41/52/118/214. The optional canonical revision field
`settings.intent.trade_show_v1` is a source-ID-sorted JSON array. Each
entry has `source` (the existing hex source ID) and `stream` (the original
audio stream index as a u32). One selected stream per source is supported.
Absence means bypass. Disabling the last entry omits the field and preserves
the earlier v2 encoding. Duplicate IDs, missing streams and picture streams
are rejected. The v1 key pins the preset. Older readers that check canonical
digests may reject projects using the new field.

This uses the existing revision, undo, Save, Save As, Auto-save and historical
snapshot packet paths. A reopened snapshot supplies the processing map.
The project retains the original recording MP4 and its baked picture.
No processed audio sidecar, personal device name, cache or generated PIN is
needed. Edit history belongs to the working store. The exported MP4 contains
the rendered result. Capture-time processing and any sound already mixed into
one source cannot be reversed by this control.

Observed on Linux with a private project copy. Auto-save changed the packet,
Undo and Redo changed the timeline checkbox, explicit Save and a fresh process
restored the enabled state and the original MP4 digest. Save As and historical
restore with this field have not been separately exercised. Preview uses the
selected source. The project export mixer limits cleanup to voice lanes.
The new export cadence checkbox and bounded recent result cache are session
controls outside the authored revision. The directional seek cache, mic silence
timer, export quality slider, MLX and encoder probes and last decoded inspection
are transient. Save, Save As, Auto-save, history and restore retain the existing
project schema and recording bytes. They omit these runtime values. No migration
is needed. New two-device recordings preserve the active signal at its original
mix level when the other device delivered only zeros. Existing mixes stay as saved.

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

## Recorded takes and device defaults

CC-32/33/36/50/64/75/78/118/193. Record setup does not publish a file. Preview checks a unique directory and the desktop removes an empty directory on exit. Encoding starts after Start and the countdown. The default working location is `takes/` beside `performance.json`. A chosen working folder overrides it for this session. Existing take folders in Videos or Movies stay in place.

CC-193 motion estimates, optical flow points, guided filter buffers and the current mask belong to the live capture worker. The composed video retains their visual result. Save, Save As, Auto-save, snapshots and restore use the same media bytes without serializing tracking history. Existing packets require no migration. The tracker adds no editable keyframes or matte corrections.

Only a completed, probed HD `Recording.mp4` enters the project as normal media with SHA-256, byte count, stream metadata and display name. PiP, the fitted background and the audible mix are baked in. The editor retains the current project state, including unfinished edits. Saving does not render the timeline or search for siblings. These files remain local to the take directory.

| Local file | Content |
| --- | --- |
| `screen.mp4` | Independent screen when any mic, system audio or webcam input was active. A silent screen-only take uses the main MP4 alone for video. |
| `camera.mp4` | Clean webcam before background, mirroring or tonal corrections. |
| `microphone.flac`, `computer.flac` | Separate clean stereo audio for each enabled source. Only the presentation mix receives mic processing. |
| `background.png` | Normalized copy of the selected custom image when recording with that webcam effect. |
| `background.jpg` | Exact 1600 × 900 bundled scene used by the webcam. A scene selection serializes as `{"Scene":"Executive"}` or another stable name. |
| `timing.jsonl` | Version 1, one JSON event per line. Start stores fps, corner, enabled inputs, host microseconds and the tuning at capture. Pause, resume and stop record host and take microseconds. Camera gaps carry take microseconds. |

Save, Save As, Auto-save and historical `project.ccpro` snapshots share the existing packet writer. SQLite user version 2 holds the saved revision JSON plus the bundle manifest and embedded media blocks. An empty draft can have no media. Auto-save waits during capture and starts after the verified import. Unnamed projects use the private projects directory. Opening a packet validates and extracts its approved originals. See [Linux save and relocation checks](../prod/docs/measurements/recording-2026-12-27/README.md). Recording-specific historical restore has not been independently exercised. Interrupted capture files and separately adjustable camera, mic and background layers are outside the new packet.

Older packets may contain raw camera and microphone files as explicit `ProjectDependency` entries of kind `recording`, version 1, under `recordings/<take SHA-256>/<filename>`. The reader and writer preserve those existing entries. No migration deletes legacy material. Check older projects for these originals before sharing.

Device tuning is global per user. **Save defaults** atomically replaces `recording-v1.json` beside the resource settings. Its JSON contains optional preferred IDs in mic, computer audio, webcam and speaker order, test volume, an optional brand digest and `tuning` (gain_db, low_cut, level_voice, noise_reduction, limit, mirror, grid, brightness, contrast, backdrop). Missing `level_voice` in an existing v1 configuration reads as false. Fresh Speech and Trade show presets enable it. Older device preferences remain readable. Native endpoint identifiers can change on upgrade or reconnect, so review unavailable devices and save new preferences. The grid is for preview only. Custom JPG/PNG input is normalized to `camera-<SHA-256>.png` beside those defaults. Missing preferences use built-in defaults. Invalid preferences require review and resave. These files do not migrate with a project or get replaced by project restore. The PIN, access switches, active device streams, audition samples, recording folder selection and live capture controls stay in memory. Opening a project cannot grant device access.

Each request keeps one fresh, four-digit challenge and the exact proposed permission set in memory. Security switches edit a draft. Apply access rights commits the batch only after the matching PIN. Cancel or acceptance destroys the challenge. None of these values are written to recording settings, journal, Auto-save, historical versions or portable projects. A later edit requires a fresh confirmation. Approved rights last until changed or the app exits.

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
| Global preferences | `performance.json`, `editor.json` (Auto-save and first edit tips), shortcuts and accessibility preferences | Application-level settings, outside project packets. Auto-save defaults to enabled and tips default to visible. |
| Text and control size | `accessibility.json` version 1, integer `settings.font_percent` from 70 to 200 | Default and reset remain 80. Existing values need no migration. Before downgrading to a build with an 80% minimum, apply a value of at least 80%. Save, Auto-save, historical snapshots and project restore exclude this user preference. |
| Reduced motion (CC-58) | `accessibility.json` version 1, optional Boolean `settings.reduce_motion` | Missing or false follows available system settings. Apply writes only a true override. Clear the option before downgrading to readers that reject unknown fields. The launch flag and host preference are transient. Save, Auto Save, snapshots, restore and export exclude all three. |
| Red light theme | `accessibility.json` version 1, optional boolean `settings.red_light` | Missing means false. Apply writes the flag only when enabled. It cannot be combined with `ultra_dark`. Older builds reject an unknown field, so apply Navy or Ultra dark before downgrading. This preference is global and excluded from Save, Auto-save, version snapshots and project restore. |
| UI caches | In-memory sequence duration, version catalog freshness, local library cards, report labels, artwork and calibration curves | Derived on demand or during load. No project schema change or migration. Save, Auto-save and historical snapshots omit these caches. Reopening or restoring uses committed project data and refreshes derived values. |

Live undo history is preserved through Save and Save As, but the current
CC-36 packet format is deliberately a current-revision format. Opening a normal
packet or historical packet starts a new live history from that saved state.
Previous-session undo stacks and job queues are not embedded in `.ccpro`.

## Known persistence gaps and intentional transient state

| State | Current location | Restore coverage / owner |
| --- | --- | --- |
| Full rich probe metadata | `Asset.streams` / `creator_probe::StreamInfo` | Actual FPS, channel count, sample rate, rotation and alpha observations are not all represented by `StreamDescriptor` in the project model. Base index/codec/time-base/geometry persist. Expanded metadata serialization and compatibility handling remain needed under the owning import/model work (CC-27/CC-30/CC-32/CC-84). |
| Export options (CC-213) | Desktop export form and project layout | Save as new destination or Update this destination commits the encoder and audio options under `variants_v1.delivery`. Each saved layout retains its own copy. Unapplied edits remain session-only. |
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

### CC-52, CC-85, CC-87 and CC-214 · Layer speed and viewer inspection

CC-32 canonical JSON under `settings.intent.splices_v1` now accepts two
optional fields. `source_len` is the positive signed 64-bit source duration
in 48 kHz ticks. Timeline `len` retains the presentation duration. The
ratio determines speed, with no separate floating-point setting to migrate.
An omitted source length means 1×. `paired_audio` is an optional unsigned
64-bit occurrence ID for separately placed embedded sound. A paired edit
requires matching source, start, offset and spans. Older separate audio
occurrences lack that association. Existing lane mask 3 carries both
components together. Fields are omitted when absent. No SQLite migration
or extra permanent media is required. Earlier readers may lose speed edits.

The CC-33 transaction writes the splice list into project settings. Save,
Save As, Auto-save and historical snapshots use the canonical document
and existing original-media inventory described below. Restore reads those
fields through the same validated settings. Export uses the source offset
and span from approved originals. A Linux auto-saved 2× edit and export
were observed. Manual reopen, historical restore and multi-layer audio
alignment still require human verification. Speed applies to current
occurrences on the selected row. Empty rows have no saved speed default.

CC-87 selected ranges and accepted waiting edits reuse those same splice
fields, split occurrence IDs, linked sound, source markers and connection
records. Connected graph projects use occurrence spans and CC-28 time maps.
Save, Save As, Auto-save, historical snapshots and restore use the existing
CC-32 paths. No extra assets or schema migration are required. Wait scan
metadata, candidate ranges and dismissed suggestions are transient. Keeping
a suggestion leaves the original media and stored timeline unchanged.

Quality, the neutral surround, hover, decoder state and temporary MP4
segments are session-only. Save, Auto-save and historical snapshots omit
them. Restore can regenerate segments from approved media. Help keeps its
own transient draft. Only the Logs draft belongs to the diagnostic store.

### CC-55 and CC-56 · Keyboard editing

Split and keyboard nudges use the existing CC-33 edit transactions and
`settings.intent.splices_v1` described below. Split keeps the original media,
assigns distinct right-hand IDs and updates the link to separately placed
sound. Save, Auto-save, historical packets and restore use the same splice
schema and media inventory. No new project fields or migration are required.
The playhead, numeric range selection and keyboard focus are transient.

File → Keyboard shortcuts writes `shortcuts.json` beside `performance.json`.
It maps command IDs to chord strings. Older eight-command profiles gain
defaults in memory. A new command stays unbound when its default conflicts
with a saved chord. Saving the preferences writes the expanded map. Project
save, Auto-save, history and restore exclude this user-level file.

### CC-53 and CC-81 · Time dilation

The [timeline field](../prod/apps/creator-desktop/src/ui.rs#L6824) sets a
minimum editing span for the current project session. The editor compares
the requested number of 48 kHz ticks with the actual end across the layers
and draws the longer span. Clearing the field or entering zero restores
automatic sizing. The source viewer keeps its own media duration.

The input draft, minimum span and insertion point in empty space are local
view state. These survive ordinary timeline edits as applicable, with the
insertion point cleared when the viewer resets. Opening a different project
or restoring a snapshot resets the view. Save, Auto-save, history snapshots
and restoration omit this state. No new project record, media, migration,
undo step, playback duration or export padding is created by this control.
Edits made in the added space use the existing timeline transactions below.
The field uses [Iced text input](https://docs.iced.rs/iced/widget/struct.TextInput.html)
and the existing event wrapper. No platform permissions, codecs, worker
scheduling or acceleration settings change. Native interaction remains for UAT.

### CC-81, CC-82 and CC-85 · Row edits

The project intent in the CC-32 canonical JSON document now includes an optional
`splices_v1` array. Each occurrence stores an unsigned 64-bit `id`, a `source`
referencing the project's 32-byte source ID, and signed integer `offset` in
the original, `start` on the timeline and positive `len`, all at 48,000 ticks
per second with exclusive ends. The `lanes` mask carries picture (1), sound
(2), a linked pair (3), or a still overlay (4). Color is derived from the occurrence ID.
Absent means legacy behavior, including a selected source when no sequence
exists. An empty array explicitly clears the assembled timeline. No database
migration is needed. Earlier builds do not understand this field.

The CC-30 validator checks source metadata, available lanes, unique occurrence
IDs and nonoverlap within each lane. The edit uses CC-33 whole-project
settings transactions including undo and redo. Save, Save As, Auto-save and
State Manager snapshots use the same canonical document and existing packet
media inventory. Each referenced original, its digest, byte length, duration
and stream descriptors are required. The packet includes approved source
files, including recordings with their composited background. Reopening or
restoring a packet rebuilds the sequence from the validated settings and
the reauthorized media. A legacy reference alone cannot grant playback.
These row edits cannot be combined with separately authored scene layers.

The monitor gain, open slider, closed viewer, source selection, transient
range and clipboard, animation state and decoded seek frames stay local to the editor.
They are excluded from saved revisions and restored packets. The output
renderer reads the original media and does not apply monitor gain.

For a whole-layer drag the editor translates the row's occurrence starts
by one signed delta, including paired sound. A lifted clip can change track
in free space. A shared still trim changes the left image length and moves
the following starts in that row, retaining their relative gaps. Each drop
goes through the existing splice transaction above. No new assets, fields
or migration are required. The drag scope, temporary ruler offset and drop
preview are discarded on release or cancellation. Save, Auto-save, snapshot
and restore use the same authored intervals. Persistence of these gestures
has not been separately qualified on a reopened project.

### CC-119 · Clip levels and additional audio rows

The same canonical intent stores optional `audio_rows_v1` (unsigned 32-bit
count beyond Audio and Music). Each `splices_v1` entry can include `track`
(unsigned 32-bit audio row, zero-based) and `gain` (unsigned 16-bit linear
percent, 0–200). Absent fields mean no extra rows, main audio and 100%.
Defaults are omitted to preserve older document digests. There is no SQL
migration. Narration, Effects and subsequent numbered rows use indices 2,
3 and up. Only audio-only occurrences may use a nonzero index. Ordinary
deletion preserves empty rows. Per-row intervals cannot overlap, but
different audio rows can sound together.

Apply and Add Track commit via CC-33 and the CC-32 settings journal. Save,
Save As, Auto-save and historical snapshots use the same document and
existing approved media inventory. Open and historical restore reconstruct
row count, assignments and levels from that intent. Separate automation,
historical restore and migration of these edits back to older builds have
not been qualified. Level edits need no additional files. The open volume
panel, unapplied slider value, paste target, scroll position, motion and
peak summaries, scratch copies of approved originals and playback filter
scripts are transient. Reopening rebuilds previews from the originals.

### CC-33, CC-41 and CC-119 · Combine audio

Combine creates a stereo 48 kHz float32 WAV in a unique `ccpro-mix-*`
directory beside the working database. Its media record has a SHA-256 ID,
path, byte count, sampled fingerprint, audio stream descriptor, display name
and duration. The new splice references it at unity level on the first
checked row. Its exact tick length excludes any sub-millisecond storage
padding. The operation trims only checked audio intervals, leaves the
original media in the project and removes trailing checked rows that became
empty. A matching authorized source can be reused. No new packet schema is
needed. The original files and the active mixed asset must remain available
to save a complete packet.

The media record and replacement spans commit as one revision. Undo
restores the previous head. The workspace keeps the WAV for Redo. Save,
Save As, Auto-save and State Manager use the existing media inventory and
canonical revision. The inspector checkbox state is local. A reopened
packet starts its own history. It does not carry the live undo stack.
Linux desktop checks covered Undo, Redo, automatic saving and reopening the
mixed packet. Separate Save As and historical restore were not exercised
with the new WAV.

### CC-41 · Audio routing and stem export

Combine stores row overrides in the optional project intent field `buses_v1`.
Keys are decimal audio track numbers (layer ID minus two). Each value holds
the role (Audio, Music, Narration or Effects) and an 80 Hz high-pass flag.
An absent field or entry uses the original layer type with the filter off.
The existing layer label supplies the subrole name. The serialized timeline
inverse stores the previous `buses` map and defaults to an empty map for older
inverses. Changes invalidate the mix, including affected music returns.

Save, Save As, Auto-save and historical snapshots share the CC-32 intent
encoder. Opening or restoring a head reloads the map. No media migration
is required. The destination, export job, external 48 kHz stereo float WAVs
and `mix.json` routing and recombination manifest stay outside the project.
Restore does not recreate external exports. Native round trips await UAT.

### Right-click layer placement and narration · 2026-12-27

CC-30/32/33/36/64/84/85/119. The audio worker produces Narration.flac in a
private take directory. Stop and add validates this original, then journals
the media reference and replacement span as one edit. Images, video and
sound picked for other layers use the same media inventory and transaction.
The canonical project document in the working SQLite store retains source
ID, original path, byte length, SHA-256, sampled relink digest when present,
display name, stream descriptors, geometry and duration. The existing ccpro
packet includes inventoried original bytes. A working store still needs
access to the originals until packing.

The existing splices_v1 array uses 48,000 ticks per second for start,
offset and length. Video uses lanes 1, sound 2, linked A/V 3 and a timed
still over the picture uses 4. Stills have zero native duration. The
occurrence supplies the hold. Narration uses audio track 2. Music is 1
and the first audio row defaults to 0. Additional rows use audio_rows_v1.
The optional clip gain is unchanged. No rewrite of older documents is
needed. Older readers restricted to masks 1 through 3 cannot read mask 4.

Save, Save As, Auto-save and historical snapshots use the same canonical
revision and inventory. Linux checks covered Undo and Redo, automatic and
explicit saving, and reopening a packet with FLAC and PNG. Save As and
restoring an independent historical snapshot with these additions were
not separately exercised. Pending microphone blocks, discarded takes,
the picker, selections, render progress, analysis and timing indexes,
decoded overlays and the verified export cache are transient. They are
not additional project dependencies. An unfinished take is not embedded.

### CC-30, CC-32, CC-33 and CC-119 · Timeline layer names and removal

The canonical v2 settings.intent object may include layer_labels_v1. This
is a JSON object keyed by decimal row ID. Graphics is 0, Video is 1 and
each audio track uses its zero-based track number plus 2. A nonempty value
overrides the display name. Names are trimmed, single-line strings of at
most 64 Unicode scalar values. The empty string marks a retired row.
Deleting a row removes only its lane bits from splices_v1, drops occurrences
with no lanes left and leaves the source inventory intact. A later placement
on a retired role restores its default label. Renaming Narration preserves
the recording action. Missing keys retain their original names and roles.

No companion files are added. Empty maps are omitted, preserving older
canonical bytes. Older builds that do not know the map may reject a changed
document during canonical verification. Settings and placements share one
revision, inverse operation and journal entry. Save, Save As, Auto-save and
historical packets use that same document. In the Linux preview a renamed
row and the removal of another row survived Auto-save and a fresh reopen.
Undo and Redo are session actions. Save As and independent historical
restore with these names were not separately exercised. Row focus, pending
text, deletion prompts, precomputed media, device sessions and validation
reports remain transient. They are never required to reopen the project.

### CC-81 and CC-82 · Range deletion

A Shift-drag on the ruler includes every layer, even scrolled audio rows.
Starting on a row fixes the selection to that row. Confirmation commits
the resulting placements through the same edit journal and `splices_v1`
representation. Split pieces carry their adjusted 48 kHz source offsets,
placement times, lengths, lane, track and gain. No schema migration, extra
assets or packet members are needed. The all-layer mask (7), selection,
pending confirmation and clipboard scope live only in memory. The mask is
never written as a placement. Save, Save As, Auto-save and history use
the ordinary project document. Linux Auto-save and in-session Undo/Redo
were exercised. Separate Save As and historical restore of the new range
edit were not exercised. The export resource readings are transient.

### CC-30, CC-32, CC-33, CC-84, CC-85 and CC-119 · Shared timeline and typed rows

This supersedes the audio-only row restriction above. The canonical intent
adds optional `track_types_v1`, a JSON object mapping decimal track indices
from 2 upward to Video, Graphics, Audio, Music, Narration or Effects.
`audio_rows_v1` remains the additional row count across all types. Missing
type entries retain the earlier Narration, Effects and numbered Audio roles.
Absent maps are omitted. No database migration is needed. Older clients
without typed row support cannot safely edit a typed project.
`layer_labels_v1` keeps IDs 0 and 1 for primary Graphics and Video and
2 + track for everything else. Empty names retire rows. Clip track indices
select matching lanes in `splices_v1`. Linked picture and sound share index
zero. Other rows can refer to separate lanes of the same media ID.

An older media-only project with multiple timed originals and no authored
sequence or other scene content derives a shared edit from saved media order.
Opening it does not write a revision. A timeline edit commits the derived
placements. An explicit empty sequence stays empty. Media removed from
an authored sequence stays in the bin until explicitly added again.

Combine journals the selected replacements and the new original together.
The original is an H.264/AAC MP4 for video plus sound, optionally with stills,
or stereo float WAV for audio alone. Source IDs, paths, digests, sizes and
stream metadata follow the existing media inventory. Save, Save As,
Auto-save and historical snapshots use the same document and packet
inventory. Linux checks exercised saving, reopening and undo/redo.
Independent historical restore and Save As with these additions were
not separately exercised. Group ordering, default colors, scroll, selection,
input cache, drop queue and decoder work are derived or transient.

### Narration transport and timeline scrolling · 2026-12-27

CC-49/52/64/119. The playhead at Start narration determines the existing
48 kHz clip start. Only successfully attached takes enter the project via
the existing FLAC inventory and splice edit. Rejected silent files remain
local and outside the packet. The playback clock, level warning, pending
start and vertical scroll offset are session state. Save, Save As, Auto-save
and historical snapshots use the existing schema without a migration and
do not restore those transient values. The latest check observed the new
clip and project save. Independent snapshot restore and Save As were not
repeated in this pass.

### CC-193 and CC-49 · Personal webcam backgrounds · 2026-12-28

**Add image** writes a normalized PNG fitted within 1920 × 1080 next
to the user's device preferences. The PNG is named
`camera-<SHA-256 of PNG bytes>.png`. Its adjacent
`camera-<same digest>.name` is a plain UTF-8 label of up to 48 characters.
Names never form paths. A repeat import of identical normalized bytes
reuses the same entry. **Save name** replaces only the label. Opening
Devices checks the local PNG digests and rebuilds thumbnails. Legacy
images and entries without a usable label get an editable fallback name.
The original import path is unnecessary after the copy is made.

The library is personal to the OS profile. Linux uses the Nexyra folder
under XDG_CONFIG_HOME or ~/.config, macOS uses Library/Application Support
and Windows uses LOCALAPPDATA. **Save defaults** stores the selected
digest and Image backdrop in the existing recording-v1.json schema.
No migration of that file is required. Saving a library image or name
does not overwrite unrelated device preferences. Git ignores generated
camera PNGs and label files in redirected profiles.

Project Save, Save As, Auto-save, history snapshots, portable copies and
restore exclude this library, names and device selection. The resulting
recording includes the composited effect. A new device needs its own
library to reuse the image in future recordings. The local take's
background.png follows the existing recording rules above.

### CC-84 and CC-35 · Relink fingerprint

The mapped single-file importer and the desktop importer both populate
`MediaSource.sampled_sha256`. CC-32 stores it as an optional 32-byte JSON
array on each media entry in the v2 revision. The SHA-256 input is
`ccp-media-samples/1` followed by a zero byte, the file length and the
distinct first, middle and last windows of up to 65,536 bytes. Each
window includes its offset and length before the data. All lengths and
offsets use little-endian u64. The full original digest and byte length
still establish identity. No sidecar or schema change is required.

Save, Auto-save and historical snapshots carry the existing revision
field. Restore reads it when present. Older revisions omit the hint and
continue through full digest verification without migration. The desktop
has its own import path. The single-file entry point has no desktop caller
and its output has not been exercised through those save and restore flows.

### CC-43, CC-52 and CC-84 · Media derivatives

The existing embedded original, digest and media metadata remain the
inputs to project saves, Auto-save, historical snapshots and restore.
Newly recognized formats use the existing format string and stream
fields. No schema migration is required. Older builds may lack a
corresponding decoder. The anonymous frame mappings, temporary animated
WebP staging files, MJPEG movies and packet indexes are disposable
session data. Reopening reconstructs them as needed. No proxy replaces
an original during project recovery or final export.

### CC-33, CC-51, CC-81, CC-82, CC-84 and CC-85 · Media and layer edits

A multi-file picker stages originals in picker order. The committed v2
revision contains the existing media records, display names, original paths,
full digests, byte lengths, sample fingerprints, metadata, stream descriptors
and placements. A confirmed project card deletion removes its media record,
trade-show entry and explicit occurrences. Other explicit placements keep
their times. An older sequence derived solely from inventory order is
derived again on open. Deletion never unlinks a user file. Undo in the
working store can reference the old original. A newly saved packet excludes
the removed original unless another retained record needs it.

A cross-row move writes the existing track and lane fields in
`splices_v1` using the 48 kHz clock. Moving one side of a main-row linked
pair keeps the original ID on the video and gives audio a separate ID.
A double-click lift to a different layer resets only the lifted occurrence.
The editor retains source identity, trim and content, including native card
text and animation bindings. It clears that clip’s camera and Focus data,
placement and motion overrides, mix and gain, acoustic edits, effects,
automation decisions, parent attachment and transitions touching it.
This also removes its overrides in saved layouts. A retimed lift returns
to the selected source duration and detaches a separately retimed partner
so that partner keeps its own timing. The pending lift ID is transient.
Typed destinations reuse `track_types_v1` and layer IDs. The journal
stores one revision per move or picker submission. No schema migration,
extra asset or sidecar is needed. Save, Auto-save and historical snapshots
use the current revision and existing original inventory. Restore reads
that same document and requires the referenced originals. A legacy media
list has no project journal. Its removals stay in memory until saved.

Linux manual checks covered delete and undo, mixed picker import with
undo and redo, saving and reopening the imported clips, and a linked video
move with undo and redo. The [Graphics drag check](../prod/docs/measurements/CC-89/README.md)
covered Save and reopen after resizing and moving within a row, then
Save and Undo after moving one edited image to another layer.
Historical snapshot recovery was not exercised
for these actions. Selection, picker errors, open menus, press times,
drag overlays, decoder observations and frame queues are transient.
The OS profile retains its CPU, RAM and mode in the existing performance
settings file. Project restoration does not override that profile.


### CC-54 and CC-55 · Local diagnostic data

The desktop stores diagnostics/local-v1.sqlite3 beside the per-user
Performance settings. It initializes missing tables on first run. The
failures and attachments tables contain entry IDs, UTC milliseconds and
JSON events. The profile row holds JSON preferences, a draft, selected
IDs, system inclusion, repository and last submission status. Missing
profile fields use defaults. The new store does not migrate or clear the
existing GitHub submission quota database. There is no project migration.
The hardware snapshot is session memory and is regenerated at startup.
Clear logs removes failures and selected diagnostic attachments while
retaining authored draft text. Project Save, Save As, Auto-save,
historical snapshots and restore exclude all of this user-local state.

### CC-40 / CC-52 / CC-84 / CC-85 · Embedded audio on Video-row imports

Video-row imports use the existing source inventory and stream descriptors.
The packet keeps the original bytes, source identity, digest, size and
stream metadata under the existing media rules. A linked primary occurrence
uses lanes 3 in `splices_v1`. Silent video uses lanes 1. When a separate
row is needed, picture and sound use lanes 1 and 2 at identical start,
offset and length in 48 kHz ticks. Additional Audio rows use `audio_rows_v1`
and `track_types_v1`. Separate occurrences have independent IDs and edits.
No new file or schema migration is required. Existing picture-only edits
remain intact because an absent sound lane may be deliberate.

The journal commits placement and any new row in one revision. Save,
Auto-save, historical snapshots and restore use the existing project
intent and original media inventory. Linux inspection of an auto-saved
packet and reopening it verified the linked, silent and secondary
placements. Historical restore and explicit Save were not separately exercised for this change.
Scrub resumption, the displayed thumbnail, indexing, progress counters,
ETA and drag feedback are transient and excluded from all snapshots.

### Timeline tools and background saving · 2026-12-28

CC-49, CC-51, CC-53, CC-55 and CC-81. The divider is a local optional
logical coordinate in the existing accessibility.json preferences, clamped
to the current window. Existing preferences without it use the default grid.
The local Library reads older three-item media records and can store a
display title and summary alongside them. Neither a title nor a catalog entry
grants access to media. Guide bindings, thumbnails, open panels, selection,
snap guides, active tools and pointer previews are outside project history.

CC-82 and CC-83. The project retains each occurrence in the existing
`settings.intent.splices_v1` array. The source digest and `offset` refer
to the original. The half-open sequence interval uses `start` and `len`
in 48 kHz ticks. Optional `source_len`, `track`, `gain` and `paired_audio`
retain rate, layer, volume and the separate embedded sound occurrence.
Combined clips use lane bits 1 and 2. A J/L edit unlinks the occurrences
before changing just one side. No rendered frames or new media files are
required for these edits. Linked captions use existing word IDs and scopes.
Occurrence effects and automation use the target ID and the source map.
The transient parent-to-child map is discarded after the transaction.

CC-118 / CC-119. The optional v2 JSON array `settings.intent.acoustic_v1`
stores sorted, nonoverlapping gain regions for each sound occurrence.
`clip` references an audio-bearing `splices_v1` ID. `start` and exclusive
`end` are 48 kHz ticks in that original's source clock. `gains` contains
four integer percentages (0–200) in speech, background, low noise and
hiss order. Unity removes the override. Region boundaries follow the
retained source interval through trims and splits. The inverse uses the
optional `acoustic` field inside `timeline_inverse_v1`. Both arrays default
to empty for older packets and are omitted when empty. Older readers
may reject packets with these fields. No schema rewrite is required.

Apply commits the mix to the same CC-32 revision used by Save, Auto Save
and historical snapshots. CC-36 reads this state on restore, including
the previous mix for undo. Rendering requires the existing verified
originals, an FFmpeg build with arnndn and the application's embedded
`prod/crates/creator-audio/assets/voice-v1.rnnn` weights. No processed
audio, speaker identities or model files are saved in the packet.
Unapplied controls, the yellow time selection, comparison mode, device,
queued samples and chart history are session-only. Historical restore and
automatic save of this field still need independent native qualification.

CC-118 Acoustic Signal Tracing. Track voices optionally runs the bundled
`prod/crates/creator-audio/assets/voxceleb_resnet34.onnx` model locally.
Apply maps the estimated speaker turns back to the selected clips' source
intervals and stores the resulting speech levels alongside the three
residual levels in the same `acoustic_v1` array. Adjacent identical gains
merge. For independent stereo speech, `gains[0]` gives the left speech
percentage. The optional integer `right_speech` (0–200) gives the right
percentage when it differs. CC-30 validates the bounds. Absent values
use `gains[0]` on both sides, so existing packets need no rewrite. Older
readers with strict field checking can reject this addition. Save, Auto Save, snapshots,
undo and restore use those gain intervals. Playback and export of saved
edits do not repeat voice matching. Reopening restores the rendered mix.
The individual speaker controls cannot be reconstructed from that mix.
Track voices computes a local turn map for the selected scope. The map,
voice embeddings, candidate profiles, appearance counts, cumulative
matched durations, dominant profile, source labels, similarity estimates,
analysis buffers, the match cutoff, chart zoom, grip size and animation state stay in memory
only. Reopening requires fresh analysis for these estimates. This adds
no asset, schema field or migration. The transient tracker layout leaves the saved workspace divider
unchanged. The normal workspace divider still saves independently.
Native observation covered local gain regions and manual Save on the
timing fixture. Per-speaker restoration, Auto Save and history restore
still require qualification on suitable speech material.

CC-118 signal removal is staged on an in-memory preview of one audio
occurrence. The menu, confirmation choice, source-slot mask, identity
anchors and temporary audition are discarded on scope change or close.
Delete alone writes neither a media file nor a project revision. Add to
timeline intersects the confirmed removal mask with the occurrence's
saved mix over its entire retained source span, even if the original
selection was shorter. Other gains, clips and project assets remain
unchanged. Resulting levels and their inverse use the same
`acoustic_v1` and `timeline_inverse_v1` records. No additional proxy
asset, schema or migration is needed for deletion. After commit use
project Undo to restore the previous intervals.

CC-89. The optional v2 JSON array `settings.intent.transitions_v1` stores
the ordered, nonoverlapping transitions. Each entry records `style` (snake
case), `start`, `cut` and exclusive `end` (48 kHz timeline ticks), `left`
and `right` (Video or Graphics occurrence IDs in `splices_v1`), `fit` (hold the
boundary pictures where extra original frames are unavailable)
and `bypass`. One occurrence may supply both sides. For two shots
separated by empty time on their row, `cut` is the integer midpoint of the gap.
The occurrence IDs resolve both lane and track, including mixed picture
cuts selected on the ruler. A still's authored interval supplies its duration.
Older readers restricted to video IDs can reject a Graphics transition.
Blends keep each side at its authored speed and hold edge frames across gaps.
Existing fit flags use this behavior without rewriting saved ranges. Fade through black
reaches black at the outgoing edge and starts again at the incoming edge.
Scene fades now include overlapping graphics, including on reopened
projects. No new fields, migration or media copies are needed. Older
readers that require touching clips can reject transitions across gaps.
Type, range and references are checked on load. Rendering checks the original handles
again. Same-layer moves and still duration changes keep both occurrence
IDs. The outgoing and incoming portions follow the respective edges,
limited by the available clip lengths. The planner recalculates the cut
and handle fit while retaining the style and bypass choice. An invalid
move of an intact pair fails without publishing a destructive revision.
Deleting or explicitly moving a participant to another layer removes
its transition in the same edit. Undo can restore it. No rendered intermediates or gallery
icons are project assets. The existing verified originals remain required.

Save, Auto Save and historical snapshots share CC-32 serialization.
CC-36 reads the same state on restore, including the optional previous
`transitions` array in `timeline_inverse_v1`. Both arrays default to empty
for earlier v2 data and are omitted when empty. Older readers may reject
authored transitions. The selected card, highlighted range and temporary
Original preview remain local to the viewer. Protected source effects
cannot yet be combined with transitions. Nonlinear timing and linked
event remapping across a blend remain outstanding. The Linux preview
reopened a published packet with the saved Iris range. Auto Save and
manual Save were not isolated from each other in this check. Historical
restore was not exercised for transitions.

CC-32, CC-33 and CC-36. A splice change through the settings transaction
can include an optional `timeline_inverse_v1` JSON string in the canonical
intent. It holds the previous placements, layer labels and types, additional
row count, captions, effects and automation. It carries no nested history
or path grants. Missing means a normal earlier v2 document. An unrelated
commit clears the portable inverse. During packet extraction the application
validates and journals the previous and current states in private staging,
checking the resulting settings and revision before publishing the working
database. This restores the last timeline operation when present. The full
local revision journal remains separate. Earlier builds lack inverse support.

Save, Auto Save and historical snapshots use the same authored settings and
original inventory. Restore uses the same packet reader. The one-minute
deadline, pending receipt and background job are session-only. Local journal
commits still precede packet publication. The timer batches dirty changes and
defers while recording, exporting or finishing an edit. Only the captured
revision can become clean. Historical restore, linked caption/effect fixtures
and other native platforms were not exercised in this pass.

### CC-146, CC-148, CC-154, CC-161–169, CC-176 and CC-180 · Authored animation sources

The broker uses two separate host-opened SQLite stores. No path comes from a
tool argument. A scene archive travels with the user. The machine's installed
runtime registry stays local. These are new version-one tables, created on
the first successful write. There is no earlier animation schema to migrate.
The reader rejects unknown scene document versions.

- `scene_revision_v1` uses the animation project ID and integer revision as
  its key. Each row contains a compact UTF-8 JSON document, its SHA-256
  digest and the contract snapshot. The document includes the logical source
  tree, file IDs, media types, roles, byte sizes, text/binary distinction,
  asset and font bindings, entry ID, seed, parameter values, optional
  parameter manifest, engine and adapter pins and dependency lock. A blank
  project has no selected entry. Older rows remain immutable.
- `scene_resource_v1` stores SHA-256 addressed chunks of at most 256 KiB
  for source, bound media and fonts. Empty resources have the empty digest
  and no chunks. The archive must include the entire table, including data
  referenced only by older revisions. Derived previews and render caches
  are separate. No credential store, provider profile, network grant,
  runtime installation directory or original media path is serialized.
  Authored text and explicitly supplied resources remain user content.
  Common credential patterns are rejected, but this cannot guarantee that
  arbitrary user files are free of secrets.
- `scene_creation_v1` binds the principal, editor project, operation and
  idempotency key through a digest to a request digest and original receipt.
  The first revision and receipt commit together after output validation.
  A retry reuses the first result even after later revisions.
- The optional document field `known_scenes` contains registered scene
  references for this revision. Absent means an empty list. Existing v1
  documents and hashes remain unchanged. Registrations for retained modules
  receive fresh module and scene IDs. Replacement clears obsolete registrations.
  Parsed candidates and diagnostics are recomputed, with no persisted Python objects.
- `scene_mutation_v1` is created on the first successful edit or restore.
  Its text key hashes the principal, editor project, tool, animation project
  and idempotency key. The request digest is a BLOB and the original response
  data is compact UTF-8 JSON. Back it up with the archive to retain retry
  behavior. The same transaction appends one revision, reuses verified
  resource chunks and saves its receipt. A restore copies the selected source,
  entry, runtime pin, bindings, parameters, lock and seed forward. Existing
  revisions, timeline clips and verified renders stay untouched. No prior
  receipt schema needs migration.
- `scene_runtime_v1`, `scene_image_v1`, `scene_reference_v1` and
  `scene_default_v1` hold the approved catalog, dependency lock, immutable
  runtime payload, pinned documentation and default per engine. A compatible
  pack is needed on the destination machine. Changing a default leaves all
  existing project pins untouched. Use a consistent SQLite backup when
  copying a live archive, including any committed WAL data.

CC-176 stores pending proposals locally in `scene_proposal_v1` on the
runtime registry connection. The key is a digest scoped to principal, editor
project, tool, animation project and request key. Each record includes a
request digest BLOB and review JSON containing the source snapshot, selectors,
source identifiers, optional proposed lock string and response data. Free-form
reasons stay out of storage. The table is created on demand. Legacy catalogs
and locks without dependency maps have no declared candidates. No animation
revision changes on proposal. A separately approved pack has its own pin.
Proposals stay local and are excluded from desktop saves and history.

**Save and restore boundary.** Broker creation, edits and restores save directly in the animation
archive. The broker reads immutable revisions and verifies source identity
independently of the desktop session. Normal desktop Save, Save As, Auto Save,
historical snapshots, portable project bundles and timeline restore do not
yet attach or reopen these stores. No desktop v2 migration is required by
this batch. Graphics authoring, timeline insertion
and derivative handling have separate tickets. Grants, current selection,
MCP sessions and connection handles are transient and require fresh host
authorization on every call.

### CC-170–175 and CC-177–179 · Broker jobs and timeline media

The broker adds the following SQLite tables on demand. Existing archives
need no rewrite. An absent table means no entries of that kind. Copy the
archive consistently with its committed WAL data.

- On a successful discovery poll, `scene_locator_v1` stores the principal,
  locator digest and JSON with the source snapshot, logical module, export
  or factory, parameters and hash, scene key and class. A different source
  revision or runtime requires fresh discovery.
- CC-177 adds a version-one `parameter_manifest` file to the existing revision
  and resource tables. Its JSON holds scene identity, module and binding
  digests, parameter schema, defaults, binding targets and widget hints.
  The document carries the current values. The existing mutation and source
  revision paths preserve previous values and manifests.
- `scene_timeline_v1` stores the broker timeline ID, revision and JSON clip
  array. Each animation occurrence references its verification receipt and
  content digest. Times are 48 kHz ticks. Copy all `scene_resource_v1`
  chunks for the placed movie or raw RGBA sequence, including superseded
  outputs. `scene_undo_v1` stores the operation ID, timeline ID, request
  digest, before and after clip arrays and commit receipt in the same
  transaction. Retaining the prior array and media allows a host to reverse
  the edit. Restoring a source revision does not rewind the timeline.
- The machine registry holds syntax receipts in `scene_syntax_v1` and
  grant-scoped PNG data and digests in `scene_preview_v1`. Exclude these
  caches from portable archives. Job handles, unplaced output, runtime
  profiles and review permissions are
  session data. A saved generated script follows the ordinary source path.

The broker commits directly to its archive. Desktop Save, Save As, Auto Save,
historical snapshots, restore and desktop Undo do not import or replay these
broker tables. No desktop project format changed. Desktop animation placement
continues through its existing editor path.

### CC-118 · Individual bursts and frequency-dependent speech edits

The optional `bands` field on an `acoustic_v1` interval is an array of
16 integer percentages in 0–200. Stereo pairs are ordered by high speech
remainder, background, rumble, hiss, then four successive speech bands
ending at 320, 800, 1800 and 3600 Hz. The filter taps use the existing
48 kHz RNNoise output. The four tap differences plus the remainder
reconstruct that speech. The array takes precedence over `gains` and
`right_speech` when present. Uniform edits omit it. Existing projects
without this field use the previous four levels and optional right speech
level. No migration is needed. Older strict readers may reject this field.

A single event uses the selected onset and exclusive end within the same
audio occurrence. Its saved per-band gains multiply the previously saved
mix only across those intervals. Save, Auto Save, history and inverse
packets use the existing CC-32/36 project paths, validation and media.
The native Linux session verified a committed burst and Undo. The new
field still needs independent Auto Save and historical restore checks.
No new file accompanies a project. The rolling event audio, detector
features, model activations, tuning sliders, provisional speaker masks
and event highlight stay local to the tracker. Reopening restores the
committed gain intervals. It does not restore the detector session.

The optional integer `removed_events` uses bit 0 for a transient, bit 1
for an impact and bit 2 for Residual noise within a gain interval. Missing
means no estimate was retired. CC-30 accepts nonzero masks from 1 through
7. Older projects require no migration. Readers that accept only 1–3
will reject edits carrying the new bit. It prevents a second subtraction
of the same residual estimate from the saved mix. The saved stereo band
gains already encode the chosen isolation strength.
Only the gains determine rendered sound. A tracker opened on existing
edits starts from those gains. Subsequent changes multiply the saved
levels up to the project maximum of 200%. Original temporarily bypasses
the edits, while All prepares a reset. Only Apply commits that reset.

CC-118 · Adaptive spectral masking uses the same `acoustic_v1` source
intervals and `timeline_inverse_v1` records above. Save, Auto Save and
snapshots serialize the committed levels and retirement bits. Manual
Save and reopening a private Linux copy retained the edited mix on
clip 7. Undo and Save restored the prior empty edit list on revision
157. Auto Save and history restore of this mask still need separate
qualification. The 64-cell profile, turn estimates,
display data, audition controls and uncommitted deletion stay in RAM.
No extra asset, audio proxy or identity information enters the project.

### CC-84 · Original stream profiles

The v2 settings intent includes optional `stream_info_v1` entries keyed by
source digest, each with the ordered stream index, kind, codec, time base,
native duration when reported, dimensions, frame and audio rates, channel
count, rotation, alpha and optional premultiplication flag. These observations
grant no file access. CC-30 validates identity, ordering, stream type, geometry
and clock against the original descriptors. Missing entries use legacy
descriptors and unknown extended data. No new asset file is required.
The shared CC-32 codec carries this data in Save, Auto-save and historical
packets, including restore. Relink retains the profile and media deletion
removes it. Old canonical documents omit the new array. Existing legacy
round-trip checks passed on Linux. Native UI restore of new profiles and
older-reader compatibility remain unverified.

### CC-119 · Clip mix and sample envelopes · 2026-12-29

The existing `splices_v1` JSON in the CC-32 project snapshot retains clip
position, source offset, source length and gain. Its new optional `mix`
object holds `muted`, `solo`, signed `pan` (−100 through 100) and nullable
`envelope`. The envelope stores `offset` and `span` in source samples and
`duration`, `fade_in` and `fade_out` in the original 48 kHz edit clock.
Splits and speed changes keep the envelope anchor. Moving just the picture
leaves audio settings with the audio occurrence. No new sidecar is required.
Missing mix means centered, unmuted, no solo or fades. Default mix is omitted
so existing canonical snapshots require no rewrite. CC-30 validates spans,
bounds and lane compatibility. The existing Save, Auto-save, history and
restore paths all carry committed splices. Pending panel fields are local.
The two CC-41 mixer doctests passed. New mix values have not been verified
through interactive save, reopen and delivery on each platform.

### CC-147, CC-157, CC-158 and CC-171 · Animation drafts · 2026-12-29

**Chat preview.** Create & preview and Update & preview inspect the returned
source locally and save a new revision when there is one valid scene.
This uses the same project transaction and v2 object as manual editing.
A render failure can leave that source revision in history. No timeline clip
is added until placement. Chat history, the in-memory copy used to identify
a follow-up, prompts and unsaved proposals are excluded from Save, Auto-save,
snapshots and restore. This workflow needs no schema migration.

**Committed source.** In Graphics, **Save revision** commits the
working tree. **Use & save** replaces the active file with the approved
OpenAI proposal and commits the tree together. The transaction checks
project identity and revision before updating the existing CC-32 store.
The optional v2 JSON object `settings.intent.animation_sources_v1` contains
`files` (relative slash-separated names to UTF-8 Python source), `active`
(the open file key) and `scene` (a nullable selected class name). Source
text is embedded. No external Python directory is needed to edit a saved
tree. The active file uses the editor's newline convention. CC-30 checks
portable logical names, case and normalization collisions, active membership,
NULs and size bounds (1,024 files and 8 MiB). The object is omitted when
absent, so earlier v2 documents keep their canonical encoding. There is no
backfill for earlier session-only drafts. Use an updated reader for documents
containing this field.

**Coverage.** Save, Save As, Auto-save, historical snapshots and recovery
serialize the committed head through the existing project document. Open,
historical restore and local undo/redo reload the corresponding source tree
and class. Portable packets carry the selected head. Local undo history is
not transferred as a separate journal. This coverage is from code inspection.
The existing storage checks exercise compatibility, history and portable
transfer, without a scene-specific fixture.

**Exclusions.** Uncommitted text, unaccepted proposals, scratch history,
static diagnostics, prompts, selected cues, grants and unverified key input stay
in memory. Projects contain user-authored code, so review imported files
before sharing. Common credential markers block a revision, but arbitrary
sensitive text cannot be identified reliably. A .py export contains only
the open editor text.

CC-147 folder import stores PNG, JPEG, GIF, BMP, TIFF, WebP and SVG images
in the optional `SceneSources.resources` map. Keys are portable paths
relative to the import root. Values are standard padded Base64 strings.
The source and encoded images share the file count and size limits above.
Missing maps load empty and empty maps are omitted, preserving prior source
hashes. The committed tree and clip binding use the same representation
for Save, Save As, Auto-save, history, snapshot restore and portable reopen.
The source digest covers the images. Workers stage them alongside the
Python tree for paths relative to `__file__`. The script library and .py
export store script text only. Unsaved imports and other file types are
outside these snapshots. No live restore was performed.

The desktop authoring tree has no CC-146 runtime pin,
locks, installed fonts, rendered output or timeline occurrence.
The separate broker archive described above is unchanged.

An explicitly tested new API key belongs to the OS credential store under
service `com.nexyra.content-creator-pro`, account `animation-openai`. There
is no key, request log or credential fallback file in project storage.
CC-171 can create a local registry table `scene_syntax_v1` on first use.
It stores a scoped validation ID, request digest and JSON receipt with
snapshot references and diagnostics. The registry is independent of project
Save, Auto-save, history and restore. A restored project must authorize its
files again. No registry data is needed to open the original document.

### CC-147, CC-152, CC-155 and CC-156 · Verified animation media

The CC-152 chapter cache is derived, session-local data. The editor keeps a
bounded set of compressed, verified chapters in memory. The worker stages
ordered copies in the private render directory and lends verified files to
the shared viewer. Partial playback, progress, device grants and cached bytes
are excluded from Save, Auto-save and snapshots. Restore rebuilds them from
the saved source on the next render. No schema or migration changes apply.
Only the assembled movie can receive a placement receipt.

The source-only description above applies until placement. **New Video layer**
and **Overlay** add the verified silent QTRLE MOV as an original through
the normal media journal. New renders are staged in a private temporary
directory. Placing publishes a digest-named file under the live project
workspace at `ccp-assets-animations/media/Animation-<sha256>.mov`.
The original's digest and byte length remain subject to the normal media
checks. Media unpacked from a portable project can have a different path.

The v2 `settings.intent` document includes optional animation maps.

* `animation_media_v1` maps verification IDs to SceneBinding objects.
  Each includes the complete Python source tree, selected class, source
  revision, runtime, source and output SHA-256 byte arrays, output and
  verification IDs, frame count, rational delivery rate (fps numerator and fps_denominator),
  integer native_fps, timing choice and pixel dimensions.
* `scene_placements_v1` maps decimal splice IDs to arrays containing the
  verification ID, horizontal translation and vertical translation. Offsets
  are signed integer percentages of the canvas. Overlay translations are
  independent of source. Standalone clips use a new Video row.
* When any occurrence has a custom size or a video target, the writer
  uses `scene_placements_v2` for the entire placement map. Each array
  contains the verification ID, X and Y offsets, integer scale from 10
  through 200 percent and a nullable video track number. Zero identifies
  the base video. Null means there is no overlay target. A bound
  overlay is visible when its video row supplies the visible picture.
  The new Graphics row uses the existing track count and type metadata.
  V1 records load at 100 percent with no target. The writer keeps v1
  for those defaults to preserve historical document bytes.

New CC-155 receipts use the SHA-256 of the compact JSON array tagged
`scene-verification-v2`. In order it contains the tag, pinned runtime digest,
source revision, width, height, delivery rate numerator and denominator,
native rate, timing choice, output ID, source digest, media digest, frame
count and final-quality flag. CC-156 requires final quality for placement.
The ID remains a 64-character hex key. Existing v1 receipts retain their
original checks over output ID, source and media digests, frame count and
quality. They do not independently attest the runtime or timing fields.
Saving or restoring a snapshot never upgrades a receipt. Render again to
obtain a v2 receipt. The session chapter cache uses v4 keys incorporating
the source revision, runtime identifier and version, native rate and budget profile.
The output ID also binds the renderer, scene, delivery pass and asset digests.

CC-85, CC-89 and CC-156 use `splices_v1` (lane 1 for standalone Video,
lane 4 for targeted Graphics), `audio_rows_v1` and `track_types_v1`.
Existing standalone Graphics animations remain unchanged on open.
**Move animation to Video** journals a new Video row for an unbound,
centered, 100% animation, preserving the occurrence ID, receipt, source
and timing. Save, Auto-save, history and restore use the existing snapshot
and media paths. The new placement routes still need full round-trip
qualification. Hover state, Studio preview rate, preview resolution
and monitor background remain session-only. No migration is required.

Absent maps load empty and empty maps are omitted. No schema backfill
or automatic execution is required. Older readers may reject new records.
The journal commits media and placement together, propagates links across
split descendants, and retains prior media for undo. Save, Save As,
Auto-save and historical snapshots use the same document and portable
media collection. A receipt in a document cannot authorize a Python job.
Restoring the committed media requires no API credentials or renderer.

Uncommitted transforms, studio chat, temporary preview samples, running jobs, stage files, credentials, and
AI preferences and the parked viewer are outside the project.
The local ManimGL runtime, separate SHA-256 manifest pin, external fonts
and system libraries are not bundled. A pin alone cannot recreate a missing
installation. The scene image resources described above travel with the source.
Frame-specific bindings and separate authored sound are not implemented.

### CC-147 and CC-157 · Animation modes and device preferences · 2026-12-29

ChatGPT and Manual share the existing committed scene tree, verified media,
placement and revision format described above. Switching tabs does not commit,
upload or execute a scene. Manual **Render preview** can run local inspection
first. The project records a revision before rendering. A preview alone creates
no timeline item. No project schema change or project migration is required.

The application settings directory now contains `ai-connections-v1.sqlite3`.
Both tables are SQLite STRICT tables created if absent. Each has a TEXT
primary key `provider` with the value `OpenAI`.

- `ai_profiles_v1` contains TEXT `credential_ref` and `model`. The only
  accepted reference is `animation-openai` for the OS service named above.
  On first load without that row, a valid legacy `animation-model-v1`
  identifier creates the link. The old file is retained. Model verification
  updates the link. The key remains in the OS credential store. Startup
  reads metadata without unlocking the vault or enabling cloud use.
- `ai_estimates_v1` contains TEXT `budget` and `blended_rate` for the USD
  budget and average USD per million tokens. Empty strings clear the inputs.
  Background writes coalesce edits independently of model verification.
  Previously these fields lived in memory, so lost amounts cannot be migrated.
  Session usage, grants and connection checks reset on restart.

Save, Save As, Auto-save, undo, historical snapshots, portable transfer and
project restore exclude this database and OS credentials. Reopening a project
on another device requires a separate local connection there. Losing the
database loses the local settings. It does not revoke the API key.


### CC-157–159 · Animation provider removal

The editor no longer uses the local language model provider. The former
endpoint, model selection, inference options and streamed text were session
data. Saved scripts remain ordinary Python source. Existing model caches on
the device are left untouched and excluded from Save, Auto-save, snapshots
and restore. No project schema change or migration is required.

### CC-147, CC-152, CC-153, CC-155 and CC-156 · Local scripts and preview

Pasting Python in Manual or ChatGPT → Advanced saves a copy of the active script in the local settings
directory in `animation-library-v1.sqlite3`. The first use creates the
`scripts` table with INTEGER primary key `id`, unique BLOB `digest` (SHA-256
of source), TEXT `title`, `description` and `source`, INTEGER `community`
(1 for Manim Community, 0 for ManimGL) and INTEGER `updated` (Unix seconds).
Re-pasting the same source retains saved metadata. Saving details updates
that source. Changed text has its own digest. The Script library tab lists the most recent
1,024 rows. It loads the selected text without executing it. This first
version has no predecessor to migrate. The library stores local plain text.
It contains neither external resources nor the rest of a multi-file project.

The library is independent of Save, Save As, Auto-save, snapshots, undo,
project restore and portable transfer. Those paths still use the existing
project scene tree and verified placement records. They do not preserve
library titles, descriptions, unsaved edits, the UI engine picker, temporary
movies, progress counters or timing estimates. Confirm the engine when
reopening a project. Installed engine packs remain device prerequisites.
Preview receipts cannot authorize timeline insertion. The desktop renders
and verifies the requested project profile before placing a draft.

## Workspace, recording and timeline changes (CC-57, CC-62, CC-74, CC-76, CC-79, CC-86, CC-88, CC-90)

- Device preferences in `accessibility.json` version 1 now include a language
  index into the append-only CC-57 language list, three Detailed flags and
  three optional divider heights in logical units. Compact, standard and
  wide windows use widths below 1024, below 1600 and 1600 or above. Missing
  fields select English, Simple and the legacy divider. Save preferences
  with Apply changes. The optional display key identifies the arrangement,
  scale and editor display using a local hash. Zero assigns a legacy layout
  to the first detected arrangement. The secondary flag enables a passive
  viewer on another available output. The layouts array retains up to 12
  earlier arrangements with their flags and divider overrides. Reset workspace
  clears the current layout choices, secondary flag and divider overrides.
  Window coordinates and searches are transient. Save, Auto-save, historical
  snapshots and restore exclude all these per-device preferences. Older
  readers that reject unknown preference fields require a settings reset.
- A scheduled preview writes `schedule-v1.json` once in the local take
  directory. Schema 1 records start and optional stop as SystemTime values
  (seconds and nanoseconds since Unix epoch), UTC offset at the start,
  duration in seconds, source kind and identifier, optional input IDs,
  frame rate, pointer request and the live-preview permission requirement.
  The additive preflight and requires_fresh_start fields describe the preview
  check. Records lacking them retain the same fresh consent requirement.
  This is intent only. The file cannot renew a grant, start another take
  after restart or prove that the recording succeeded. It can remain
  after cancellation. Presenter text and preparation checks stay in the
  desktop session and never enter the worker request. CC-79 sends only a
  transient X11 controller ID when available. Controller exclusion, skipped
  intervals, overload and disk warnings are live worker reports. No new
  project fields are required. Save, Auto-save, snapshots and project
  restore omit all presenter text, preparation checks and warnings.
- CC-76 keeps the latest local schedule beside performance settings in
  `last-schedule-v1.json`, a JSON pair of SystemTime and outcome
  (waiting, started, saved, blocked, cancelled or interrupted). A sibling
  .lock serializes scheduled previews. Startup reads the last outcome
  without rearming the timer. An abandoned waiting or started record
  indicates a cancelled, missed or interrupted schedule. Earlier profiles
  have no last outcome. No schedule grants or device IDs are copied into
  projects by this record. Save, Auto-save, snapshots and project restore
  exclude both local schedule files.
- The local take's `timing.jsonl` start event identifies scheduled starts,
  actual start time, requested and available pointer metadata and the
  absence of click events. Optional pointer records hold an output frame
  index at the take frame rate, original picture PTS, picture size, tip,
  shape or hidden state, hotspot and scale. The frame index excludes
  pauses. Older journals without these fields have unknown capabilities.
  Importing a finished video does not attach this journal to the project.
  Reconstructed pointer geometry, styles and idle fade are transient.
- CC-86 and CC-88 use existing v2 `attachments` and `maps` in CC-32.
  An attachment stores child ID, optional parent ID, offset and optional
  role, generated flag, timing and audio lane policy. Each map stores the
  clip ID, sequence intervals, source endpoints and knot timestamp pairs.
  The temporary edit plan carries replacements into CC-33. The serializer
  needs no migration. Save, Auto-save, historical snapshots and restore
  use the existing fields for committed snapshot data. The desktop splice
  editor does not yet author these graph or curve plans. Reopening a
  project after these operations has not been verified.

Save, Auto-save, historical snapshots and restore exclude device preferences,
local take journals, scheduling intent, private preparation, uncommitted
plans and qualification reports. Copying the project alone cannot restore
these items. No project version change is required.

### CC-51 · Titles and focus markers

The rail text field and inspection zoom are session-only. Opening a title or
marker creates a separate local Python draft. Save revision and Deploy use the
existing CC-147 source and CC-156 placement records described above. Project
Save, Auto-save and historical restore follow the same committed revision and
media rules. Unsaved fields and drafts are excluded. No schema change or
migration is required.

### CC-53 · Inspector controls

Graphic alignment and stroke are session defaults. Their values become Python
source in the generated draft, using the same save and restoration path as
CC-51. The aspect buttons use the existing export settings. They introduce no
new saved field, historical record type or migration.

### CC-92 and CC-93 · Focus, Ken Burns and Parallax

The existing project settings JSON keeps legacy `focus_v1` entries readable.
They store one source-relative interval, a target rectangle in basis points,
a zoom percentage and a smoothing flag per video occurrence. The new editor
can remove an old move or replace it explicitly.

New edits use optional maps under `variants_v1` in the same project file.
Missing maps default to empty and empty maps are omitted on write. No
conversion of an older project or additional camera sidecar is required.

- `camera` in the live layout and each saved composition maps occurrence IDs
  to ordered moves. Each move stores start and exclusive end in 48 kHz source
  ticks, mode, curve, up to 64 two-axis anchors in basis points of the
  composed picture before captions, zoom and speed percentages. Highlight
  settings include shape, size in basis points, RGB ink, glow, fade, vignette,
  RGB tint, percentage opacity and blur. Resizing retains the same center
  and writes those existing size fields. For previously authored Focus,
  the viewer and exporter derive a 200 ms tail limited by the next
  camera move and clip boundary. Newly applied Focus on a highlight
  keeps the return inside the selection.
- Focus and Ken Burns accept a decimal pause. Applied moves store a
  positive integer `pause_ticks` in 48 kHz timeline ticks, rounded to
  the nearest tick. Missing values and zero input use the existing timing
  and omit this optional JSON field, preserving earlier packet bytes.
  A Focus hold on a highlight sets the effect length to the hold plus
  up to 400 ms each to enter and return, capped by the highlight. Only
  the ramps shorten when needed. Ken Burns adds a hold for each anchor,
  including both ends.
  The shared draft default, slider scale, display unit and unfinished text are transient.
  The authored values travel with the existing layout and saved compositions
  through Save, Auto-save, revision snapshots, undo and restore. There are no
  new files or schema version changes. Older apps cannot reproduce these holds.
- New Ken Burns moves also store `scan_speed` as a JSON integer from 1
  through 1200, default 100 for new drafts. Unlike the old `speed` field,
  this controls projected distance per second at a fixed zoom. Absence
  selects the legacy timing and zoom. Serialization omits the absent field
  in existing moves including embedded history. Editing and applying an
  old Ken Burns move converts only that move. Older builds lack this
  timing model. The path, duration and reachable anchors are derived
  from the authored coordinates, zoom, project aspect and speed.
- For moves with `scan_speed`, the guide and compositor now treat the
  existing coordinates as exact pivots. This changes the framing and
  duration estimate of previously clamped scans. Reopening keeps their
  authored timing.
- Applying Ken Burns or Focus to a timeline highlight writes
  `fit_highlight: true` alongside the two source ticks and any pause.
  Ken Burns also keeps `scan_speed` for use when applying to a whole clip
  without a highlight. The preview and exporter derive the movement time
  from the authored interval and current occurrence time map. The optional
  flag is omitted from older moves so those schedules and packet bytes
  remain readable. Save, Auto-save, snapshots, undo and restore use the
  existing layout record. No migration, extra file or asset is required.
  Older readers lack this timing mode.
- Applying the full scan to a clip selected without a highlight grows
  the interval from the clip's start. It extends the occurrence only when the new end
  exceeds the existing clip. The splice `len`, camera `end` and any linked
  source trim are committed together. Camera extensions consume any gap
  before shifting later occurrences on that row and their linked audio.
  Their new `start` values and any translated transition bounds are part of
  the same revision. Video requires available source
  material. Manual still edge drags update `start` and `len` on the left
  or just `len` on the right. The resize cursor, bounds, drag feedback
  and yellow selection are transient. The existing schema covers both
  operations without a migration. Save, Auto-save,
  historical snapshots, inverse edits and restore use the existing
  splice and layout records in the project and require the same media.
  The pending input, compiled curve, targeting state and
  temporary preview override are session-only. No new files or assets
  are required. This is a source trace, pending native round-trip UAT.
- `parallax` is shared by layouts. Its keys are stable group IDs (the first
  allocated track number). Values are nonempty arrays of unique Graphics
  track numbers in back-to-front order. Existing three-element arrays
  load unchanged. The editor numbers rows from the front, starting at
  Layer 1. Adding a row inserts a new track at the back. Removing a row
  retains the other members and removes the group when empty. Explicit
  track names, placed media and trims use existing timeline records.
- New Parallax moves set `layer_only` on each affected occurrence and
  intersect the selected interval with that occurrence in source time.
  Travel, push, blur and Z are repeated in the three legacy slots. Other
  fields include edge coverage, perspective, camera travel, warmth and
  grain. Both an absent `layer_only` and explicit `false` mean a shared move
  with three depth presets. Save, Auto-save, history and restore preserve
  the original field presence in layouts and `timeline_inverse_v1` so older
  revisions retain their canonical bytes without migration. Only `true`
  selects a local move. A local move overrides the shared
  motion for its interval. Older readers expecting exactly three tracks
  cannot load a resized stack.

Adding, reordering, applying and removing layers use the splice transaction
for undo, Save, Auto-save, historical snapshots and restore. Group drags
change splice starts together. Whole-clip paste stores new occurrences,
typed tracks and any paired audio IDs, reusing the original media.
Splits retain intersecting source intervals and trims preserve the move
clock. Restore requires the original linked media or relinking. No
flattened preview is authoritative. The clipboard, multi-selection,
unapplied controls, selected row, pointer position and path guides
are session only. Native round-trip and visual acceptance remain unverified.

### CC-95 · Overlay placement

The project intent field canvas_v1 maps each graphics occurrence to a
normalized rest rectangle [x, y, width, height]. A missing entry uses the
original animation transform or fitted still. Splice transactions carry
the pose through Save, Auto-save, snapshots, undo and reopen. Split and
duplicate children inherit placement and removed clips lose it. The
provisional drag and its guides stay in the viewer and are never exported.

### CC-96 · Overlay layers

Each canvas_v1 entry also stores the crop percentages, angle, layer order,
move group, lock and snapping choices. Recording attachment stores the
parent occurrence ID and reference camera rectangle. Without a live parent
the overlay uses its screen pose. Older rectangles default to unlocked,
uncropped, screen-relative poses. The same project intent transaction
covers Save, Auto-save, snapshots and restore. Selection is transient.

### CC-97 · Overlay motion

Optional motion on canvas_v1 stores enter, during and exit preset indices,
enter and exit milliseconds, X/Y displacement percentages, intensity,
speed and curve. A missing value is static. The pose transaction persists
all values through Save, Auto-save, snapshot restore and reopen. Ghost
guides and endpoint editing mode are temporary.

### CC-82 · Connected timeline edits

Connected projects retain native occurrences, links, graphics, audio and
time maps in the existing edit journal. Their desktop root indices last for
one revision only and are regenerated after Save, Auto-save recovery,
snapshot restore and reopen. The editor translates changed boundaries back
into native rates before committing. Splice documents keep their existing
schema and match split camera links by occurrence and overlap.

### CC-98 · Animation timing

canvas_v1 carries two phase locks (default off) and an optional entrance
sound occurrence with signed 48 kHz delay. The stored durations are the
requested values. Effective times are derived from clip length. The same
Save, Auto-save and snapshot transaction restores these links and moves.
A split or duplicate never takes ownership of the original sound twice.
Unreleased handles stay in the viewer.

### CC-99 · My graphics

The project library is the collection of native groups on its timeline.
Each optional canvas_v1 card contains a template, text children, accent,
padding, stroke, divider, crop mode and optional thumbnail source digest.
The verified PNG rendition is an ordinary media original included by
the existing packet and history paths. Editing makes a new immutable PNG.
Save, Auto-save and snapshot restoration retain source references and
committed children. Missing originals must be reconnected for edits.
Unapplied inspector text stays in memory. Older entries have no card.

### CC-101 · Frame and background

Optional frame_v1 stores background kind, media digest, fit mode, crop,
palette, opacity, blur, padding, corner, shadow and border settings.
Absence means the original undecorated composition. Custom media uses the
project inventory, grants and relink paths. Animated backgrounds use
sequence time modulo source duration. Save, Auto-save, history and restore
carry the recipe. Preview-only black and gray remain viewer preferences.

### CC-102 · Layouts

Optional variants_v1 stores the active pixel size, caption anchor and
alternate layouts. Each alternate contains its size, caption anchor,
frame recipe, camera focus map and canvas poses (including manual pins).
Active values continue to live in frame_v1, canvas_v1 and the focus map.
A switch exchanges those values in one journal entry, sharing media and
timing. Missing variants imply the legacy 16:9 preview. Save, Auto-save
and snapshot restore retain copies, switches and pinned positions. Viewer
proxy resolution and transient safe guides remain independent.

The optional composition record inside timeline_inverse_v1 captures the
preceding layout book, live frame, focus, poses, caption style and scene
placements when changed. Portable reopen uses these values to seed the
prior revision before replay. Packets without the field retain the old
timeline-only inverse.

### CC-213 · Destination options

Save as new destination creates a separate layout. Update this destination
writes the active copy. The optional delivery record in variants_v1
stores preset, size, aspect, FPS, recording-rate preference, container,
video and audio codec, quality and rate control, target size, effort,
audio rate, channels and bitrate. New destinations default to Bitrate.
Existing explicit rate-control choices remain valid. Older delivery field
maps may contain `still_duration`. The editor ignores that key and omits
it on the next destination update. No database migration is required.
Only a loose still without a timeline uses the five-second source default.
The 48 kHz splice endpoints, source mappings and saved effects determine
timeline export. Changing destination settings cannot change those ranges. Saved options share the layout transaction
for Save, Auto-save, historical snapshots, portable reopen and undo.
Unapplied form changes are transient. Output paths, private conversion
files, measured times, progress and the device route are never restored.

### CC-85

Saved splices_v1 records placement, duration, source length and sound rows. canvas_v1 and layout poses add transparency (0–100) and blend (0 normal, 1 lighten, 2 darken), defaulting to zero for older documents. Existing project JSON, autosave, history snapshots and restore carry these fields and use the existing media references. Pending picker choices are transient.

### CC-86

connections_v1 maps child splice IDs to parent IDs (0 pins absolute time). Omitted maps default empty. Save, autosave, local history, packet inverse and restore carry the map. Group selection is session-only. Source-linked effects remain on the occurrence.

### CC-100

chapters_v1 stores ordered titles, optional 48 kHz positions and optional occurrence, source digest and source tick anchors. Missing arrays mean no chapters. Saved with project JSON, autosave, snapshots and inverse restore. Card pixels use the existing graphic media path. Clipboard exports are external.

### CC-124

LayoutBook and CompositionLayout add a numeric variant (legacy default zero, separate IDs assigned on switch or copy). The layout JSON and timeline inverse persist these through save, autosave, snapshot and restore. Frozen review proposals are transient and require a new review after reopen.

### CC-125

Decisions use existing automation target, operation key, model/version, choice and pin fields. Project saves, autosave, snapshot journal and packet inverse retain review state. Unapproved drafts are session-only.

### CC-156

Scene audio and attachment use the existing splices_v1, connections_v1 and canvas_v1, referencing verified project media. Journal, packet, autosave and snapshot restores use those same fields. Pending options, notification, cached previews and active jobs stay in memory for the open project only.

### CC-142 · Shot review

The project intent field `shots_v1` stores sorted triples of source content
digest (32 bytes), source presentation time in microseconds and approval
(true for approved, false for rejected). Missing or empty means unreviewed.
Save, autosave, historical snapshots and journal restore use the same project
settings. A timeline inverse carries the previous decisions for a spliced
project. No new media file is required. Decisions follow the same original
through trimming and constant-speed edits without modifying speech or video.
The sensitivity slider and current suggestion are session controls. Candidate
scores are derived data in analysis cache version 3 and regenerate from
the approved source on a cache miss. Native round trips await human UAT.
