# Native export defects found during actual workflow — 2026-12-13

The parented Linux GTK Import and Save As dialogs created
`target/export-profile/Export-Profile.ccpro` from the existing `docs/media/hd.mp4`
fixture. Reopening that actual packet and selecting its video reached the real
Export panel and destination picker.

1. The first export failed before rendering with `Invalid("CC-39")`. The
   selected-source fallback used a millisecond original span while its stream
   used a different native clock. The fallback now uses the native rational
   stream clock. Static-image holds use an export-only millisecond clock.
2. The next run rendered 540 frames and mixed/muxed the original audio, then
   failed during independent inspection. FFprobe rejects `fd:0` with
   `Doesn't support pass file descriptor via URL, please set it via -fd {num}`.
   `fd:` accepts the regular file inherited as descriptor 0. All three independent
   validation inputs now use the same valid fd protocol as the existing media
   decoder. The failed job published no destination file; its writer lock
   remained as expected.

The retained `updated.trace` and `updated-fixed.trace` are diagnostic runs,
not successful throughput comparisons. The preserved earlier baseline has
these defects, so its selected-source path supplies no successful matching
export baseline. No tests, test cases or benchmark harnesses were added.

3. After fixing descriptor syntax, strict metadata validation rejected the
   actual 540-frame H.264 output: `540000/8999 FPS` instead of `60/1 FPS`.
   Dimensions, codec and frame count matched. The video-only Matroska staging
   pass had quantized packet timing to milliseconds before MP4 remuxing.
   CC-214 now uses the destination container for its video-only intermediate,
   preserving MP4/MOV's native rational video clock. Validation was not relaxed.
   `output-metadata-failure.png` retains the observed values. These failed runs
   did not publish an output and are not throughput benchmarks.
