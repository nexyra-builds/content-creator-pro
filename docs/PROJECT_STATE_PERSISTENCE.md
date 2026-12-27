# Project state and restore inventory

Updated 2026-12-27. Owners include CC-30, CC-32, CC-33, CC-36 and CC-50, with the
feature-specific owners named below. This records the current implementation,
including known omissions. It is not a claim that every planned editor feature
or every item of application UI state already round-trips.

## Timeline Trade show speech processing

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
| Global preferences | `performance.json`, `editor.json` (Auto-save), shortcuts and accessibility preferences | Application-level settings, outside project packets. A saved explicit Auto-save choice is respected; absence of a choice defaults to enabled. |
| Text and control size | `accessibility.json` version 1, integer `settings.font_percent` from 70 to 200 | Default and reset remain 80. Existing values need no migration. Before downgrading to a build with an 80% minimum, apply a value of at least 80%. Save, Auto-save, historical snapshots and project restore exclude this user preference. |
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
