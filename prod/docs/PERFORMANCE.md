# Performance and streaming

Content Creator Pro by Nexyra · 0.3.0 · CC-04, CC-44, CC-45, CC-54, CC-61, CC-84, CC-119, CC-131–CC-135, CC-139, CC-142–CC-144

Native UI stage diagnostics now have a separate opt-in
[trace and measurement-scope record](UI_LATENCY.md). Scene-analysis timings
below do not measure physical input-to-present or complete project-save/export
latency.

## Start in the editor

1. On first launch the full-window **Performance** page follows the 2.250-second loading bar. It uses 80% CPU and 80% memory with **Prefer device** on a fresh profile. An older profile without the setup flag keeps its values and sees the page once. **Apply and continue** saves the draft. **Skip for now** or Escape keeps the prior settings. Both choices write the setup flag in the same per-user preferences file. Simply quitting before either choice leaves setup pending.
2. Drag the main slider to compare measured speeds. **Match target** selects the lowest joint budget reaching at least 95% of the highest measured throughput. Or set CPU and RAM separately from 1% to 100%. Release an individual slider to measure a custom combination. The worker count follows the available CPU budget. **Detect again** refreshes hardware and timings for the current draft. **Defaults** restores 80/80 and **Prefer device** in the draft.
3. Reopen Performance via **File → Settings**, the sliders icon next to Record or **Ctrl+,** on Linux and Windows or **Command+,** on macOS. **Apply changes** saves overrides for future sessions. **Cancel** or Escape discards pending changes. The graph follows the selected point with a damped spring. Use `--reduced-motion` for an immediate response.
4. Import an MP4, MOV, M4A or WAV. The inspector reads supported headers first. The analysis worker then reads the first decodable selected video and audio streams using a local FFmpeg executable. The audio lane shows peak amplitude and the video lane shows sampled image change. The image is a representative still. Marks are suggestions. No edits are applied.
5. Use **Stop** to cancel analysis or select another source. Only the newest selection will be published. **Retry** starts a fresh request after an error. A completed analysis can be reused during that session. Switching projects clears the cache. A reopened media list requires a fresh import before the app can read an original again.

![Native Performance tab](preview/performance.png)

## How to read the graph

Each point compares the median elapsed time of a single conversion worker using CPU scoring with the median time for the selected budget and scoring route. A 2× result means half the elapsed time for this local batch. It only measures scene analysis. Timings vary with load and exclude decoding, playback, recording and export.

The isolated analysis process converts 32 generated 320 × 180 RGB frames to 160 × 90 luma planes and scores 31 adjacent pairs. After a warm-up it takes the median of five runs. The sweep covers 20% to 100% in ten-point steps and includes a custom selection separately. The worker reuses a result for identical worker counts and scoring routes. The UI displays the actual scoring route, eligible CUDA and Apple MLX status, memory headroom and cache allowance. No project media is needed. Device failure can trigger a CPU-only retry. Unmeasured values have no speedup or target. A target is a recommendation for this workload, and is applied only by user choice.

## Observe the same engine from a terminal

From the workspace root build all members once. The following commands work with Cargo and the matching workers. The compiled Linux package also accepts the arguments after the last double dash via `content-creator-pro-development`.

```console
cargo build --locked --workspace --profile preview
cargo run --locked --profile preview -p creator-desktop -- --performance
cargo run --locked --profile preview -p creator-desktop -- --analyze docs/media/hd.mp4 --also docs/media/hd.mp4
cargo run --locked --profile preview -p creator-desktop -- --analyze docs/media/uhd.mp4 --cpu --cpu-percent 25 --ram-percent 50
cargo run --locked --profile preview -p creator-desktop -- --performance --prefer-device
```

One input returns a single JSON document. Repeated `--also` arguments process files in order with one session cache and output one JSON line per request. The diagnostics exclude file paths and images. `request_us` measures analysis lookup or execution after source inspection. `analysis_ms` records the original worker time even on a hit. `summary_bytes` is the current total cache charge.

The command line changes settings for that invocation only unless you explicitly pass `--save` to `--performance`. To persist CPU-only mode or to return to the defaults, use the appropriate command below.

```console
cargo run --locked --profile preview -p creator-desktop -- --performance --cpu --cpu-percent 60 --ram-percent 50 --save
cargo run --locked --profile preview -p creator-desktop -- --performance --auto --cpu-percent 80 --ram-percent 80 --save
```

[Preferences](../crates/creator-resources/src/preferences.rs) use a versioned JSON record, a synced temporary file and a same-directory replacement. On unreadable settings the desktop reports the problem and uses defaults in memory. It does not automatically overwrite the record.

| Host | Per-user location |
|---|---|
| Linux | `$XDG_CONFIG_HOME/nexyra/content-creator-pro/performance.json`, otherwise under `~/.config` |
| Windows | `%LOCALAPPDATA%\Nexyra\Content Creator Pro\performance.json` |
| macOS | `~/Library/Application Support/Nexyra/Content Creator Pro/performance.json` |

## How a request gets resources

The [hardware reader](../crates/creator-resources/src/lib.rs) starts with logical CPU availability. Linux considers visible cgroup v1 or v2 limits and available RAM. Windows queries memory, process commit and job ceilings. macOS reads physical RAM and estimates reusable pages with Mach. Probes run at startup, refresh and analysis admission. Memory estimates can change between readings. A missing reading gets a conservative fallback and a warning.

| Resource | Rule in this version |
|---|---|
| CPU work slots | Floor of available logical CPUs times the CPU fraction, with a minimum of one. Nine CPUs at 80% allow seven slots. |
| RAM target | Floor of effective physical capacity times the memory fraction. Allocate on demand. |
| Usable memory | Smaller of target and 90% of currently available memory. A real zero stays zero. This leaves room for other software even at 100%. |
| Summary cache | At most one quarter of usable memory, capped at 128 MiB for this compact data type. The rest remains available for processing. |
| Stream admission | Reserve a 32 MiB base and 16 bytes per padded source pixel. Allow concurrent audio if two more slots and 48 MiB fit after reserving the primary stream. Reduce decoder concurrency to fit extra surfaces. |
| Pressure | Shrink the cache on a new admission. Fall back to sequential reduction when needed. Insufficient memory for the base request returns a retryable message. |

These percentages are work budgets. They do not pin cores or guarantee process CPU or resident memory usage. Codec internals, GPU drivers, the UI, I/O and operating-system threads have separate overhead. The process does not reserve 80% of RAM at startup. This build does not yet continuously rebalance a running job when another application consumes memory. Separate editor instances do not share a system-wide broker.

## Follow the Rust implementation

1. [Desktop](../apps/creator-desktop/src/performance.rs) sends slow work to a blocking executor. Selection changes invalidate the old generation and cancel its task. While it stops, one pending selection represents the latest request. The render loop polls at 180 ms during analysis. It reads atomics and tries to borrow the latest progressive lanes without waiting. Closing a project retires large cache and list objects on a background executor.
2. [Supervisor](../workers/creator-analysis/src/supervisor.rs) checks local file identity and active policy. On a miss it launches a sibling process with a bounded two-event channel. Version 2 uses JSON headers capped at 1 MiB. A final video reply includes a fixed 172,800-byte RGB tail. The editor never receives an entire source stream. A 12-second device probe and 75-second no-progress limit protect the controller. The decoder has a separate 60-second inactivity watchdog. Healthy long inputs have no elapsed-duration cap.
3. [Admission](../crates/creator-media/src/cc_045.rs) charges CPU, RAM, GPU and scratch demands without underflow. Realtime, visible and background jobs are ordered stably. [Reservations](../crates/creator-compute/src/cc_134.rs) subtract existing work before accepting another stream. Actual scheduling currently covers visible analysis in one editor. Capture and playback reservations still require their engines.
4. [Decode](../crates/creator-streams/src/decoder.rs) accepts an opened regular file on a seekable descriptor. Input protocols are restricted to fd. There is no shell or arbitrary URL. The OS pipe supplies backpressure. Audio comes through in chunks of at most 4,096 mono 16 kHz float samples. Sampled RGB frames arrive at 320 × 180 and 4 Hz. Aspect-preserving padding protects tall and wide clips. Audio and video use independent decoder processes, so overlapping them can increase I/O on slow disks.
5. [Video reduction](../workers/creator-analysis/src/batch.rs) reuses a maximum of 32 RGB buffers and converts batches into ordered 160 × 90 luma planes. For parallel conversion it looks for inventory-verified GNU OpenMP in the Linux runtime (administrator-owned libraries for unstaged Cargo runs), LLVM OpenMP in a signed Mac application’s `Contents/Frameworks/libomp.dylib`, or a signed `libomp.dll` beside the Windows analysis worker. If unavailable, it selects a private Rayon pool or serial execution. The team size respects the CPU budget and the number of frames in the batch. Only one conversion executor is active. [Scene scoring](../workers/creator-analysis/src/route.rs) compares adjacent planes in order and carries a predecessor across batches. See [optional GPU details](ACCELERATORS.md).
6. [Audio and motion](../workers/creator-analysis/src/streams.rs) reduce data into 640 bins per lane. The audio path retains peaks, sample count and a sum of squares for RMS. Each lane can publish snapshots approximately every 200 ms. Motion advances at completed batch boundaries. Slow readers may skip intermediate states. Only a complete validated result can enter the cache. Sampling cannot guarantee exact edit boundaries, speaker timing, or capture synchronization.
7. [Cache](../crates/creator-streams/src/cache.rs) keeps derived records in anonymous memory maps. This avoids mapping writable media that another process could truncate. A byte-accounted least-recently-used index evicts older records before insertion. It keys on path bytes, size, modification time, dimensions, duration, policy and protocol. Unix also includes device, inode and change time. Metadata identity is weaker than a full source digest. No durable proxy cache exists yet.
8. [Containment](../workers/creator-analysis/src/contain.rs) groups processes on Unix and uses a kill-on-close job on Windows. A failed device operation retries on CPU. A worker crash or inactivity can trigger one CPU restart. A user cancellation never requests recovery. This is process lifecycle management. Untrusted codec isolation and platform hardening remain release work.

![Imported launch recording with real motion and audio summaries](preview/analysis.png)

## Connect future engines

Carry a single live allocation ledger into capture, playback, proxies, speech and export. Admit live sources first and bound the preallocated audio ring by samples. Keep disk, allocation and locks out of the realtime callback. Use indexed presentation timestamps for preview and delivery. Drop obsolete preview requests only. Block a producer outside the UI when an export queue is full, preserving every required frame and sample. Bring each GPU stage online independently only after validating the actual profile against a CPU baseline. Record sustained latency, memory, frame drops and recovery on native machines before closing tickets.

## Implementation references

- [Rust available parallelism](https://doc.rust-lang.org/std/thread/fn.available_parallelism.html), [Linux resource controllers](https://docs.kernel.org/admin-guide/cgroup-v2.html), [Windows job objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects) and [Rust Windows child handles](https://doc.rust-lang.org/std/os/windows/process/trait.ChildExt.html).
- [FFmpeg file descriptor protocol](https://ffmpeg.org/ffmpeg-protocols.html#fd), [anonymous maps](https://docs.rs/memmap2/latest/memmap2/struct.MmapMut.html#method.map_anon), [Rayon thread pools](https://docs.rs/rayon/latest/rayon/struct.ThreadPoolBuilder.html) and [GNU OpenMP runtime](https://gcc.gnu.org/onlinedocs/libgomp/).
- [Accelerator runtime references](ACCELERATORS.md) and [local observations](BUILD_RECORD.md).
