# Native UI latency investigation

2026-12-13 · CC-49, CC-54, CC-58 and CC-59. This records implemented diagnostic
and rendering paths. It does not certify physical presentation latency, human
UAT or application-wide responsiveness.

## Opt-in tracing

Set `CCPRO_UI_TRACE` to a new local JSONL filename before launching the desktop.
The filename's parent must exist; an existing file is not overwritten. See the
[root UAT command](../../CONTRIBUTORS.md#optional-native-ui-timing-trace).
Omitting the variable disables the recorder and its stage clock reads.

The pinned native event loop records the following separate stages:

| Stage | Measured boundary |
| --- | --- |
| `event_processing` | A native event/message processing batch. |
| `update` | One application-message update call. |
| `view` | Construction of the application's widget view. |
| `layout` | Native widget-tree layout. |
| `draw` | Widget drawing/primitive preparation. |
| `render_submit` | The renderer/compositor presentation call, including its software painting work where applicable. |
| `redraw` | The encompassing native redraw handler. |
| `screenshot` | Renderer-owned modal capture; available in the updated candidate only. |
| `input_to_render_return` | Oldest pending keyboard/pointer/wheel/touch event observed by this event loop to the next successful renderer return for that window. |
| `dropped_records` | Queue overflow count, stored in `elapsed_us`; this is a count rather than a duration. |

Records contain `stage`, `at_us` relative to the recording epoch, `elapsed_us`
and a window ID or `null`. Stage spans can nest and must not be summed as
independent work. Neither message contents, typed text, media bytes, file paths
nor credentials are included in a timing record.

An 8,192-record nonblocking channel moves record writes to a local writer
thread. Overflow is reported rather than blocking input. On Unix the new trace
file is created with mode 0600. The recorder is diagnostic and opt-in; its own
overhead must be kept consistent between compared runs. Records are best effort;
process exit can lose a still-queued tail, so file length is not proof that every
event was captured.

`input_to_render_return` is not a one-to-one acknowledgment of each input, proof
that the desired new pixels were displayed, or timing of the first correct
decoded frame. The renderer may return without changing an identical surface.
Operating-system compositor queues and physical scanout remain outside this
boundary. CC-59 still requires platform traces or high-speed capture, separate
first-correct-frame ownership and representative cold/warm workloads before
its complete latency requirements can be considered satisfied.

## Implemented reductions in rendering work

- The software compositor compares retained layers and repairs an older back
  buffer using that buffer's age. It paints only changed regions, then presents
  the complete retained buffer on every native redraw. Native expose regions
  are not represented by widget damage alone: skipping presentation or sending
  only widget damage could leave stale pixels after a native chooser closes.
  Scale, backdrop and surface failures invalidate incompatible history.
- Damage regions completely covered by retained larger regions are painted once. Existing clipped-image and
  clip-mask reuse paths avoid resampling untouched backdrop pixels. Empty or
  non-finite transient quad geometry is rejected before rounded-path creation,
  avoiding a startup panic from invalid layout dimensions.
- Modal screenshots can copy a compatible known-age software buffer and repair
  only its changed regions in private memory. They neither present that copy
  nor mutate native buffer-age history. Incompatible buffers use full rendering.
  Fixed-size RGBA output avoids repeated vector growth during channel conversion.
- Modal opening retains a shared sharp screenshot during the fade instead of
  repeatedly drawing the covered workspace. The existing blocking worker
  downsamples and blurs at at most 640 pixels, then prepares a smooth image at
  the captured physical content dimensions when its output fits 64 MiB. That
  prepared image uses nearest/1:1 display sampling, so interpolation is not
  repeated on each opacity frame. Opaque images whose nearest sampling selects
  identical native texels use row copies or premultiplied opacity interpolation;
  source alpha, endpoint sample phases, outer edges and full mask coverage are
  checked before any write. Other cases retain the existing sampler. Larger
  captures keep the low-resolution image and linear sampling. The sharp snapshot is released after the fade settles.
- The workspace's widget tree, layout, focus and scroll state remain mounted
  while its drawing is suppressed by the retained snapshot or fully opaque
  blur. Without either complete backdrop, the existing workspace draw path
  remains available.
- Save/history workers no longer discard read-only media selection. Completion
  preserves the latest selection while existing project/revision and mutation
  serialization guards remain in force. Storage digest reuse and bounded
  streaming changes are described in [version history](PROJECT_VERSION_HISTORY.md).

These descriptions identify work removed from the source path. They do not
assign a measured whole-application speedup to any individual change.

## Evidence and qualification boundary

Raw investigation captures and their phase summaries are retained under
[`measurements/ui-latency-2026-12-13`](measurements/ui-latency-2026-12-13).
The completed [scoped comparison](measurements/ui-latency-2026-12-13/README.md)
records typing redraw p95 of 13.609 → 8.771 ms and median largest render call
per modal opening of 144.733 → 28.263 ms (three openings). Input-to-render-return
p95 changed only from 9.408 to 9.232 ms; its median increased when correct native
expose presentation replaced an invalid no-presentation shortcut. Read the raw
sample counts, candidate hashes, reproduction and remaining 60 Hz/physical
presentation limits with those figures. Intermediate captures are preserved
but are not substituted for the final comparison.

The retained [final Performance layout capture](measurements/ui-latency-2026-12-13/performance-final.png)
shows both wide cards with finite backgrounds and aligned bottom edges, including
the shortened 110-logical-pixel accelerator-details viewport (150 in narrow layouts). The final capture uses the existing 1440×900 offscreen command; the earlier native capture established the shared card bounds. The parent row explicitly uses
intrinsic height so a Fill child cannot propagate infinite height from the
outer scroll container. This agent-reviewed capture is not human acceptance
of every window size, scaling factor or nested-scroll interaction.

A published comparison must retain exact code/build identities, commands,
fixtures, dimensions/DPI, hardware and renderer, workload phase, cache state,
sample counts, aggregation and raw records. Separate backend processing,
offscreen software drawing, native render return and verified physical
presentation. Keep p99 withheld for fewer than 1,000 measured interactions,
as required by the existing CC-59 reporting function. Human UAT needs the
human's recorded acceptance independently of these diagnostics.

The integrated workspace preview build passed without compiler errors or
warnings after these UI changes. Native GTK chooser opening/cancellation
restored the entire editor without stale chooser pixels; the
[capture after dismissal](measurements/ui-latency-2026-12-13/native-chooser-dismissed.png)
records that check. `cargo check --locked --offline -p creator-desktop --features gpu-ui` also
passed without warnings. This compilation is not GPU runtime qualification;
native Windows/macOS qualification remains outstanding. No new tests or test cases
were authored for this investigation.

## Source map

- [Native trace implementation](../vendor/iced_winit/src/program/latency.rs)
  and [event-loop instrumentation](../vendor/iced_winit/src/program.rs).
- [Software compositor and screenshot path](../vendor/iced_tiny_skia/src/window/compositor.rs).
- [Software drawing and mask/span reuse](../vendor/iced_tiny_skia/src/lib.rs).
- [Modal draw control](../apps/creator-desktop/src/ui/modal_card.rs) and
  [workspace/modal composition](../apps/creator-desktop/src/ui.rs).
- [Existing CC-59 aggregation contract](../crates/creator-ui/src/cc_059.rs).
