# Desktop delivery implementation — 2026-12-13

This records implementation and remaining work for CC-213, CC-214, CC-216 and
CC-221. It is not human UAT or complete native-platform qualification. The original ticket requirements and numbered function comments
remain authoritative.

## Update for 2026-12-27

CC-214. With CPU only selected, choosing Maximum Quality (4K) defaults
compression effort to Fast (x264 veryfast) at the existing CRF 16. Choosing
Smallest still requests slow encoding. This can trade file size for speed.
For HD to UHD software upscaling with eight or more available threads,
two decode the source and the encoder takes the remaining budget after
filtering and audio. The x264 route stages compressed AAC separately so
video lookahead can advance while the Trade show filter waits for audio.
This temporary file stays in the export job directory. CUDA processing,
device probes and hardware preset defaults are unchanged by this fix.

CC-213/214/214-sub-1/221. High Quality and Maximum Quality retain compatible
SDR H.264 video at matching dimensions and cadence after checking that every
presentation timestamp occurs once on the requested grid. Missing or irregular
timing, or an oversized packet report, falls back to encoding. Edited audio
is processed independently. For eligible single-source material the
alternative path streams native YUV through the selected encoder. The
verified output cache retains up to eight results totaling at most 256 MiB or
1/32 of the admitted memory budget, whichever is smaller. It binds to the frozen project, inputs,
settings and device policy. All publication paths recheck originals and
verify staged media. Compositing and other edits still use the shared CPU
renderer. [Measured results and scope](measurements/recording-2026-12-27/README.md).

CC-51/64/133/214/214-sub-1/216. The streaming route accepts all preset and
custom output profiles for an eligible single H.264 SDR recording. It fits
the picture inside a changed aspect ratio with black bars, rounds the output
frame count up at a partial final frame and keeps the source audio interval.
Bitrate and estimated target size use the requested rate budget. VP9 and
explicit CRF use software. H.264 and HEVC can use NVENC, AMD AMF or VAAPI,
or VideoToolbox. On eligible machines Auto splits a bounded thread budget
between two Rayon tasks with separate handles checked against the authorized
original. It projects one startup plus the remaining frame cost using sample
progress. Without independent handles or resource headroom the probes run
sequentially. Final decode checks still apply to the selected output.

The desktop can run playback, analysis, capture preview and export together.
Export uses the original frozen revision. A live take can be added only
after finalization. One device worker owns capture and one operation at a
time can replace the project. An export already in progress keeps its
original settings and destination.

CC-118. Trade show can retain the compatible picture while processing the
selected audio before AAC encoding. The shared mixer handles voice cleanup
before gain, ducking and summing. Other audio roles bypass this filter.
It uses the same 48 kHz preset as selected-source playback. Bounded rendered
blocks may differ from a continuous pass near edits or seeks.

## Earlier delivered behavior

The Export panel contains six editable starting presets: Maximum Quality (4K),
High Quality (1080p), Web Optimized, Social Media Optimized, Small File Size and
Custom Configuration. Controls cover even custom dimensions, UHD/1440p/1080p/
720p, aspect ratio, rational FPS, container, video codec, quality/bitrate/target
size, compression effort, audio codec, sample rate, bitrate, mono/stereo and
Opus complexity. Incompatible choices fail preflight. Opus output uses its
48 kHz decoded clock. Target-size calculations include fixed-rate PCM where
selected and reject content-dependent ALAC; size remains an estimate.

Quality-mode size and pre-render duration estimates remain unknown where no
measurement supports them. During video rendering, actual completed frames
and elapsed time supply an estimate for the remaining video work. Audio and
verification follow; the estimate does not claim to cover those later phases.
Higher output frame rates repeat original frames rather than inventing motion.
Upscaling is explicitly described as adding no source detail.

An authored sequence is preferred. A project with no authored sequence can
export its explicitly selected source, including its audio tracks. Static
images are decoded from their original bytes once, composed over the selected
solid background with preserved aspect, and held for the selected duration.
The image route currently rejects authored graphics/crop/framing it cannot
reproduce. Export never modifies the authored project to create this fallback. Video
occurrences use the source stream's native clock; image holds use an export-only
millisecond clock, preserving fractional hold durations.

MP4 supports H.264/HEVC with AAC. MOV supports H.264/HEVC with AAC, PCM16,
PCM24 or ALAC. WebM supports VP9 with Opus or Vorbis. Audio can be disabled.
The video-only intermediate uses the destination container so MP4/MOV
timestamps retain their native precision through final audio muxing. Strict
output validation reports actual and requested dimensions, codec, frame rate
and frame count when they differ.
All routes require the actual local FFmpeg encoders. Linux development tools
can use `/usr/bin`; Windows/macOS require compatible tools beside the app.
GPU detection does not establish a qualified encoder: the current implementation
uses CPU delivery and respects the Performance CPU/RAM budget. NVIDIA, AMD and
Apple hardware codec routes remain assigned to the accelerator subtickets.

Timed video uses the existing shared scene compiler, original-source compositor
and exact rational timestamp mapping. Audio uses the shared mixer for gains,
mute, fades, narration/music ducking and linked peak protection. Independent
originals receive explicit read-only grants.
Companion audio resolves its own trimmed occurrence and unit-speed source map;
audio chunks split at source-map boundaries instead of borrowing the primary
original's offset. Unsupported speed curves remain explicit failures.
Work runs on a blocking executor; FFmpeg processes own encoding/decoding.
Queues, output progress and image/audio
buffers are bounded; cancellation stops the active encoding/validation work.
No new recurring idle timer was introduced.

### Delivery latency work

An explicit `DeliveryReuse` lease binds the project, revision, job and frozen
digest. It enables up to 16 decoded original RGBA frames per bounded batch;
available RAM can reduce that window. The decoder hashes the original before
each newly decoded batch and checks descriptor identity for every request.
The lease rehashes registered originals after rendering, and the supervisor
retains its final source verification before publication. Ordinary delivery
callers keep their existing per-request verification behavior.

Batch entries are raw source frames indexed by native presentation timestamps.
Repeated output timestamps can reuse a source frame; lower output frame rates
can skip unused entries. Authored composition still evaluates every requested
output timestamp. A source/occurrence/map/context change, invalid lease,
changed file, failed decoder or reduced reservation retires incompatible work.
This path does not substitute preview quality for delivery quality.

Matching-size RGBA output writes the held compositor buffer directly to the
encoder. Resizing borrows the source buffer and allocates only its destination.
Offline audio decodes up to one second at a time, bounded by PCM memory and
exact clip, audio-lane and source-map boundaries. This amortizes decoding and
hashing while retaining cancellation and the shared audio evaluation.

The supervisor verifies authorized source digests, freezes the complete
canonical authored snapshot and output profile, preserves the session workspace
for the whole job, and rechecks original bytes before publication. Output cannot
replace the project document, working store, private workspace or imported
originals. Staging resides on the destination volume. Existing destinations
are bound to their initial digest and rechecked under a writer lock.

Publication requires independent codec/dimension/rate/frame-count/duration
checks, strict full video/audio decoding, and streamed decoded audio timestamp
and sample-coverage checks. Audio permits only container-clock rounding and
bounded codec priming/padding. Cancellation or failure before the atomic commit
preserves the previous destination. Successful outputs provide Play and Open
folder actions. A compact inspection record is retained under the output
directory's `.ccpro-export-inspections` folder.

## Files and ownership

| Owner | Relevant implementation |
| --- | --- |
| CC-213 | `crates/creator-delivery/src/cc_213.rs`, `apps/creator-desktop/src/export.rs`, `apps/creator-desktop/src/ui/export_page.rs` |
| CC-214 | `crates/creator-delivery/src/cc_214.rs`, desktop export controller and panel |
| CC-216 | `crates/creator-delivery/src/cc_216.rs`, `cc_214.rs` codec validation and actual encoder inventory |
| CC-221 | `crates/creator-delivery/src/cc_221.rs`, desktop frozen-job/source/destination supervisor |
| Existing CC-38/CC-41 connection | `crates/creator-media/src/cc_038.rs`: explicit companion audio grants and content-based demux whitelist |

## Remaining implementation and qualification

All four delivery tickets remain **Partially implemented**. A successful build
does not satisfy their complete checklists.

- Export control drafts, compression/quality options and presets are session
  state. They are not yet a versioned packet payload. Existing persisted
  `ProjectIntent.delivery` is a different authored contract. Switching projects
  or restoring versions must not be described as restoring these new controls.
- Independent saved destination variants, source-size presets, exact conversion
  preview, destination-specific safe-area/caption checks and guidance remain.
- Enabled project effects, custom ducking intent, caption burn-in, unsupported
  background/framing effects, rotated originals and unresolved dependencies
  reject explicitly. High-bit-depth/alpha video, interpolation and unsupported
  multi-layer source composition need their existing mapped renderer work.
- CPU encoder availability is checked at runtime; native Windows/macOS player
  acceptance, 4K60 sustained delivery, preview/export comparison and end-to-end
  audio synchronization qualification have not been established by these edits.
- Publication checks decoded frames and audio coverage, but complete per-frame
  PTS/color/caption audits and the ticket's injected disk-failure/native atomic
  replacement scenarios remain unqualified.
- Native FFmpeg work is process-isolated; Rust scene composition executes on
  the desktop's blocking executor. A complete dedicated render-worker process
  route remains part of the owning architecture work.

## Verification

- `python3 tools/jira_index.py check`: passed; 343 physical files, 109 archive
  members, 452 records and 293 tickets remain covered.
- `cargo check --locked --offline -p creator-desktop`: passed after mapped
  estimator/preflight and strict decoded-audio validation were implemented,
  with zero errors and zero warnings.
- After the explicit delivery batch changes, the same desktop check passed.
  Existing `cargo test --locked --offline -p creator-media --doc cc_038` passed
  one existing case, and `cargo test --locked --offline -p creator-media --doc
  cc_041` passed two existing cases. These are regression checks, not an isolated
  export benchmark or proof of the new opt-in batch route's end-to-end output.
- Final `cargo build --locked --offline --workspace --profile preview` passed
  with zero errors and warnings, including the last display-name guard. The
  parent integration record retains directly relevant existing checks. No tests,
  test cases or application benchmark harnesses were written.
- An actual Linux native workflow imported the existing `docs/media/hd.mp4`,
  saved a `.ccpro` packet, closed/reopened it with its media name preserved,
  completed analysis, and exported through the real panel and destination
  chooser. Published output has 540 H.264 frames at exact 60/1 FPS, 1920×1080,
  9.000 seconds, and stereo AAC at 48 kHz for 9.000 seconds. Internal full A/V
  validation and audio-coverage checks passed before atomic publication; an
  additional direct strict FFmpeg decode exited 0 with empty diagnostics.
  The [workflow record](measurements/export-workflow-2026-12-13/README.md) retains
  binary/source identities, commands, settings, source/output hashes, raw traces,
  screenshots and output inspection. This is not human UAT or all-platform
  qualification.

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| Native 9-second 1080p60 export: destination confirmation → atomic publication | Matching successful baseline unavailable | 23.071 s, one instrumented shared-host observation | Not established |

The observation includes full independent output validation, strace overhead
and concurrent existing workspace checks. OS file caches were warm; the app's
batch cache was fresh. Trace evidence records 34 video decode batches and 9
audio chunks for the 540-frame export. No comparable export speedup, real-time
4K, GPU codec performance or physical input-to-present latency is claimed.

## Official API references

The command routes and container/codec constraints use the official
[FFmpeg command documentation](https://ffmpeg.org/ffmpeg.html),
[codec documentation](https://ffmpeg.org/ffmpeg-codecs.html),
[container/muxer documentation](https://ffmpeg.org/ffmpeg-formats.html), and
[FFprobe documentation](https://ffmpeg.org/ffprobe.html), and
[fd protocol documentation](https://ffmpeg.org/ffmpeg-protocols.html#fd). Capabilities still
depend on the exact installed build; documentation alone is not qualification.

### Finalizing the export · 2026-12-27

CC-213/214/221. CPU, GPU, Apple and cached outputs enter the same
**Writing file to disk** panel. Encoding streams to a private file on the
target volume. The panel shows seven stages, with a live decoded-frame
counter on fresh playback checks. The bar measures stage and frame
completion. It cannot estimate the drive's remaining physical writes.

Writeback uses a writable handle, including on Windows. It overlaps the
staged digest and original rechecks within the available worker budget.
Multiple independent large originals can share up to three bounded Rayon
workers. Final verification populates eligible cache entries in the same
read. Memory limits and digest checks still apply. The initial single-source
cache key excludes only the transient project ID at revision zero. Job
ownership, the saved canonical revision and grants retain the full ID.

For H.264 MP4 at 1920 by 1080 or larger with 600 to 250,000 frames, six
available threads or more and acceleration permitted, a bounded packet
scan checks a complete uniform presentation grid. An eligible sync sample
near the middle splits playback validation between CPU and NVDEC on Windows
or Linux, or CPU and VideoToolbox on Apple silicon. Separate handles read
the same staged file. Both frame counts must match the split. Cancellation
stops outstanding child processes. An unsupported split or decoder failure
returns to the full software check. Independent audio coverage is checked
across the whole output. Other profiles use the common software verification
and concurrent writeback. The encoder routes are unchanged. Apple MLX
processing and VideoToolbox media decoding are separate operations.

A successful verification still precedes atomic publication. The app
does not concatenate independently encoded fragments or hold uncompressed
UHD batches. See the [Linux measurements](measurements/recording-2026-12-27/README.md).

## Authored sequence delivery on December 27

CC-213, CC-214, CC-214-sub-1 and CC-221. The splice graph previously
always requested a software encoder and sent only start and finish events.
It now reports FFmpeg frame counts and actual encoder progress. For H.264
and HEVC the edited sequence can try NVENC on Linux and Windows x64, AMD
VAAPI on AMD render nodes, AMF on Windows x64 or hardware-only VideoToolbox
on Apple silicon. CPU preference, Advanced CRF and VP9 use software.
Failed hardware attempts retain verified originals and retry with a fresh
output, ending with at most one software attempt. The existing single-source
CUDA and MLX encoder path is unchanged. Native AMD and Apple behavior and
device-loss recovery still need qualification.

Edits and audio mixing use the frozen CPU graph. If the largest native
canvas matches the requested aspect and is smaller than the output, with
no larger overlays and matching video aspects, the NVIDIA path tries a
single upload followed by CUDA Lanczos scaling into NVENC. Other sizes
use output-resolution composition. Unsupported CUDA scaling can retry
NVENC with host scaling. No preview proxy is exported.

An idle authored sequence can start preparing after 700 ms in the Export
panel. The editor cancels obsolete jobs and transfers matching work to the
confirmed export. The temporary storage cost includes staged originals and
one encoded output. This is whole-output reuse. Arbitrary H.264 cuts,
overlays and continuous audio cannot generally be appended as independent
file bytes. The application binds preparation to the frozen document,
profile, options, quality policy and device mode. Pending work uses a
single-result channel. Completed files can move into the destination's
staging directory on the same volume or stream in 1 MiB blocks across
volumes. The source recheck, independent playback record keyed by output
bytes and delivery contract, final digest, cancellation and guarded
replacement still apply. Only the confirmed operation publishes a user
destination. Preparation time counts toward overall processing time.

### CC-213.04 · Readings in the export panel

After choosing the destination, the native editor samples process counters
and compatible device counters on a blocking worker about every 800 ms.
The encoder never waits for a sample. A bounded channel drops stale readings
under pressure. Stopping the job disconnects the sampler. The job identifier
prevents late updates from changing another export.

The compact strip shows logical core equivalents and summed resident bytes
for the editor, children and grandchildren. Shared pages may count more than
once. This includes other active editor work. GPU total is device-wide usage
when a single matching NVIDIA, AMD or Apple adapter reports it. It cannot
isolate MLX work or measure occupancy of the dedicated video engine.
Unmatched, unavailable and ambiguous readings show a dash. Hovering the
strip shows the requested policy, processing route and active check.
The progress bar switches from video progress to the seven file stages.
During idle preparation only a short preparation message is shown.

### CC-85 / CC-119 / CC-214 · Shared layered picture

Scrub selects the highest occupied video row. Playback, Combine and
delivery resolve its visible intervals with a sorted boundary sweep before
opening decoders. A covered video keeps its linked audio. Graphics composite
in track order above video. Combine selects by stable row ID and trims
only checked lanes in the requested range. A mixed selection uses the
largest selected moving picture dimensions, project frame rate, H.264 and
stereo AAC. The project keeps the exact cut length even if the last encoded
frame ends later. Sound alone uses the float WAV path. An MP4 is opaque
including picture gaps inside the selected mix. Unchecked rows stay editable.
