# Camera motion reference

[Section index](sections.tsv) identifies the two user-supplied documents by SHA-256, section and original line range. The **brief** begins “The fix should be one continuous camera path”. The **specification** is “Nexyra Ken Burns motion” dated January 1, 2027. The source documents remain attachments. This digest keeps the implementation references independent of personal links in the originals.

| Brief | Specification | Decision and source to inspect |
| --- | --- | --- |
| 1, 10 | 1–2, 13 | Trace CC-92 and CC-93 from the editor through the shared splice graph. Treat CC-94, CC-105, CC-228 and CC-248 as planning and acceptance references. |
| 2–3 | 3–4 | Camera speed S is an integer from 1 through 1200. The new default is 100. Multiply the reference rate by S/1200. Expose incomplete travel and never retime sound or moving footage. |
| 4–5 | 5–8 | Use clicked pivots, including at picture edges. Parameterize the scan by projected distance. Integrate a quintic speed ramp only at the ends. Preserve close framing. |
| 6 | 9 | Keep fractional source extents and interpolate the image. Check crop rounding, edge behavior and chroma alignment. |
| 7–8 | 10–12 | Resolve the same pose at each output presentation timestamp for preview and export. Distinguish the transform from the downstream encoder. |
| 9 | 10 | Speed is a static edit. Preserve active playback while editing the draft and apply the new schedule when reviewing the committed move. |
| 11 | 14 | Review bounds, continuity, rate, duration, rendering, project round trips and actual display pacing separately. |

For new Focus edits the timeline highlight bounds both the entrance and return. A long range allows 400 ms ramps. A shorter range shares the remaining time equally between the ramps after reserving any explicit hold. Previously saved Focus edits keep their original timing. Parallax retains its own motion settings.

## CC-92 and CC-93 implementation map

- [Editor update and camera commands](../../prod/apps/creator-desktop/src/main.rs#L2525) arm the viewer on panel entry or picture selection. Esc ends drawing and Delete undoes the last path point. [CameraGuide](../../prod/apps/creator-desktop/src/ui.rs#L2290) projects onto the fitted image, excluding the caption band. Dragging a handle measures the change in distance from the center on each axis. The opposite edge moves by the same amount.
- [Render graph](../../prod/apps/creator-desktop/src/export.rs#L1885) keeps the authored interval in source ticks. Newly applied highlighted Focus fits the return inside that interval. A legacy Focus tail is limited by the occurrence end and the next camera move. The shape uses the zoom ramp times when Fade in / out is enabled.
- [Path planning](../../prod/crates/creator-graphics/src/cc_093.rs#L37) maps zoomed distance to screen widths. For zoom z and width-to-height ratio A, a displacement between clicked pivots has projected length (z − 1) × hypot(dx, dy / A). Each pivot p in [0, 1] gives a source crop origin (1 − 1/z) × p and extent 1/z. This holds the clicked feature at its original relative position in the zoomed frame and keeps the crop in bounds. Insetting the pivots themselves used to detach the line from the numbered markers and merge distinct edge anchors. Consecutive identical pivots share one distance. Linear stays straight. Bézier and Spline fit quintic segments with common tangents and zero second derivatives at the anchors. Bézier uses tighter turns. A bounded table with 64 samples per segment approximates arc length. Cubic pieces on this distance scale retain common velocity at the joins. Their acceleration is approximate.
- The reference is the previous default traversal fraction of 0.84 applied to a five-second move spanning one screen width, for example a 2× pan from (0, 0.5) to (1, 0.5). This is an analytical calibration. No before-and-after playback measurement was available. The new traversal takes 4.2 × distance × 1200 / speed seconds. The same route takes twelve times as long at 100 as at 1200. This ratio applies to the new schedule. Legacy moves fitted every route to their selection.
- The [time expression](../../prod/apps/creator-desktop/src/export.rs#L1938) runs from the original timeline origin even when seeking. It integrates the velocity ramp with I(u) = u⁴(2.5 − 3u + u²). The first and last 16% of the visible travel time are the ramps. Total normalized area is 0.84. Legacy fixed-speed intervals preserve the original schedule. Linear has a uniform rate. The zoom stays constant throughout new scans.
- [Project state](../PROJECT_STATE_PERSISTENCE.md#cc-92-and-cc-93--focus-ken-burns-and-parallax) documents storage, old moves, history and transient controls. [Settings → How-to Guide](../../prod/apps/creator-desktop/src/ui/settings.rs#L66) describes targeting, speed, timing and layer controls.

## Pauses and targeting

Opening a camera tool on a highlighted image seeks into the highlight if the playhead was outside it. Both tools offer an input and a slider. Choose **s** for decimal seconds such as 0.5, 1.5 and 3.33 or **ms** for milliseconds. Switching units preserves the duration. Larger typed values extend the slider range. In Focus, zero uses the full highlight and a positive value sets the exact hold with up to 400 ms for each ramp. In Ken Burns it adds time to every anchor, including the first and last.

For anchor distance fraction d and zero-based index i, arrival is d × travel time + i × pause. Each leg leaves one pause later. The [FFmpeg expression evaluator](https://ffmpeg.org/ffmpeg-utils.html#Expression-Evaluation) selects the leg by media time and holds the pivot until departure. With pauses, each eased leg uses its own velocity ramps. On a highlight, travel time is the selection duration minus the total time spent paused. Apply asks for shorter pauses or a longer range if the pauses fill the interval.

## Ken Burns and still-image duration

- Highlight part or all of one image on its row. Open **Focus here → Ken Burns**, select a zoom above 100% and place at least two points. Drag numbered anchors to adjust them. Press **Delete** to undo a point or **Esc** to release the sticky line.
- **Apply Ken Burns** schedules every anchor within the highlight and leaves clip placement and duration intact. Drag either edge to change the speed by changing the available time. The last visible frame uses the final anchor.
- Select the whole clip with a click to use an integer **Camera speed (%)**. The panel shows the full scan time. **Apply Ken Burns** uses the existing time first, then [extends the selected occurrence](../../prod/apps/creator-desktop/src/main.rs#L9960) through the last anchor. The edit uses the same [precision trim](../../prod/crates/creator-timeline/src/cc_083.rs#L26) as an edge drag. A blocked extension leaves the project intact. Once the gap is full the remaining clips on the row move together, including their linked audio. Moving footage and linked audio need unused source material.
- On a still image, hover over either edge for the horizontal resize cursor and drag. The opposite edge stays put. Dragging the end of the left image at a shared cut also shifts every later clip on its layer. A gap fills before following items move. Hold near the right edge to extend the view. Release to commit, or press **Esc** to cancel. When the yellow selection covers an edge, resize the yellow interval there or clear the selection to trim the image. **Shift** draws a new selection. **Alt** bypasses snapping.
- The guide caches the route across hover and playhead updates. Hit testing searches the ordered row index. Export and preview evaluate the same camera coefficients against the original timeline. FFmpeg's [perspective source](https://ffmpeg.org/doxygen/trunk/vf__perspective_8c_source.html) counts the first output frame as one. The compositor subtracts one for zero-based media time. No new native dependencies, hotkeys or hardware settings are involved. Interactive positioning, frame pacing and signed builds remain unqualified.

## Parallax walkthrough

1. Choose **+ Track → Parallax**. Use **+** beside Parallax until three layers are visible. Layer 1 is closest. Drag a layer name within the group to reorder it.
2. Right-click each layer to place media. Align all three clips over the same time. Use the sky or full background on Layer 3, the boat on Layer 2 and a transparent front wave on Layer 1.
3. Click a layer name to affect its entire row, or drag over an occupied interval. Open **Focus here → Parallax**. Set **2D layers**, **Edge coverage** to 115%, and **Pan speed** to 100%. Leave the default pan for the first review. Apply each layer separately.

| Layer | Travel at 1080p | Push | Blur | Alternative 3D depth Z |
| --- | ---: | ---: | ---: | ---: |
| 1 · front wave | 150 px | 118% | 0 | 0 |
| 2 · boat | 60 px | 108% | 1 | 500 |
| 3 · background | 20 px | 102% | 3 | 1500 |

4. Press **Space** to review. Travel controls how far the layer moves, Push controls enlargement, and Blur softens the layer. If motion reaches the available edge, increase Edge coverage or reduce Travel. Keep Warmth and Grain at zero until motion is clear.
5. To compare **3D camera**, use the last column instead of individual Travel and Push values. Use the same **Camera pan** of 150 px and **Camera push** of 118% on each layer. Higher Z reduces apparent movement. Choose **Apply parallax** for each layer.
6. For a custom route, click points on the picture. Drag a point to adjust it. Delete removes the last point and Esc detaches the line. Use the same route and time range on each layer for coordinated motion. The new Ken Burns speed units do not apply to Parallax.

## Engineering and verification limits

The editor caches the projected guide and recomputes geometry when the draft or canvas size changes. No media is decoded to plan a path. The graph omits unreachable segments on short cuts. Frame rendering remains on the existing worker with its cancellation, platform budgets and encoder selection. No custom GPU kernel, new runtime dependency, new permission or packaging change is part of this camera work. The [FFmpeg perspective implementation](https://ffmpeg.org/doxygen/trunk/vf__perspective_8c_source.html) evaluates fractional source coordinates on each active frame. The viewer uses linear sampling and export uses cubic. The [Iced canvas API](https://docs.rs/iced/0.13.1/iced/widget/canvas/trait.Program.html) supplies the cursor and drag events.

On 2027-01-01 the Ubuntu preview on an isolated Xvfb display opened three adjacent stills with two transitions. A selection inside the middle image sought from the first image to the correct frame. Applying three Ken Burns anchors with 1.5 s holds extended the middle image and moved the third and its cut. Save and Open Recent restored the three points and 1.5 s. A 3.33 s Focus hold on the last image reserved room to return. The input and slider were exercised in both tabs, including switching 500 ms to 0.5 s, dragging after entering 15.5 and rejecting a negative input. A combined NVENC export passed file verification. FFprobe reported 1929 H.264 frames at 1920 × 1080 with AAC. Sampled frames showed the center hold, subsequent pan and Focus return. Physical input-to-display latency and cross-platform hardware qualification remain open. CC-93 also retains its separate pointer telemetry and independent endpoint framing requirements.
