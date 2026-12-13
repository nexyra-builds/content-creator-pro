# Native project/import/export workflow — 2026-12-13

This is one actual Linux GUI workflow observation, not human UAT, a new test
case, an isolated throughput benchmark or cross-platform qualification.

## Result

The running preview application imported existing `docs/media/hd.mp4` through
its parented GTK chooser, saved `target/export-profile/Named-Export.ccpro`,
closed and reopened that packet, retained the `hd.mp4` display name, completed
analysis and exported through the actual Export panel/destination chooser.
`final-export-complete.png` shows its successful completion and output actions.
`fresh-named-save.png` and `fresh-named-reopen.png` retain the name round trip.

The published `target/export-profile/outputs/final-1080p60.mp4` contains:

- H.264, 1920 × 1080, exactly 60/1 FPS, 540 decoded frames, 9.000000 seconds.
- AAC, stereo, 48,000 Hz, 9.000000 seconds.
- 65,731 bytes; SHA-256
  `5622245bde4ac2d7f1f3bced0bb941c6916f59b9ddf361a9f3cbd327609133b7`.

Internal independent frame/inventory inspection, strict full A/V decoding and
streamed decoded-audio PTS/sample coverage all passed before the successful
`renameat2(..., RENAME_NOREPLACE)` publication in `final-export.trace`.
An additional direct full FFmpeg decode exited 0 with no diagnostics; retained
files are `final-output.json` and `final-full-decode.log`.

The original media's SHA-256 remained
`a724614f48670f2e2fa2c486c79c50b1b29ec5539bdd8f0ffc4220ae82300ab0`.
The saved packet's SHA-256 is
`4d65ea17ef9ff6d1dfe2c4f72b2077601d7f49e434a115189aa3ec1cd5f36d16`.
The fixture is a small synthetic timing/audio clip, not representative complex
camera footage or a many-layer authored project.

## Exact environment and invocation

Repository HEAD: `9103e24b4659934e14be4efa250c55772cad1f30`, plus the working
changes identified by `final-source-and-binary-sha256.txt`. Final locked offline
workspace preview build passed with zero warnings/errors. The full build took
15.82 seconds; the last display-label guard required an 8.07-second incremental
workspace build, also clean. These build times are not runtime benchmarks.

Linux x86_64, Intel i9-11950H, 8 cores / 16 logical CPUs, 131,073,440 KiB RAM;
FFmpeg 8.0.1-3ubuntu2+esm5. Performance settings retain CPU 80%, RAM 80%, device
preference `accelerated`. Actual export used the qualified CPU route with
12 threads; no GPU codec acceleration is claimed.

Xvfb used `:98`, 1920×1080×24; the app client was 1536×1152. GTK's native file
chooser ran through a private D-Bus session, with this private portals.conf:

```ini
[preferred]
default=gtk
org.freedesktop.impl.portal.FileChooser=gtk
```

The final launch from `prod/` was:

```bash
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET \
  DISPLAY=:98 GDK_BACKEND=x11 XDG_CURRENT_DESKTOP=XFCE \
  XDG_CONFIG_HOME=/home/linux/Desktop/nexyra/content-creator-pro/prod/target/export-profile/fresh-config \
  LD_LIBRARY_PATH=/tmp/ccpro-ui-tools/extracted/usr/lib/x86_64-linux-gnu \
  RUST_BACKTRACE=full dbus-run-session -- \
  strace -f -ttt -T -s 512 \
  -e trace=execve,rename,renameat,renameat2,link,linkat \
  -o docs/measurements/export-workflow-2026-12-13/final-export.trace \
  ./target/preview/creator-desktop --open target/export-profile/Named-Export.ccpro
```

The real native controls were operated with xdotool; chooser windows were
explicitly focused before typing their paths. No application harness or test
case was authored. The export used unchanged High Quality (1080p) defaults:
MP4/H.264, 60 FPS, CRF 20, medium compression, AAC 192 kbps stereo/48 kHz.

Independent output verification from `prod/`:

```bash
ffprobe -v error -count_frames \
  -show_entries stream=codec_type,codec_name,width,height,avg_frame_rate,nb_read_frames,sample_rate,channels,time_base,duration:format=duration,size \
  -of json target/export-profile/outputs/final-1080p60.mp4
ffmpeg -nostdin -v error -xerror -err_detect explode -threads 1 \
  -i target/export-profile/outputs/final-1080p60.mp4 \
  -map 0:v:0 -map '0:a:0?' -threads 1 -f null -
```

## Timing limits

`final-observation.json` retains one raw diagnostic observation: 23.071 seconds
from destination confirmation to atomic publication, including 22.271 seconds
from encoder process launch to publication. The latter includes video rendering,
audio mixing/encoding and full independent validation. Process tracing confirms
34 bounded video decode batches and 9 audio decode chunks for the 540-frame,
9-second export. The app had fresh in-process batch caches; OS file caches were
warm from prior diagnostic attempts. Concurrent existing workspace checks and
strace overhead make this a shared-host workflow observation, not isolated
throughput. It does not measure physical display/input latency.

A comparable successful baseline is unavailable: the preserved earlier desktop
(SHA-256 `ab5312c0e9651c1a533f3275aeb9e979d44cde98b91139984da4d1447074bb48`)
rejects this selected-source route before encoding. `runtime-fixes.md` records
the actual native-clock, fd-protocol and intermediate timestamp defects fixed
while following the workflow. No export time reduction or real-time claim is
made from these observations. Windows/macOS, other codec combinations, 4K,
authored effects and native-player acceptance retain their documented limits.
