# Project versioning, media import and delivery integration

Implementation date: 2026-12-13. This is an integration record, not human UAT.

The user's [detailed request](../../docs/requests/2026-12-13-project-versioning-media-export-detailed.md)
and [consolidated request](../../docs/requests/2026-12-13-project-versioning-media-export-consolidated.md)
are preserved verbatim. Their additions are implemented through the existing
storage, UI, media and delivery owners; original JIRA requirements remain intact.

## Implemented behavior and evidence

| Area | Owners | Implementation record |
| --- | --- | --- |
| Automatic packet saves and retained versions | CC-32, CC-36, CC-50, CC-51 | [Version history](PROJECT_VERSION_HISTORY.md), [project packets](CCPRO_PROJECTS.md) |
| State Manager, menus and bottom saving indicator | CC-49, CC-51, CC-55, CC-58 | [Menus and modals](MENUS_AND_MODALS.md) |
| Content-based image, audio and video import | CC-52, CC-84 | [Universal media import](UNIVERSAL_MEDIA_IMPORT.md) |
| Editable export controls and CPU delivery | CC-213, CC-214, CC-216, CC-221 | [Export implementation](EXPORT_IMPLEMENTATION.md) |
| Files and metadata required for recovery | CC-30, CC-32, CC-36 | [Persistence inventory](../../docs/PROJECT_STATE_PERSISTENCE.md) |

File shows Auto Save with a right-aligned On/Off toggle. It is on by default
and respects an explicitly saved off preference.
Committed changes wait for a safe processing boundary; active saves show a
white 3-pixel bottom bar with centered `Auto saving to {file name}.ccpro` text.
This overlay does not change the workspace layout.

The separate history uses a one-shot wake five minutes after launch and then
the same launch-anchored cadence. Busy intervals coalesce. Unchanged canonical
authored state does not create duplicate versions. State Manager between File and
Help shows the newest retained versions; restoration preserves the current
state before adopting a validated selected packet.

File, State Manager and Help use transparent buttons with 12-logical-pixel
text, equal 10-logical-pixel gaps and text opacity of 0.5, increasing to 1 on
hover/press. File retains its existing 10-logical-pixel left inset, with matching
hit regions and flyout anchors.
Save and history
workers permit read-only media selection and preserve the latest selection
when their captured session returns. Project mutations remain serialized.

Media routing uses real stream metadata and CPU decoding, so GPU or MLX
availability is not an import requirement. Original source bytes remain
authoritative. Runtime format prerequisites and unsupported cases are explicit
in the media record rather than inferred from filename extensions.

Export has six editable presets and controls for container, dimensions, aspect,
frame rate, codec, quality, bitrate, target size and audio. Supported scenes
render to MP4, MOV or WebM using verified originals and the shared composition
and audio paths. Cancellation and validation failures preserve the previous
destination. Hardware codec routes are still separate planned work; current
CPU delivery respects Performance resource budgets.

## Reported compiler failures

The missing `ui/export_page.rs` is now an implemented panel. The desktop declares
its actual `creator-core` dependency for canonical history snapshots.
`creator_delivery::cc_214::compile_scene` connects the shared scene compiler.
The desktop converts the hardware budget into the renderer's `ResourceBudget`.
The delivery crate uses `creator-probe` for its still-image route, and the export
completion handler consumes its project owner instead of leaving an unused
message field. No warning suppression was added for these issues.

## Limits

These changes do not establish native Windows/macOS qualification, human UAT,
GPU codec acceleration or real-time 4K performance. Export drafts are currently
session-only; unsupported authored effects and dependencies fail explicitly.
The persistence inventory distinguishes portable authored state from local
preferences, derived caches and state still needing persistence support.

No tests or test cases were added. The [scoped native UI comparison](measurements/ui-latency-2026-12-13/README.md)
records actual software redraw improvements and limits. The integrated locked
workspace preview build and optional GPU UI check pass without warnings.
Existing canonical/storage/render/audio checks passed. Native Linux Import →
Save As → reopen preserves original media display names and permits analysis;
the fresh packet exported 540 H.264 frames at exact 60/1 FPS, 1920×1080,
9.000 seconds, with 48 kHz stereo AAC. Strict independent full A/V decoding
passed before atomic publication, and an additional FFmpeg error-strict decode
passed. See [export evidence](EXPORT_IMPLEMENTATION.md) for exact scope.
Storage and export have no valid before/after end-to-end throughput comparison. Source-level reductions in repeated work
are not claims of physical input-to-present latency or real-time 4K delivery.

## Progress after this implementation pass

The original 279 tickets plus 14 authorized accelerator subtickets remain 293.
Four delivery tickets gained partial implementations; no complete-ticket or
human-UAT claims were added from these scoped checks.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| Code completed to JIRA spec/req. | 32 | 32 | 0 |
| Partially implemented | 36 | 40 | +4 |
| Remaining | 225 | 221 | -4 |
| Human UAT completed | 0 | 0 | 0 |
| Total | 293 | 293 | 0 |

`creator-plan --write` reconciled all 293 tickets and 1,067 owned files. The
planner now recognizes mapped functions with lifetime/type parameters. The
JIRA catalog check passes for all 452 physical/archive records. Original JIRA
specifications remain unchanged; installer development remains deferred.
