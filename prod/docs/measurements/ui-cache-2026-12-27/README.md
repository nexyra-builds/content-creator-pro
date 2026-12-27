# Linux desktop redraw comparison, 2026-12-27

CC-49, CC-51, CC-54, CC-58, CC-132 and CC-213. The timing comparison covers
the combined UI build. There are no isolated startup, project, export, cache-hit
or hardware-calibration speed measurements.

| Operation | Original ms (n) | Updated ms (n) | Time reduction |
| --- | ---: | ---: | ---: |
| Inner device scroll, p95 | 6.558 (44) | 3.925 (45) | 40.1% |
| Outer Performance scroll, p95 | 71.200 (48) | 29.735 (45) | 58.2% |
| Settings opening, slowest redraw at 2× | 584.251 (7) | 167.929 (6) | 71.3% |
| Report opening, slowest redraw at 2× | 372.334 (7) | 121.896 (7) | 67.3% |
| Report scroll, p95 at 2× | 577.165 (20) | 71.539 (25) | 87.6% |

These are milliseconds in the native redraw handler. Opening rows measure
the maximum single redraw inside each marked interaction, which can include
menu work and asynchronous arrivals. They do not measure total time until
the page is usable. Render submission still takes 29.241 ms and 71.379 ms
at p95 for the outer page and report scroll respectively. Software painting
and presentation are combined. The virtual display cannot measure scanout.
The results do not establish sustained 60 Hz or playback performance.

## Reproduction and raw observations

- The baseline is a6c38f8eb434a83b7391dbab6aec36967b328480. The working tree
  is identified by the SHA-256 of the tracked Rust source diff from that base
  (git diff -- prod/apps/creator-desktop/src prod/vendor/iced_tiny_skia/src),
  73251d273f28b92a1f021a892fd24e6756cc1433ee36168d6c887a0708fcbaf4.
  Each run directory includes the measured executable digest.
- Linux 7.0.0-48-generic, Intel Core i9-11950H, 8 cores and 16 threads,
  tiny-skia software backend, Xvfb 3840×2160×24. One new process per
  geometry and build, warm build and OS caches without flushing. Each
  isolated profile uses the saved performance.json here with setup complete,
  80% CPU and RAM, default Navy and 80% font. No media or export load.
- The existing [replay](replay-scroll.sh.txt) is retained as a verbatim
  command record. Its temporary directory contained Xvfb and xdotool in
  extracted/usr/bin, their libraries in extracted/usr/lib/x86_64-linux-gnu
  and performance.json under config/nexyra/content-creator-pro. It uses
  local absolute paths, an empty output directory per run, ffmpeg for
  screenshots and the normal live repository label request. No report
  was submitted. Network response times were uncontrolled.
- Standard used 1440×780 at 1× with 22 wheel down/up pairs per scroller.
  HiDPI used 3636×2036 at 2× with 12 down/up pairs on the report card
  after expanding labels. Event coalescing and asynchronous changes can
  cause different redraw counts. Individual wheel events are not samples.
- Each phase uses the lines after its start count through its end count
  in trace.jsonl, filtered to stage redraw. Divide elapsed_us by 1000.
  Sort ascending and use rank ceil(0.95 × n) for scrolling or the maximum
  for each opening. Reduction is (original − updated) / original × 100%.
  No dropped_records entries were observed.

Build each revision from prod with `cargo build --locked --workspace --profile preview`.
The replay commands from the analysis directory were

```sh
./replay-scroll.sh before-cache hidpi
./replay-scroll.sh before-cache standard
# After rebuilding the updated workspace
./replay-scroll.sh final-ui hidpi
./replay-scroll.sh final-ui standard
```

## Visual checks

[Report scroller](report-scroll.png) and a separate [Ultra dark capture](ultra-dark.png)
show the prepared blur. [Red light](red-final.png) shows the 80% button fill
after selecting the theme, applying and opening the desktop again with
`--open` and a copy of Named-Export.ccpro on ext4. The packet digest was
4d65ea17ef9ff6d1dfe2c4f72b2077601d7f49e434a115189aa3ec1cd5f36d16.
A profile on tmpfs was excluded by the storage check. The file and UI
profile were moved to an isolated supported filesystem for this check.
The opened editor displayed hd.mp4 and 00:09. Screenshots are downscaled.
Other platforms, GPU rendering, the intermittent text overlap, a forced
late screenshot and human UAT remain unverified.
