# CC-55 How-to Guide · 2026-12-28

Linux x86-64, Intel Core i9-11950H, Iced software renderer, Xvfb 1440 × 900.
Both local working trees were based on 192d1fdf3ce6a3945942d55cc65164e44f844ae9.
The preview binary SHA-256 values identify the two uncommitted builds.

- Before (5.5 s) `b7f27d9a067835b9bb7e4219dd78095eb8cb8ab5fdc1db20906a3fc852c3026c`
- After (7 s) `850ba1d30c65d95ae3d27efd7e14ed91fccb432c9e211b095cecb511d73c2515`

From prod, build with `cargo build --locked --offline --profile preview -p creator-desktop`.
Run the existing native trace with `CCPRO_UI_TRACE="$d/$name.jsonl" DBUS_SESSION_BUS_ADDRESS=unix:path=$d/no-bus PATH=$d/empty target/preview/creator-desktop`.
The private XDG profile and display were shared. Each build ran in a fresh process
after setup. Use an empty project and Ctrl+Comma. In Settings, open How-to Guide
at (1333,65), move to Save as (79,505), wait 0.4 s and click with xdotool.
After expiry, dismiss File with Escape and repeat. Three runs per build include
first use and two warm repetitions. OS caches were uncontrolled.

The raw extracts retain the last input_to_render_return event before each guide
screenshot and its screenshot record. Median elapsed_us for that input event
was 34634 before and 32921 after, a 4.95% reduction. This is the time from
native input to renderer return. The updated destination draw includes a
target outline, while the previous version waited for capture and blur.
The trace cannot establish when the full card or pixels reached a physical
display. The sample is too small for a general performance claim.
