# Desktop recording and device defaults · 2026-12-27

## Latest recording, timeline and export observations

CC-32/33/36/50/51/63/64/67–73/75/78/118/133/193. These later runs supersede the earlier multi-file take description below. In a private Linux session the [virtual headset](plugafter10.png) replaced [the former selection](plugbefore10.png) in setup. The [speaker test](speaker10.png) routed both channels to HeadsetOut. Recording used HeadsetMic. The application follows changed routes during setup, leaving an active take alone. The [Wayland display](waycheck9.png) run included [pause and resume](waypause9.png). A 32.802272 s active interval produced a [32.833 s 1080p30 take](verified9.png) from a 4K virtual GNOME display. X11 window capture worked. Wayland window selection was offered but not separately verified. Auto selected CPU for this scene analysis. Native Windows/macOS behavior, physical headset jacks, real hair edges and dark-room quality still need qualification.

On a private copy of a blank revision-zero Desktop project, [opening recording](empty12guard.png) and [previewing](preview12.png) preserved the file. The [live preview](active12.png) remained visible. After [stopping](stopped12.png), revision 1 included exactly one 1,000,613-byte MP4 with the PiP baked in. Auto-save, Save, Save As and opening a relocated copy retained its SHA-256. Raw tracks stayed in private take storage. The original Desktop packet was left alone. One earlier Xvfb run shared the desktop session bus and may have exposed a file chooser. Subsequent runs used a separate D-Bus session.

CC-40/52. In the editor, a ruler seek reached [8.200 s](seek14.png) and reverse dragging reached [1.833 s](back14.png). These are position checks. No physical input-to-display latency was measured.

### CC-11/213/214/214-sub-1/221 performance record

Ubuntu 26.04 x86-64. Intel i9-11950H, 16 logical threads, about 125 GiB RAM, NVIDIA RTX A3000 Laptop, driver 595.112.07. Local uncommitted builds based on a6c38f8eb434a83b7391dbab6aec36967b328480. Build IDs below are SHA-256 of the executable. Ran `cargo build --locked --workspace --profile preview` under prod. The first build adding the local audio dependency used --offline to update Cargo.lock. All final builds were locked. The editor ran under Xvfb at 1440 × 900. High Quality HD MP4, quality 16, 48 kHz stereo AAC, 256 kb/s requested, Prefer device with CPU and memory settings at 80%. Encoder tests used local virtual captures with PiP and synthetic audio. No AI export processing.

* A, export11.ccpro, revision file SHA-256 44703b23fd74950cb4cb4b7eb29a6d4d6cb7d8245e5b75cc5beb30bbe51be097, source fb57fbac8eb3f2b890ff9ec81bd94c32384dff725214c6000a2b52559e031828. 11.366667 s, 1080p30, conversion to 682 frames at 1080p60 BT.709.
* B, empty12.ccpro, SHA-256 5fdcfb0d5f5f68a322528c39e86f8dae51729c754e50a3414a436c831878a23f, source 59215f4ba80165e877926d9d3ff629c377f712238e770863459641265a983edc. Matching cadence, 9.966667 s, 299 frames, BT.709 1080p30 and 469 AAC packets.
* C, trade17.ccpro, SHA-256 9f4b46132cb45eb55e9e0169427705fb7cfa85fe6652e9a3cff86c01c9886b53, contains B's original MP4 with Trade show enabled. Same video and audio durations.

| Build | Desktop SHA-256 | Media runtime |
|---|---|---|
| 13 | 35c6cc13b17afbeeeb1e485f267a4a6f58ff5449555fb4a6651b9e9cd3d0cd41 | Linux development /usr/bin FFmpeg 8.0.1-3ubuntu2+esm5 |
| 14 | 1fe34928a25c1b7876e6990dd2e7a02f5b1a3e5dc8c88c20cfcf869c6a0a9419 | Same |
| 15 | 2a81bd1ab1a620842de9033c933fe5e05e1275ed7d937b09a4e31864401705c7 | Development and staged FFmpeg n8.1.3-1018-g945159fc5b |
| 16 | 17ebba550d2a26e48192f2bc1a36c7e0daab50be608e651662ffdffc6cb8dcdb | Development |
| 17 | b596ae7198d9e7dc23a5fea7868b284e35d1ab36c69a07f96b784f60a3849ee5 | Staged |
| 19 | b61e73a482d28dcc36753d7c61a932fae12be7618d49e519dc0bed7d6a459816 | Staged |
| 23 | 278b348f1085a7a393939182b243bc8c467e4d650cea4cb38ecd79015c27c5e9 | Staged, shared timeline mix |

Elapsed wall time from confirming the GTK destination to first observed nonempty published file including staging, verification and dialog handoff. Poll interval about 20 ms. Excludes app launch, opening the project, selecting the preset and typing the destination. One observation per row. OS cache uncontrolled in ordinary runs. Only the explicit cache hit reused a prior encoded result.

| Project | Build, route | Start (Unix s) | End (Unix s) | Elapsed s |
|---|---|---:|---:|---:|
| A | 13 CPU compositor |1798370660.793854990|1798370717.231831662|56.437977|
| A | 14 NVENC |1798371339.435685076|1798371352.614142439|13.178457|
| A | 14 same process cache hit |1798371404.348776079|1798371406.239691346|1.890915|
| A | 15 [NVENC](result15.png) |1798371482.251758221|1798371488.131203087|5.879445|
| A | 15 [staged NVENC](bundled15.png) |1798371528.136591177|1798371533.539305883|5.402715|
| B | 16 [original streams](native16result.png) |1798371708.648595304|1798371710.364499758|1.715904|
| B | 16 coldA |1798372072.452295288|1798372074.097803278|1.645508|
| B | 16 coldB |1798372104.345341000|1798372106.011423335|1.666082|
| B | 16 [coldC](coldCresult.png) |1798372122.375905994|1798372124.103552510|1.727647|
| B | 19 fresh19 |1798372504.994042631|1798372506.237086405|1.243044|
| B | 19 fresh20 |1798372523.950883891|1798372525.258988018|1.308104|
| B | 19 fresh21 |1798372538.201700026|1798372539.489783568|1.288084|
| C | 17 clean18 |1798372350.133161895|1798372353.122673059|2.989511|
| C | 19 clean22 |1798372552.447221197|1798372555.472338693|3.025117|
| C | 23 clean23 |1798372892.688236274|1798372895.741428095|3.053192|
| B | 23 fresh24 |1798372908.712707891|1798372910.113584044|1.400876|

A took 55.39% less time between builds 14 and 15 and 89.58% less between builds 13 and 15 using the same development tools. Reduction is (original − updated) / original × 100. The cache hit and initial NVENC result on build 14 share SHA-256 fc2d7ba6553d9783da0cdd9dae330ce2d30ed46aa813dd8022d16d175be16ca9.

Cold runs used a fresh process and private empty HOME, TMPDIR and XDG directories per output, retaining only performance and accessibility settings. Each had a separate copy of the packet and a new destination. Linux mincore reported 0/258 resident pages before opening the packet. Immediately before confirming export it reported 0/258 packet pages and 0/245 extracted media pages in each run. OS executable and library caches, filesystem metadata, drive caches and driver state were not flushed. No global cache changes. A fresh process eliminates the editor's in-memory export result.

B's three-run median for builds 16 and 19 was 1.666082 s in development and 1.288084 s staged, equivalent to 10.03 and 7.75 s per minute on this short fixture. B's first and three subsequent development outputs were byte identical (d63f23bf9d0f9969a7ee4c695fa979c21d38c0a3d539ff2f7c8da7b6b5014b4c). All three build 19 staged outputs matched one another (3a40d043faafe5b116db567bd31b1d2de54321d85524c36cd0bc53a4f29d0b65). Muxer tags differed across runtimes. Both delivered video e021e9ce5aff8725e1d29632d8521919b578c3174e078052e4988904420f7f6b and audio b0244b6191031b30a20820ba5555d5c03f9a53a0c4691c0a18d59129b751b875. Neither A's frame conversion nor C's audio processing met 15 s per minute. The user's 3,318-frame source was unavailable. These ratios do not predict arbitrary projects.

### CC-30/32/33/38/41/52/118/214 Trade show

The [timeline control and playback](trade17played.png) were exercised on B, followed by [Undo](trade17undo.png), [Redo and Save](trade17redo.png) and [fresh reopen](trade17reopen.png). Auto-save changed the copy before explicit Save. C's filtered exports matched each other (a8c77fce051c7401f546d042536257def72c00943d1e62d462863b2683d8c9e0). The encoded picture matched B, with audio 25fa4dd5fc5f3cab9184fe1848a0f9cd0d33275a68667e944c0bb917f237b837. No human speech, crowded venue, isolated music stem, quality, delay measurement or subjective listening comparison was available. Full wet mix means no dry signal is added back. It does not guarantee removal of overlapping voices or every sound. The CPU mixer processes only matching voice lanes before gain and summation. Multi-lane behavior and cross-block continuity with this preset still need native qualification.

CC-07/39/41. Build 23 carries Trade show on the shared timeline mix, outside the encoder settings. Playback and delivery consume the saved edit. The earlier capture preset in Devices is labeled Noisy room. The desktop uses the full authored video sequence when present. An unsequenced source can still be exported with its own saved treatment. Selecting a file cannot silently replace an existing audio or graphics timeline without video. Build 23 repeated B and C once each with the same cold procedure and target/payload23. Each output was byte-identical to its respective build 19 result. These were separate reopen and export runs, not cache hits.

Existing checks passed under prod before the final shared mix wiring. After the wiring the locked workspace build, staging, staged self-check, and the two fresh exports above passed. No new automated tests or human UAT.

```sh
set -e; (target/preview/creator-desktop --self-check && cargo test --locked --profile preview -p creator-capture-api && cargo test --locked --profile preview -p creator-storage --test cc_036 && cargo test --locked --profile preview -p creator-storage --doc cc_032) && cargo test --locked --profile preview -p creator-media --doc cc_041 && cargo test --locked --profile preview -p creator-media --doc cc_038 && cargo test --locked --profile preview -p creator-ui --doc cc_052
target/payload23/creator-desktop --self-check
```

### Recorded commands

Isolated harness from the repository root. These are recorded shell invocations on the private development fixtures. D-Bus, display number, local directories and window coordinates are session specific. No tests were added. In the older ordinary runs the desktop launched using the same isolated display, config and PipeWire, with the working HOME reused. Each build used the corresponding executable directory and input listed above. For B and C, a new app directory was used for each cold run. The invocation below shows fresh19. Build 16 used target/preview. Build 17 used target/payload17. C substituted trade17.ccpro. The control was checked at (1178,606) before saving C. ColdB needed an additional click on the asset and Export before a destination chooser opened. Selection retries preceded the timed interval.

```bash
python3 tools/ci/stage_runtime.py --binaries prod/target/preview --output prod/target/payload19 --cache prod/target/media-cache --version 0.3.0.0 --source-sha "$(git rev-parse HEAD)" --target x86_64-unknown-linux-gnu

d=/home/linux/Desktop/nexyra/content-creator-pro/prod/target/rec-native-O02w; base=/tmp/ccpro-gui-review.4YuD46; export LD_LIBRARY_PATH="$base/extracted/usr/lib/x86_64-linux-gnu" XDG_SESSION_TYPE=x11 XDG_RUNTIME_DIR="$d/runtime" XDG_CONFIG_HOME="$d/config" XDG_CACHE_HOME="$d/cache" XDG_DATA_HOME="$d/data" XDG_STATE_HOME="$d/state" HOME="$d" PIPEWIRE_RUNTIME_DIR="$d/runtime" GDK_BACKEND=x11; unset WAYLAND_DISPLAY WAYLAND_SOCKET; xd="$base/extracted/usr/bin/xdotool"; if [ -s "$d/display" ]; then export DISPLAY=":$(cat "$d/display")"; fi; test "$DISPLAY" = :2 || exit; "$xd" search --name '^Content Creator Pro by Nexyra$' && exit; p="$d/fresh19"; mkdir -m700 "$p" || exit; export HOME="$p" XDG_CONFIG_HOME="$p/config" XDG_CACHE_HOME="$p/cache" XDG_DATA_HOME="$p/data" XDG_STATE_HOME="$p/state" TMPDIR="$p/tmp"; folder=config/nexyra/content-creator-pro; mkdir -p "$p/$folder" "$p/cache" "$p/tmp"; cp "$d/$folder/"{performance,accessibility}.json "$p/$folder/"; cp --reflink=never "$d/empty12.ccpro" "$p/empty12.ccpro"; sha256sum "$p/empty12.ccpro"; set -- "$p/empty12.ccpro"; python3 - "$@" <<'PY'
import os,sys,ctypes as c,mmap
for path in sys.argv[1:]:
 with open(path,'rb') as f:
  os.fsync(f.fileno())
  os.posix_fadvise(f.fileno(),0,0,os.POSIX_FADV_DONTNEED)
  m=mmap.mmap(f.fileno(),0,access=mmap.ACCESS_COPY)
  v=(c.c_ubyte*((len(m)+4095)//4096))()
  rc=c.CDLL(None).mincore(c.byref(c.c_char.from_buffer(m)),c.c_size_t(len(m)),v)
  print(os.path.basename(path),rc,sum(v),'resident pages of',len(v))
  m.close()
PY
export XDG_CURRENT_DESKTOP=Test GTK_USE_PORTAL=0; mkdir -p "$p/config/xdg-desktop-portal"; printf '[preferred]\ndefault=gtk\n' >"$p/config/xdg-desktop-portal/portals.conf";  dbus-run-session -- prod/target/payload19/creator-desktop "$p/empty12.ccpro" >"$p/updated14.log" 2>&1

# In another shell
d=/home/linux/Desktop/nexyra/content-creator-pro/prod/target/rec-native-O02w; base=/tmp/ccpro-gui-review.4YuD46; export LD_LIBRARY_PATH="$base/extracted/usr/lib/x86_64-linux-gnu" XDG_SESSION_TYPE=x11 XDG_RUNTIME_DIR="$d/runtime" XDG_CONFIG_HOME="$d/config" XDG_CACHE_HOME="$d/cache" XDG_DATA_HOME="$d/data" XDG_STATE_HOME="$d/state" HOME="$d" PIPEWIRE_RUNTIME_DIR="$d/runtime" GDK_BACKEND=x11; unset WAYLAND_DISPLAY WAYLAND_SOCKET; xd="$base/extracted/usr/bin/xdotool"; if [ -s "$d/display" ]; then export DISPLAY=":$(cat "$d/display")"; fi; test "$DISPLAY" = :2 || exit; win=$("$xd" search --name '^Content Creator Pro by Nexyra$' |head -1); "$xd" windowfocus "$win" windowsize "$win" 1440 900; "$xd" mousemove 152 273 click 1 sleep 3 mousemove 1351 88 click 1 sleep .5 mousemove 1384 486 click --repeat 18 --delay 30 5 sleep .5 mousemove 1197 543 click 1; sleep 1
d=/home/linux/Desktop/nexyra/content-creator-pro/prod/target/rec-native-O02w; base=/tmp/ccpro-gui-review.4YuD46; export LD_LIBRARY_PATH="$base/extracted/usr/lib/x86_64-linux-gnu" XDG_SESSION_TYPE=x11 XDG_RUNTIME_DIR="$d/runtime" XDG_CONFIG_HOME="$d/config" XDG_CACHE_HOME="$d/cache" XDG_DATA_HOME="$d/data" XDG_STATE_HOME="$d/state" HOME="$d" PIPEWIRE_RUNTIME_DIR="$d/runtime" GDK_BACKEND=x11; unset WAYLAND_DISPLAY WAYLAND_SOCKET; xd="$base/extracted/usr/bin/xdotool"; if [ -s "$d/display" ]; then export DISPLAY=":$(cat "$d/display")"; fi; test "$DISPLAY" = :2 || exit; "$xd" search --name "^Export video$" windowfocus key ctrl+a || exit; "$xd" type --delay 2 "$d/fresh19.mp4"; sleep .4; set -- "$d/fresh19/empty12.ccpro" "$d/fresh19"/config/nexyra/content-creator-pro/project-workspaces/*/ccp-assets-*/media/*; python3 - "$@" <<'PY'
import os,sys,ctypes as c,mmap
for path in sys.argv[1:]:
 with open(path,'rb') as f:
  os.fsync(f.fileno())
  os.posix_fadvise(f.fileno(),0,0,os.POSIX_FADV_DONTNEED)
  m=mmap.mmap(f.fileno(),0,access=mmap.ACCESS_COPY)
  v=(c.c_ubyte*((len(m)+4095)//4096))()
  rc=c.CDLL(None).mincore(c.byref(c.c_char.from_buffer(m)),c.c_size_t(len(m)),v)
  print(os.path.basename(path),rc,sum(v),'resident pages of',len(v))
  m.close()
PY
date +%s.%N; "$xd" key Return; for i in {1..1200}; do if test -s "$d/fresh19.mp4";then date +%s.%N;break;fi;sleep .02; done; ffprobe -v error -show_entries stream=codec_name,color_space,width,height,sample_rate,channels,duration,bit_rate,nb_frames,r_frame_rate -of csv "$d/fresh19.mp4"; sha256sum "$d/fresh19.mp4" "$d/native16.mp4"
ffmpeg -v error -i "$d/fresh19.mp4" -map 0 -c copy -f streamhash -hash sha256 -

# Original timing command for ordinary runs with the destination chooser open
d=/home/linux/Desktop/nexyra/content-creator-pro/prod/target/rec-native-O02w; base=/tmp/ccpro-gui-review.4YuD46; export LD_LIBRARY_PATH="$base/extracted/usr/lib/x86_64-linux-gnu" XDG_SESSION_TYPE=x11 XDG_RUNTIME_DIR="$d/runtime" XDG_CONFIG_HOME="$d/config" XDG_CACHE_HOME="$d/cache" XDG_DATA_HOME="$d/data" XDG_STATE_HOME="$d/state" HOME="$d" PIPEWIRE_RUNTIME_DIR="$d/runtime" GDK_BACKEND=x11; unset WAYLAND_DISPLAY WAYLAND_SOCKET; xd="$base/extracted/usr/bin/xdotool"; if [ -s "$d/display" ]; then export DISPLAY=":$(cat "$d/display")"; fi; test "$DISPLAY" = :2 || exit; "$xd" search --name "^Export video$" windowfocus key ctrl+a || exit; "$xd" type --delay 2 "$d/baseline13.mp4"; sleep .4; date +%s.%N; "$xd" key Return; for i in {1..6000}; do if test -s "$d/baseline13.mp4";then date +%s.%N;break;fi;sleep .02; done; ffprobe -v error -show_entries stream=codec_name,color_space,width,height,sample_rate,channels,duration,bit_rate,nb_frames,r_frame_rate -of csv "$d/baseline13.mp4"
```

The staged Linux build checked 78 files, the bundled encoders and required audio filters. The local GStreamer setup lacked x264enc and nvh264enc, so there is no comparative speed claim. Rayon schedules independent verification jobs within the budget. Child process thread limits constrain OpenMP runtimes where present. No separate OpenMP kernel was benchmarked.

## Historical development runs before these changes

Working tree based on `a6c38f8`, Linux x86-64, Cargo preview profile. The desktop ran inside a private 1440 × 900 Xvfb display with isolated HOME, settings and PipeWire. The screen source was an 800 × 500 X11 message window, the camera a moving synthetic ball (320 × 240), and the audio a test tone routed through DemoOutput and VirtualMic. No personal screen, physical microphone, webcam or external service was used. All checks below are local development observations.

## Access and global configuration

* CC-51/63/64/75. The [Record prompt](record-pin.png) showed a fresh PIN. Escape left all inputs blocked. In [Security](security-batch.png) two switch changes stayed pending until Apply access rights opened [one prompt](pin-final.png). Canceled and reapplied. The old code failed and the fresh code [approved screen and webcam together](batch-allowed.png). Clicking Record twice opened [setup without a prompt](record-no-prompt.png) and left both audio inputs blocked. Blocking both approved inputs in one batch during a live camera test disconnected the PipeWire link and stopped the worker after confirmation. Record then opened [Security](security-final.png). PIN screenshots are from an expired virtual session.
* CC-64/118. [Mic waveform](mictest.png) and [listen-back](listen.png) ran with synthetic input. The speaker test linked both playback channels to the virtual output. The control level is test volume. It leaves system volume alone.
* CC-78/193. [Live Aurora preview](aurora.png) exercised local segmentation on synthetic frames. The test has no human subject and gives no evidence about face or hair edges. That earlier capture predates the system-default speaker entry and the revised Stop test button.
* Saved Trade show, VirtualMic and a custom background. Quit, relaunched and confirmed [saved settings](devices-final.png) without access. Approved again, enabled the mic and camera and recorded in a fresh project. The [take log](tuned-timing.jsonl) records the 95% processed blend, low cut, limiter and Image option. This percentage is a mix control, not a measured noise reduction. The take contained 80 video frames at 30 fps plus AAC. The original mic remained in a separate FLAC. Save and reopen of a copy after moving the source folder preserved [all six hashes](brand-before) including the background [on extraction](brand-after).

## Fitted backgrounds

CC-78/193. The ten supplied scenes are 1600 × 900 RGB JPEGs with 160 × 90 RGBA thumbnails in `crates/creator-studio/assets/scenes/`. The images were center-cropped and resampled with Lanczos3 at JPEG quality 94. No generative redraw was used. Some supplied material is intentionally defocused and the garden scene contains visible stock markings. Distribution rights have not been verified.

The test camera provided 320 × 240 frames. With the [gallery open](gallery-live.png), switched from Earthrise to [Executive](gallery-executive.png) during live preview. A 4:3 frame uses the middle 1200 × 900 of a 1600 × 900 scene, then resizes to 320 × 240. The [recording preview](scene-preflight.png) and [reopened playback](scene-replay.png) show the same office in the lower-right corner. The five file digests [before](scene-before) and [after](scene-after) moving the source directory and opening a copy match. The packet's background.jpg also matched executive.jpg byte-for-byte. This [take](scene-timing.jsonl) intentionally had both audio inputs disabled. After restart the [webcam test](verify-devices.png) used the saved scene with fresh access. This synthetic camera shows the background fit only. The final bilinear inset resampling change was built after the recorded example.

## Screen, PiP, sharing and delivery

CC-32/33/36/50/64/75/78/214. In the earlier [preview](pinpreview.png), enabled separate computer audio, mic and webcam. Started, paused, resumed and stopped. [Journal](timing.jsonl) shows equal take time at pause and resume. The first recording predates the tuning fields in the v1 log. Save As and Save were followed by quit, relocation of the originals and [reopen of a copied packet](relocated.png) under clean settings. Sorted SHA-256 digests [before](before) and [after](after) match for the composed take, screen, camera, mic, system audio and timing file.

The 87-frame 30 fps take exported from the relocated project through the default HD profile. [Completed export](hdresult.png) and [decoded frame](hd-frame.png). The export SHA-256 was `5cbe601b459992ae1770c1f01eaaad63ce90a24512a3444721df9cd3af2557e6`. FFprobe reported H.264, 1920 × 1080, 60 fps, 174 frames and 2.900 seconds. Stereo AAC was 48 kHz and 2.900 seconds. A full audio decode with volumedetect reported mean −25.1 dB and maximum −21.4 dB. Both inputs used the same signal, so this does not establish independent source isolation or long-run sync. The exact source duration fix addressed fractional end points at video and audio stream boundaries.

## Checks and limits

Ran from `prod/` with the pinned Linux toolchain. Existing checks passed.

```sh
cargo build --locked --workspace --profile preview
target/preview/creator-desktop --self-check
target/preview/creator-capture --notices
cargo test --locked --profile preview -p creator-capture-api
cargo test --locked --profile preview -p creator-storage --test cc_036
cargo test --locked --profile preview -p creator-storage --doc cc_032
```

CC-70/71/72/73. Worker Rust type checks passed on this Linux host with cross-target native dependency builds bypassed. The Windows check reported an existing unused mut warning in CC-36.

```sh
export LIBSQLITE3_SYS_USE_PKG_CONFIG=1 PKG_CONFIG_ALLOW_CROSS=1
cargo +stable check --locked --offline -p creator-capture --target x86_64-pc-windows-gnu
DOCS_RS=1 cargo +stable check --locked --offline -p creator-capture --target aarch64-apple-darwin
```

No native Windows or macOS link, Swift build, installation, OS permission exercise, Intel Mac, Wayland session, physical device, noisy venue, human quality assessment or speed benchmark was performed. Windows uses whole-desktop gdigrab, DirectShow mic/camera and WASAPI loopback. A scoped Windows picker and Media Foundation camera path are outstanding. Mac uses ScreenCaptureKit and FFmpeg AVFoundation. Device timing, interruption recovery and long recordings need platform verification. There is no post-capture layer editor, local speaker identification, guaranteed speech separation or measured latency claim. Recording-specific automatic and history restore were not exercised independently. The final build rechecked the PIN and saved settings UI after the capture and relocation runs.

### CC-193 and CC-11 · Native PiP refinement

Linux x86-64 working tree based on `eaee948`, Rust 1.100.1 preview profile, CMake 3.31.6, libclang 21. OpenCV 4.12.0 core, imgproc and video were statically linked through [opencv-rust 0.102.0](https://github.com/twistedfall/opencv-rust). CMake reported Python disabled for the build. The worker's dynamic dependencies listed neither OpenCV nor Python. The feature adds no Python runtime or script. Existing installer staging tools are separate.

Replayed the existing portrait fixture (SHA-256 `a6f11efaa834706db23f275b6115058fa87fc7f14362681e6abe14e82749de3e`) via a private PipeWire camera providing 640 × 360 BGRA at 30 fps. The virtual camera scaled a still to those dimensions. Used a private 1440 × 900 Xvfb display, an 800 × 500 Demo window, Library scene, mirrored bottom-right PiP and disabled audio. Preview showed the presenter in front of the scene in Devices and Record. Switching to Original and back, mirroring, starting from preview, stopping and replaying in the desktop succeeded. The recorded H.264 stream decoded without errors at 1920 × 1080, 246 frames over 8.2 seconds. The take's background.jpg matched the Library asset by SHA-256.

Commands from the repository root, with the native source and build tree already cached and TAKE set to the private recording directory.

```sh
LIBCLANG_PATH=/usr/lib/llvm-21/lib cmake -DJOBS=8 -P tools/ci/opencv.cmake
ldd prod/target/preview/creator-capture
prod/target/preview/creator-capture --notices
prod/target/preview/creator-capture --self-check
prod/target/preview/creator-desktop --self-check
(cd prod && cargo check --locked --profile preview -p creator-capture)
ffprobe -v error -show_entries stream=codec_name,width,height,nb_frames,duration "$TAKE/Recording.mp4"
ffmpeg -v error -xerror -i "$TAKE/Recording.mp4" -f null -
sha256sum "$TAKE/background.jpg" prod/crates/creator-studio/assets/scenes/library.jpg
```

Capture worker SHA-256 `9c53b0f0a258f5ca3e6d652b88a6be65316dddfd36bc974ded2efdd41b60d956`. Composed MP4 SHA-256 `edd023a223c82b5add7896b128ae9c7675e20917d09075a3643a170f0ba30b87`.

This checks integration with a static portrait. It does not measure movement accuracy, hair edges, bright-object rejection, low light, render speed or latency. No physical camera, native Windows or macOS build, installer or human acceptance check was performed. The plain Cargo fallback was compile-checked only.

## 2026-12-27 follow-up · screen detail, sound and delivery

CC-40, CC-52, CC-64, CC-75, CC-143, CC-213, CC-214, CC-214-sub-1 and CC-221.
Working copies based on eaee94840c7210c5ee80a5850974e1cd5d3bdcb6. Same Linux
host and GPU as above, FFmpeg 8.0.1. Measurements are single wall-clock
observations with no averaging. No physical latency measurement. No personal
media included here. User project copies were removed after measurement.

### Bidirectional source scrub

Existing isolated 1440 × 900 Xvfb exercise with export11.ccpro
(44703b23fd74950cb4cb4b7eb29a6d4d6cb7d8245e5b75cc5beb30bbe51be097).
One drag per fresh process, synthetic source already open. Executable SHA-256
4f589abca0dd9bdcac4b8bff798f111366bcfe3ae52e28ead11ab9d67b3d5c86
[before](scrub-old.png), 8f858468a3d816a826ab6da514e2d622ac94902eaa4e25c162c6aab35e4133e9
[after](scrub-new.png). The existing gesture was `"$xd" mousemove 210 650 mousedown 1; for x in $(seq 220 10 1340) $(seq 1330 -10 340); do "$xd" mousemove "$x" 650; sleep .018; done; "$xd" mouseup 1`.
At 2 Hz the viewer retained a picture in 10/10 samples, previously 0/10.
This measures continuity only. The mostly static fixture cannot demonstrate
frame accuracy at every cursor position. The viewer coalesces requests and
caches up to three extra frames per short seek within the grant budget.

### Desktop export timings

One privately relocated 17.300 s 60 Hz 1080p H.264/AAC packet,
SHA-256 11fd54fe21b49273bb9fbe77012a702b5b7de2c0593893f63b1bc39c43804af8.
Source 0d70505b7db49a8879177c9d3c1ac5bf25d5ef98e021b16213d7e03abaf9e7ca.
Preview profile built from prod with the native OpenCV configuration above
and `cargo build --locked --workspace --profile preview --features creator-capture/opencv-pip`.
On a private display and D-Bus session launch
`dbus-run-session -- prod/target/preview/creator-desktop "$p/Untitled project.ccpro"`
with a new HOME and XDG folders per run. Auto, CPU 79%, RAM 86%.
Select Recording.mp4, Export, Maximum Quality (4K), 60 fps, stereo 48 kHz,
AAC 256 kbps. Time from chooser Return to a nonempty published destination,
including checking inputs, probes, rendering, inspection and replacement.
Measurement command after entering the private destination in the chooser

```bash
date +%s.%N; "$xd" key Return; for i in {1..1800}; do if test -s "$p/result.mp4";then date +%s.%N;break;fi;sleep .02; done
ffprobe -v error -show_entries stream=codec_name,color_space,width,height,sample_rate,channels,duration,bit_rate,nb_frames,r_frame_rate -of csv "$p/result.mp4"
sha256sum "$p/result.mp4" "$p/Untitled project.ccpro"
```

Repeat with repeat.mp4 in the same editor and unchanged intent. OS page caches
were uncontrolled. Both variants used CPU Lanczos and NVENC after a cold CUDA
scaler timeout. All outputs had 1,038 frames, BT.709 UHD and 17.3 s stereo.
Binaries and results are SHA-256.

| Build | First run, empty app and CUDA caches | Repeat, warm app | Output for both |
|---|---|---|---|
| 066a8139e81a482e3a55f21ad6f236306b51952842da70cd67405bd24a57e2a7 · P4 CQ16 | 1798375179.379263085 to 1798375208.301120813 · 28.922 s | 1798375221.942678156 to 1798375227.780596671 · 5.838 s | 1503f98ba2972aaf7ec60002fb91d32e28c8b86af9baa7d0553e7a5504d232cb |
| 7d868071535e92602de0f63a26394a9f7dc411ffc83c06f40af14bf6b407b1ba · P1 CQ14 | 1798375469.916945143 to 1798375497.287178553 · 27.370 s | 1798375515.662808462 to 1798375516.725752237 · 1.063 s | 74e8d3888e40c797d357432c100f5313440e3a4bfa1c9588dad5e9f812b8b8a7 |

5.36% and 81.79% lower respectively. Encoder configuration and file sizes
differ. These runs compare the same requested preset, not identical encoders.
An earlier intermediate 8f858468 build with warm driver cache and empty editor
cache selected CUDA and P4 NVENC in 24.074 s (1798374992.052571239 to
1798375016.126526972). The original compositor job was stopped. Its ETA is
not a measured baseline. The 10× first-run and 4× real-time goals remain unmet.
The 24-frame CUDA scale probe alone took 18.323 s cold and 1.318 s warm
with the following command, one run per state.

```bash
time ffmpeg -hide_banner -loglevel error -xerror -nostdin -threads 4 -i 'RECORDING.mp4' -vf 'format=yuv420p,hwupload_cuda,scale_cuda=3840:2160:interp_algo=lanczos,fps=60:start_time=0:round=up:eof_action=pass' -c:v h264_nvenc -preset p4 -tune hq -multipass disabled -rc vbr -cq 16 -b:v 0 -frames:v 24 -an -f mp4 -y "$p/test.mp4"
```

### 57-second UHD diagnosis and repair

Source recording aee019a4297bbaddb9ac5805593df9b6fa891d19041bff9ba1d69d4473fd1bff,
system track 6708b5094c0bd247872e21ff9bfd9a888d1a92690ffb1a07ed740b6400b12b44.
The original export 68d82eef4a116967a0557f5f6af2b91710047c5ed5e554d972a52189303198cd
had x264 CRF 51 in its encoder parameters and only 228129 bps video.
`ffmpeg -hide_banner -nostdin -i "$f" -vn -af volumedetect -f null -` for each file
showed −20.6 dB peak for computer audio and −26.6 dB in both mixed files.
Mic-only `-af astats` showed −inf peak and RMS. System default source
reported muted at inspection. The new capture branch preserves the nonzero
stream's level when a second enabled device supplies only digital zeros.
No new live microphone capture or hardware acceptance performed.

Direct CUDA comparison on the first 240 frames, one warm-driver invocation each.
The downscaled PSNR averages for P1 CQ14, P4 CQ16 and the damaged file were
46.175882, 46.189131 and 30.587394 dB. The first two video-only encodes took
2.816 and 3.445 s and produced 7025312 and 2753608 bytes. This is a source-size
comparison and cannot establish native 4K quality.

```bash
for pair in p1:14 p4:16; do out="$d/${pair%:*}.mp4"; time ffmpeg -v error -xerror -nostdin -threads 4 -i "$f" -vf 'format=yuv420p,hwupload_cuda,scale_cuda=3840:2160:interp_algo=lanczos,fps=60:start_time=0:round=up:eof_action=pass' -c:v h264_nvenc -preset ${pair%:*} -tune hq -multipass disabled -rc vbr -cq ${pair#*:} -b:v 0 -frames:v 240 -an -f mp4 -n "$out"; ls -l "$out"; ffmpeg -hide_banner -threads 4 -i "$out" -threads 2 -i "$f" -filter_complex_threads 4 -filter_complex '[0:v]scale=1920:1080:flags=lanczos[hd];[hd][1:v]psnr=shortest=1' -an -f null - 2>&1|tail -1; done
for out in "$d"/p{1,4}.mp4 "$original_export"; do ffmpeg -hide_banner -threads 4 -i "$out" -threads 2 -i "$f" -filter_complex_threads 4 -filter_complex '[0:v]trim=end_frame=240,scale=1920:1080:flags=lanczos[hd];[hd][1:v]psnr=shortest=1' -an -f null - 2>&1|grep 'PSNR'|tail -c 170; done
```

A separate direct repair using the original 1080p picture and computer FLAC
took 19.471 s to encode and 15.684 s for full strict decoding, warm driver.
This excludes desktop overhead. H.264 3840 × 2160, 3431 frames, 60/1, BT.709,
13,391,055 bps, 57.183333 s, AAC stereo 48 kHz, −20.6 dB peak.
SHA-256 74adf6d5a600ebf962c7ad5e10e456b9bf65961556091b811cb7fbc86c48d668.
The original file was preserved. No mic signal could be reconstructed.

```bash
time ffmpeg -v error -xerror -nostdin -threads 4 -i "$p/Recording.mp4" -i "$p/computer.flac" -map 0:v:0 -map 1:a:0 -map_metadata -1 -map_chapters -1 -vf 'format=yuv420p,hwupload_cuda,scale_cuda=3840:2160:interp_algo=lanczos,fps=60:start_time=0:round=up:eof_action=pass' -color_primaries bt709 -colorspace bt709 -color_trc bt709 -color_range tv -c:v h264_nvenc -preset p1 -tune hq -multipass disabled -rc vbr -cq 14 -b:v 0 -af apad -c:a aac -ar 48000 -ac 2 -b:a 256k -t 57.183333333 -movie_timescale 720000 -movflags +faststart -n "$tmp/verified.mp4"
time ffmpeg -v error -nostdin -err_detect explode -xerror -threads 8 -i "$tmp/verified.mp4" -map 0:v:0 -map 0:a:0 -fps_mode passthrough -stats_period 3600 -progress pipe:1 -f null - | grep ^frame=
```

### Build coverage

Final Linux executable 53a81ed7fe94bb12e6b163fd41f8a7546f91ffb2986d65eeb512a60258a3b70a
includes the mic warning, mixer and worker activation changes after the
timings. Existing preview doctests passed via `cargo test --locked --profile preview -p creator-ui --doc cc_052`
and `cargo test --locked --profile preview -p creator-media --doc cc_040`.
For aarch64-apple-darwin and x86_64-pc-windows-gnu,
`cargo +stable check --locked --offline --target "$target" -p creator-delivery -p creator-mlx`
passed. `bash -n tools/ci/stage-mlx.sh` passed. No native Windows or Apple
execution, signed packaging, MLX Metal measurements or human UAT.

## Preset routing, concurrent preview and recent documents

CC-51, CC-64, CC-133, CC-214, CC-214-sub-1, CC-216 and CC-221.
Linux i9-11950H, 16 logical CPUs, 125 GiB RAM, NVIDIA RTX A3000 Laptop,
driver 595.112.07, FFmpeg 8.0.1. Auto with default 80% CPU and RAM settings.
The desktop ran under a private 1440 × 900 Xvfb display and D-Bus session
with isolated HOME, XDG folders and TMPDIR. No project files are included.
One observation per row, no aggregation. The host was shared. OS and driver
caches were uncontrolled and could be warm. Each first export missed the
editor's verified cache. The times include staging, probes, source checks,
encoding or remux, independent validation and atomic publication. They
exclude opening the project, choosing settings and physical display latency.

From the repository root, with the private display environment active,
`p` set to the isolated working directory, `project` to a relocated packet,
`xd` to xdotool and `out` to a new output path, the existing desktop workflow was

```bash
cv="$PWD/.ci-cache/vision/native"
export OPENCV_LINK_LIBS="static=opencv_video,static=opencv_imgproc,static=opencv_core,static=zlib" OPENCV_LINK_PATHS="$cv/lib" OPENCV_INCLUDE_PATHS="$cv/include" LIBCLANG_PATH=/usr/lib/llvm-21/lib
(cd prod && cargo build --locked -p creator-desktop -p creator-capture --profile preview --features creator-capture/opencv-pip)
export HOME="$p" XDG_CONFIG_HOME="$p/config" XDG_CACHE_HOME="$p/cache" XDG_DATA_HOME="$p/data" XDG_STATE_HOME="$p/state" TMPDIR="$p" XDG_CURRENT_DESKTOP=Test GTK_USE_PORTAL=0
dbus-run-session -- prod/target/preview/creator-desktop "$project" &
# Select media and preset in the app and enter the private destination in Export video.
date +%s.%N; "$xd" key Return; for i in {1..6000}; do if test -s "$out";then date +%s.%N;break;fi;sleep .02; done
ffprobe -v error -show_entries stream=codec_name,color_space,width,height,sample_rate,channels,duration,bit_rate,nb_frames,r_frame_rate -of csv "$out"
sha256sum "$out"
```

Executable SHA-256 values identify the working revisions based on
`647d18845e91aba4b5eeaf730c6e1ac766126b6e`.

| Revision | Preview executable SHA-256 |
|---|---|
| Baseline | 6b18500223175ff37048dfd0555563b6b7b29d49677480c0a2a9d01174843ee8 |
| Direct YUV | 0098dad834cc19a3f567783658ebb9462e2d424e9edd129a2c0f0bb2e78003f5 |
| Concurrent probes | 9f7791dd6462ba37063e1f34f7c95606a4a852a940f8022a0fbdeb37a757e71b |
| Startup adjustment | a226cc37946824bb013e0ce7499aa08c0d02192dbfaee146316bb2bdea3701f3 |
| A · independent compressed audio | 597ea953df920aba2825863c240e08e98da96588035a5eaae8fac5379c367733 |
| B · portrait padding and multi-entry cache | 06e2dd78affd2e5d6c5e42b2d7939c8029d9109039934176ee786e5cab9ff9c8 |
| C · packet timing and teardown adjustment | da3c81fbc5ed66cc48339204bd2fd138b61cc37f980f91beb239428a3e223c1a |

### Existing 9.966667 s synthetic recording

Packet 5fdcfb0d5f5f68a322528c39e86f8dae51729c754e50a3414a436c831878a23f,
first recording 59215f4ba80165e877926d9d3ff629c377f712238e770863459641265a983edc.
Fresh editor process per row. Web Optimized, H.264 1080p30 BT.709, 8 Mbps
target, 299 frames, 48 kHz stereo AAC at 192 kbps requested.

| Revision and route | Start to finish, Unix seconds | Seconds | Output SHA-256 |
|---|---|---:|---|
| Baseline compositor | 1798384071.264258240 to 1798384099.013197622 | 27.749 | 511025d2b627c7991fa0112f6db5d7f6ab3079ff2655ba9bf5bc03950de2cf6d |
| Direct YUV x264 | 1798384456.337211140 to 1798384466.541127472 | 10.204 | aecc0b045876d490cdabd3d350ee42f7481bae3b452903b242252cc6c58499b3 |
| Concurrent probes x264 | 1798384822.587330589 to 1798384830.297135781 | 7.710 | aecc0b045876d490cdabd3d350ee42f7481bae3b452903b242252cc6c58499b3 |
| Startup adjustment NVENC | 1798385013.356410064 to 1798385018.142282850 | 4.786 | 19f3fac574e8f9c32225a897400280b45e94853df22f337ecddc0af90191c933 |
| C · NVDEC and NVENC | 1798386283.951779400 to 1798386288.955455280 | 5.004 | 19f3fac574e8f9c32225a897400280b45e94853df22f337ecddc0af90191c933 |

Baseline to C took 82.0% less elapsed time on this short recording.

### 57.183333 s 4K60 original with Trade show enabled

Private packet 551bc8030a8695ed26850fdc4dd63309495ac07984c5041e7ea9b62bbadaa176.
Second asset 74adf6d5a600ebf962c7ad5e10e456b9bf65961556091b811cb7fbc86c48d668.
H.264 3840 × 2160 at 60 fps with 3,431 frames and stereo 48 kHz AAC.
Stock presets plus Web Optimized with resolution changed to 720p, 8 Mbps
target. Every 30 fps result retained 1,716 frames (57.2 s). Both 60 fps
profiles retained 3,431 frames. All included 57.183333 s stereo AAC.
Social is 1080 × 1920 at 30 fps. The desktop reported NVDEC, CUDA scaling
and NVENC for the accelerated resizes. During C Web 720p
`nvidia-smi --query-gpu=utilization.encoder,utilization.decoder --format=csv`
showed 7% encoder and 100% decoder in one sample. This is a snapshot.

| Revision and route | Start to finish, Unix seconds | Seconds | Output SHA-256 |
|---|---|---:|---|
| A · Web 1080p30 | 1798385526.470967106 to 1798385555.894424809 | 29.423 | bdb9ee1a486ffd01988c418c9173337843eee588f530271888683f12388d6ade |
| A · Web 720p30 | 1798385582.221158463 to 1798385610.295968747 | 28.075 | 1e1bf51ec5ef3153eea30c1e8ad8573b8f199dc24426c8c1d2a2b0d229a236b3 |
| A · Small File 720p30 * | 1798385623.452644357 to 1798385650.426744659 | 26.974 | 7ce9adab7702724803963eef2fbf905901f18ece900266bab299bd5ae8952b8d |
| A · High Quality 1080p60 | 1798385669.520302151 to 1798385699.639511662 | 30.119 | 60742264d6eedea3d4c1a31589729fecb5f03c54e904cbcc6d2d48153b778496 |
| B · Social portrait x264 | 1798385839.403958920 to 1798385878.988005162 | 39.584 | 590d5ccdf6b25a3b3cd96a4bd7cdaf8fb1e84b5124fd58df3c16ea89241146e0 |
| B · Maximum 2160p60 NVENC * | 1798385896.445283818 to 1798385973.642176697 | 77.197 | d9506d5860a5c1102f52ae81d6538435ddedd4397290a282c93f87a8c6997072 |
| B · Social after Maximum (cache) | 1798385998.821698909 to 1798386000.786585478 | 1.965 | 590d5ccdf6b25a3b3cd96a4bd7cdaf8fb1e84b5124fd58df3c16ea89241146e0 |
| C · Maximum 2160p60 original video | 1798386033.290669574 to 1798386057.234369193 | 23.944 | 2b0d296648602516571ebcf8f78a6f3996b434d92ddc8f62e89af829e4762e12 |
| C · Web 720p30 | 1798386077.585585687 to 1798386105.627521752 | 28.042 | 1e1bf51ec5ef3153eea30c1e8ad8573b8f199dc24426c8c1d2a2b0d229a236b3 |
| C · Web 720p30 (cache) | 1798386112.124622149 to 1798386114.184098850 | 2.059 | 1e1bf51ec5ef3153eea30c1e8ad8573b8f199dc24426c8c1d2a2b0d229a236b3 |
| C · Social portrait | 1798386124.820339215 to 1798386151.020869723 | 26.201 | 14d502d10bcba2a92efcc7633ab02f14a84164374da0e402d84be74767ba47b3 |
| C · Web 1080p30 | 1798386165.909434160 to 1798386195.089516433 | 29.180 | bdb9ee1a486ffd01988c418c9173337843eee588f530271888683f12388d6ade |
| C · Small File 720p30 | 1798386200.718642607 to 1798386228.399001775 | 27.680 | 7ce9adab7702724803963eef2fbf905901f18ece900266bab299bd5ae8952b8d |
| C · High Quality 1080p60 | 1798386233.984078787 to 1798386264.295386571 | 30.311 | 60742264d6eedea3d4c1a31589729fecb5f03c54e904cbcc6d2d48153b778496 |

An asterisk denotes an approximate end using the published file's
`stat -c%z` change time because the polling process ended early. Both files
were verified separately with ffprobe. A High Quality overlapped compilation.
The reported 27-minute ETA was interrupted and cannot serve as a completed
baseline. The seven-second-per-minute goal would allow 6.67 s on this
recording. Only the two verified cache hits met it. C Maximum reused the
matching original encoded video, avoiding another lossy generation. Running
`ffmpeg -v error -nostdin -i "$i" -map 0:v:0 -c:v copy -f hash -hash sha256 -`
on the input and C Maximum returned the same elementary stream hash
7472d8f47ae058f583ae74deb7b012325e69c48f704047e909cb48c2ffe1f96f.
This case involves no upscaling. Camera, speaker and perceptual quality
cannot be inferred from stream metadata.

### Interaction and platform checks

On the private X11 screen with other capture sources disabled, preview
continued during Small File Size export. The reverse order also worked
with [preview started during Social export](preview-during-export.png).
Both exports had 299 frames and stereo 48 kHz audio. After opening six
relocated documents the [five most recent](open-recent.png) remained,
with a reopened document promoted and no duplicate. No interaction latency
comparison was measured. On C, the delivery and MLX crates passed
`cargo +stable check --locked --offline --target "$target" -p creator-delivery -p creator-mlx`
from prod for aarch64-apple-darwin and x86_64-pc-windows-gnu. Native Windows,
Apple silicon, AMD devices, layered timelines and the full cross-product of
custom profiles remain unqualified. No new test cases or human UAT.

### CC-214 · CPU-only UHD startup and upscaling

Same Linux host, FFmpeg version, preview build command, Xvfb desktop
workflow, destination polling and ffprobe invocation as in the preset
measurements above. One observation per run. No aggregation. CPU only,
79% CPU, 86% RAM. Private copy of the existing project revision
94c503751e8fa492d89d5553bd5e32929c768f66cb105844117fc284b1b8169f.
Its selected H.264 source is
36c1beb296bdb29e889a970c0862cb2aaf2bf1a1f7dbe8cca4fe2ddd3c68f1c6,
1920 × 1080 at 60 fps, 57.183333 seconds. Trade show enabled. Choose
Maximum Quality (4K), H.264 3840 × 2160 at 60 fps, CRF 16, stereo AAC
48 kHz at 256 kbps. Source upscaling is required here, unlike the earlier
matching 4K packet copy. OS caches uncontrolled, app output cache miss.

On revision C above, chooser confirmation was at 1798387064.987031066.
At 1798387092.421040939 all 24 FFmpeg threads showed futex waits via
`ps -T -p "$pid" -o wchan= | sort | uniq -c`. The 48-byte staged output
and zero-frame counter were unchanged at 1798387098.746457766. The private
run was cancelled. This is a lower bound on the observed stall, with no
completed baseline or valid percentage reduction. Compilation overlapped
part of the baseline observation.

Updated preview executable
1f3933b6d9f225bbb9e2bb8ed59d3660f8a37bd608d35ffcfcd69051aae709d3,
same base revision as C. CPU-only Maximum Quality now defaults to Fast.
The software upscale used two decode threads, two filter threads and
seven x264 threads, with separate compressed AAC input and one audio
encoder thread. No CUDA comparison was run for this CPU change.

The Linux build completed with the locked preview command above. The
delivery crate also passed `cargo +stable check --locked --offline --target "$target" -p creator-delivery`
for aarch64-apple-darwin and x86_64-pc-windows-gnu. Neither target was
executed natively. No human acceptance is recorded.

| Compression | Start to publication, Unix seconds | Seconds | Output SHA-256 |
|---|---|---:|---|
| Fast (veryfast) | 1798387142.757429949 to 1798387244.260210199 | 101.503 | f5dbbfae64113e827253e6c28833a78c13fb6fc9b26e3a2091931d90ca4e3d1b |
| Smallest (slow) | 1798387611.372010862 to 1798387851.278012695 | 239.906 | 9c8d4ac209dc4bf5b0b736d8e0909d1ce567549e67bcd9656a462661e71d10f4 |

Both completed with 3,431 H.264 BT.709 frames, stereo AAC at 48 kHz and
57.183333 s on each stream. The Smallest rerun used the same shell timing
loop with 80 ms polling and its own fresh desktop. Two interrupted private
sessions were excluded (starts 1798387273.223708999 and 1798387498.563659861).
The first reached frame 105 by 1798387283.434816753. The Fast result took
57.7% less time than Smallest on the updated build. They are different
compression efforts at CRF 16. Neither meets seven seconds per minute.

### CC-30/32/33/52/58/81/82/85/214 · Player and timeline

The speaker opens a vertical monitor control. Its blue-to-aqua fill reaches
mute at zero, independent of the encoded sound. Play and Pause share a
button, Stop returns to In, and Close clears only the viewer. The buttons
reuse CC-58's reduced-motion-aware spring inside the existing transport.

Use the ruler to seek. Drag across Video, Audio or both rows to mark a range.
Hold Shift while starting inside an existing block. Copy and Paste use the
project-local clipboard and the platform command key with C or V. Click a
different source card to mark a second recording. Return with Timeline to
choose a destination. Pasting both lanes inserts time. Pasting one replaces
that lane only. A body drag moves a whole occurrence and replaces overlapping
material on its lanes. Delete removes a block or range. Linked deletion
closes the gap, and single-row deletion leaves the other row in place.
Use Undo to reverse a transaction. Monitor position and gain are local.

The Linux preview used the same locked build command and private Xvfb
environment as the CPU check. On executable
`f97af5c901a6ae08b7b968c170f20855d4ca489aaa72c7edaaf384d41b46d813`,
the existing empty12.ccpro fixture B was copied to an isolated directory.
The UI showed 100%, 38% and 0%. A linked insertion extended its 9.967 s
clock to 11.995 s. Shift-drag, copy, paste, move, delete and undo worked
on the audio row. Import of Recording-HD.mp4
(`5cbe601b459992ae1770c1f01eaaad63ce90a24512a3444721df9cd3af2557e6`)
and a video-only paste preserved the independent audio edits. After Save
the packet hash was `6f83b6892665dc278b115a92bea9e72f61872d4ed02855fd0f82159dc42db962`.
With the second 2.9 s original selected and monitoring muted, the Web
Optimized export passed publication verification. The output
`c49795462f1e1d1d5754e648e910125dcc2437065f468258af855ba7633ec094`
had 360 H.264 frames at 1080p30 and 11.995271 s of AAC. FFmpeg
volumedetect reported a peak of −20.8 dB. This checks that the file
contains signal and does not establish perceived quality.

Reopening initially required clicking Timeline, and playback rejected a
fractional final frame. Executable
`20e18ef16ecf1afb9c4adfa937847fb65d60e8a9dcccda012a4ee93c3858ee62`
restored the sequence directly and played across the second-source cut.
Pause held at 6.716 s and Stop returned to zero. The source seek path can
inspect a paused frame before creating the playback proxy. Continuous
playback uses a temporary 640 × 360 proxy on first play. Delivery reads
the originals again. Both use the same lane times and gaps. This new
multi-cut renderer uses CPU FFmpeg, independently of the existing
accelerated single-source route. It opens a decoder per used lane segment.
Large numbers of cuts, very short cuts, additional audio streams, native
Windows and macOS playback and dedicated historical restoration of row
edits remain unqualified. No measured player speedup or human acceptance.

The [final Linux viewer and two-source timeline](player-splices.png) show
the reopened edit and a 58% monitor setting on preview executable
`dc4c1103fd5407ff87f89b2b0c8d673aadb184267bf9368706ce837c48a3d2ca`.
Existing CC-52 navigation doctest and CC-36 packet round trip passed.

### CC-30/32/33/41/44/49/52/53/81/82/85/119/214 · Streaming edits and Combine audio

This supersedes the full-length playback proxy above. Play sends the selected
timeline graph directly to separate bounded picture and sound readers.
Approved compressed originals are staged with streaming digest checks and
reused on subsequent seeks. A cold run still needs file verification and
space for the input copies. The cache of small motion and peak arrays is
keyed by source digest, and canvas geometry is reused while the cursor moves.
Rows map the actual source offset and duration to these bins. No CUDA
encoder settings changed.

Right-click a sound occurrence, adjust 0–200% and Apply. Click + Track
to add a destination, or click a row name to target an audio-only paste.
Scroll over the timeline for more than four audio rows. Shift-drag to mark
time inside a clip. Combine opens the inspector. Check the occupied layers
to mix in the marked interval or explicitly choose full tracks. The result
is an editable stereo clip. The workspace keeps the WAV so Redo can restore
it without rendering again. This avoids repeated source decoding, effects
and summation for the combined part. It adds about 23 MB per minute of
stereo float32 audio and does not speed up the picture encoder itself.

#### Linux checks

The base was 647d18845e91aba4b5eeaf730c6e1ac766126b6e plus the in-progress
desktop changes above. Executable SHA-256 values identify the compared
builds. Both used the same optimized preview profile, i9-11950H, 16 logical
CPUs, 125 GiB RAM, Linux x86-64, CPU FFmpeg and private 1440×900 Xvfb.
Each Play measurement started a fresh desktop with no proxy or staged
inputs. The OS file cache was uncontrolled. The same isolated copy of
fixture B, empty12.ccpro, had SHA-256
`f524095e4218b87ccefd1c846249756c2ffdefdd7b365f86bd662d8756ff39f1`.
It contained a 9.967 s recording with the opening audio replaced by
a short splice. No user project was changed.

| Operation | Before | After | Time reduction |
| --- | ---: | ---: | ---: |
| Play click to first elapsed clock change in Xvfb | 1.543 s | 0.309 s | 80.0% |
| Combine three full audio rows to visible replacement, warm inputs after Undo | unavailable | 0.562 s | unavailable |

Each is a single observation. No averaging, physical-display timing,
audio-onset measurement or export speedup is implied. An earlier Combine
capture at 323,725 sampled unchanged picture pixels and gave no timing.

| Build | Executable SHA-256 | Before click, Unix seconds | First change PTS at 60 Hz |
| --- | --- | ---: | ---: |
| Previous | dc4c1103fd5407ff87f89b2b0c8d673aadb184267bf9368706ce837c48a3d2ca | 1798390397.257495693 | 107903423928 |
| Streaming | decb937bb91999c8be2384a0abf7015c833af29915298ef3578a14e60e3152fb | 1798391007.741079075 | 107903460483 |
| Combine | 12385e25cf1036259021883b5fa540eaaff55ad1fe066614e9880e279cc5e3eb | 1798391484.121153260 | 107903489081 |

The Combine sample used the three-row edit of B, all.ccpro SHA-256
`39283108e120bd0260f60bb95d877148f3ea7ed2ebb6d9d013fe48fad323fd64`,
after playback, a full mix and Undo. Audio had two occurrences. Music
and Narration each had one. The result contained 478416 samples per
channel. The [full mix](combine-all.png) retained the video.

Commands were run from the repository root with the isolated profile and
display described above. The pointer was on Play at 371,541 after lowering
the monitor to zero. The Combine run used the same capture with size 22x8,
offset 280,790 and pointer at 1275,406. Elapsed time is the first changed
PTS divided by 60 less the timestamp immediately before xdotool.

```sh
cv="$PWD/.ci-cache/vision/native"
export OPENCV_LINK_LIBS="static=opencv_video,static=opencv_imgproc,static=opencv_core,static=zlib"
export OPENCV_LINK_PATHS="$cv/lib" OPENCV_INCLUDE_PATHS="$cv/include" LIBCLANG_PATH=/usr/lib/llvm-21/lib
(cd prod && cargo build --locked -p creator-desktop -p creator-capture --profile preview --features creator-capture/opencv-pip)
dbus-run-session -- prod/target/preview/creator-desktop "$HOME/empty12.ccpro"
# In the second shell on the private display, with xd pointing to xdotool
ffmpeg -v error -f x11grab -draw_mouse 0 -framerate 60 -video_size 46x14 -i "$DISPLAY.0+465,533" -copyts -fps_mode passthrough -frames:v 240 -f framemd5 "$d/$label.md5" &
pid=$!
sleep .65
date +%s.%N | tee "$d/$label.start"
"$xd" click 1
wait "$pid"
awk '!/^#/ && $NF!=last {print $3,$NF; last=$NF}' "$d/$label.md5" | head -4
```

On build 09d0d198f5714c7fefcc25382694e49925ce0245c65d355a6328a0b986673f07
the [range inspector](combine-panel.png) combined Audio and Narration
from 2.777 to 6.303 seconds with Music unchecked. The [result](combine-range.png)
retained the earlier narration and the independent music occurrence.
FFprobe reported 169296 stereo float32 frames at 48 kHz including storage
padding. The occurrence ends at the selected sample. Ctrl+Z and Ctrl+Shift+Z
restored the separate and mixed states. Playback reached 9.967 s. Auto-save
and fresh reopen retained the 54% clip levels and the WAV. High Quality
1080p MP4 export completed verification. FFprobe identified 1920×1080 H.264
(9.983333 s) and 48 kHz stereo AAC (9.967 s). FFmpeg volumedetect reported
a mean of −25.9 dB and peak of −21.1 dB.

Existing CC-52 navigation, CC-36 packet and both CC-41 mixer checks passed.
Very large edits still open a decoder per participating segment. Long-file
latency, native Windows and Apple playback, subjective listening, pan, solo,
fades, stem export, and a dedicated mixed-asset historical restore remain
unqualified. No new tests or human acceptance were recorded.

The final Linux executable
`8d292dd3e22e7752b92d83271860e9b432c988b3a4864351a7c3215ab582c2ab`
adds the explicit scope label shown in the inspector image. A full-track
operation starts with unchecked layers. The range operation above was
repeated with this build. [Undo returned the three rows](timeline-add-track.png).
The + Track control is immediately before Copy.

The shared Rust checks for creator-timeline, creator-core, creator-delivery
and creator-audio passed for aarch64-apple-darwin and x86_64-pc-windows-gnu
with cargo +stable check --locked --offline. Native desktop cross-checks
could not build bundled SQLite on this host. With LIBSQLITE3_SYS_USE_PKG_CONFIG=1
and DOCS_RS=1 to skip native dependency builds the Apple desktop type check
passed. Windows desktop hit the existing unsafe-code prohibition in
document_activation.rs at lines 297 and 306. Neither check links or runs
a native application.

### Layer editing and export observations on December 27

Workspace 647d18845e91aba4b5eeaf730c6e1ac766126b6e with local updates.
The identifiers below are SHA-256 of the running creator-desktop binaries
at the stated stages. Linux x86-64, i9-11950H, NVIDIA RTX A3000 Laptop,
local storage, 1440×900 Xvfb with tiny-skia. Default 80% resource settings.
OS file cache was uncontrolled and likely warm. One observation per workload
and build. These are engineering observations, without a release throughput
or physical presentation guarantee.

| Build | SHA-256 | Change |
|---|---|---|
| A | 79919644fbba8bf712242a32725514fb85ec5b63643d3d7daf818716dc4b5972 | Layer recording and graphics before repaint changes |
| B | 115f0a2bafdb6d52a57c54f98a10cc8857c57f7953bef17f1cb4066feab5fbea | Repaint and paste changes |
| C | 7cbced5157d8b7ce2171b1ccc50e9e1a18dddab574eae137a6134114573776b0 | Concurrent writeback and cache fill |
| D | efadbdbb81f8982e73075ed717d0137ab1ecafb85765692af2994eef7cef6842 | Concurrent CPU and device checks and timing index |
| E | 721ebed9f77910a2d79bae51441dd703e3f488063304e9f578e6a3264a4ab43a | Overlapped original checks and stable draft reuse |
| F | 0410b3bbf2e78cc483b7611d077ca0dfa027b666fb8ddd1b859dee44525f34dd | Playhead affordance |

Builds from the repository root, A then B through F in separate shells.

```sh
cv="$PWD/.ci-cache/vision/native"; export OPENCV_LINK_LIBS="static=opencv_video,static=opencv_imgproc,static=opencv_core,static=zlib" OPENCV_LINK_PATHS="$cv/lib" OPENCV_INCLUDE_PATHS="$cv/include" LIBCLANG_PATH=/usr/lib/llvm-21/lib; cd prod; cargo build --locked -p creator-desktop -p creator-capture --profile preview --features creator-capture/opencv-pip >/tmp/creator-exp-build 2>&1; tail -12 /tmp/creator-exp-build
cv="$PWD/.ci-cache/vision/native"; export OPENCV_LINK_LIBS="static=opencv_video,static=opencv_imgproc,static=opencv_core,static=zlib" OPENCV_LINK_PATHS="$cv/lib" OPENCV_INCLUDE_PATHS="$cv/include" LIBCLANG_PATH=/usr/lib/llvm-21/lib; cd prod; cargo build --locked -p creator-render -p creator-analysis -p creator-desktop -p creator-capture --profile preview --features creator-capture/opencv-pip >/tmp/creator-exp-build 2>&1; tail -12 /tmp/creator-exp-build
```

**CC-64/84/85/119 and CC-30/32/33/36.** An isolated PipeWire loopback
(TestMic, 400 Hz input) supplied a microphone duration of 6.170667 s at
48 kHz. A second take lasted 6.346667 s. Those are content lengths.
Starting from the 9.967 s virtual take packet
74f99b11211c2bdcaae842f8abe087f729454e19e85dad2b4b55ca9e513e6d83,
the Stop and add click at 1275,310 to first changed narration-row
capture was 389 ms (107903574502 / 60 minus 1798392907.977324513).
Use the earlier x11grab procedure with size 22x8 and offset 280,840.
No previous recording action existed for comparison. Right-click placement
of assets/brand/cc-pro-v7.png, preview, two Undo and two Redo actions,
Auto-save, Save and reopen retained the FLAC and still. A local 1.48 s
Ogg/Vorbis channel announcement with the .ogx suffix was added to Music.
No physical microphone, exhaustive codec suite, historical restore or
Save As run for this fixture.

**CC-40/49/52/59/81/82.** On A a video gap painted black pixels into
the toolbar that survived playback. On B delete the still, Shift-drag
a video-only range, delete it, seek inside, then play across the gap.
The black background remained confined to the viewer. Imported docs/media/hd.mp4,
copied its video range into the other recording, checked the source label,
preview, playback, Undo, Redo, and reopen. On F [the playhead](playhead-hover.png)
highlighted inside its 11 logical pixel radius. In the scaled test window
a press at x523 near x515 and drag to x620 moved only the playhead to
about x611. Moving outside restored normal appearance. A press ten screen
pixels from x544 moved the underlying clip at that scale, then Undo restored
it. Shift-drag across the line selected the range. Hover latency was not timed.

[Raw playback and narration traces](editor-traces.tar.gz). The fresh
process on each build used the same loaded 9.967 s packet with FLAC and
PNG, SHA-256 6f648dae7750547cc7f784d9247c159fc9e9102aeb57eb2a4aa476460da402cb.
Set CCPRO_UI_TRACE to the label's JSONL before launch. After preview was
ready, mute monitor volume. Use the private display environment described
above and label before or after. Archived JSONL stops at the ending line.
For each stage take elapsed_us from lines (lo, hi], sorted nearest rank
ceil(q × n). Sample peak RSS every 250 ms plus ps overhead. Child sums
double count shared pages and are approximate.

```sh
app=$("$xd" getwindowpid "$win"); "$xd" mousemove 1066 486 click 1 mousemove 1065 540 click 1 mousemove 371 541; sleep .7
wc -l < "$d/$label.jsonl" > "$d/$label.lo"
ffmpeg -v error -f x11grab -draw_mouse 0 -framerate 60 -video_size 46x14 -i "$DISPLAY.0+465,533" -copyts -fps_mode passthrough -frames:v 240 -f framemd5 "$d/$label.md5" &
pid=$!
sleep .65
date +%s.%N | tee "$d/$label.start"
"$xd" click 1
for i in {1..40};do date +%s.%N; ps --pid "$app" --ppid "$app" -o pid=,comm=,rss=;sleep .25;done > "$d/$label.rss"
wait "$pid"
wc -l < "$d/$label.jsonl" > "$d/$label.hi"
awk '!/^#/ && $NF!=last {print $3,$NF; last=$NF}' "$d/$label.md5" | head -4
```

| Operation | A | B | Time reduction |
|---|---:|---:|---:|
| Median redraw | 28.330 ms | 21.844 ms | 22.89% |
| p95 redraw | 33.738 ms | 28.011 ms | 16.97% |
| p95 render submit | 31.924 ms | 26.107 ms | 18.22% |
| p95 draw | 0.294 ms | 0.227 ms | 22.79% |
| p95 update | 0.027 ms | 0.021 ms | 22.22% |
| First changed clock pixels | 240.33 ms | 235.37 ms | 2.06% |

Clock PTS were 107903558232 and 107903584135 at 60 Hz, with click
timestamps 1798392636.959673860 and 1798393068.681300307. Redraws above
16.667 ms were 331 of 340 and 421 of 428. None exceeded 100 ms. Desktop
peak RSS was 95,876 then 96,004 KiB. With direct children it was 279,472
then 277,472 KiB. No material memory improvement established. Software
render submission remains the largest cost.

**CC-213/214/221.** The following numbers include save-dialog confirmation,
source checks, encoding or reuse, verification and publication. The timer
stops on the first observation of the new filename. The private output
paths did not already exist. Last-write to rename is a Linux filesystem
timestamp approximation (mtime to ctime), including independent decode,
file checks and publication. It does not measure drive throughput in isolation.
Inputs and outputs were kept out of the repository.

The 1080p60 High Quality mixed timeline was an 11.45 s sequence including
the inserted clip, narration and Ogg. Project hash
dd81ee9868ce7ca0342742c0fb84e2df28bd330bfabe40d92013d789d3633f26.
Both CPU outputs were 568,107 bytes with SHA-256
d511657930458a5142ef1b5c162509e7b788e11b9f8017b8c18c25850aa71daf.
The Maximum Quality 4K source was a 57.183333 s 3840×2160 60 Hz H.264/AAC
file, SHA-256 873c19481b77af1246b9fb99bf98c636068920585a0992b6c078d8a4432ee3ba.
Import a private copy in a new process and export the selected source.
Original H.264 was retained, so this measures no upscale or video re-encode.
Background analysis and other workstation load varied. All recorded UHD
outputs were 95,927,353 bytes, SHA-256
95d13100928fa5105232d7397f6f886120c0accb025b0a471b5a5a358cf9e5ae.
E is the last export build in this comparison. F changed only the playhead.

| Operation | Original | Updated | Time reduction |
|---|---:|---:|---:|
| Mixed timeline B → C, first writeback change only | 7.497 s | 7.784 s | −3.83% |
| UHD first export C → E, fresh app cache | 21.771 s | 13.426 s | 38.33% |
| UHD finalization estimate C → E | 18.014 s | 10.698 s | 40.61% |
| UHD repeat after autosave D → E | 3.673 s | 1.425 s | 61.21% |

Raw times in seconds. The last two columns use local time on December 27.

| Build / output | Start epoch | Seen epoch | Last media write | Publication ctime |
|---|---:|---:|---|---|
| B prior |1798393421.934443149|1798393429.431123882|11:43:48.469145483|11:43:49.417572453|
| C updated |1798393584.957583215|1798393592.741113155|11:46:31.723240766|11:46:32.733797969|
| C large1 |1798393764.656408051|1798393786.427429405|11:49:28.389817146|11:49:46.403693684|
| D large2 |1798394237.362379401|1798394250.521774784|11:57:20.017843771|11:57:30.490654490|
| D large2repeat |1798394294.893985757|1798394298.566824740|11:58:17.555143923|11:58:18.545133183|
| D large2warm |1798394315.459452847|1798394316.960146910|11:58:36.330722103|11:58:36.927933762|
| E large3 |1798394499.676005705|1798394513.101879871|12:01:42.379000447|12:01:53.076805891|
| E large3again |1798394525.341000865|1798394526.765700731|12:02:06.288072783|12:02:06.738657684|

C also had a repeat under concurrent external playback and compilation,
1798394182.011994588 to 1798394191.518750307. Excluded from comparisons.
The existing save-dialog polling procedure used the private Xvfb display.

```sh
"$xd" search --onlyvisible --name "^Export video$" windowfocus key ctrl+a type --delay 2 "$out";sleep .5; date +%s.%N; "$xd" key Return; for i in {1..1000};do if test -f "$out";then date +%s.%N;stat -c %s "$out";break;fi;sleep .02;done
stat -c '%s %w %y %z' "$out"
sha256sum "$out"
```

For the independent verification stage only, one [CPU and NVDEC run](uhd-decode.log)
each took 16.558 s and 18.856 s. A [concurrent run](uhd-split.log)
at a sync sample took 9.237 s (44.21% less than CPU alone). Counts were
2,000 plus 1,431 frames. This exercise used the following existing FFmpeg
checks with f pointing at large1.mp4.

```sh
for opt in "-hwaccel cuda -hwaccel_output_format cuda -extra_hw_frames 10" "";do echo "$opt"; time ffmpeg -nostdin -v error -xerror -err_detect explode -threads 8 -filter_threads 1 -nostats -stats_period 3600 -progress pipe:1 $opt -protocol_whitelist fd -i fd: -map 0:v:0 -map 0:a:0? -threads 1 -fps_mode passthrough -f null - < "$f"; done
time { ffmpeg -nostdin -v error -xerror -err_detect explode -threads 8 -filter_threads 1 -nostats -stats_period 3600 -progress pipe:1 -protocol_whitelist fd -i fd: -to 33.333333 -map 0:v:0 -map 0:a:0? -threads 1 -fps_mode passthrough -f null - < "$f" & a=$!
ffmpeg -nostdin -v error -xerror -err_detect explode -threads 1 -filter_threads 1 -nostats -stats_period 3600 -progress pipe:1 -hwaccel cuda -hwaccel_output_format cuda -extra_hw_frames 10 -ss 33.333333 -protocol_whitelist fd -i fd: -map 0:v:0 -map 0:a:0? -threads 1 -fps_mode passthrough -f null - < "$f"
wait "$a"; }
```

Linux preview builds, creator-render and creator-capture self-checks and
existing tests passed. For CC-08, the Windows build formerly failed on the
existing Explorer ABI declaration and call. Two scoped lint expectations
allow those operations on Windows. The rest of the desktop still rejects
unsafe code by default. The following cross-target checks are Rust type
checks only. Native linking, runtime capture, device-loss fallback, virtual
and physical audio, VideoToolbox/MLX, Windows 10/11 and macOS acceptance
are outstanding. No human UAT or status promotion.

```sh
cd prod
cargo test --locked --offline -p creator-ui --doc cc_052
cargo test --locked --offline -p creator-storage --test cc_036
cargo test --locked --offline -p creator-media --doc cc_041
for t in x86_64-pc-windows-gnu aarch64-apple-darwin;do LIBSQLITE3_SYS_USE_PKG_CONFIG=1 DOCS_RS=1 cargo +stable check --locked --offline --target "$t" -p creator-desktop -p creator-capture -p creator-render > /tmp/ccpn-$t 2>&1; grep '^error' /tmp/ccpn-$t|head;tail -1 /tmp/ccpn-$t;done
```

### Reproducing stalled progress and software encoding on an authored timeline

CC-213, CC-214, CC-214-sub-1 and CC-221. Same base revision, hardware,
isolated display and second preview build command as build F above.
Accelerated preference, 90% CPU and RAM. Private copy of the reported
project, SHA-256 407705c590c3fa257023259b976e62a44cda9bbc953a4b310733610aa0ce970e.
No user media is in this report. The native editor loaded the copied packet
and exported Maximum Quality 4K, H.264, quality 16, stereo AAC at 256 kbps.
The picture starts with a 290-frame gap, a 300-frame overlay and two
1080p60 cuts. The sound graph contains a separate audio source and silence.

The original GPU-preferred run used libx264 slow. The destination appeared
at 12:11:06.081806756 after staging began at 12:08:27.133531066. The
isolated F replay used the same software codec and filter script digest,
showed the same stationary progress indicator, and produced a byte-identical
23,690,895-byte file. The pre-existing job's verification and a later
build briefly overlapped this replay. No terminal export failure or
deadlock was reproduced. The problem was encoder selection and a lack
of intermediate progress. Later builds showed frame counts and actual
device use. OS cache uncontrolled, one observation per row, no aggregation.
All launches used fresh editor cache except J repeat. H cold was the
first CUDA scale use in this isolated profile, without flushing driver caches.

| Build | Desktop SHA-256 | Path |
|---|---|---|
| F | 0410b3bbf2e78cc483b7611d077ca0dfa027b666fb8ddd1b859dee44525f34dd | Software baseline |
| G | 24ddcefba01cd1627dd9e8c2895908a23b2f10d171219f8eda36d10d9c619ad5 | Host scaling, NVENC |
| H | 4d8f861c927e5fcb4a91ca3e23f37f3cada9c130d9ae91456cb3dcbe6d36a20f | CUDA Lanczos, NVENC |
| I | bf780252dc032878a3b7fa4a33a3dd9b0372acf0d0808f08a50553f2c2b55841 | Preparation before confirmation |
| J | 9951ee18f08023c5992d8e9702ca6d3e0c007717508943676b935184929cfd0d | Joined preparation and layer controls |

For each run use the private environment and native chooser workflow above.
The display timestamps below are December 27 local time from Linux stat.
The origin for the first interval is staged output file creation, after
input checks and setup. Its end is publication ctime. The other interval
starts just before confirming the save dialog and ends on observing the
destination, including time waiting for the existing job. The initial F
poll ended before the file appeared so only ctime is available for its end.
I's dialog was confirmed long after background work started.

```sh
"$xd" mousemove 1328 95 click 1 sleep .4 mousemove 1288 299 click 1 sleep .35 mousemove 1277 337 click 1
"$xd" mousemove 1283 486 click --repeat 24 --delay 25 5 sleep .4 mousemove 1197 537 click 1 sleep 1.2
# For J repeat, scroll to bottom and click Export at 1191 444.
"$xd" search --onlyvisible --name '^Export video$' windowfocus key ctrl+a type --delay 2 "$out"
sleep .5
date +%s.%N
"$xd" key Return
for i in {1..4000}; do if test -f "$out"; then date +%s.%N; stat -c %s "$out"; break; fi; sleep .02; done
stat -c '%w %y %z %s' "$out"
ffprobe -v error -show_entries stream=codec_name,width,height,duration,nb_frames,avg_frame_rate -of compact "$out"
ffmpeg -v error -i "$out" -map 0:a -c:a copy -f hash -hash sha256 -
```

| Build | Birth | Last media write | Publication | Confirm epoch | Seen epoch |
|---|---|---|---|---|---|
| F |12:11:02.376846948|12:13:51.319014721|12:14:00.176918662|1798395060.474288450|poll ended|
| G |12:14:27.431623103|12:14:51.404083647|12:15:00.391265678|1798395265.621445944|1798395300.421774005|
| H cold |12:16:12.905479309|12:16:42.766312835|12:16:52.287052242|1798395370.737702263|1798395412.301773929|
| H warm driver |12:17:11.984838632|12:17:29.934056881|12:17:39.502540221|1798395429.818800265|1798395459.511480475|
| I |12:19:42.287208702|12:20:00.346341519|12:20:13.433870937|1798395611.578711053|1798395613.459427659|
| J |12:28:15.284645583|12:28:33.591447058|12:28:43.522339364|1798396096.929807485|1798396123.538256788|
| J repeat |12:28:53.331233044|12:28:53.379343963|12:28:53.741228605|1798396131.950903747|1798396133.765958443|

| Operation | Original | Updated | Time reduction |
|---|---:|---:|---:|
| F → J, staged file creation to publication | 177.800 s | 28.238 s | 84.12% |

This comparison is a shared-machine observation with different encode
backends and a warm driver on J. The two confirmation intervals for J
were 26.608 and 1.815 seconds. I's 1.881 seconds after confirmation
excludes work done earlier. A fresh sub-20-second guarantee is unsupported.
The 91,435,559-byte GPU files H warm, I and both J runs had SHA-256
9ad2c1406df171b0f5f4f8c4038d8642b75570cae9a8b6b62c0c7397a53caf41.
F and I had the same AAC payload SHA-256
c2b5cef393156fb6ff12e364e918eb8e0d64bc6ae1a3a7f79a0d6a17577fdaf2.
ffprobe showed 3,008 video frames at 3840×2160, 60 fps and 2,351 AAC
packets. This establishes inventory and preservation of the existing
audio mix. It does not establish subjective quality or a separate mic
and computer sound recording.

### CC-30, CC-32, CC-33, CC-51 and CC-119 layer actions

Linux preview d18fdcfb7034a22fef816318ab3943656ed52b86de2994018d69899be83fd9ea
on a copy of the mixed timeline packet
820faa332d3a49aca8e5e58e2f34c36a5fa24cae5566470f91056abae434d704.
Selected Narration, renamed with Enter, cancelled deletion, confirmed
deletion and checked the other tracks. Added rows, renamed Audio 5 with
an outside click, used Undo/Redo, deleted the row and restored it with
Undo. Auto-save and reopening retained the renamed row and the removed
Narration. Changed from UHD preparation to custom 720p, verified 687
1280×720 frames and AAC in the resulting 11.45-second MP4. On J,
loss of window focus committed a new name, Ctrl+Z and Ctrl+Shift+Z
restored the two names. Escape cancelled editing. No layer latency
benchmark. [Inline editor](rename-layer.png) and [confirmation](delete-layer.png).

Repeated the existing Linux checks listed above plus
`cargo test --locked --offline -p creator-storage --doc cc_032`.
Five tests passed. The two foreign-target type checks used the same
stand-ins described above and do not qualify native builds or devices.

### CC-50, CC-51, CC-81, CC-82, CC-85 and CC-119 · Timeline range actions

On the same Linux preview setup, build
09a4e67d6f7c1f82fb712aec98f8f000d4576689851bfdd8d5cb0906d7bfc469
opened a private copy of the mixed 11.45-second packet. The
[Open Recent flyout](recent-menu.png) showed five entries. Back returned
to File. Selecting the first recent item reopened the packet.

With the numbered ruler at y=640, Shift-drag from x=360 to 580 selected
[all layers](select-all-layers.png). Delete presented
[the affected times](confirm-range.png) of 00:01.556 to 00:03.682.
Escape preserved the highlighted interval. Confirming on the second attempt
[closed the gap](ripple-all-layers.png) on the video, audio, music and
narration rows. Undo restored the original cut. Dragging from (570,753)
back to (345,720) with Shift, releasing Shift first, selected only
[Audio](select-one-layer.png) despite crossing into Video. The toolbar
Delete button prompted for 00:01.411 to 00:03.586 on Audio.
[The result](ripple-one-layer.png) kept music, narration and video in
place. Checked Undo, toolbar Redo and Auto-save. A click inside the
video followed by Delete requested separate clip confirmation. No media
was deleted on Escape. The Linux build
ca2dea6eef49ef384a6ec73118af2a7b6a151e63bae0fda5ec1d3a54e9decbd2
reopened the auto-saved copy with the split Audio row and presented
the single-row prompt on Backspace. These are interactive observations.
The timeline crate has no runnable doctests. No measured latency comparison
for these gestures, the menu or the export readings.

### CC-213, CC-214-sub-1 and CC-221 · Live resource strip

Build abbb5c99b60f9e7073b14898c26db0f73b65b2e589fa867cf01faf23e3098b4e
used the Linux setup, GPU preference, 4K project, export chooser and
ffprobe invocation described for J. With the editor plus its workers
running, the panel initially showed dashes. Live readings changed between
frames 1672 and 2790. Hover showed the requested policy, CPU edits,
CUDA scaling and NVENC. The published 3008-frame H.264 and 2351-packet
AAC file SHA-256 matched J. The GPU percentage covers the entire device.
This is a functional check, not a throughput measurement. Native device
readings on Windows, AMD and Apple silicon remain unverified.

The release-style preview build
ae9b211a6e79d6973a4fd5724fd4b8b014c063675fd13f3530e3669b400b565d
repeated both drags and the export. The selection screenshots above show
the final opaque highlight and caption contrast. [Video progress](export-readings.png)
and [file checks](export-writing.png) show the compact meter layout.
The final MP4 matched J byte for byte again.

### CC-40, CC-52 and CC-55 · Space shortcut

Linux optimized preview
8d7c522e378788ae96f65abf7091ba5212f71124ca3a6c976fe314e2bfdd4fe1
on the same private display, 11.447-second edited project, monitor muted.
Both click and keyboard playback reported unavailable audio before
connecting a private PipeWire null sink. With that sink, Space started
and paused playback. Clicked the ruler at (310,640), held Space 1.15 s
then released. The viewer showed Playing. Tapping Space showed Paused.
Entered “a b” in Search and the viewer stayed paused. Pressing Space
inside the clip delete confirmation left the prompt open. The shortcut
changes no saved state. No key-to-presentation benchmark. Five relevant
existing checks passed before the shortcut change. The final preview
build and Windows GNU and Apple silicon Rust checks passed. The latter
use the same native dependency stand-ins described above. Physical audio
and native input on those targets remain unverified.

### CC-30 / 32 / 33 / 52 / 81 / 82 / 84 / 85 / 119 / 214 · Shared timeline

Linux x86_64 preview, private Xvfb and independent local settings. Used a
copy of empty12.ccpro, an existing microphone FLAC and test.mp4. Music
started at zero. The second video began at 9.967 s on a 20.234 s ruler.
Added Video 2 and placed updated14.mp4 on it. Placed aurora.png on
Graphics. Checked Audio and Music in Combine. ffprobe reported stereo
pcm_f32le, 20.234 s. Undid and selected all five rows. ffprobe reported
1920×1080 H.264, 1215 frames, 20.250 s and stereo AAC, 20.234 s.
Undo and Redo restored the separate and combined placements respectively.
Saved and opened in a new process, played and paused via Space.

Final preview 0209a5386feb0276724b3b3d490f2ef7bbcca54d8bc9f8d3ed599f16141a49b5
also placed an unplaced original back on that timeline. Selected a range
across the video cut with both picture rows and sound. The linked mix
showed the same occurrence ID on primary picture and sound. ffprobe
reported 225 H.264 frames and stereo AAC. Repeated the range operation
after reopening, then checked Undo and Redo separately after saving.
See [the track picker and range mix](unified-tracks.png).
The reported lengths are media durations. No speed or latency comparison.
Windows GNU and Apple silicon Rust checks used native dependency stand-ins.
No native runtime, device or hardware acceleration qualification on those targets.

### Narration transport, silence and scroll · CC-49/52/64/119

Linux x86_64 optimized preview, desktop SHA-256
`43439afcd418215e7d29fbaf353bda83c0003e7b3b60d9139a886b32107cdfcb`.
Private Xvfb, copied range.ccpro with nine rows, private PipeWire and
WirePlumber policy with TestOut connected to TestMic. The first development
session could enumerate physical hardware and was stopped. The final check
used virtual devices only.

Three wheel steps reached the Narration row. It remained in view through
seeking, recording and clip placement. An off-origin right click showed
00:00.000. With no input the warning appeared, Stop and add refused the
take and left clip 3 intact. With the panel open a drag changed the start
to 00:02.916. During a 400 Hz diagnostic tone the transport reached
00:05.483 and Stop and add placed clip 5 at 00:02.916 with visible peaks.
FFmpeg astats on the 3.39 s FLAC showed -20.77 dBFS peak on both channels.
Narration uses picture-only monitoring to prevent speaker bleed. These are
functional observations, not latency measurements or physical headset UAT.
Windows GNU and Apple silicon targets passed Rust checks with native build
stand-ins. Native builds, live routes and physical A/V sync remain unverified.

### CC-193 / CC-49 · Personal backgrounds · 2026-12-28

On Linux x86-64, built the preview workspace using
`cmake -DJOBS=5 -P tools/ci/opencv.cmake` and opened the desktop with
`--reduced-motion` under a private D-Bus session and Xvfb at 1440 × 900.
Settings → Devices → My backgrounds accepted the existing
image 0.24.9 lossy_alpha.webp fixture and the project’s cc-pro-v7.png.
**Save name** stored Green Room and pressing Enter stored Studio.
Reselecting Green Room and saving defaults preserved the selected image
and both names and thumbnails after restarting. Checked Git exclusions
for both generated filenames. No original image or personal profile
data is in this evidence. The app’s camera test was not started.
Live compositing, camera-border inspection, Windows and macOS remain
unverified. No performance benchmark or human acceptance was recorded.
