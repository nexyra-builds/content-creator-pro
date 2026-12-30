# Universal media import implementation

2026-12-13 · CC-84 and the connected CC-52 source viewer. Both tickets were
**Partial** on that date. See the CC-52 update below. This records the implemented import expansion and its verification;
it does not certify every format/profile or native platform.

## Implemented routes

Import now inspects actual content through the isolated `creator-render` worker.
File extensions guide the chooser but do not authorize a decoder or determine
the media category. The typed Video, Sound and Image commands validate the
probed category before adding an asset. Generic import also permits a valid
file with a misleading extension.

| Input family | Connected handling |
| --- | --- |
| PNG, JPEG, WebP, TIFF, BMP and AVIF | Decode a real frame to bounded straight RGBA; preserve the original file and native dimensions. Static images have zero duration. |
| SVG | Parse and validate locally, reject active/external content, then rasterize with pinned `usvg`/`resvg` 0.42. |
| GIF and APNG | Keep animated inputs on the timed media path; a single-frame GIF uses the still path. |
| MP3, WAV, AAC, FLAC, OGG/Vorbis, M4A, AIFF and Opus | Probe audio streams and require a successful initial decode; use the existing authorized audio/transport path. |
| MP4, MOV, MKV, AVI, WebM, MPEG and M4V; MPEG-TS variants | Probe container and streams, validate initial decoding, and use content-based demuxing in analysis, source playback and proxy input. |

These are connected input families, not claims that every codec, animation,
profile or file variant has been qualified. An unavailable decoder, invalid
stream, unsupported variant, oversized still or timed-out inspection produces
an error rather than a successful placeholder asset. Originals are never
overwritten or transcoded in place. Initial decoding does not validate every
later frame of a damaged file.

The probe supplies actual stream indices, codec names, native dimensions,
rational time bases and frame rates, audio rate/channels, rotation and alpha
indicators. The mapped `probe_imported_media` function streams the original
digest, checks any expected identity, rejects changed input, and returns real
stream descriptors. It does not invent editable camera or cursor sources from
flattened pixels. The portable domain model currently persists stream index,
codec, time base and geometry; additional probe fields are not all preserved
through that model yet.

CC-84.02/.06 · 2026-12-28. The mapped single-file importer computes the
CC-35 sampled fingerprint in the same pass as the full digest. It also
rejects duplicate stream indices and video tracks without dimensions.
The editor retains its separate import path. The Linux preview check for
`creator-timeline` and `creator-desktop` passed, as did the existing
`cc_035` and `cc_035_history` storage suites and the PNG and SVG worker
probes below. These checks exercise the relinker and worker independently.
They do not directly invoke the mapped importer or verify multi-file drops.

The still viewer uses the same decoder on its existing background owner and
rejects cancelled or obsolete results. The normal viewer, analysis decoder and
proxy builder no longer force every non-WAV input through the MOV demuxer.
Existing playback clocks, source grants and source identity checks remain in
use.

## Runtime and resource boundaries

The software baseline is the same for Apple Silicon M1 and later, Windows and
Linux/Ubuntu/Debian. Import does not require NVIDIA, AMD, Metal or MLX. Existing
hardware-aware analysis and Performance overrides remain separate; this change
does not add a GPU codec or inference adapter.

The runtime requires compatible FFmpeg and FFprobe executables with seekable
`fd` input, the supported container readers and software decoders. Windows and
macOS resolve real executable files beside the worker/application. Linux can
also use `/usr/bin/ffmpeg` and `/usr/bin/ffprobe`. The explicit
`creator-render --self-check` diagnostic checks the required software decoder
and demuxer inventory, including a software AV1 decoder for AVIF. A passing
inventory does not replace decoding and playback qualification of real files.

FFmpeg receives an already opened, seekable descriptor, an explicit demuxer
allowlist and an `fd`-only protocol allowlist. It cannot follow playlists,
network URLs or external image sequences through this route. Inspection uses
one decoder thread, bounded responses and a ten-second child-process deadline;
the outer worker request has a thirty-second deadline. Cancellation and timeouts
terminate and reap child processes. Still raster output is limited to 128 MiB
and 16,384 pixels on either edge; these are decoded-buffer limits, not a claim
that total process memory is limited to 128 MiB.

SVG input is limited to 8 MiB and 20,000 XML nodes. Script, foreign objects,
animation elements, event handlers, external/data resource references and CSS
external-resource requests are rejected. Resource resolvers are explicitly
disabled. Native canvas limits also apply. SVG rendering itself runs on a
blocking worker; it does not yet have an interruptible inner rasterization
deadline. System font availability can affect SVG text rendering.

The implementation follows the documented [FFprobe stream/format output](https://ffmpeg.org/ffprobe.html)
and [FFmpeg descriptor protocol](https://ffmpeg.org/ffmpeg-protocols.html#fd).
The SVG resource behavior was checked against the locked
[`usvg` image resolver API](https://docs.rs/usvg/0.42.0/usvg/struct.ImageHrefResolver.html).

## Source map

| Responsibility | Source |
| --- | --- |
| Mapped ingest function and original identity | [cc_084.rs](../crates/creator-timeline/src/cc_084.rs) |
| Probe protocol, stream metadata, bounded decode and safe SVG | [creator-probe](../crates/creator-probe/src/lib.rs), [local implementation](../crates/creator-probe/src/local.rs) |
| Isolated probe and explicit runtime diagnostic | [render worker](../workers/creator-render/src/main.rs), [headers](../workers/creator-render/src/headers.rs) |
| Choosers, category validation and project integration | [session.rs](../apps/creator-desktop/src/session.rs) |
| Background still preview | [performance.rs](../apps/creator-desktop/src/performance.rs) |
| Timed source playback and analysis | [cc_052.rs](../crates/creator-ui/src/cc_052.rs), [decoder.rs](../crates/creator-streams/src/decoder.rs) |
| Proxy input and still metadata persistence | [cc_043.rs](../crates/creator-media/src/cc_043.rs), [cc_032.rs](../crates/creator-storage/src/cc_032.rs) |

## Verification performed

The following existing checks ran on Linux against the active, uncommitted
`prod/` workspace. Repository HEAD was `9103e24`; that historical commit does
not contain this implementation. FFmpeg was 8.0.1. GPU acceleration was not
required or exercised. Commands below ran from `prod/`:

```bash
cargo check --offline -p creator-probe -p creator-render -p creator-timeline -p creator-ui -p creator-streams
cargo build --locked --offline -p creator-render
cargo test --locked --offline -p creator-storage --test cc_035
./target/debug/creator-render --probe assets/brand/cc-pro-v7.png
./target/debug/creator-render --probe assets/brand/cc-pro-v7.svg
./target/debug/creator-render --self-check
```

- The targeted compile check and final render-worker build passed without
  warnings.
- All three existing CC-35 checks passed: original preservation during relink
  preview/reverification; ambiguous copies and unsafe links; and real-media
  metadata filtering before reassignment. The existing HD MP4 fixture and
  misleading-extension case exercised actual worker probing.
- Existing PNG and SVG branding assets probed successfully as zero-duration
  stills at 1,024 × 1,024 and 1,280 × 1,280 respectively.
- The final explicit worker self-check reported
  `CCP-PROBE/2 ready metadata=media-streams,images,safe-svg render=unavailable`.
  The last build/self-check followed the nearest-millisecond duration display
  correction; the three storage checks preceded that one-line correction.

No tests or test cases were written. No generated fixtures, new harnesses,
installers or performance benchmarks were created. These checks do not prove
native interaction, all-format playback or export, complete corruption
handling, Windows/macOS operation, or human UAT.

## Remaining implementation and qualification

CC-84 still needs persistent orientation, frame-rate, alpha/blend and richer
audio metadata throughout the project model; explicit flattened-source
capability reporting; and staged multi-file import with per-file errors.
Timed GIF, APNG and animated WebP routes need native qualification across hosts. SVG rejection,
transparent media, wide codec/profile coverage, missing-runtime behavior and
cross-platform save/reopen/playback/export require native qualification.

The December 13 source viewer left CC-52 target picking, edited sequence
inspection and live display and audio qualification open. See the December 28
inspection results below.

## Progress and performance

Both affected tickets retain their existing Partial classification. This
documentation update changes no status counts:

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **32** | **32** | **0** |
| Partially implemented | 36 | 36 | 0 |
| Remaining | 225 | 225 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Media inspection and source decode | Not benchmarked | Not benchmarked | Not measured |

No comparable before/after performance measurement was run. Bounded work and
background execution do not establish real-time playback or whole-app latency.

# Native picker ownership follow-up — 2026-12-13

CC-51 / CC-55 / CC-84: the shared desktop file route previously created every
`rfd::AsyncFileDialog` without a parent. During the reported Import stall, the
running GNOME portal recorded `Failed to associate portal window with parent
window`; both portal and GTK/GNOME backend services were active. This establishes
the missing-parent defect and its corresponding portal warning. It does not by
itself establish that every reported Import failure had the same cause.

The pinned `iced_runtime` now exposes a callback borrowing the actual native
window and display handles. The existing `iced_winit` adapter supplies both from
the live window; the desktop uses them to configure rfd before continuing the
asynchronous picker. Import, typed uploads, Open, Save/Save As, relink, portable
secondary dialogs and export destination pickers retain that parent. Wayland
receives its actual display connection; no handles are reconstructed or guessed.
The native file chooser and existing verified import transaction remain in use.

Verification after this change: `cargo check --offline -p creator-desktop`
passed in 3.00 s; `cargo build --locked --offline --profile preview -p
creator-desktop` passed in 13.48 s, without warnings. These are compilation times,
not application performance measurements. No tests or test cases were added.

The integrated Linux application subsequently completed Import through the
native GTK portal chooser on Xvfb display `:98` with a private D-Bus session and
fresh configuration. Selecting the existing `docs/media/hd.mp4` fixture produced
a Ready asset; native Save As then created `target/export-profile/Export-Profile.ccpro`
(94,208 bytes). The [retained workspace screenshot](measurements/export-workflow-2026-12-13/import-ready-export-controls.png)
shows the ready imported clip and real export settings. The corresponding trace
is `docs/measurements/export-workflow-2026-12-13/updated.trace`; the app log is
`target/export-profile/updated.log`. This verifies that scoped native import/save
route, not physical input-to-present timing or human UAT. Windows/macOS/Wayland
qualification remains outstanding. Running an app on an isolated X display
while sharing another desktop's session bus can display the portal chooser on
that other desktop.

API references: [rfd parent support](https://docs.rs/rfd/0.15.4/rfd/struct.AsyncFileDialog.html#method.set_parent)
and [XDG FileChooser parent/modal contract](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.FileChooser.html).
The exact upstream revision and limited patch are recorded in
[`vendor/iced_runtime/PATCHES.md`](../vendor/iced_runtime/PATCHES.md).

CC-30 / CC-32 / CC-36 / CC-84 also preserves the original display basename on
new imports. A bounded optional `MediaSource.display_name` survives snapshots
and content-addressed packet relocation; the desktop asset label and mapped
project search prefer it over the extracted storage filename. The field is
omitted when absent to preserve canonical old-document hashes. It never changes
source identity, read authorization or extraction paths. Previously created
packets that discarded the label cannot reconstruct it from their hashes.


### Layer import and timing reuse · 2026-12-27

CC-84/85. Right-click a row label for placement at the playhead or empty
row space for placement at that time. A selection on the row takes
precedence. Right-clicking an existing sound clip still adjusts its gain.
Narration has Start narration, Stop and add, and Discard. Video now brings available sound with the picture.
Graphics takes a still, and sound rows take an audio stream. A still holds
for the selection or five seconds. Short sources replace only the part
they cover. The microphone uses the chosen start and the recorded duration.

Use All files for an uncommon suffix. The shared local demuxer list in
creator-probe covers Ogg including .ogx, ASF, FLV, MXF, DV, CAF, W64,
lossless and elementary streams and other named containers. A valid
duration, available decoder and supported stream layout are still required.
No network playlists or automatic lossy conversion. The Linux exercise
placed an Ogg Vorbis channel announcement named channel.ogx onto Music.

The background importer overlaps fingerprinting with probing on files
of at least 1 MiB if the CPU budget has two threads. One optional scan
can index H.264 movie packet timing on that pool. It is limited to eight
seconds, 4 MiB of probe output, 200,000 frames and 8,192 sync samples.
Only uniform, complete grids qualify. At most 16 indexes and 32 verified
media descriptions are memoized by original digest and size. Export
checks original bytes before reuse and probes normally on a miss.

### CC-84 / CC-85 · One project clock

Import appends video with available sound, starts the first standalone
sound on Music at zero and appends further sound to that row. Still images
default to five seconds on Graphics. Right-click a row to place a specific
lane at a chosen time. Project cards seek existing placements or explicitly
add an unplaced original. See the Linux observations in
[the recording log](measurements/recording-2026-12-27/README.md).

### Source timing and interactive scrubbing · 2026-12-28

CC-43, CC-52 and CC-84. Direct seeks into three local VP8 WebM screen
captures failed when the demuxer skipped the only sync picture. Decoding
from the beginning worked. The viewer and splice renderer now keep decode
history for WebM and animated images and sample the source timestamp.
The cold path can still be expensive. No project source is replaced.

The direct viewer keeps a per-grant LRU of recently decoded RGBA frames,
including every playback sample. Private mappings are charged by bytes up
to a quarter of spare memory and at most 256 MiB. A cold WebM seek or a
slow eligible seek can schedule a single low-thread MJPEG build using
CC-43. The timestamp map uses the container start time and selects the last sample at or before the cursor,
including repeated PTS. A checked byte range selects its JPEG packet.
Installer builds use OpenCV imgcodecs and imgproc with libjpeg-turbo.
The normal Cargo build uses the Rust JPEG decoder. Proxy generation
does not apply to rotated or transparent media, HDR, playback, audio,
composite rendering or delivery. Fast gestures can supersede requests.

Linux x86-64, preview profile, private Xvfb and session bus. Opened the
same 26.742 s project, waited for the 80,455,222-byte verified MOV,
then selected x positions 635, 799 and 635 on the 1440 × 900 timeline
at y 646. Process tracing with `strace -qq -f -ttt -s 100 -e trace=execve,openat`
on the desktop process showed FFmpeg launch counts of 10 to 12 before
and 10 to 10 after across that single warm-proxy sequence. The updated
counter returned to 9.833 s, stepped forward to 9.850 s and back to
9.833 s. No user content or paths are retained in these notes.
These observations cover process launches and cursor behavior only.
No comparable latency, FPS or physical presentation benchmark was run.

The existing image 0.24.9 animated WebP sample anim.webp produced six
RGBA samples with 100 ms delays. The desktop played through the end
and reopened the project. The original WebP remains the project asset.
The private APNG preserves composited frames for analysis and rendering.
The timeline output still uses the selected graph’s output pixel format.
Existing checks included `cargo test --locked --offline --profile preview -p creator-media --doc cc_043`
and `cargo test --locked --offline --profile preview -p creator-ui --doc cc_052`.

CC-197. Optional trusted oiiotool can decode signed TGA, FITS and
selected RAW signatures or provide a HEIF fallback. A private copy,
forced reader, checked header and bounded 8-bit PNG keep still previews
on the existing RGBA path. The Linux 3.1.20.0 reader decoded the existing
black_white.tga at 1280 × 720. Its reported dependency inventory lacked
LibRaw and libheif. These optional readers are not bundled or qualified.
The review entry point checks decoder names only and cannot approve a
camera profile or redistribution. RAW adjustments, HDR precision, color
matching, final output fidelity and Windows/macOS remain unverified.

#### Linux process trace details

All observations used local worktree builds on top of `e5aee5a`, an
Intel Core i9-11950H, CPU preview, the same private 50% CPU and RAM
settings, and the same local VP8 source plus the 600 ms WebP sample.
The command was `strace -qq -f -ttt -s 100 -e trace=execve,openat -o "$trace" prod/target/preview/creator-desktop --reduced-motion --open "$project"`.
After proxy verification, the pointer selected 635, 799, 635 along
the ruler with 0.8 s waits. Counts below are cumulative FFmpeg execs
at the beginning and end of each single sequence. No timing aggregation
or extrapolation. Local trace files contain filenames and are temporary.

| Preview binary SHA-256 | Before | After |
| --- | ---: | ---: |
| Interim FFmpeg proxy `ab7d2de90af036e436c38a460099402f990f248da814fdac9a4e3bd1b5d3fe47` | 10 | 12 |
| In-process JPEG `583b6875fcf0f0bff12f33003c25a6272f4f977bfdc0eca8d812249d12af289c` | 10 | 10 |
| Container clock `c578b2a163c967bf2bd2b7f7fb8f059a4a172399be7917e9a23a0c05d27b704c` | 11 | 11 |

An additional bidirectional drag on the last build returned to 9.833 s
with the launch count still at 11. No physical input-to-present
measurement was taken. The source's container and video both began
at 2 ms. Different track origins still need separate qualification.

### CC-52 · Random access and continuous scrubbing · 2026-12-28

The native viewer uses the active grant's exact timestamp cache first, then
the verified whole-clip MJPEG packet index if available. An eligible paused
source that cannot fit in the decoded cache can request the temporary index
on its first miss. The existing CPU, storage, recording and export gates
still apply. The current derivative can use a 360p, 540p or 720p box
depending on preview geometry and scratch space. It is disposable.

During indexing, adjacent forward requests reuse a streaming decoder.
The viewer caches the target and up to four previous frames for reversals.
A forward miss outside the next 24 grid positions can reuse a frame already
in the read-ahead queue. A more distant miss beyond the queue, a change
of phase or a backward miss repositions the decoder. Source identity, bounds, budget and the active
proxy owner gate reuse. An idle watcher releases the pipe, child and reader.

Large timeline jumps signal the outgoing native seek generation so the
latest coalesced position can run. The jump threshold is the larger of one
second and 2% of the active span, to allow ordinary pointer motion on long
clips. A paused eligible WebM can seek by cue and retry with decoder history
if the cue fails. Playback, animated canvases and composited scenes retain
their own decoding paths. Cold source authentication, decoder startup,
long keyframe gaps, damaged cues and proxy generation can still delay
a first visit. A fast drag can skip intermediate pointer positions.

#### Linux verification of decoder launches

Used the [existing bidirectional drag](measurements/recording-2026-12-27/README.md#bidirectional-source-scrub)
with separate copies of export11.ccpro (11.367 s H.264, SHA-256
44703b23fd74950cb4cb4b7eb29a6d4d6cb7d8245e5b75cc5beb30bbe51be097).
One fresh process per binary on the i9-11950H, Linux x86-64, CPU UI,
80% CPU and RAM settings, private D-Bus and Xvfb, 1440 × 900. The OS
cache was uncontrolled. Used y=635 for the current ruler because the
older y=650 selected a row. After selecting the media, the command was
`"$xd" mousemove 210 635 mousedown 1; for x in $(seq 220 10 1340) $(seq 1330 -10 340); do "$xd" mousemove "$x" 635; sleep .018; done; "$xd" mouseup 1; sleep .8`.
Used the same strace command as above. The updated binary was built over
655a615 with `cargo build --locked --offline --profile preview -p creator-desktop`
under prod. The existing baseline was the previously recorded container
clock preview binary. Raw counts include the background encoder.

| Desktop binary SHA-256 and gesture | FFmpeg execs before | FFmpeg execs after |
| --- | ---: | ---: |
| c578b2a163c967bf2bd2b7f7fb8f059a4a172399be7917e9a23a0c05d27b704c, first drag | 3 | 24 |
| ca87f9ab59e20c6296433e3cbed59d177058cc5bd23b6bdc6cdc7ff1969a22b1, first drag | 3 | 19 |
| Same updated process after index publication, clicks x=635, 799, 635 at y=635, 0.8 s waits | 19 | 19, 19, 19 |
| Same updated process, repeat drag | 19 | 19 |

Both fresh runs ended at 1.516 s and the input packet hashes were unchanged.
These are single observations with no averaging. They establish process
reuse only. The short fixture cannot establish cold random access at
15:56, per-frame correctness, physical presentation latency or behavior
on Windows or macOS. Indexed WebM fallback remains unqualified.

#### CC-52.05 · Returning to the active seek

The viewer remembers the initial timeline position while a generation is
in flight. Returning to it withdraws the jump signal. If the reader already
stopped for that jump and the signal was withdrawn during teardown, the
paused worker can retry once. A cancelled owner cannot retry.

Repeated the Linux exercise above on the same host, profile, fixture and
settings with preview SHA-256
`26f4a517d170ce788b2a1f729c3db56fdcf07ca7b220ec0fb7b138000c6b12ed`.
One run, cumulative FFmpeg launches 3 to 18 on the first drag, then 18 at
each of the three ruler clicks and 18 after the repeat drag. The viewer
showed a paused picture at 1.516 s after each drag and 4.283 s after the
click sequence. The packet digest was unchanged after exit. This exercise
does not isolate cancellation during teardown or measure display latency.

#### CC-52 / CC-140-sub-1 · Paused scrub and device preference, 2026-12-28

The private disk index begins alongside the first eligible paused decoder.
Its storage allowance now follows free space and duration. Publication still
requires a complete verified derivative. The foreground reader can queue
3–79 pictures depending on the RAM grant and preview size. A 60 Hz window
contains at most 1.317 seconds of media. A ready forward jump can consume
that queue without reopening FFmpeg. The initial implementation used a 1,330 ms no-picture guard. The
progress checks described below supersede it.

Settings → Performance owns the existing per-user mode and resource
limits. Auto and Prefer device can run an independent decoder alongside
software when the CPU and memory grant permits. Linux tries CUDA or VAAPI
with render-node discovery, Windows tries D3D11VA and Apple tries
VideoToolbox. The software path divides its worker allocation between
FFmpeg codec and scaling threads with runtime SIMD dispatch. CPU only
skips hardware startup. MLX remains eligible for analysis on Apple silicon.

The ready queues carry exact timeline ticks. A device frame requires a
real hardware download to NV12 and conversion to RGBA. Software can
deliver immediately. There is no device startup timer. Auto uses observed
first-picture costs to break ties and Prefer device favors a ready device.
Late duplicates are discarded. The reader tracks transfer-inclusive
startup using a moving average. The next cold request compares its arrival
rate with actual startup or an interrupted trial's lower bound. Rapid jumps
can skip unproductive probes. A slower cadence or new profile can retry.
The settings view reports the last direct frame route separately from
scene scoring. The API, raster and thread grant scope observations to
one source. Grants, derivative and telemetry are session-only.

Repeated the 11.367 s exercise above with the same project SHA, i9-11950H,
Linux, RTX A3000 Laptop GPU, Xvfb size, private D-Bus, preview build command,
80% CPU/RAM and Prefer device. Each binary ran in a private directory using
`dbus-run-session -- strace -qq -f -ttt -s 150 -e trace=execve,openat -o "$d/trace" "$binary" --reduced-motion --open "$d/viewer.ccpro"`.
The separate analysis worker was unavailable in this setup. OS cache was
uncontrolled, application cache fresh. Single runs on working tree 655a615,
no averaging. Raw cumulative FFmpeg exec counts including background work

| Binary SHA-256 | Before | After first drag |
| --- | ---: | ---: |
| 26f4a517d170ce788b2a1f729c3db56fdcf07ca7b220ec0fb7b138000c6b12ed | 0 | 15 |
| 1c013ef3149e1968e95159aea771e0008c89aa81f6aef54a07626724fe3229fa (430 ms trial, CPU recovery) | 0 | 17 |
| 171bb37a444336e55599040ecccc0639e3b4476fe505ee7b96d272be655203a8 (850 ms trial, CUDA download confirmed) | 0 | 8 |
| 2ebe5c2f4fa8b41783ba3896e847a36bb2c96ae1553367a0a67f89f91e522f1e (every cold seek raced, 11 device launches) | 0 | 23 |
| 537a3e2c7aa9453f1dccf59ab2b59bb7dabf6d127d133c07dfbb614a1531b160 (adaptive, Prefer device, one device launch) | 0 | 16 |
| Same adaptive binary, Auto, one device launch | 0 | 16 |
| Same adaptive binary, CPU only, zero device launches | 0 | 15 |

The baseline and all three adaptive runs displayed 1.516 s. The three
ruler clicks and repeat drag in Prefer device held at 16, 16, 16, 16.
The corresponding 850 ms and unconditional race runs held at 8 and 23
respectively. The timed trials are historical. The adaptive drag showed
an attempted CUDA launch, without a confirmed hardware presentation.
The trace showed six software decode threads and two filter threads on
this machine. Fewer launches can also reflect slower startup. This does
not establish a speedup or physical latency on a 90-minute recording.

For the final native check the adaptive binary ran from its build
directory with its analysis worker, Prefer device and the same private
11.367 s copy. After selecting the card, adjacent ruler clicks at
(635,635) and (638,635) separated by a 0.53 s shell sleep produced
`CC-140-sub-1 · cuda scrub frame downloaded as NV12 and converted to RGBA`.
The viewer showed 4.316 s and the input packet digest remained unchanged.
This verifies hardware frame use separately from the rapid-drag runs.
No AMD, Apple or Windows hardware was exercised.

Existing preview checks passed under `prod`

- `cargo test --locked --offline --profile preview -p creator-ui --doc cc_052`
- `cargo test --locked --offline --profile preview -p creator-media --doc cc_038`
- `cargo test --locked --offline --profile preview -p creator-media --doc cc_043`
- `cargo test --locked --offline --profile preview -p creator-storage --test cc_035_history`

### CC-33 / CC-51 / CC-81 / CC-82 / CC-84 / CC-85 · Desktop media actions

In the Linux native preview under Xvfb with a private working copy,
a Project card menu opened the shared confirmation. Delete removed the
card and Undo restored it. In the GTK portal, one Import selection of
aurora.png and test.mp4 created both cards and their placements. One
Undo removed both, Redo restored them and the saved copy reopened.
The picker validates in order and rejects the batch on an invalid file.
Typed row uploads advance sequentially within their destination. A range
that runs out before the next file rejects the batch.

Before the gesture update below, a stationary hold highlighted both Video rows.
Moving the second linked picture there kept its sound on Audio. Dropping
onto Audio kept the packet digest unchanged. Undo, redo and reopening
the working copy preserved the observed row assignment. This manual
exercise excludes the other typed row combinations and human acceptance.

### CC-40 / CC-52 / CC-84 / CC-85 · Sound on Video rows

Main Import and direct Video-row placement include sound when the probe
finds an audio stream. On the primary row a linked cut carries picture
and sound. A secondary video or a conflict with separate primary audio
uses an available Audio row, adding one if necessary. The two placements
share source, start, offset and length in the import transaction. They
can be edited independently afterward. An exact existing aligned sound
occurrence is retained. A silent file adds no sound. The existing clip
level control can silence an unwanted soundtrack. No changes are applied
retroactively to stored cuts. To add sound to an earlier picture-only
placement, right-click Audio at its start and select the original via
All files. Account for any source trims when aligning existing edits.

Play starts sound from the current timeline position. Ruler or slider
dragging interrupts playback and releases the sound device. Release
resumes only if playback was running. Clicking Stop or losing focus
cancels automatic resumption. Video bars indicate changes in the picture.
The separate audio waveform indicates peaks.

In a private Linux desktop session under Xvfb, an MP4 with stereo AAC
produced sound through the main Import path. Before the change, using
Upload Video on a row with this same source left Audio empty and opened
no editor playback stream. Placing its sound separately restored stereo.
Afterward one Video-row picker selection of that MP4 and a silent VP8
WebM produced a linked first clip and a picture-only second clip. During
the ruler drag the private PipeWire sink lost both editor links. On release
both reconnected and the output monitor measured a peak of −1.3 dB.
The slider also resumed Play. Placing another instance on Video 2 over
the first produced an aligned Audio 2 occurrence in the saved packet.
Reopening that packet restored both sound rows and the silent WebM.
These checks do not measure physical speaker output or latency.

### CC-43 / CC-44 / CC-52 / CC-54 · Seeking and preparation

The viewer reports file verification by bytes already hashed. It estimates
the remaining time for the current file separately from timeline analysis.
Timeline progress counts unique sources by duration and draws the live
motion and peak summaries while they arrive. The estimate uses the current
source's observed video or PCM rate after startup. It changes when the
codec or workload changes. Verification and analysis remain cancellable.
The separate indexing indicator runs until the temporary seek index
finishes or fails. A complete timeline waveform does not guarantee a
ready proxy.

A Linux VP8 capture had only one marked keyframe across 242.88 seconds.
A cold jump to 03:27.400 finished after the former fixed timeout without
reporting a stall. The paused streaming reader now checks input offset
and decoded picture progress, keeps the eight-second inactivity guard,
and can switch to a newly verified index at the requested tick. The
viewer rechecks up to three recent inactive handles when crossing cuts.
Analysis scheduling leaves the active index alone. Proxy decoding can
use up to four threads inside the spare CPU and memory allocation.
Timeline dragging draws the presented picture and its actual timestamp
without another decoder. The Linux exercise included a drag to 03:52.116
after index publication. No physical latency, 90-minute workload or
GPU versus CPU comparison was measured.

A separate Linux reproduction started playback on the MP4, dragged to
03:56.116 in the mixed project and released over the WebM. The timeline
decoder previously reported a stall before producing a picture. During
startup the viewer now checks the file position on the first staged
sequential input of each playback process. Video decoding uses the
available CPU and memory allowance across its inputs. After the change
the same jump resumed playback. Cold decoding still takes seconds.
Playback continues to use original media even when the paused index
is ready. The playback monitor does not change export input selection.

### CC-81 · Moving between rows

Double-click the same segment and hold the second click to lift it.
Only other rows of the same role receive the white-to-gray overlay at
10% opacity. A single press retains normal same-row movement. The Linux
preview moved a linked picture from Video to Video 2 with its audio still
on Audio. Other role combinations require further qualification.

## CC-43 and CC-52 · Temporary viewer segments

Eligible inspected video uses a private, per-source MP4 cache. A bounded
FFmpeg worker verifies the original digest, then builds 30 fps segments
fitted within 1280 × 720 with keyframes every half second. Auto may reduce
the displayed raster. A closed segment can serve paused seeks before the
last segment is ready. Playback requires the requested span to be ready.
Audio always uses the source. A high-resolution override, unavailable cache,
unsupported input or insufficient resources keeps the existing source path.
Stills and animated WebP retain dedicated handling. The viewer cache never
enters delivery. A 30 fps proxy cannot expose every distinct 60 fps sample.
See the [profile](measurements/scrub-2026-12-28/README.md) and
[UAT checklist](VIEWER_UAT.md).

## CC-52 · Inspect a paused detail and handle missing originals · 2026-12-28

The existing transport, In/Out range, fullscreen, hand tool and recording
indicators remain in place. With a paused picture and the Select tool, open
Focus and click a detail. The viewer doubles the magnification up to 8×
and centers the detail as far as the picture edges allow. Click the percentage
to fit the whole picture. The hand tool still pans. The viewer applies these
gestures to the displayed frame, including composited layers. They return before
the dispatcher edits the project or submits playback. Delivery takes no viewer
transform. CC-92 owns authored camera moves.

The playback worker now retains the original file metadata for each resolved
clip interval, including graphics and audio. It checks the active originals
as cuts start and on the existing periodic check. A staged file or proxy
cannot keep a missing original playing indefinitely. An error stops the
worker and the current generation clears the picture. No new disk checks
run on the pointer path. Inspection adds no saved fields or migration.

### Native observations

Linux x86-64, Iced desktop preview in an isolated 1440 × 900 Xvfb session,
reduced motion, temporary copies of aktiver.mp4 and videogame1.webm.
The previous preview binary SHA-256 was
`850ba1d30c65d95ae3d27efd7e14ed91fccb432c9e211b095cecb511d73c2515`.
The final preview SHA-256 was
`2ff4a9854ea04e7fb4115631a3728dce43dc7dba659cd3e0354324c5287b1eef`.

| Action | Before | After |
| --- | --- | --- |
| Scrub back and forth, pause at 00:19.300, zoom to 156% and open Focus | The status stayed Paused and the panel said In development. | The viewer offered click zoom. Clicking WO-248 centered it at 312%. Fit returned to 100%. The displayed position stayed at 00:19.300. |
| Move the working copy and seek to 00:35.633 | The missing-source message appeared and the picture cleared. | The picture cleared, the missing-source message stayed visible and the viewer asked for reconnection. |
| During playback of the second clip, move its working copy | No earlier two-clip observation recorded. | Playback stopped at 01:08.871 and the missing-source warning replaced the picture. The initial run also said Preparing preview. The final wording removes that conflict. |

After auto-save settled, the project SHA-256 before and after the zoom, Fit
and disconnect sequence was
`a5366be9a82513b605771d3dfe8d3b7d2a124cd8794b697603db83afa317f9fc`.
Native captures are local under `target/cc-52-review/` to keep media out of Git.
The existing `cargo test --locked --offline -p creator-ui --doc cc_052`
check passed, including the generation, range and inspection assertions.
`cargo build --locked --offline --profile preview -p creator-desktop` passed.
Export isolation was checked in the data flow. No pixel comparison of exports
or timing benchmark was performed.

Human UAT and physical display, audio and format qualification remain open
on supported hosts, including timed GIF/APNG, complex composites and proxy
timing. Cancellation teardown timing, long cold and warm 90-minute seeks,
indexed WebM recovery and first correct displayed frame remain unmeasured
in this check. Keep the existing [scrub profile](measurements/scrub-2026-12-28/README.md)
and [UAT checklist](VIEWER_UAT.md) for CC-43 and CC-59. Compare prepared
and cold jumps separately. Backend timings do not establish the one-second
input-to-picture goal.

### CC-52.01 · Timeline playhead correction · 2026-12-28

Previously, pressing the ruler, releasing a click in an empty lane or selecting
a clip could seek to that time. Timeline pointer scrubbing now starts only
on the playhead handle or line. The slider under the viewer, keyboard
navigation and media-card navigation keep their existing behavior.

In the Linux preview on a private Xvfb display with two clips, the playhead
stayed at 00:30.166 through a ruler click, a drag starting elsewhere on the
ruler, an empty-lane click and a clip click. The second clip was selected.
Shift-drag still highlighted a range. Double-click and hold lifted the clip
and Escape cancelled the move. Grabbing the line through a clip then moved
the playhead to 00:43.883. The existing CC-52 doctest and desktop preview
build passed. These observations cover Linux only. No timing benchmark ran.

## Timeline gesture update · 2026-12-28

Use **Select range** in the left timeline toolbar to drag a yellow interval on
one row. The ruler targets all rows. Use **Move clip** to drag a clip body
horizontally or trim its edge. Shift-drag temporarily selects time in Move
clip mode. Hold Alt to bypass snapping. Double-click and hold the second
press in Move clip mode to move between compatible layers. An ordinary
horizontal move keeps its original layer when the pointer strays vertically.
Overlapping followers shift to make room. Use **Overwrite** for a deliberate
replacement. Only grabbing the playhead scrubs the timeline.

### CC-84 · Verified batch ingest and original profiles

The desktop picker and window drops now use the mapped
`probe_imported_media` identity pass. The existing two-worker budget can
overlap the media inspection and hashing. Sampling shares the digest read
and the verified file handle remains available for timing reuse. No new
decoder, accelerator or unconditional worker pool is involved.

The drop collector groups the window's per-path events after 65 ms of quiet.
Each group uses the same staged transaction as the picker. Duplicate or
invalid inputs report filenames together before a project write. Events
farther apart can form distinct groups. A document switch clears pending
paths. Asset hover details report original properties and identify flattened
pictures. Missing alpha mode remains unknown. New v2 records retain stream
profiles independently of permission to read the file.

The existing Linux worker self-check, brand PNG and SVG probes, CC-35,
CC-35 history and CC-36 checks passed. The locked desktop check passed.
These checks cover worker decoding, identity, history and legacy compatibility.
Native multi-drop behavior and new-profile restore still need interactive
verification on each platform. No new tests or timing comparison.

## CC-84 · Portable video input update, 29 December 2026

[The desktop picker](../apps/creator-desktop/src/session.rs) includes uppercase
camera extensions and additional QuickTime, 3GPP, Windows Media, MPEG transport,
broadcast, raw video and legacy movie extensions. All files and drag and drop
use the same content probe. [The shared demuxer list](../crates/creator-probe/src/lib.rs)
applies to source inspection, playback, proxy creation, analysis and timeline
compositing. The worker restricts FFmpeg to the supplied file descriptor. Network
playlists, executable input scripts and references to other files stay excluded.

[Stream inspection](../crates/creator-probe/src/local.rs) uses QuickTime brands
and older movie atoms to distinguish MOV in the ISO media family. It uses the
stream clock when timestamps are provided. For a single elementary video stream
without duration, it can use frame count and stream rate. A missing count can
trigger a bounded frame scan. A nominal rate alone cannot recover variable
frame timings. Missing dimensions, unusable rates, encrypted payloads, absent
decoders and timed-out scans can still prevent import.

The [native runtime inventory](../../tools/ci/stage_runtime.py) records the
compiled FFmpeg readers, decoders and writers for each target. These lists also
include components outside the local import policy. An extension alone cannot
establish support. Existing export profiles remain MP4, MOV and WebM. See the
[portable preview evidence](PORTABLE_RUNTIME_DELIVERY_2026-12-29.md) for
the specific samples exercised.
