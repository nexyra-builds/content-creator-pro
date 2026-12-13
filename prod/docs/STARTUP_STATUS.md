## Retained development baseline and current integration

The table below retains earlier development observations, with dated startup
updates. Its old unverified/headless statements are historical; current
2026-12-13 integration evidence is summarized after the table and in
`docs/PROJECT_VERSIONING_MEDIA_EXPORT.md`. Installer development remains deferred.

The current source is a Rust starting point. The following observations apply to the 0.3.0 development build. A successful build alone never closes a ticket.

| Original tickets | Delivered behavior | Scope of evidence |
|---|---|---|
| CC-08, CC-47, CC-55 | The first native window requests fullscreen at creation, before its initial application surface is presented. Escape dismisses overlays first and restores the resizable window at the editor root. | A 2026-12-13 native Wayland trace observed initial 2560 × 1440 logical geometry and a 3840 × 2160 first buffer, without a smaller application configure. Windows/macOS and X11 window-manager presentation still need native qualification; this is not human UAT. |
| CC-08, CC-48 | Navy launch layer with the transparent original on-dark SVG centered in a 60% wide box. The white line uses the same 20% gutters and tracks preparation stages plus a 2.250-second minimum display interval. | Rendered offscreen at 1440 × 900. The line is three physical pixels high. A status label identifies pending preparation; the logo is static. Timed redraws stop after the minimum interval while background completion remains event-driven. |
| CC-08, CC-58, CC-61 | Hardware/device discovery, display/editor/shortcut preferences and first-run calibration settle behind the loading layer before a direct transition to Performance or the editor. Error paths keep existing fallback/status behavior. Apply or Skip acknowledges setup per user. File → Settings opens the page later. | Rendered the app views offscreen. Live startup timing, saving, dismissal and reopening require user acceptance. |
| CC-47, CC-48, CC-49 | Software drawing scales SVGs, canvas paths, labels and clipping consistently. | Rendered the empty editor offscreen at 150% with a 2048 × 1128 logical viewport. Native monitor changes and pointer alignment remain unverified. |
| CC-48, CC-50, CC-51 | Montserrat Medium 500 for interface text. The wide header, empty viewer and File menu share the Nexyra &#124; Content Creator Pro SVG. The Revision 7 icon stays at the top left. | Rendered the editor and Performance panel offscreen at 1440 × 900. Live menu interaction, GPU display and export isolation remain unverified. |
| CC-04, CC-08, CC-84 | Offline media inspection through a separate Rust worker. | Working for both nine-second MP4 reference files on the Linux build host. Playback has a separate transport. |
| CC-40, CC-52 | Play an explicitly imported source in the viewer. Inspection and In/Out are local to the viewer. Live pictures fit within 1280 × 720. The original stays unchanged. | Linux tests used a timed virtual audio device. A native display, speakers and edited sequence playback remain unqualified. Build with ALSA development files on Linux. Playback needs FFmpeg and FFprobe with the fd protocol next to the desktop executable or in /usr/bin on Linux. |
| CC-04, CC-44, CC-45, CC-119, CC-142 | Local FFmpeg streams, sampled cover, audio peaks and motion bins. The editor can cancel a selection, discard outdated results and reuse a memory-mapped summary. | The extracted Linux launcher analyzed both HD and UHD sources. The second HD request hit the cache. The native media view was rendered offscreen. Live cancellation and long recordings remain unverified. |
| CC-45, CC-131–CC-135 | Performance starts at 80% on fresh profiles. Compare local scene-analysis speeds, match the recommended budget or adjust CPU, RAM and scoring policy independently. | The Linux CPU renderer displayed a measured curve, CPU fallback and device status. NVIDIA and Apple hardware and full-stream speedups remain unverified. |
| CC-139, CC-143, CC-144 | Optional CUDA and MLX-C scene-score adapters and CPU fallback. | CPU fallback observed on Linux. No compatible NVIDIA or Apple hardware was present. No acceleration claims for capture, codecs, audio or speech. |
| CC-11–CC-13 | Unsigned development DEB containing the editor and four workers. | Built, inspected and extracted. Ran the extracted launcher. No system installation or clean-machine qualification. |
| CC-50, CC-51, CC-53–CC-55 | Media-list files, picker, search, chooser and nested navigation. | Source compiled. OS dialogs and live interaction remain unverified in this headless environment. |
| CC-35, CC-32, CC-33 | Locate and folder previews verify moved originals; Apply changes locations with persistent undo and redo. | Five Rust regression tests passed for identity, metadata, hash filtering, ambiguity, cancellation, post-preview change, history across reopen and v2 document compatibility. Native picker interaction remains for UAT. |
| CC-36, CC-30, CC-32 | Selected-original and snapshot-only portable projects preserve authored dependencies and reopen into fresh validated projects. | One Rust regression test passed with rich project round trips, omitted-original resolution, dependency preservation, tamper rejection, cancellation, symlinks and destination preservation. Native transfers across operating systems remain for UAT. |

The startup details above refine the original tickets. They do not add Jira numbers or change the release gates. See `docs/BUILD_RECORD.md` for exact observations and `planning/file-to-ticket.tsv` for ownership of supporting files.

### Integration verified on 2026-12-13

- The locked full-workspace preview build and optional GPU UI compilation pass
  without warnings. Existing canonical, persistence, render and audio checks
  pass; no new tests were authored.
- Linux virtual-display native Import → Save As → reopen → Export passed.
  New packets preserve the original media display name, reopened jobs analyze
  normally, and a 540-frame 1080p60 H.264/AAC MP4 passed complete independent
  decoding before atomic publication. See `docs/EXPORT_IMPLEMENTATION.md`.
- File/State Manager/Help use transparent 12-logical-pixel text at opacity
  0.5 normally and 1.0 on hover/press, with equal 10-logical-pixel gaps. File’s
  existing 10-logical-pixel left inset and aligned flyouts are preserved; Auto Save is
  default-On with a right-aligned toggle. Performance cards align and the
  wide hardware-details viewport is independently scrollable at 110 logical
  pixels. The local `.ccpro` association now uses the approved CC Pro icon.
- Current Linux measurements and exact limits are in `docs/UI_LATENCY.md`.
  Native Windows/macOS, physical display pacing, hardware codec parity,
  real-time 4K and human UAT remain unqualified.

These scoped observations do not close additional tickets or replace their
complete requirements. Current counts and remaining work follow below.
