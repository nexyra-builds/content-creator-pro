# Desktop delivery implementation — 2026-12-13

This records implementation and remaining work for CC-213, CC-214, CC-216 and
CC-221. It is not human UAT or complete native-platform qualification. The original ticket requirements and numbered function comments
remain authoritative.

## Update for 2026-12-27

CC-213/214/214-sub-1/221. Unchanged compatible SDR H.264 recordings can
retain their video and source cadence in High Quality. The user can force
the requested output cadence. For eligible single-source material the
alternative path streams native YUV through the selected encoder. The
verified output cache retains one result up to the lesser of 32 MiB and
1/32 of the admitted memory budget. It binds to the frozen project, inputs,
settings and device policy. All publication paths recheck originals and
verify staged media. Compositing and other edits still use the shared CPU
renderer. [Measured results and scope](measurements/recording-2026-12-27/README.md).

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
