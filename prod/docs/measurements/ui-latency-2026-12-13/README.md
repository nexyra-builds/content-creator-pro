# Native UI investigation — 2026-12-13

CC-49 / CC-51 / CC-54 / CC-58 / CC-59. Agent-driven interaction with the actual
native desktop on an isolated X11 display; this is not human UAT, physical
input-to-photon measurement, or a cross-platform performance certification.
No tests, test cases, media fixtures or benchmark executable were added.

## Compared candidates and workload

[Candidate manifest](candidate-manifest.json) records exact executable SHA-256
identities, repository HEAD, CPU details and build/backend. Both candidates
contain uncommitted workspace work and the same opt-in event-loop recorder.
The baseline executable is retained locally at `/tmp/ccpro-ui-baseline/creator-desktop`;
the updated candidate was built from `prod/` with
`cargo build --locked --offline --workspace --profile preview`.

Linux x86-64, Intel Core i9-11950H, 16 logical CPUs; CPU tiny-skia renderer.
Xvfb :97 used a 1920×1080×24 screen with no window manager, a 1536×1152 client,
and the same saved accessibility/settings profile. Client pixels beyond the
virtual screen are rendered but cropped in screen captures. This is a native
widget/event-loop exercise on a virtual display, not a hardware display test.
Application and filesystem caches were not flushed. The final paired workload
ran without concurrent Cargo builds or export jobs; ordinary host activity was
not CPU-pinned or controlled. Each application was allowed to finish startup.

The published comparison uses **before-isolated.jsonl** and
**reviewed-isolated.jsonl** only. `after-*`, `final-*`, `qualified-*` and
`optimized-*` retain intermediate diagnostic candidates. `before-native` and
`before-x11` had unreliable focus for injected keyboard events and supply no
published typing result. The private GTK portal/session bus used for the updated
native chooser does not participate in report typing or its backdrop rendering.

## Reproduction

Run the existing desktop with a new local trace filename and an isolated
configuration directory. The temporary diagnostic tools used here were unpacked
under `/tmp/ccpro-ui-tools/extracted`, not installed as application packaging.

```bash
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET DISPLAY=:97 GDK_BACKEND=x11 XDG_CURRENT_DESKTOP=XFCE XDG_CONFIG_HOME=/absolute/private/config CCPRO_UI_TRACE=/absolute/new-trace.jsonl dbus-run-session -- ./target/preview/creator-desktop
```

Use the actual File/Help controls with xdotool on that display, or perform the
same actions manually. For each of three openings: click Help, wait 300 ms,
click Report a Bug, wait one second, then Cancel and wait 500 ms. The third
opening stays open. Before uses Help (322,16), report row (450,95); updated uses
Help (216,16), report row (340,95). Cancel is (220,833).

Click title (400,480), type the following at 35 ms between key events, then
click description (400,610) and type its text with the same cadence. Wait 500 ms.
No submission occurs and no issue is posted.

- Title: `Latency profiling draft - do not submit. This form should stay responsive during typing.`
- Description: `This is an isolated UI performance exercise using the existing report form. It will not be submitted. Switching fields, scrolling labels, and editing this text should remain fluid.`

The xdotool invocation uses its existing `mousemove`, `click 1`, and
`type --delay 35` commands. Phase files record zero-based start/end JSONL line
ranges. Summaries group `elapsed_us / 1000` by stage and use sorted nearest-rank
percentiles: index `ceil(p × sample_count) - 1`. No p99 is published because
there are fewer than 1,000 measured input events per run. There were no reported
trace-queue drops in the compared recordings.

## Observed results

| Operation | Original | Updated | Time reduction |
| --- | ---: | ---: | ---: |
| Report typing redraw p95 | 13.609 ms | 8.771 ms | 35.6% |
| Report typing software render/present-call p95 | 12.768 ms | 8.079 ms | 36.7% |
| Input to renderer return p95 | 9.408 ms | 9.232 ms | 1.9% |
| Largest render-call duration per modal opening, median of three openings | 144.733 ms | 28.263 ms | 80.5% |

Typing contained 579/550 redraw samples and 539/538 input-to-render-return
samples (before/updated). Redraws over 16.7 ms declined from 13 to 2; maximum
redraw decreased from 49.681 to 28.186 ms. Input-to-render-return p50 **increased**
from 0.495 to 1.428 ms: unchanged redraws now still present the retained buffer
to restore native expose regions correctly. This trades an invalid no-presentation
shortcut for correct native chooser recovery; the p95 result is close and subject
to normal host variability. Render return can coalesce input and does not prove
physical presentation of the desired changed pixels.

Opening maxima were 141.833, 144.733, 146.125 ms before and 33.882, 26.598,
28.263 ms after. These are the slowest render calls during each one-second
opening interval, **not** total time until the modal becomes ready. Screenshot
capture is now separately traced; updated captures were 5.880, 3.866 and
4.279 ms. The baseline did not have that separate stage, so no screenshot
speedup is claimed. CPU animation still misses the 16.7 ms 60 Hz frame target;
application-wide real-time behavior and real-time 4K remain unqualified.

## Findings and fixes

- Repeated full-window software backdrop sampling: prepare the smooth blur
  once on the blocking worker (64 MiB prepared-output cap), preserve a shared
  sharp snapshot during the fade, and use a qualified row-copy/premultiplied
  blend path for opaque images selecting identical native texels. Rotation,
  non-equivalent scaling, translucent source pixels and partial masks use the
  existing renderer. Oversized blur preparation retains the bounded low-res path.
- Repainting obscured content: omit covered workspace drawing while keeping
  its widget tree/focus/scroll state; remove damage rectangles fully covered by
  already retained larger rectangles. Actual exposed pixels remain correct.
- Modal capture: copy compatible aged software buffers and repair private
  damage, preserving compositor ownership/history and full-render fallbacks.
  Alpha is restored before blending because the native buffer is XRGB; the
  age/format contract is documented by
  [softbuffer Buffer](https://docs.rs/softbuffer/0.4.8/softbuffer/struct.Buffer.html).
- Native picker regression: pass the actual window and display handles to
  asynchronous dialogs. The separate native workflow imported media and saved
  a packet. Always present the complete retained software buffer on redraw,
  while painting only damage, to restore pixels uncovered by native choosers.
- Performance cards: explicitly bound the wide row under the page scroller,
  align both card bottoms, and independently scroll accelerator details.
- Startup/settings panic: collapsed or invalid transient geometry no longer
  reaches a panicking rounded-path constructor.
- Storage/probe/export findings and runtime corrections are recorded in
  [backend measurements](../backend-latency-2026-12-13/README.md),
  [version history](../../PROJECT_VERSION_HISTORY.md), and
  [delivery implementation](../../EXPORT_IMPLEMENTATION.md).

[Report screenshot](report-reviewed.png) retains the final visual review;
[earlier native Performance screenshot](performance-cards-bounded.png) records
card alignment. The [final 110px viewport](performance-final.png) was inspected
using the existing `creator-desktop --performance-frame` command: raw BGRA,
1440×900, converted to PNG for review. The nested hardware viewport is 110
logical pixels wide-layout height and 150 in narrow layouts. The
[native chooser dismissal](native-chooser-dismissed.png) leaves no stale strip.
The final workspace preview build and optional `gpu-ui` Cargo check both passed
without compiler errors or warnings.
The [native trace contract](../../UI_LATENCY.md) documents stage limits.
Linux compilation and this virtual-display run do not qualify native Windows,
macOS, physical display pacing, audio delivery under load, or human UAT.
