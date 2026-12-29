# Viewer and reporting UAT checklist

**Ready for hands-on review in the Linux preview.** Leave each item open until
a person verifies it. This checklist records human acceptance separately from
the [engineering measurements](measurements/scrub-2026-12-28/README.md).

Reviewer __________  Date __________  Build __________  OS __________
CPU / GPU __________  Performance mode __________  RAM __________

From the repository root, launch the updated Linux preview with
`./prod/target/preview/creator-desktop`. Use a working copy of the project.
For the reported jump, keep aktiver.mp4 first and videogame1.webm starting
at about 00:52.533 on Video 2. Use the same clips and layout for both timings.

## 1 · Jump and scrub

- [ ] From the start, jump to **03:45.133** while indexing. Record the time to the first correct picture. Cold seek ______ s.
- [ ] Return to the start and repeat after indexing finishes. Prepared seek ______ s. The requested target is **one second or less**. Record the picture change, since the playhead can move before the frame arrives.
- [ ] Scrub in both directions, change direction quickly and jump between distant positions. The final picture follows the released position without a stale frame or “Playback stalled” message.
- [ ] Play across five-second source boundaries. Look for freezes, repeated tails, gaps or flashes. In this layout the WebM boundary at source 02:55 is near timeline 03:47.533.
- [ ] Drag during Play. Sound stays quiet while dragging and resumes on release wherever audio exists. The silent WebM should stay silent.
- [ ] If a 90-minute 60 fps recording is available, record the same cold and prepared timings for 01:30 → 45:00. Cold ______ s. Prepared ______ s.

## 2 · Hover controls

- [ ] Hover over the main picture. Speed, Quality and Background appear. Move away and confirm they disappear. Reduced motion makes this change immediate.
- [ ] Try Auto, 144p, 480p, 720p, 1080p and 4K UHD while paused and during Play. The position stays put on a paused change. Playback continues on a playing change. The source limits visible detail.
- [ ] Choose a light gray, a dark gray and black. The surround is flat with no gradient. The image, source letterboxing and timeline stay unchanged. Use app theme restores the original surround.

## 3 · Layer speed and delivery

- [ ] Select a video layer. Check its name in Speed. With no selected layer, confirm that the visible video is targeted.
- [ ] Choose 2× on one video layer and a different speed on another. Check each duration and later cuts on that row. Independent music and narration keep their placement.
- [ ] Listen to a clip with speech. Check intelligible pitch and lip sync. A slowdown that would overwrite independent audio should explain the conflict and leave the edit intact.
- [ ] Return to 1× and verify the original duration. Try Undo and Redo. Save and reopen with different layer speeds. Check the same edits in the restored project.
- [ ] Choose 144p preview and a gray surround. Export at 1080p or UHD. Verify the chosen output size, detail from the original, layer timings and sound. The viewer controls and gray surround must be absent.

## 4 · Help and Logs

**GitHub reporting accepted on 2026-12-28.** The user reported UAT complete for
[CC-54](../planning/tickets/CC-54.md), [CC-55](../planning/tickets/CC-55.md)
and [CC-56](../planning/tickets/CC-56.md) and confirmed both submission paths.
The build and operating system were unspecified.

| Entry point | Human UAT result |
| --- | --- |
| Help → Report a bug or request a feature | Passed. GitHub reporting worked. |
| Settings → Logs | Passed. GitHub reporting worked. |

The planner tracks full-ticket completion separately. Background job recovery
(CC-54), shared keyboard commands (CC-55) and assistive editing (CC-56) still
have open engineering requirements.

**How-to Guide accepted on 2026-12-28 (CC-55).** The user confirmed that
the revised guide looked good and worked during UAT after the Goto item
buttons, earlier highlight and seven-second duration were added. Platform
coverage was unspecified. See the [Linux timing notes](measurements/how-to-guide-2026-12-28/README.md).

### Additional review items

- [ ] Help → Report a bug or request a feature opens the compact form with report type, labels, title, description and direct submit. No diagnostic selection or system information appears.
- [ ] Leave an unfinished Help draft. Open Settings → Logs. Confirm the independent report pane stays on the right as the table scrolls.
- [ ] Select a log and review the Markdown. Toggle system information and confirm only the chosen diagnostics appear. Reopen Help and confirm its draft is unchanged.
- [ ] Use Copy Markdown or Export report to inspect the content locally. Live submission creates a public issue or comment. Skip it unless you intend to publish.

**Overall viewer and reporting checklist** ☐ Accepted  ☐ Needs changes  ☐ Blocked

Record any failure with the source, timeline position, cold or prepared state,
selected layer, speed, preview quality, elapsed seconds and what appeared.
