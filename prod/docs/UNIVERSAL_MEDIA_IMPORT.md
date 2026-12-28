# Universal media import implementation

2026-12-13 · CC-84 and the connected CC-52 source viewer. Both tickets remain
**Partial**. This records the implemented import expansion and its verification;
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

CC-52 still needs target picking and edited-sequence inspection integration,
plus live display/audio behavior qualification on the supported hosts. This
source-viewer expansion does not complete the edited-sequence viewer.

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
Narration has Start narration, Stop and add, and Discard. Video takes picture only,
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
