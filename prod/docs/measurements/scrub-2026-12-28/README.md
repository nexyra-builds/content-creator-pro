# Viewer seek profile and layer timing · 28 December 2026

CC-43, CC-52, CC-87 and CC-214. [Human UAT checklist](../../VIEWER_UAT.md)

## Scope

The command-line comparison uses the same FFmpeg 8.0.1 installation for both
paths. The original seek uses the preview filter from the local working tree
based on 655a615bf0e285ccdb5b831d7d9e586f806c94a5 before the five-second cache.
The candidate uses the MP4 segment command below, followed by a direct file
seek. Both are backend probes, independent of the Rust build. Native observations
use the modified working tree, Linux x86-64 Ubuntu 26.04, Cargo preview profile,
Iced software rendering in a private 1440 × 900 Xvfb display and a virtual audio sink.
Intel i9-11950H, 8 cores and 16 logical processors, 125 GiB RAM, RTX A3000
Laptop GPU with 6 GiB, driver 595.112.07. No page cache eviction or pinning.
Input had been probed and was read repeatedly. The temporary directory
used tmpfs. The project profile for successful Save and export used ext4.

The supplied timeline position 225.133 seconds less approximately 52.533 seconds
of preceding video gives 172.600 seconds in videogame1.webm (409454975 bytes,
SHA-256 047db55e9f976e197283a9caefecfc08b9042ad200fa0399c72e096d6f622368).
The 3836 × 1517 VP8 video has 4,623 packets with one marked keyframe.
Both direct jumps reported “Discarding interframe without a prior keyframe!”
and returned zero frames. Recovering the reference history from the beginning
requires processing over 3,200 packets. This accounts for a long delay
without establishing every component of the user-reported 30 seconds.

## Raw results

All times below are seconds. Single observations except where stated.
Wall time includes process launch. The concurrent pair ran to completion,
without cancelling the slower process.

| Operation | Wall | User | System | Peak KiB | Exit |
| --- | ---: | ---: | ---: | ---: | ---: |
| Direct CPU seek, no output | 0.18 | 0.07 | 0.10 | 59796 | 183 |
| Direct CUDA seek, no output | 0.66 | 0.13 | 0.49 | 330020 | 183 |
| Full prefix CPU | 16.55 | 91.09 | 0.77 | 158216 | 0 |
| Full prefix CUDA and download | 13.80 | 1.02 | 0.73 | 343828 | 0 |
| Concurrent CPU | 13.91 | 78.17 | 0.56 | 151344 | 0 |
| Concurrent CUDA and download | 15.90 | 0.96 | 1.93 | 344580 | 0 |
| Prepare 49 MP4 parts, approximately 139 MiB | 37.70 | 227.56 | 1.81 | 227480 | 0 |
| Prepared CPU seek 1 | 0.17 | 0.16 | 0.09 | 84500 | 0 |
| Prepared CPU seek 2 | 0.15 | 0.15 | 0.08 | 83696 | 0 |
| Prepared CPU seek 3 | 0.16 | 0.15 | 0.07 | 81888 | 0 |

Median prepared seek 0.16 seconds. Each successful seek emitted one 960 × 380
RGBA frame, 1,459,200 bytes. The three prepared outputs had identical SHA-256
789bab7a0699e8d74c330883e7ef4ef591bb950e170713faa316d329d0458c50.
The original CPU and GPU outputs differed bytewise. The prepared input
is lossy, scaled and sampled at 30 fps. These are different representations
of the same requested instant. No quality equivalence or physical screen
latency is claimed. An exploratory seek inside a whole-source concatenation
list failed to seek and cost several seconds. The implementation directly
selects a file or constructs a list beginning at that file.

Parallel readers did not reliably win on this dependent VP8 prefix.
The application uses a serialized, cancellable writer with bounded FFmpeg
decoder and encoder teams, and a reader independent of the writer.
Rayon could schedule independent inputs, but a second thread pool around
the codec would compete with it for cores. No OpenMP versus Rayon timing
comparison was made. The existing mapped frame cache handles repeated
scrubs. The proxy key is the verified source digest plus the source tick
divided by 240,000. At 90 minutes this means 1,080 files and 162,000
30 fps samples, independent of 60 fps source frame count. No 90-minute
or cross-platform latency qualification has been performed.

## Commands used

The shell variable d points to an empty scratch directory. The fixture
remains outside the repository. These are recorded profiling invocations.
The app uses approved input descriptors and its private directory.

```bash
/usr/bin/time -f 'wall=%e user=%U sys=%S maxRSS_KiB=%M status=%x' ffmpeg -hide_banner -nostats -nostdin -xerror -benchmark -copyts -start_at_zero -threads 6 -filter_threads 2 -noaccurate_seek -ss 172.583333 -i "$HOME/Videos/videogame1.webm" -an -vf "settb=1/720000,setpts=PTS-8284800*15,select='lte(pts,0)+gt(selected_n,0)',fps=60:start_time=0:round=up:eof_action=pass,trim=end_frame=1,scale=960:380:flags=fast_bilinear,format=rgba" -threads 1 -fps_mode passthrough -frames:v 1 -f rawvideo - > "$d/cpu.rgba" 2>"$d/cpu.log"; tail -6 "$d/cpu.log" |cut -c1-180; wc -c "$d/cpu.rgba"
/usr/bin/time -f 'wall=%e user=%U sys=%S maxRSS_KiB=%M status=%x' ffmpeg -hide_banner -nostats -nostdin -xerror -benchmark -copyts -start_at_zero -threads 1 -filter_threads 1 -hwaccel cuda -hwaccel_output_format cuda -noaccurate_seek -ss 172.583333 -i "$HOME/Videos/videogame1.webm" -an -vf "settb=1/720000,setpts=PTS-8284800*15,select='lte(pts,0)+gt(selected_n,0)',fps=60:start_time=0:round=up:eof_action=pass,trim=end_frame=1,hwdownload,format=nv12,scale=960:380:flags=fast_bilinear,format=rgba" -threads 1 -fps_mode passthrough -frames:v 1 -f rawvideo - > "$d/gpu.rgba" 2>"$d/gpu.log"; tail -6 "$d/gpu.log" |cut -c1-180; wc -c "$d/gpu.rgba"
/usr/bin/time -f 'wall=%e user=%U sys=%S maxRSS_KiB=%M status=%x' ffmpeg -hide_banner -nostats -nostdin -xerror -benchmark -copyts -start_at_zero -threads 6 -filter_threads 2 -i "$HOME/Videos/videogame1.webm" -an -vf "settb=1/720000,setpts=PTS-8284800*15,fps=60:start_time=0:round=up:eof_action=pass,trim=end_frame=1,scale=960:380:flags=fast_bilinear,format=rgba" -threads 1 -fps_mode passthrough -frames:v 1 -f rawvideo - > "$d/cpuFull.rgba" 2>"$d/cpuFull.log"; tail -6 "$d/cpuFull.log" |cut -c1-180; wc -c "$d/cpuFull.rgba"
/usr/bin/time -f 'wall=%e user=%U sys=%S maxRSS_KiB=%M status=%x' ffmpeg -hide_banner -nostats -nostdin -xerror -benchmark -copyts -start_at_zero -threads 1 -filter_threads 1 -hwaccel cuda -hwaccel_output_format cuda -i "$HOME/Videos/videogame1.webm" -an -vf "settb=1/720000,setpts=PTS-8284800*15,fps=60:start_time=0:round=up:eof_action=pass,trim=end_frame=1,hwdownload,format=nv12,scale=960:380:flags=fast_bilinear,format=rgba" -threads 1 -fps_mode passthrough -frames:v 1 -f rawvideo - > "$d/gpuFull.rgba" 2>"$d/gpuFull.log"; tail -6 "$d/gpuFull.log" |cut -c1-180; wc -c "$d/gpuFull.rgba"
mkdir -p "$d/proxy"; cd "$d/proxy"; /usr/bin/time -f 'wall=%e user=%U sys=%S maxRSS_KiB=%M status=%x' ffmpeg -nostdin -v error -xerror -threads 4 -filter_threads 1 -i "$HOME/Videos/videogame1.webm" -map 0:V:0 -an -sn -dn -vf "fps=30:start_time=0:round=up,scale=1280:720:force_original_aspect_ratio=decrease:force_divisible_by=2:flags=fast_bilinear,setsar=1,format=yuv420p" -c:v libx264 -preset ultrafast -crf 20 -threads 2 -bf 0 -g 15 -sc_threshold 0 -f segment -segment_time 5 -segment_format mp4 -reset_timestamps 1 part-%09d.mp4 2> "$d/build.log"
for n in 1 2 3; do
/usr/bin/time -f 'wall=%e user=%U sys=%S maxRSS_KiB=%M status=%x' ffmpeg -nostdin -hide_banner -nostats -xerror -benchmark -copyts -start_at_zero -threads 6 -filter_threads 2 -noaccurate_seek -ss 2.583333 -i part-000000034.mp4 -an -vf "settb=1/720000,setpts=PTS-124800*15,fps=60:start_time=0:round=up:eof_action=pass,trim=end_frame=1,scale=960:380:flags=fast_bilinear,format=rgba" -threads 1 -fps_mode passthrough -frames:v 1 -f rawvideo - > "$d/seek$n.rgba" 2>"$d/seek$n.log"
tail -c 185 "$d/seek$n.log"; done; wc -c "$d"/seek*.rgba
(/usr/bin/time -f 'wall=%e user=%U sys=%S maxRSS_KiB=%M status=%x' ffmpeg -hide_banner -nostats -nostdin -xerror -benchmark -copyts -start_at_zero -threads 6 -filter_threads 2 -i "$HOME/Videos/videogame1.webm" -an -vf "settb=1/720000,setpts=PTS-8284800*15,fps=60:start_time=0:round=up:eof_action=pass,trim=end_frame=1,scale=960:380:flags=fast_bilinear,format=rgba" -threads 1 -fps_mode passthrough -frames:v 1 -f rawvideo - > "$d/cpuRace.rgba" 2>"$d/cpuRace.log") &
(/usr/bin/time -f 'wall=%e user=%U sys=%S maxRSS_KiB=%M status=%x' ffmpeg -hide_banner -nostats -nostdin -xerror -benchmark -copyts -start_at_zero -threads 1 -filter_threads 1 -hwaccel cuda -hwaccel_output_format cuda -i "$HOME/Videos/videogame1.webm" -an -vf "settb=1/720000,setpts=PTS-8284800*15,fps=60:start_time=0:round=up:eof_action=pass,trim=end_frame=1,hwdownload,format=nv12,scale=960:380:flags=fast_bilinear,format=rgba" -threads 1 -fps_mode passthrough -frames:v 1 -f rawvideo - > "$d/gpuRace.rgba" 2>"$d/gpuRace.log") &
wait
```

## Native observations

- A direct seek to 02:52.683 in the single WebM opened part-000000034.mp4
  while later parts were still being produced. A separate Play observation
  near that point used a monitor list starting at part 34 and advanced the
  counter. The earlier build ran a competing indexer on import. Scheduling
  the part writer before the initial picture removed that duplicate in
  the repeated Linux observation.
- Hover showed Speed, Quality and Background. The 480p choice updated the
  chip. Selecting #333333 produced a neutral surround. The app's own
  composition and any bars already encoded inside the picture remain visible.
- The existing prod/target/rec-native-O02w/Recording-HD.mp4 was 2.900 s.
  Selecting 2× showed 1.450 s. A native High Quality MP4 export completed
  verification. FFprobe reported H.264 1920 × 1080 and AAC, each 1.450 s.
  The initial temporary profile on tmpfs was rejected by the existing
  project store filesystem check. The isolated ext4 profile succeeded.
- The controls, proxy and export observations used successive local preview
  builds. The last changes preserve hover across a layer edit, identify
  shard use in diagnostics, and select 720p for prepared Auto seeks when
  the hardware budget permits. These are separate from the backend samples.
- The original Help card and the Logs side panel were exercised with curl
  absent from the process path. Help retained its own draft. A selected
  scheduler entry appeared in the Logs preview. No remote issue or comment
  was sent. No live credential validity or permission was established.

