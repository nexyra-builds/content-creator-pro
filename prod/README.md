# Content Creator Pro by Nexyra

Native Rust desktop workspace · 0.3.0 development build · GPL-3.0-or-later

[Open the ticket register](TASK_COMPLETION_LIST.md) · [Set performance budgets](docs/PERFORMANCE.md) · [Watch the launch](docs/preview/content-creator-pro-startup.mp4) · [Read the build record](docs/BUILD_RECORD.md) · [Find an implementation](planning/entrypoints.tsv)

![Native Settings and Performance tab](docs/preview/performance.png)

On first launch, **Tune performance** opens after startup preparation and the minimum 2.250-second loading interval. Hardware discovery, preference loading and first-run calibration run behind the fullscreen loading layer. **Match target** selects the lowest measured budget within 5% of peak scene-analysis speed. **Apply and continue** saves your choices. **Skip for now** keeps your current settings. Either choice dismisses setup for this user. To override later, use **File → Settings**, the sliders icon next to Record, or Ctrl+, on Windows and Linux and Command+, on Mac. The [Performance page](docs/PERFORMANCE.md) shows how the speedup is measured.

This version implements sampled media analysis, source playback, `.ccpro` project packets, durable import/relink history, automatic saves and retained project versions. CPU export is connected for supported scenes; the remaining timeline, recording, speech and advanced delivery requirements are tracked separately. The included clips are opt-in development media. A new workspace stays empty.

## 1. Build the native shell

Install Rust with [rustup](https://rustup.rs/). The repository pins Rust 1.100.1, Rust 2024 and rustfmt. Use the host linker and SDK for your target. Linux needs a C toolchain, a desktop session and an active XDG file portal for the native picker. Windows uses the MSVC build tools and Windows SDK. macOS uses the Xcode command line tools. Only Linux x86-64 compiled in this handoff.

From the folder containing this README, build every workspace member so that the desktop can find its sibling media worker.

```console
cargo build --locked --workspace
cargo run --locked -p creator-desktop -- --self-check
cargo run --locked -p creator-desktop -- --probe docs/media/hd.mp4
cargo run --locked -p creator-desktop -- --performance
cargo run --locked -p creator-desktop -- --analyze docs/media/hd.mp4 --also docs/media/hd.mp4
cargo run --locked -p creator-desktop -- --analyze docs/media/uhd.mp4 --cpu --cpu-percent 25 --ram-percent 50
```

**Media runtime requirement.** Use compatible FFmpeg and FFprobe 7 or later with the `fd` protocol and the required codecs, beside the workers or at `/usr/bin/ffmpeg` and `/usr/bin/ffprobe` on Linux. Use `.exe` executables on Windows. Inspection validates actual stream metadata and decoding through the media worker; SVG uses the bounded local renderer. The build never fetches drivers, speech models or a decoder. CUDA, MLX and GNU OpenMP are optional. See [local dependencies](../CONTRIBUTORS.md), [media support](docs/UNIVERSAL_MEDIA_IMPORT.md) and [device installation and fallback](docs/ACCELERATORS.md). Installer development remains deferred.

The two nine-second references are HD and UHD. The second HD request above reuses the session cache. The last command temporarily lowers the work budgets. The first Cargo build can fetch dependencies. Once they are cached, add `--offline`.

For the same native PiP tracking as installer builds, run `cmake -P ../tools/ci/opencv.cmake` from this directory and launch `target/preview/creator-desktop` directly. The script needs CMake 3.22+, a C++ compiler and libclang. It checks the pinned OpenCV source archive, builds static core, imgproc and video libraries and enables `creator-capture/opencv-pip`. Set `LIBCLANG_PATH` to the directory containing libclang if detection fails. The plain Cargo workspace commands below rebuild the worker with the simpler presenter mask.

For a smooth development preview, use the optimized profile. The workspace step matters because running the desktop package alone does not build the other executables.

```console
cargo build --locked --workspace --profile preview
cargo run --locked --profile preview -p creator-desktop
```

The navy launch screen cuts directly to Performance or the editor. The header, File menu and empty viewer reuse the transparent Nexyra | Content Creator Pro SVG. The window and top-left corner use the Revision 7 clapperboard. All app-rendered interface text uses the embedded Montserrat Medium face. Use `--reduced-motion` to move the graph crosshair immediately.

## 2. Explore the current controls

- **Import** accepts common image, audio and video formats, including PNG/JPEG/WebP/GIF/SVG/TIFF/BMP/AVIF, MP3/WAV/AAC/FLAC/OGG/M4A/AIFF/OPUS and MP4/MOV/MKV/AVI/WebM/MPEG/M4V, subject to the installed runtime's codec support. Actual content is inspected independently of the extension. Drop a single file or use Command+I on macOS and Ctrl+I on other systems. Select an entry to preview/analyze it. **Stop** cancels work and **Retry** can restart it. See [the implemented routes and limitations](docs/UNIVERSAL_MEDIA_IMPORT.md).
- **File → Save / Save As** writes a self-contained `{project_name}.ccpro` packet with the current authored revision, media originals and permitted dependencies. The open session retains its undo history; reopening a packet restores its saved revision. **Open Project** also accepts legacy `.ccp` databases and `.ccplist` media lists. See [project packets](docs/CCPRO_PROJECTS.md) and [local double-click registration](../CONTRIBUTORS.md#project-packets-and-double-click-opening).
- **Auto Save** defaults to on and preserves explicit saved preferences. A thin white bottom bar identifies the packet being saved. **Versionized Video States** retains up to 12 changed project snapshots on a launch-anchored five-minute cadence, independently of Auto Save; selecting one preserves the current state before restoration. [The persistence inventory](../docs/PROJECT_STATE_PERSISTENCE.md) distinguishes authored state from local settings, caches and remaining gaps.
- **Locate** reconnects the selected project source. **Relink folder** searches a selected directory and previews verified matching files. Choose candidates and **Apply relink** to commit one undoable edit. Wrong-content, changed, ambiguous and inaccessible files are reported while the saved source references remain intact.
- **File → Create portable project** saves a `.ccpbundle` containing the current revision, selected originals and authorized dependencies. Select individual originals, **Select all**, or **Snapshot only**. Open the bundle through **Open Project**, choose a new `.ccp` destination and locate any omitted originals before switching. Existing destination files are never replaced.
- **File → New Video** resets the workspace. A dirty media list offers Save, Discard and Cancel. Open, Save, New and Quit also use the platform command modifier with O, S, N and Q.
- **Timeline → Actions** opens a chooser. **More** reveals nested tools. Use Back, Close or Escape to leave the inspector. These controls expose planned edits. No selection expands automatically to the whole recording.
- **Record** shows setup preferences. The camera starts off. No device opens in this build. **Export** offers editable presets, dimensions, frame rate, codec, video/audio quality and bitrate controls for MP4, MOV and WebM. CPU rendering uses verified originals and validates the staged output before publication. Unsupported authored effects fail explicitly; advanced delivery and native platform qualification remain open.

These control paths are implemented in Rust. Live window input and system dialogs still need native verification. The [build record](docs/BUILD_RECORD.md) distinguishes observed results from compiled code.

The CC-35 and CC-36 regression suite exercises relink identity, persistent undo, portable round trips and failure handling. Build the existing metadata worker before running the tests:

```console
cargo build --locked -p creator-render
cargo test --locked -p creator-storage --tests
```

Storage fixtures use private directories in the crate's checkout because the project writer requires a durable local filesystem; a memory-backed temporary directory is deliberately rejected. Cached builds can add `--offline` to both commands.

## 3. Pick up a Jira ticket

For example, to implement the pointer pulse, start with CC-91.

```console
cargo run --locked -p creator-plan -- CC-91
```

1. Read [CC-91](planning/tickets/CC-91.md), including its dependency on [CC-90](planning/tickets/CC-90.md). Open [pulse_pointer_hotspot](crates/creator-graphics/src/cc_091.rs). The typed inputs, outcome, six numbered instructions and failure conditions sit directly above the function.
2. Check [the shared domain values](crates/creator-contracts/src/domain.rs) and [the integration guide](docs/ARCHITECTURE.md). Decide which types must become stricter before connecting the function. Keep the pointer tip fixed while the arrow scales, and keep the camera transform separate.
3. Replace the pending return with real domain logic. Keep its ticket ID and numbered requirements in Rustdoc. Connect the call to the relevant worker and desktop command. An internal helper does not establish an end-to-end feature.
4. Update [progress.tsv](planning/progress.tsv) with actual behavior, remaining work and a workspace-relative evidence file. Use real tab separators. If a module moves, update [entrypoints.tsv](planning/entrypoints.tsv).
5. Regenerate the register and ownership maps. Review the changed files with the implementation.

```console
cargo fmt --all
cargo build --locked --workspace
cargo run --locked -p creator-plan -- --write
```

The Rust planner reconciles the 279 keys, recorded functions and 1,673 numbered instructions. It rebuilds [TASK_COMPLETION_LIST.md](TASK_COMPLETION_LIST.md), [checklist.tsv](planning/checklist.tsv) and [file-to-ticket.tsv](planning/file-to-ticket.tsv). It works locally and never changes a remote Jira instance. The original Jira import remains in [planning](planning/content-creator-pro-jira-import.csv).

## 4. Package a Linux development build

On an amd64 Debian-family build host with `/usr/bin/readelf` and `/usr/bin/dpkg-deb`, use a fresh output directory.

```console
cargo build --locked --workspace --profile preview
cargo run --locked -p creator-pack -- --linux-deb target/preview dist
```

Adjust the input folder if you set `CARGO_TARGET_DIR`. The packager refuses to overwrite an existing package. The current DEB needs glibc 2.39 or newer, FFmpeg 7 or later, and the desktop dependencies listed in its control file. It is unsigned and intended for local development. Its extracted launcher was inspected without modifying the host's installed packages.

The authorized [installer CI workflow](docs/INSTALLER_CI.md) builds a Debian amd64 DEB, Windows x64 NSIS EXE and Apple silicon DMG after updates to main and publishes a complete preview set to the separate installer repository. Optional credentials enable Windows signing and Apple notarization. Native CI and installation qualification remain distinct from implementing the scripts. RPM, AppImage, managed MSI/PKG and Intel Mac automatic delivery remain outside this change. See [the release table](planning/COVERAGE.md) and [CC-279](planning/tickets/CC-279.md) for the full production requirements.

## 5. Read the source material

- [Performance and streaming](docs/PERFORMANCE.md) includes CLI commands, budgeting rules, cancellation, limits and implementation handoffs.
- [Architecture and next integration steps](docs/ARCHITECTURE.md) explain the separation between running code and the ticket functions.
- [Engineering plan](planning/content-creator-pro-engineering-plan.md), [scope and decisions](planning/specifications/README.md) and [ticket coverage](planning/COVERAGE.md) preserve the original roadmap. Historic implementation descriptions refer to the earlier baseline.
- [Source-to-ticket crosswalk](planning/trace/source-to-ticket.csv) retains 7,837 source records. [Dependencies](planning/trace/dependencies.csv) retains 1,177 edges. The preceding web shell, executable guide and historical test scripts are outside this Rust source tree.
- [Revision 7](assets/brand/cc-pro-v7.svg) and [Concept 04](assets/brand/concept-04/README.md) ship with source artwork, exported PNGs, Montserrat Medium and notices. See [LICENSE](LICENSE) for workspace code. Fonts and third-party components retain their own terms.
