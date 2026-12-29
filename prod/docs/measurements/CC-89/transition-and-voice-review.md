# Smooth transitions and Trade Show voice cleanup

Research and validation plan, 2026-12-29. No application or ticket status change.

## What is slowing down the picture

The first priority is Picture Arrange. At 1280 × 720 the monitor asks for 60 frames per second. The observed Picture Arrange preview delivered roughly two. Even a ready proxy could not supply smooth playback through this effect. The five-second proxy index solves a different problem, finding the input frames.

There are two independent issues.

1. [The renderer](../../../apps/creator-desktop/src/export.rs#L1495) decodes two windows, converts them to full-resolution YUV 4:4:4, combines them, then converts the result back to YUV 4:2:0. Fade can use a single picture. Iris uses a compiled transition. Picture Arrange and Picture-in-Picture evaluate coordinates, branches and lookups in a custom expression. [FFmpeg's custom transition loop](https://github.com/FFmpeg/FFmpeg/blob/n8.0/libavfilter/vf_xfade.c#L228-L255) calls its expression evaluator once per pixel per plane. At 720p60, that is 165,888,000 evaluations per second. Four worker threads were busy on the observed proxy run. This path was CPU based despite the presence of an RTX A3000. There was no GPU comparison.
2. [The cut planner](../../../crates/creator-timeline/src/cc_089.rs#L120) can stretch each side to fill the entire selection when the edit has too little spare footage or uses one continuous shot. In the fixture, 72,862 ticks of outgoing material and 72,863 ticks of incoming material each fill 145,725 ticks. The action moves at about half speed even when rendering meets its deadlines. Sound runs at normal speed. [Silent playback](../../../crates/creator-ui/src/cc_052.rs#L2295) also holds the clock if the next picture has not arrived.

### Measurements

Linux x86-64, i9-11950H, NVIDIA RTX A3000 Laptop GPU, FFmpeg 8.0.1, automatic scheduling, CPU and RAM preferences at 80% in the isolated profile. Working tree based on 89dea1cf8bdfbc3850dd5979ed40d26770afac01. Preview executable SHA-256 21e51775284d4520ca5019c9bb863fb0dcbaa1fa32a5a5c1b37a39ad06db1006.

Used the existing [CC-89 native review](README.md) and the saved 61,488 to 207,213 tick range. The existing docs/media/hd.mp4 fixture has SHA-256 a724614f48670f2e2fa2c486c79c50b1b29ec5539bdd8f0ffc4220ae82300ab0. Launched with `target/preview/creator-desktop --open "$XDG_CONFIG_HOME/nexyra/content-creator-pro/projects/project-1a72VN/Untitled project.ccpro" --reduced-motion` on an isolated 1500 × 960 Xvfb display. Used the existing gallery and Replay. No new test harness. A concurrent editor preview was active during the first four fixture windows. It had ended before the last two. No filesystem cache flush. Command lines identified proxy concatenation versus direct media reads.

The independent live observation was a running 11.195 second Picture Arrange preview. Its graph used two cached proxy lists, four filter workers, three decoder threads per input, 672 output frames and no audio filter in that video process. Graph SHA-256 8383116d43d562ae04429caeda69d2da493ce07df3b09fdcaf693d963286feee. Only rendering metadata and counters were inspected. Source identity and cache warmth beyond the observed proxy use are unknown.

Sampled the video child's `/proc/<pid>/io` with `date -u +'%FT%T.%NZ'`, `ps -p <pid> -o etimes,time,pcpu,stat` and `cat /proc/<pid>/io`. The existing monitor pipes raw RGBA to stdout. Each estimate is the change in wchar divided by 3,686,400 bytes per frame and by elapsed seconds. Times below are UTC on 2026-12-29. Each row is one interval, without pooling. The figures approximate output throughput. Queueing, other writes and observation overhead can affect short samples. They do not measure presentation latency, GPU performance, maximum unpaced throughput or total export time.

| Effect and input | PID | Start | End | First wchar | Last wchar | Approx. fps |
|---|---:|---|---|---:|---:|---:|
| Fade, fixture proxy | 128461 | 05:58:19.088910625 | 05:58:20.709816559 | 188235776 | 545652736 | 59.8 |
| Iris, fixture original | 128534 | 05:58:27.113605880 | 05:58:28.637937589 | 81100800 | 331776000 | 44.6 |
| Picture Arrange, fixture original | 128689 | 05:58:39.796398476 | 05:58:56.338300066 | 3686400 | 132710400 | 2.1 |
| Picture Arrange replay, fixture original | 128899 | 05:59:08.597916164 | 05:59:18.246328746 | 3686400 | 84787200 | 2.3 |
| Iris, fixture original | 129112 | 05:59:39.895975576 | 05:59:41.589113009 | 66355200 | 420249600 | 56.7 |
| Picture Arrange, fixture original | 129200 | 05:59:48.449572367 | 05:59:56.088712433 | 3686400 | 66355200 | 2.2 |
| Picture Arrange, independent live proxy | 127448 | 05:57:40.953403292 | 05:59:08.693608596 | 1725235200 | 2436710400 | 2.2 |

### Proposed execution order for CC-89 and CC-258

1. Keep the selected duration and current saved edits intact. For new blends, show how much original footage is available on each side and default to normal speed. When footage runs out, offer a shorter blend, a hard cut or an explicit stretch. Within a single continuous shot, explain that two different views need either a second source or a timing change.
2. Replace the most expensive per-pixel expressions first. For Picture Arrange and Picture-in-Picture, calculate the rectangles and sampling coordinates once per frame or column. For geometric wipes, precompute a reusable reveal map per shape and size, then compare against progress. Keep image-dependent hue and luminance calculations local to each frame. Use a direct source switch for editorial cuts. Retain built-ins that meet the frame budget. Avoid redundant color conversions while checking edge and color fidelity.
3. Use bounded reusable CPU buffers, SIMD on x86-64 and ARM64, and the existing worker budget for independent tiles. Avoid oversubscribing FFmpeg workers. Compare optional GPU compositing with CPU processing including upload, readback and presentation on each device. Respect Performance overrides. [NVIDIA guidance](https://docs.nvidia.com/cuda/cuda-c-best-practices-guide/index.html) and [Apple Metal](https://developer.apple.com/documentation/metal/performing-calculations-on-a-gpu) support evaluating the full path. Use MLX only for qualified array operations. Keep a CPU fallback.
4. Cache completed preview frames around the cut using source identities, source windows, effect settings, color and resolution, and edit revision. Cancel obsolete work. Reuse at replay and prepare the next cut ahead of playback. In Auto, lower preview resolution if the measured frame budget is missed. Respect explicit preview quality. Keep export on originals with the same timing and geometry.
5. Use the existing CC-89 and CC-258 review paths. Record first-frame latency separately from sustained throughput and frame pacing, cold versus warm. At 60 fps the frame budget is 16.67 ms. Check late and repeated frames, preview/export agreement, text, masks, sound sync and cancellation. Report each effect separately on Linux, Windows 10/11 and macOS 14+ Apple Silicon. Do not extrapolate this sample to the entire gallery.

## Trade Show voice cleanup

The [timeline preset](../../../crates/creator-audio/src/cc_118.rs#L9) uses a high-pass and low-pass, tracking FFT denoising with 30 dB requested reduction, a 4:1 gate at 0.015 (about −36.5 dBFS amplitude reference), EQ and a limiter. It processes the whole selected source stream. The 100% label means fully processed sound. It does not measure how much crowd noise was removed. The recording path already has a separate [Rust RNNoise candidate](../../../crates/creator-audio/src/cc_118.rs#L44). The [earlier observations](../recording-2026-12-27/README.md#cc-303233384152118214-trade-show) did not establish speech quality in a crowd.

First check routing. The [action](../../../apps/creator-desktop/src/session.rs#L2471) reads the selected media asset and its first audio stream. The [splice renderer](../../../apps/creator-desktop/src/export.rs#L1478) checks source membership. Other mix paths check the stream and voice role too. Confirm the highlighted occurrence resolves to the intended source, stream and role in preview and delivery. This is a concrete discrepancy. Its relationship to the reported symptom is unconfirmed.

| Approach | Useful for | Limit |
|---|---|---|
| Adaptive threshold and downward expansion | Noise in pauses and quiet room sound. Estimate the noise floor during likely speech gaps. Ease the gain down with a cap, hold and release. | A loud PA can dominate. Speech and crowd entering one mic together pass through an open gate together. Quiet syllables can disappear. [FFmpeg gate](https://ffmpeg.org/ffmpeg-filters.html#agate) |
| Spectrogram and soft mask | Reduce persistent noise by frequency band. Estimate a gain between zero and one, smooth it across time and frequency, apply it to complex coefficients and reconstruct with inverse STFT and overlap-add. | A magnitude image alone loses phase. [OpenCV filtering](https://docs.opencv.org/4.x/d4/d86/group__imgproc__filter.html) can smooth a mask. [STFT reconstruction](https://docs.scipy.org/doc/scipy/reference/generated/scipy.signal.ShortTimeFFT.html) belongs in the audio path. |
| Source separation | With independent synchronized mic channels, evaluate spatial separation such as AuxIVA or ILRMA offline. The [linked repository](https://github.com/tky823/audio_source_separation) moved most blind separation methods to [ssspy](https://github.com/tky823/ssspy). | Duplicate mono channels provide no spatial diversity. Blind separation does not identify the intended person. For overlapping talkers on one mic, [reference-conditioned isolation](https://google.github.io/speaker-id/publications/VoiceFilter/) is a separate candidate if a clean reference exists. |

### Recommended panel and validation order for CC-118, CC-41 and CC-254

- Show the actual source and audio stream. Loop the highlighted excerpt. Draw the level envelope in dBFS against time with a draggable threshold, estimated noise floor and a shaded gain-reduction trace. Add an optional spectrogram for persistent noise. Offer level-matched Original, Cleaned and Removed sound. Hearing syllables in Removed tells the editor to back off. Align both signals before computing the difference. Keep audition changes temporary until Apply.
- First compare the existing preset and Rust RNNoise candidate against untreated, level-matched voice. Include the adaptive expander alone. Try soft spectral suppression only if it addresses residual noise. Avoid stacking all stages by default. Evaluate separation separately when the material actually contains overlapping speech. Require human listening on the affected recording before choosing an algorithm or promising isolation.
- Use a 48 kHz float pipeline with per-stream history. Keep successive noise estimates and recurrent state ordered. Reuse plans and buffers. [RustFFT](https://docs.rs/rustfft/latest/rustfft/) supports automatic AVX and NEON selection. Use bounded Rayon workers across independent sources or offline analysis. Keep allocation, disk access, GPU synchronization and analysis off the device callback. CC-145-sub-2 allows optional offline acceleration only after total-cost and sample-equivalence checks.
- Preserve originals, per-source bypass and undo. Keep the existing trade_show_v1 preset reproducible. Version editable parameters separately. Check Save, Auto Save, snapshots, reopen and export using the same parameters. Cache analyzed data separately from project state.
- Apply the existing level-matched CC-118 and CC-254 acceptance criteria with quiet and crowded speech. Listen for cut syllables, pumping, unnatural gaps and voice distortion. Check the onset, tail and compensated delay, unchanged music and system tracks, and exact bypass before encoding. Compare preview and master after reopen. The native timing fixture cannot answer these listening questions.
