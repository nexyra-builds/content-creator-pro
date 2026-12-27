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
