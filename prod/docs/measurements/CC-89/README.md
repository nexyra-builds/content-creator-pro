# CC-89 · Scene transitions

The timeline rail opens a vertically scrollable inspector with 31 three-column
SVG cards. Select a video range or a ruler range around one visible cut.
Click the artwork or its label to commit and play just that range.
An explicit clip selection also targets that clip when no range is drawn.
The panel identifies the entire clip before applying. An active range
takes priority over a clip selection or a transition under the playhead. Fade In / Out
starts with a fade through black. In and Out select the individual directions.
Fades include the graphics in the displayed scene. Other styles blend the
video beneath the graphics. The inspector warns when graphics overlap.
A visual blend can bridge empty time between two shots. A fade through
black reaches black before the gap and rises from black after it. These
operations do not move either clip or change the sound. An intervening
third shot is rejected. Smash Cut requires a touching pair.
J-Cut and L-Cut require touching clips with the corresponding linked audio.
They move the picture switch around the original sound cut. Smash Cut keeps
an actual abrupt edit. Match Cut is a manual visual match at the midpoint.
The editor does not detect matching subjects. The stylized wipes use built-in
or procedural shapes. JPEG Image Wipe uses a block pattern.

The range planner checks available original footage on both sides. When
possible, Shorten to handles selects a smaller range for the next application.
With no extra footage, including inside a continuous shot, blends stretch
the picture from the two selected halves. This can repeat frames and alter
picture-to-sound alignment within the range. The inspector identifies the
fit. Sound stays on the original clock. Overlapping replacements retire
the prior effect in the same edit. Original is a temporary monitor comparison.
Bypass, Enable and Remove change the saved state. The marker above the
tracks and the On the timeline list identify saved ranges.

## Observed in the native Linux editor

Working tree based on 89dea1c. Linux x86-64, isolated Xvfb display,
1500 × 960, preview profile with reduced motion. The existing nine-second
`docs/media/hd.mp4` timing fixture has a sparse moving reference and sound.
No user projects were used. Evidence spans iterative preview builds.

- [Range and gallery](gallery.png) and [applied fade](fade.png).
  The first card kept the selection and started playback. The scrollable
  gallery reached Hue and the saved range list. The final row retained
  one card at the left.
- The local SQLite revisions recorded fade, fade_in, fade_out and iris
  at ticks 61488 to 207213, split at 134350. Undo returned to Fade Out.
  Redo returned to Iris. The published v2 packet contained the Iris entry
  in revision 6. Reopening that packet displayed the marker and the
  [saved Iris range](reopen.png). Selecting the entry restored the video
  row highlight alone. Remove cleared it at revision 7. Clicking the
  Fade In / Out label wrote revision 8 and playback stopped at 00:04.316.
- The native 1080p export of Iris reported verified. FFprobe reported
  540 H.264 frames and 9.000 s each for video and AAC audio. This confirms
  the total durations only. It does not establish audible continuity or
  pixel accuracy.
- Existing checks used `cargo check --locked --offline -p creator-desktop`,
  `cargo build --locked --offline --profile preview -p creator-desktop` and
  `target/preview/creator-desktop --self-check`. No new tests or benchmarks.

## Single-clip autoplay follow-up · 2026-12-29

Repeated the native review on an isolated local project copy using Linux
x86-64, an Xvfb display at 1500 × 960 and the preview profile. No project,
original media, frames or diagnostic exports are included here.

- Under the opening graphic the transport advanced but the displayed
  graphic obscured the fade. The updated scene fade visibly passed through
  black and back with the same opening graphic present.
- A separate selection across two clips included 13,973 ticks of empty
  video. The previous planner rejected it. The revised Wipe played and
  the saved transition survived reopening the copy.
- Inside one 4× WebM clip, the original decoder stalled on a cold Dissolve
  while the index was building. Replay with the index available worked.
  During the revised review the decoder switched to the available MP4
  segments without a second click. The time counter advanced and moving
  frames appeared. Choosing Wipe then replaced Dissolve in the same
  1,227,972–1,426,829 tick interval and visibly played the wipe.
- On the final preview build, the original decoder exited while the
  inspector still showed 10 of 14 parts. With no further input, indexed
  playback started and the counter advanced. Clicking a separate clip
  showed Entire clip, then Iris highlighted and played its full length.
  The working revision stored Iris from tick 589,882 to tick 802,586.
- The viewer keeps its verified input cache on transition-only commits.
  A first-frame handoff uses the source time after speed mapping. It is
  limited to single-clip WebM reviews at up to 720p. A second request,
  a seek or a presented frame retires the pending handoff. Building the
  required segments can still take time. No latency comparison was run.

## Still open

Source masks and linked events through overlaps, CC-88 nonlinear maps,
short-handle qualification on two different originals, small text,
motion, duplicate-frame and audio-pop inspection, every effect and output
profile, historical restore, Windows and Apple Silicon qualification and
human UAT remain open. The edit path blocks combinations with protected
effects. No new keyboard shortcut or platform dependency was introduced.
