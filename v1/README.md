# Content Creator Pro by Nexyra

Native Rust desktop workspace · 0.3.0 development build · GPL-3.0-or-later

[Open the ticket register](TASK_COMPLETION_LIST.md) · [Set performance budgets](docs/PERFORMANCE.md) · [Watch the launch](docs/preview/content-creator-pro-startup.mp4) · [Read the build record](docs/BUILD_RECORD.md) · [Find an implementation](planning/entrypoints.tsv)

![Native Settings and Performance tab](docs/preview/performance.png)

On first launch, **Tune performance** opens after the 2.250-second loading bar. **Match target** selects the lowest measured budget within 5% of peak scene-analysis speed. **Apply and continue** saves your choices. **Skip for now** keeps your current settings. Either choice dismisses setup for this user. To override later, use **File → Settings**, the sliders icon next to Record, or Ctrl+, on Windows and Linux and Command+, on Mac. The [Performance page](docs/PERFORMANCE.md) shows how the speedup is measured.

This version implements sampled media analysis, named SQLite projects, durable import and relink history, and portable project snapshots. Recording, interactive playback, timeline editing, speech recognition and delivery still need implementation. The included clips are opt-in development media. A new workspace stays empty.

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

**Decoder requirement.** Use a compatible FFmpeg 7 or later with the fd protocol and required decoders, either beside creator-analysis or at /usr/bin/ffmpeg on Linux. Use ffmpeg.exe on Windows. The media inspector can read headers without FFmpeg. The build never fetches drivers, speech models or a decoder. CUDA, MLX and GNU OpenMP are optional. Read [device installation and fallback](docs/ACCELERATORS.md) before packaging a native build.

The two nine-second references are HD and UHD. The second HD request above reuses the session cache. The last command temporarily lowers the work budgets. The first Cargo build can fetch dependencies. Once they are cached, add `--offline`.

For a smooth development preview, use the optimized profile. The workspace step matters because running the desktop package alone does not build the other executables.

```console
cargo build --locked --workspace --profile preview
cargo run --locked --profile preview -p creator-desktop
```

The navy launch screen cuts directly to Performance or the editor. The header, File menu and empty viewer reuse the transparent Nexyra | Content Creator Pro SVG. The window and top-left corner use the Revision 7 clapperboard. All app-rendered interface text uses the embedded Montserrat Medium face. Use `--reduced-motion` to move the graph crosshair immediately.

## 2. Explore the current controls

- **Import** picks an MP4, MOV, M4A or standard WAV file. Drop a single file directly or use Command+I on macOS and Ctrl+I on other systems. Select another imported entry to analyze it. The timeline shows sampled motion and audio peak levels. **Stop** cancels work and **Retry** can restart it.
- **File → Save Project** creates or reopens a named `.ccp` project with persistent history. **Open Project** also supports existing development `.ccplist` media lists; these remain separate from project databases.
- **Locate** reconnects the selected project source. **Relink folder** searches a selected directory and previews verified matching files. Choose candidates and **Apply relink** to commit one undoable edit. Wrong-content, changed, ambiguous and inaccessible files are reported while the saved source references remain intact.
- **File → Create portable project** saves a `.ccpbundle` containing the current revision, selected originals and authorized dependencies. Select individual originals, **Select all**, or **Snapshot only**. Open the bundle through **Open Project**, choose a new `.ccp` destination and locate any omitted originals before switching. Existing destination files are never replaced.
- **File → New Video** resets the workspace. A dirty media list offers Save, Discard and Cancel. Open, Save, New and Quit also use the platform command modifier with O, S, N and Q.
- **Timeline → Actions** opens a chooser. **More** reveals nested tools. Use Back, Close or Escape to leave the inspector. These controls expose planned edits. No selection expands automatically to the whole recording.
- **Record** shows setup preferences. The camera starts off. No device opens in this build. **Export** reports that rendering is pending.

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

Linux RPM and AppImage, Windows EXE and MSI, and the four macOS packages have Rust task boundaries only. All nine production artifacts still require release payloads, platform evidence and signing. See [the release table](planning/COVERAGE.md) and [CC-279](planning/tickets/CC-279.md).

## 5. Read the source material

- [Performance and streaming](docs/PERFORMANCE.md) includes CLI commands, budgeting rules, cancellation, limits and implementation handoffs.
- [Architecture and next integration steps](docs/ARCHITECTURE.md) explain the separation between running code and the ticket functions.
- [Engineering plan](planning/content-creator-pro-engineering-plan.md), [scope and decisions](planning/specifications/README.md) and [ticket coverage](planning/COVERAGE.md) preserve the original roadmap. Historic implementation descriptions refer to the earlier baseline.
- [Source-to-ticket crosswalk](planning/trace/source-to-ticket.csv) retains 7,837 source records. [Dependencies](planning/trace/dependencies.csv) retains 1,177 edges. The preceding web shell, executable guide and historical test scripts are outside this Rust source tree.
- [Revision 7](assets/brand/cc-pro-v7.svg) and [Concept 04](assets/brand/concept-04/README.md) ship with source artwork, exported PNGs, Montserrat Medium and notices. See [LICENSE](LICENSE) for workspace code. Fonts and third-party components retain their own terms.
