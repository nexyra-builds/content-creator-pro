# CC Pro — Internal Performance Evidence & Sales Usage Notes

**Purpose:** Evidence appendix for the public marketing README. The marketing page intentionally translates raw task measurements into creator-friendly benefits, while preserving the correct comparison base.

**Important:** These figures were transcribed from the provided CC Pro engineering iteration histories (the uploaded ~4,100-line performance and Jira summary). They have **not** been independently rerun in this README-authoring session. They do not compare measured performance with Final Cut Pro or Adobe Premiere. Multiple tests were performed in different development builds and environments; do not combine them into an end-to-end product speedup.

## Numbers referenced in README

| Workload / engineering iteration | Before | After | Faster by | Time saved per operation | Evidence basis / caveat |
| :-- | --: | --: | --: | --: | :-- |
| Return to already analyzed 4K footage (dev51 media analysis) | 1,090.849 ms first analysis | 0.258 ms cached reaccess | **4,228.1×** | 99.98% | Cold vs warm state, **not** a software-upgrade comparison; both in one app session. The result measures sampled analysis/cache lookup, not opening a full project or decoding/exporting every frame. |
| Open Settings (CC-52 UI redraw) | 101.88 ms previous UI | 11.36 ms updated UI | **8.97×** | 88.85% | Offscreen software redraw, does not include physical screen presentation or user click latency. |
| Synchronize four cameras (CC-185, dev51) | 10.251 ms one worker | 4.139 ms parallel workers | **2.48×** | 59.62% | Synthetic, preloaded audio; excludes importing/decoding source files. |
| 4K window-frame acquisition (CC-67/68 Linux) | 14.19 ms earlier version | 7.26 ms optimized version | **1.95×** | 48.84% | X11 covered-window test in controlled virtual display, not a full live recording/export workload. |
| 4K video streaming, 12 consecutive requests (CC-40 Streaming HPC) | 11,415 ms original | 6,586 ms updated | **1.73×** | 42.30% | Median over three Rust worker-path runs with Linux CPU processing; no UI presentation, GPU or export. |
| Four-track audio processing (CC-41) | 288.86 ms older decoder strategy | 163.32 ms paired strategy | **1.77×** | 43.46% | Eleven runs per mode in Linux; equal audio output. |
| Preview 10,000 nested linked edit elements (CC-29) | 23.546 ms first functioning version | 12.179 ms optimized version | **1.93×** | 48.28% | Initial version vs optimized backend, not a measured end-user timeline interaction. |
| Redraw video picture (CC-52) | 35.46 ms earlier working viewer | 9.39 ms optimized viewer | **3.78×** | 73.52% | Offscreen software-rendered view, with remaining tail-latency issues. |
| Native Performance tuning screen: 32-frame scene-analysis batch (source development profile) | 196 ms single worker | 123 ms tuned mode | **1.59×** | 37.24% | The actual performance screen's locally measured scene-analysis batch; not representative of complete video processing. |

**Calculation:** `speed multiplier = before time / after time`, and `time reduction = (before time - after time) / before time`. Speedup is the ratio of elapsed times for the *same* task and environment. The 4K cache figure compares fundamentally different stages (first computation versus a warmed result lookup); use only with an explicit “previously analyzed” qualifier.
