# Backend latency measurements and probe completion fix

2026-12-13 · CC-04 / CC-45 / CC-59 / CC-84. These measurements use existing
commands and fixtures. They measure backend request/process time, not native
input-to-present latency or full-rate playback. No tests, test cases, fixtures
or benchmark programs were added.

## Host and compared builds

- Linux x86-64, Intel Core i9-11950H, 16 logical CPUs; FFmpeg
  `8.0.1-3ubuntu2+esm5`. The [host manifest](host.txt) retains the full command
  output. Analysis reported 134,219,202,560 total memory bytes and about
  103 GB available at the first run.
- Profile: Cargo `preview`, optimized. Analysis explicitly used CPU mode,
  80% CPU and 80% RAM; the resulting budget admitted 12 threads. Scene
  conversion reported GNU OpenMP with up to five workers. No GPU or MLX ran.
- Repository HEAD was historical `9103e24`; both compared builds include the
  current uncommitted `prod/` implementation. [Before hashes](before-sha256.txt)
  and [after hashes](after-sha256.txt) identify the actual executables; the latter
  also identifies the two changed probe source files.
- Before binaries were copied unchanged to
  `/tmp/ccpro-backend-baseline.1sa0At/`; after binaries were read from
  `prod/target/preview/`. The temporary copy is local comparison material,
  not a retained release artifact. All media tools used `/usr/bin` on this host.
- Inputs: existing `docs/media/hd.mp4` and `docs/media/uhd.mp4`, nine-second
  developer references. Their hashes are in the before manifest. Neither file
  was changed. These references have limited scene variation.
- File-system cache was not flushed. Each analysis process started with an
  empty application cache; its second `--also` request reused that process's
  validated cache. Paired probe measurements ran sequentially, before then
  after for each fixture, with five pairs per fixture. No benchmark commands
  ran concurrently with each other. The host was not CPU-pinned or isolated
  from ordinary desktop activity.

## Initial analysis baseline

Three separate process runs per fixture used the existing CLI:

```bash
./target/preview/creator-desktop --analyze docs/media/hd.mp4 --also docs/media/hd.mp4 --cpu --cpu-percent 80 --ram-percent 80
./target/preview/creator-desktop --analyze docs/media/uhd.mp4 --also docs/media/uhd.mp4 --cpu --cpu-percent 80 --ram-percent 80
```

| Operation | Samples, ms | Median, ms |
| --- | --- | ---: |
| HD uncached analysis request | 279.104, 263.355, 284.313 | 279.104 |
| HD validated cache request | 0.678, 0.528, 0.508 | 0.528 |
| UHD uncached analysis request | 1105.854, 1048.523, 1106.867 | 1105.854 |
| UHD validated cache request | 0.505, 0.456, 0.625 | 0.505 |

The initial full process medians were 450 ms for HD and 1370 ms for UHD. Each
process includes two content inspections, one uncached analysis, one cache hit
and CLI setup/teardown. `request_us` starts **after** source inspection; it must
not be presented as total import time. Each successful uncached analysis
reported 36 sampled video frames and 144,043 mono audio samples. The initial
worker-only probe medians were 90 ms HD and 110 ms UHD.

Raw `before-hd-*` and `before-uhd-*` JSON files retain the hardware, budgets,
reported worker time and cache state for each observation. Their `.time` files
record process wall/user/system time, maximum RSS and exit status. All exited
successfully. These are baseline observations; no analysis-kernel speedup was
measured or claimed in this change.

## Observed stall and fix

The existing probe supervisors slept for fixed 10 ms and 12 ms intervals while
waiting for child completion. The retained `probe-uhd-trace.*` process traces
show the worker resuming approximately 7 ms after FFprobe's `exit_group` call
and 9.5 ms after FFmpeg's call. Trace overhead affects these intervals; the
traces identify polling delay rather than supplying the benchmark totals.

The existing bounded reply reader now unparks its supervisor at EOF/error in
`creator-probe/src/local.rs::output` and `creator-probe/src/lib.rs::invoke`.
The supervisor continues checking cancellation, deadlines and exit status; if
EOF arrives just before process exit, it uses a short completion backoff.
There is no new thread, process, idle timer, decoder bypass or weaker source
validation. `after-probe-uhd-trace.*` records the updated process behavior.

## Paired results

| Operation | Original median | Updated median | Time reduction |
| --- | ---: | ---: | ---: |
| HD worker probe | 80 ms | 70 ms | 12.5% |
| UHD worker probe | 120 ms | 100 ms | 16.7% |
| HD full desktop probe command | 80 ms | 80 ms | 0.0% |
| UHD full desktop probe command | 130 ms | 120 ms | 7.7% |

| Operation | Before samples, ms | After samples, ms |
| --- | --- | --- |
| HD worker probe | 80, 90, 90, 80, 80 | 70, 70, 70, 70, 70 |
| UHD worker probe | 120, 130, 130, 110, 110 | 100, 100, 110, 100, 100 |
| HD desktop probe | 100, 80, 110, 80, 80 | 80, 80, 100, 70, 70 |
| UHD desktop probe | 130, 120, 130, 120, 130 | 130, 110, 120, 110, 130 |

GNU `time` reports hundredths of a second here, so these small differences
have 10 ms quantization and ordinary run variability. In particular, the full
HD command showed no median improvement. Reduction is
`(before_median - after_median) / before_median × 100%`.

Each paired command used this existing operation with the before or after
executable, substituting `hd`/`uhd` and `creator-render`/`creator-desktop`:

```bash
/usr/bin/time -f 'wall_seconds=%e\nuser_seconds=%U\nsystem_seconds=%S\nmax_rss_kib=%M\nexit=%x' -o RESULT.time EXECUTABLE --probe docs/media/hd.mp4 > RESULT.stdout 2> RESULT.stderr
```

`paired-before-*` / `paired-after-*` retain worker results;
`paired-desktop-before-*` / `paired-desktop-after-*` retain full CLI results.
All paired outputs were byte-identical (`cmp`) and exited successfully.

The diagnostic traces used the existing operation under:

```bash
strace -ff -ttt -T -e trace=execve,clone,wait4,clock_nanosleep,exit_group -o TRACE ./target/preview/creator-render --probe docs/media/uhd.mp4
```

The targeted build completed without warnings:

```bash
cargo build --locked --offline --profile preview -p creator-render -p creator-desktop
```

The existing `creator-render --self-check` also passed; its response is retained
in [after-self-check.stdout](after-self-check.stdout). No new tests were written
or executed for this small supervision change.

## What remains

Cached analysis is already sub-millisecond on these inputs; uncached UHD
decoding and reduction remain the larger measured backend cost. Do not remove
decode validation or identity checks to manufacture faster import numbers.
No standalone existing CLI was found for isolated twelve-request render-buffer
timing, and the shared-render doctest does not emit those stage timings.
Consequently this record claims no streaming, export, recording, physical UI
or application-wide latency result. Native platform/device qualification and
the broader CC-59 telemetry requirements remain open. Ticket statuses are
unchanged by this measured probe fix.
