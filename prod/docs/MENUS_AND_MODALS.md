# Desktop menus and shared modal decoration

Implementation update: 2026-12-13. CC-47, CC-49, CC-51, CC-55 and CC-58 remain Partial.

File, State Manager and Help use compact menu rows, separators and shortcut hints. They close
on an action, outside click, Escape or window focus loss; hovering between the
buttons switches an already-open menu. The redundant Close menu action is
removed. A dismissing click is consumed so it cannot edit the workspace beneath.
The keyboard wrapper prevents a previously focused background field from taking
menu keystrokes. Existing guarded project/report command routes are preserved.

The fullscreen window controls now have centered glyphs inside contiguous
36×32 logical-pixel targets, including the full height of the black bar. Their
background stays transparent; icon opacity is 0.7 normally and 1.0 when hovered
or pressed. The separate File, State Manager and Help text buttons use 12-logical-pixel
text with equal 10-logical-pixel gaps, transparent backgrounds and no capsule
decoration. File retains its existing 10-logical-pixel left inset; the
buttons' hit regions and all three flyout anchors follow the new geometry.
This spacing update passed `cargo build --locked --offline -p creator-desktop
--profile preview` without warnings and was inspected using the existing
1440×900 `--performance-frame` renderer on Linux. No new tests or latency
benchmarks were added; native Windows/macOS interaction remains unqualified.
Their text opacity is 0.5 normally and 1.0 when hovered or pressed. State Manager
sits between File and Help. The dash still performs native minimize;
the square restores a normal window targeting 1536×1152, 50% larger in each
dimension than the previous 1024×768 default, capped to 90% of the current
fullscreen OS-logical dimensions. The initial normal-size setting uses the same
target; the application still opens fullscreen.
Escape at the editor root uses the same bounded restore action.
The centered top-bar title shows the current project filename without its
extension, matching the editor's project-name source. An unnamed or blank name
shows `Untitled project`. It follows the committed session after successful
Open, Save As or New actions; a failed or cancelled operation keeps the current
title.

Save and Save As now publish self-contained `.ccpro` packets. The displayed
project name comes from that public packet, independently of the private
working database. File-manager and dropped-project opens share the guarded
Open action. See [project packets and verification](CCPRO_PROJECTS.md).

State Manager shows the latest 12 retained versions, newest first,
with operation, sequence and local date/time on one line. Long names can scroll
horizontally. Restore is disabled during active processing and preserves current
work before switching. Automatic saves use a separate white, 3-pixel loading
bar at the window bottom with centered `Auto saving to {file name}.ccpro` text.
The indicator overlays the workspace without moving its controls; only its
active widget requests redraws, and reduced motion keeps it static.

File's Auto Save row has a right-aligned On/Off label and toggle. It defaults
to On when no preference exists and retains an explicitly saved Off choice.
Preference writes are asynchronous; the toggle is unavailable while its prior
write is pending. Automatic save/history jobs permit read-only media selection
and merge the latest selected source when they finish. Project-mutating file
commands remain serialized and preserve their existing dirty-state guards.

Save uses the configured Ctrl/Cmd+S binding, Save As defaults to Ctrl/Cmd+Shift+S,
Settings uses Ctrl/Cmd+Comma, and generic Import uses Ctrl/Cmd+I. A saved binding
that already owns Shift+S takes precedence over the Save As fallback. F1 opens
configured documentation; Alt+F and Alt+H open menus on Windows/Linux. The
documentation action remains unavailable until its HTTPS URL is configured.
Typed upload commands have no invented platform shortcuts. Arrow-key row
selection and native accessibility qualification remain outstanding.

## Settings → How-to Guide · CC-55

Choose an arrow button under **Goto item** to locate a control without running the command. The guide
shows the current shortcut for macOS, Windows and Linux. A dash indicates a
platform without that binding. Edit shortcuts opens the existing keyboard
editor. Apply or cancel pending Settings changes before using either link.

The first destination draw outlines the target. The card and halo can appear
before the blur finishes. The spotlight uses one in-memory capture of the app window after navigation.
The worker creates a blurred backdrop with a circular vignette, a sharp crop
and a blue-to-aqua Nexyra outline. No screenshot is saved or attached to
diagnostics. The instruction card and target appear above the File and Help
menus for 7 seconds. Click or press Escape to dismiss early. Reduced Motion
keeps the size steady. Where an action requires a live recording, the guide
points to Record without opening any capture device.

Register each new shortcut in `SHORTCUTS` in
`apps/creator-desktop/src/ui/settings.rs` with the stable ID, keys, icon,
action and result. The same rows supply editable defaults, preferences and
the shortcut editor for `Primary+` commands. Keep the dispatch and the
guide target together when adding a control. Fixed keys use their literal
binding, with `Mod` for the platform command modifier and `|` for alternatives.

Linux verification on 2026-12-28 used the preview profile in a private Xvfb
session. The guide displayed at 1440 × 900 and 790 × 730. The final Save As
highlight remained visible past four seconds and cleared without opening
the save dialog. The File label and halo stayed inside the top edge. The
optional GPU UI passed a compile check only. Windows and macOS visual
verification remains open.

## Diagnostics and feedback · CC-52, CC-54, CC-55, CC-133, CC-135-sub-1

On 2026-12-28 the user confirmed successful GitHub reporting from both
Help and Settings → Logs. The [human UAT record](VIEWER_UAT.md#4--help-and-logs)
records sign-off for CC-54 through CC-56 separately from the earlier offline checks.

Help → Report a bug or request a feature opens the original 80% × 66%
form. Its manual title, type, description and labels stay separate from the
Logs draft. Opening Help loads repository labels with the original five-minute
cache. It never attaches logs, a system snapshot or an existing-issue target.

Settings → Logs uses up to 94% of the window width and 90% of its height. The report
stays on the right while users scroll the log list. A page contains up to
20 entries from expanded groups. Search includes timestamps, messages, source
locations, components, event codes and operation IDs. Dates use UTC and
include both endpoints. Sorting applies within each group. Select page
uses the current expanded page. All matching includes collapsed rows and
other pages. Related logs selects or deselects the entire operation across
filters. Refresh takes a new snapshot of the log list.

Quitting while Logs is open restores the independent Help draft before
the project save prompt. Canceling that prompt leaves both drafts available.
Closing Logs clears any pending failure lookup and comment destination.
Editing a reviewed draft, refreshing the table or changing repositories
requires a fresh review before commenting on an existing issue. Only an
issue selected from the current matches can receive a comment.

The submission worker counts the Markdown heading toward the comment
limit. A response can include the submitted text as escaped UTF-8 JSON,
so transport byte limits are separate from draft character limits. Label
pages are bounded at 256 KiB, issue lookups at 8 MiB and submission
responses at 1 MiB. An uncertain POST still keeps its quota reservation.

The desktop diagnostics worker inventories hardware once per process. The
snapshot describes the machine at startup, even when exporting earlier
failures. It may list shared GPU memory. Hardware inventory does not certify
an active decoder. The CPU indicator describes parallel worker capacity
under the current Performance budget. Scene analysis and the most recently
observed scrub path are separate readings. Missing values are unknown.
MLX scene scoring and VideoToolbox decoding have separate roles.

The bounded queue feeds a local SQLite store. File work and scheduler
context use a rolling minute of memory with at most 512 routine entries.
Opening the list freezes the available entries for review. Failures and
context explicitly selected for a draft can survive restart. Both expire
after seven days by default. A shorter retention can be selected. A 4 MiB
default failure payload budget excludes draft data, attachments and SQLite
overhead. Rotation removes the oldest failures or, if disabled, rejects new
failures at the ceiling. Panic recording is local, opt-in and best effort.
A hard process exit can interrupt pending writes.

Use the existing diagnostic macro for approved events. Supply a reviewed
component, function, event code, operation ID and a description of what the
caller attempted and how it recovered. Keep raw errors, media names,
personal paths, credentials and project content out of events. The call
site supplies the file and line. Avoid per-frame and audio callback events.
This scope covers worker failures, a small amount of file context and
CPU scheduling. No feature-wide tracing or periodic sampling is enabled.

Log exports include the cached startup snapshot. Reports include only
selected entries and optionally system information. The editable draft is
stored locally as entered. Review the redacted Markdown before sharing.
Pattern matching cannot identify every secret. Copy and file export work
offline. Labels load on explicit request. A similarity check fetches up to
100 recently updated open repository items and compares text locally.
Selecting a match changes submission to a comment. The last submission
status can be refreshed manually in Log settings.

Linux verification on 2026-12-28 used the locked offline preview build
of creator-desktop in an isolated 1440 × 900 Xvfb session. The initial build used a shared card.
The corrected build reopened the compact Help draft after an independent
Logs review with one scheduler entry. Network access was disabled for this check. Scrolling the table left the composer in place.
Reopening restored the text, selection and system preference. The selected
log export contained source, function and startup inventory. Changing
checkboxes updated the review. A Markdown export without the system
section contained the two selected scheduler events and redacted a sample
home path. Selected messages can themselves describe the hardware in use.
No live GitHub request was made. Windows, macOS, long retention, crash
recovery and sustained log volume were outside that verification run.

On 2026-12-28 the Linux preview was rebuilt with
`cargo build --locked --offline --profile preview -p creator-desktop`.
In an isolated 1440 × 900 Xvfb session with curl unavailable, canceling
Quit from Logs on an unsaved project restored the original Help bug draft.
The separate Logs feature request, selected scheduler entry and system
information choice survived restart. Changing the repository returned the
review to editing. No live submission, remote response sizes or comment
delivery were exercised.

Report submission now replaces the form with a centered indeterminate loading
bar inside the same fixed card. It shows no invented percentage and requests
widget redraws without polling application state. Reduced motion keeps the
indicator static. Fields and submit actions are absent while one request is
active; the draft is retained in application state.

After a confirmed success, the card shows the CC Pro icon to the left of the
Nexyra Content Creator Pro banner at the top, followed by the centered
transparent [thank-you PNG](../assets/brand/report-thank-you.png). The message
below the image thanks the user specifically for their bug report or feature
request, centered at 24 logical pixels instead of 16. The image retains its
aspect ratio and shares a stable embedded handle for renderer caching. The
card retains the same dimensions while acknowledging submission.
It closes automatically after three seconds. This is a configured
display-duration change, not a measured processing-speed improvement. A
generation-bound, one-shot timer cannot close a subsequently opened dialog.
The confirmation stays in the dialog. Submission leaves the timeline status unchanged.
Failure restores the editable draft and error instead of dismissing it or
claiming success. Pending labels are invalidated after success, and a new draft
begins only on the next explicit Open. No report transition sets startup state.
The backdrop keeps its stable widget-tree slot so late blur results cannot
reset editing focus or scroll while the form is open.

The user-supplied speech-bubble artwork was edited using the built-in imagegen
tool in background-extraction mode (`transparent_background: true`). The saved
PNG is 1474×1067 RGBA with transparent background pixels and opaque white
lettering. The acknowledgement update passed the existing Linux preview build
without compiler errors or warnings, PNG alpha inspection and planner checks.
No new tests or benchmarks were added. No live issue was submitted for this
visual change; the successful-submission screen still awaits human UAT.
The final image prompt was:

> Use case: background-extraction. Edit target: the most recent user attachment, the colorful overlapping speech bubbles with bold white text THANK YOU!. Remove ONLY the surrounding white background and output a PNG with genuine alpha transparency. Preserve the original colorful bubble shapes, overlapping colors, their layout, and the white THANK YOU! lettering exactly; the white letters must remain opaque. Keep all bubble tails and edges complete, no new objects, no banner, no logos, no shadow, no checkerboard baked in. Use a tight but unclipped transparent margin around the artwork. This PNG will be placed within an application thank-you dialog.

Typing/focus source review identified avoidable software-renderer work:
tiny-skia's image mask limited output pixels but still sampled the entire
scaled fullscreen blur for small dirty regions. The pinned raster path now
intersects axis-aligned image paint geometry with the physical dirty region,
retaining the source transform, filter, opacity and exact mask. Rotated images
retain the previous rendering path. This removes that source-level bottleneck;
native input-to-present improvement has not been established by that change alone.

The current software compositor respects back-buffer age and paints only
changed regions, then presents the complete retained buffer on every redraw.
Widget damage does not include native expose regions; this full presentation
restores pixels uncovered when a native chooser closes. Duplicate full-window
painting is avoided. Empty or non-finite quad geometry is rejected before
rounded-path creation instead of causing a startup panic.
Modal screenshots reuse a compatible known-age software
buffer and repair changed regions in private memory; incompatible buffers
retain the full-render fallback. Native buffer history is not changed by a
screenshot. The card opens over an opaque prepared backdrop. Covered workspace drawing is
omitted while its layout and widget state remain mounted. The
[native timing record](UI_LATENCY.md) documents these paths and the opt-in
`CCPRO_UI_TRACE` stages without equating render return with physical display.

The coordinating agent reports a clean current full-workspace preview build.
The scoped Linux software UI comparison and its remaining timing limits are
recorded in [measurements](measurements/ui-latency-2026-12-13/README.md).
Native Windows/macOS qualification remains outstanding. No tests or test
cases were added. Native hit targets, nested scrolling, typing responsiveness,
restore sizing and live report success/failure still require recorded human
UAT on the supported platforms.

Human UAT can launch with `--dev-unlimited-reports`. This explicit, nonpersistent
option skips the local two-per-hour quota and records actions in a separate UAT
SQLite history, preserving normal quota records. The report form identifies the
active mode. Validation, single in-flight submission and completed-report
duplicate prevention remain in effect. GitHub permissions and service limits
still apply. The flag accepts `--reduced-motion` in either order. Updated
[root UAT commands](../../CONTRIBUTORS.md) include the flag. The workspace preview
build, CLI help and documented Bash command syntax passed; no live issue was
submitted to exercise the bypass.

Both paths use the same report submission handler, quota database,
GitHub issue creation and acknowledgement. The original grouped credential
is decoded by the worker only for the built-in repository. Grouping is
reversible and provides no secret storage. Custom Logs destinations use
their own NEXYRA_GITHUB_TOKEN. The user did not identify the credential used
for the successful submissions.

The shared in-app layer covers reports, save confirmations, relinking, portable
project dialogs, dependency notices and shortcut editing. It captures the
window once before revealing the card, removes the persistent top bar from the
background crop, downsamples to at most 640 pixels on the longest axis and
blurs and dims on a blocking worker. When the full-size output fits 64 MiB,
the worker prepares it at the captured dimensions using bilinear sampling.
Larger captures retain the low-resolution image. The card and its opaque
backdrop appear together. If capture or filtering exceeds the 500 ms fallback,
a solid theme surface covers the editor until a valid current blur is ready.
The timeout releases the card and still accepts a delayed screenshot for
that dialog. A closed or replaced dialog rejects old results. Only one
capture/filter job runs at a time. Ultra dark and Red light retain 80% of
the blurred background brightness so low-contrast panels remain visible.
See the [Linux replay](measurements/ui-cache-2026-12-27/README.md).

The background becomes inert while a dialog is open. Its widget tree remains
mounted so scroll positions and text selections are retained even while covered
drawing is skipped. A damped opening
scale from 0.98 to 1 changes drawing only; layout, hit regions, edit coordinates
and exported effects are unchanged. Animation subscriptions stop when settled.
`--reduced-motion` shows the final card without scaling. Window screenshot acquisition itself
belongs to Iced's renderer and can still cost time on a large display; this
change does not establish a measured input-to-present latency guarantee.

CC-58. Settings → Accessibility → Always reduce motion persists an opt-in
for this user. The launch flag and operating system can also enable reduced
motion. At startup and on focus, the app checks [Windows client-area animation](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow),
[macOS Reduce Motion](https://developer.apple.com/documentation/appkit/nsworkspace/accessibilitydisplayshouldreducemotion)
or the GNOME animation preference through the [XDG Settings portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html).
If a portal does not expose the key or fails to respond within 500 ms,
the editor keeps the previous reading. The saved override remains available.
These settings affect interface decoration only.

The viewer hover fade and timeline wheel use the shared spring. Reversals
append targets up to 64 keys, then restart at the current visible value.
Precise scrolling bypasses the spring. Picking or scrubbing stops wheel
motion. A static reduced-motion shortcut guide uses a deadline after its
capture instead of requesting frames throughout the seven-second display.

The mapped `sample_liquid_motion` accepts an initial state followed by timed
target changes. Replay preserves position/velocity when a target changes; work
is bounded for long frames and invalid inputs fail explicitly. The current
modal caller uses one opening target. Closing removes the dialog immediately;
exit animation and remaining panel/button motion are still CC-58 work. Native
OS file-picker styling is outside this in-app layer. The user's explicit blur
request supersedes the older CC-58.05 no-full-window-blur preference; its
no-idle-loop constraint remains in force.

Settings > Performance keeps Scene analysis and Selected settings aligned at
the bottom in the wide layout. Accelerator names, status, timings and fallback
reasons remain available in an independent nested scroller. Short wide layouts
use a 110-logical-pixel details viewport, with flexible space above the box to
anchor it to the card bottom; narrow or zoomed layouts stack the cards
and bound the details viewport to 150 logical pixels. This changes presentation,
not accelerator availability or backend qualification. A retained
[native layout capture](measurements/ui-latency-2026-12-13/performance-cards-bounded.png)
shows finite, aligned wide cards after explicitly bounding the parent row's
height; it does not replace human nested-scroll or all-scale qualification.

Earlier flyout/decorations verification: the locked offline workspace preview build and the optional
`gpu-ui` renderer compile check passed without warnings. The planner validated
279 tickets and 765 owned files. The native Linux/X11 binary launched and displayed the workspace
without a panic; this is not menu/modal interaction qualification. An attempted
synthetic menu keystroke did not establish interaction evidence, and further
input was skipped when the launched application lacked focus. No tests or test
cases were authored, no live GitHub issues were posted, and no installers were
produced. No comparable before/after latency benchmark was run. Native Windows,
macOS, modal transitions and human UAT were outside that build check.

See [ACCELERATORS.md](ACCELERATORS.md) for separately researched AMD ROCm/HIP
integration, CPU/RAM policy and the existing NVIDIA/MLX routes. That document
does not claim an implemented AMD adapter.

## CC-50, CC-51, CC-81 and CC-82 · December 27

File → Open Recent places up to five projects on a light elevated panel.
Bold dark slate filenames sit above medium gray folder paths in the
same sans-serif family. Hovering highlights the row in blue. A tooltip shows the full location. The workspace behind the list
does not accept pointer actions or show its own tooltips.

Shift-drag the numbered ruler to select time on every layer, including
scrolled rows. Shift-drag inside a row to select just that layer. Drag
in either direction and release to keep the yellow-green highlight.
Delete, Backspace and the Delete button request confirmation. Cancel
keeps the selection. Escape outside the prompt clears a range. Confirming
a range removes time and shifts later clips on the selected layers.
Deleting one unlinked clip leaves surrounding clips in place. Clicking
a name selects the entire layer for a separate named confirmation.
Double-click to rename. Enter or leaving the field commits a nonempty
name and Escape cancels.

CC-40, CC-52 and CC-55 use the same Play/Pause command for Space and
the viewer controls. A held Space toggles once. Input fields consume
typed spaces. The shortcut is inactive during recording, settings, open
menus or modal prompts.

## CC-54, CC-55 and CC-56 · December 28

The timeline shows active file work, preview indexing, analysis, capture
finalization and export progress. Stop both cancels analysis and preview
indexing together. Cancel export uses the export worker. Recording
finalization protects the take until the capture worker finishes. A failed
save leaves Retry save and Save as available after the worker stops. A
cancelled retry preserves the error. Successful saves clear it quietly.

File → Keyboard shortcuts lists the application bindings. Split uses
Ctrl+K on Linux and Windows and Cmd+K on macOS by default. The scissors
button and shortcut share one undoable edit. Pause inside the selected clip
to cut it. Each half keeps its original source and sound.

| Input | Effect |
| --- | --- |
| F6 | Open Actions and focus the paused playhead position in milliseconds. |
| Shift+F6 | Focus media search. |
| Tab or Shift+Tab | Move between available input fields. |
| Up or Down | Target the previous or next clip on the timeline. |
| Left or Right | Step one frame. Hold Shift for ten frames. |
| Alt or Option with Left or Right | Nudge the selected clip by one project frame. |

The Actions fields use From and To in milliseconds. A range on an
existing row keeps its scope. Otherwise the numeric selection spans all
layers. Keyboard recording controls require an active preview in the
focused editor. They do not register system-wide shortcuts.

### Verification

The Linux preview built with
`cargo build --locked --offline --profile preview -p creator-desktop`.
In a private 1440 × 900 Xvfb session using reduced motion and Recording-HD.mp4,
the editor rejected a duplicate Ctrl+Z and retained Ctrl+Alt+Z for Split
across restart. The shortcut split both video and sound, Undo restored the
original, and the scissors produced a cut that reopened after Auto-save.
Two consecutive nudges kept the same clip targeted. F6 and Shift+F6 moved
directly between numeric position and search. Tab reached range fields.
The native title reflected clip and range selection.

The mapped semantic tree has no native screen-reader bridge yet. These
observations cover the Linux editor only. Save failure injection, export
cancellation during project replacement, Windows, macOS, global shortcut
grants and screen-reader sessions at 200% remain unverified.

### Timeline and menu update · 2026-12-28

CC-51 and CC-55. File, Open Recent, State Manager and Help suppress editor
tooltips until the menu closes. The menu wrapper stays mounted so the
active editor and scroll positions survive navigation.

In Settings → How-to Guide, Select range and Move clip identify the two
buttons at the top of the timeline toolbar. The configurable defaults use
Ctrl on Windows and Linux and Cmd on macOS. Shift+A selects time and
Shift+D switches to clip movement when combined with that modifier.
The same modifier with D duplicates a clip, J joins a matching cut,
Shift+K changes the audio link and Shift+M toggles snapping. Alt+B and
Alt+E with the modifier open the confirmation for cutting before or after
the playhead. Use Option for Alt on macOS.
