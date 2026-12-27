# Development build record

10 December 2026 · Content Creator Pro by Nexyra · 0.3.0 · CC-01, CC-02, CC-04, CC-08, CC-09, CC-11–CC-13, CC-44–CC-45, CC-47–CC-50, CC-54, CC-58, CC-84, CC-119, CC-131–CC-135, CC-139, CC-142–CC-144

## CC-49, CC-58, CC-61, CC-132 and CC-133 · Display and setup revision

Built the locked preview workspace on Linux and compiled the optional `gpu-ui` desktop feature. Rendered [Performance](preview/performance.png) using the local analysis worker and [the editor](preview/editor.png) with the software renderer. The [first-launch illustration](preview/content-creator-pro-startup.mp4) uses 2.250 seconds of rendered splash frames followed by the rendered Performance still. It illustrates the sequence and does not record live timing. A separate design export used a 3072 × 1692 physical viewport at 150% scale. The application preview command retains its original 1440 × 900 viewport.

The editor layout and the calibration curve were inspected offscreen. Interactive startup, saving and reopening preferences, native window events, NVIDIA and MLX execution remain for user acceptance. No tests were written, modified or run. No installers were built.

## Earlier build record

Debian 13 x86-64, rustc and Cargo 1.100.1, Iced 0.13.1 software rendering and local FFmpeg 7.1.6. Built 33 workspace packages with the recorded lockfile. Formatting and compilation completed without warnings in the final runs. No tests were written or run. Measurements below came from normal CLI operations on local media.

```console
cargo fmt --all -- --check
cargo build --workspace --locked --offline
cargo build --workspace --locked --profile preview --offline
cargo run --locked --offline -p creator-plan -- --write
```

The [Rust packaging tool](../tools/creator-pack/src/main.rs) produced an unsigned Linux amd64 DEB. It inspected ELF symbols and packaged the desktop, four workers, launcher, artwork and notices. The extracted launcher ran the metadata and analysis workers. Its dependencies include glibc 2.39 or newer and FFmpeg 7 or newer. The package recommends libgomp1. Release contacts, distribution licensing checks, signatures and clean-machine acceptance remain open. No system package was installed.

| Artifact | SHA-256 |
|---|---|
| DEB 0.3.0~dev1 | `7a35a6617893da8ed87badceb4755b5d171ea228b58de9c304ab1a2457b62cf2` |
| creator-desktop | `c878aeb0853df93537efda5f4dd5b95c099c63613c31a4139959bdabd9250b0f` |
| creator-analysis | `6f59a20d2e9bdebb4ed66ac6ee03ba4a4cf7ca04ffd1e3447fb0db1024a96736` |
| [HD](media/hd.mp4) | `a724614f48670f2e2fa2c486c79c50b1b29ec5539bdd8f0ffc4220ae82300ab0` |
| [UHD](media/uhd.mp4) | `df55ffac3e4c19fe4922a9f52f5142c1b4f03d3a263b4f7780a7a7c79945e8f1` |
| Original 0.1.0 source, previously reconciled with [input hashes](../planning/trace/input-hashes.json) | `ec3f5d756108617c9181ee39cfe4e1d587c1220a5a1a19cb93940c2ff9a7b5ca` |

## Observed work from the extracted package

The desktop saw 9 logical CPUs and 10,451,398,656 bytes of RAM. Auto requested 8,361,118,924 bytes. At the HD admission snapshot only 7,164,750,643 bytes were budgeted after the available-memory reserve. These values are scheduling inputs. They are not peak-RSS measurements.

| Input and policy | Actual work | Single observation |
|---|---|---|
| [HD first request](measurements/results.jsonl) · 1920 × 1080 · Auto 80/80 | Seven CPU slots. Video and audio overlapped. A private two-worker Rayon group processed image batches. 36 sampled frames and 144,043 mono audio samples. | 357,469 µs request, of which the analysis worker reported 345 ms. One mapped entry charged 197,125 bytes. |
| [Same HD source](measurements/results.jsonl) · same process | The mapped session entry was reused. The original worker duration remains in the cached report. | 276 µs lookup and result processing after header inspection. |
| [UHD](measurements/uhd.json) · 3840 × 2160 · CPU only 25/50 | Two slots and a 5,225,699,328-byte RAM target. Sequential audio and video. Serial plane conversion. 36 sampled frames and 144,043 audio samples. | 1,685,137 µs request. The worker reported 1,672 ms. |
| Prefer device | No usable CUDA driver. The probe reported a CPU selection with its reason. | No physical accelerator timing. |

The two nine-second clips are developer references. Their supplied image content has little variation. No scene candidates were emitted. Audio includes decoder padding. These are isolated observations for the 4 Hz overview and mono 16 kHz waveform. They do not measure full-rate UHD playback, a 60 fps export, sustained UI latency or end-to-end startup time. The inputs and policies differ, so their timings cannot establish a parallel speedup.

The corresponding arguments follow. The second pair was run with its own temporary XDG configuration directory. A second process loaded the saved policy without flags.

```console
content-creator-pro-development --performance --prefer-device
content-creator-pro-development --analyze docs/media/hd.mp4 --also docs/media/hd.mp4
content-creator-pro-development --performance --cpu --cpu-percent 25 --ram-percent 50 --save
content-creator-pro-development --analyze docs/media/uhd.mp4
```

## Display and platform limits

The earlier [media view](preview/analysis.png) used the previous startup recording combined with the reference HD file's audio, imported explicitly.

The host has no graphical display session. Keyboard, pointer interaction, live cancellation, watchdog recovery, signed bundles, native Windows and macOS builds, GPU execution and clean-machine installs remain unverified. GNU OpenMP was unavailable to the loader because the mounted library path did not have the required root ownership. The Rayon fallback ran. Windows and Mac have source-level implementations only. See [remaining release gates](ARCHITECTURE.md) and [hardware scope](ACCELERATORS.md).

## CC-01 · Original 0.1.0 baseline report

**Partial · 10 December 2026 · Debian 13 x86-64.** This record covers the non-test portion of [CC-01](../planning/tickets/CC-01.md). The original 0.1.0 source was available separately as a ZIP and an extracted directory. The directory matched all 82 file paths and content hashes in the [frozen manifest](../planning/trace/archive-members.json). It had no Git history, so clean Git checkout provenance remains open.

### CC-01.01–03 · Source identity and tools

The native 0.3.0 handoff identified commit `543af983beca03605bbedaf6af56f0010d095789`. The working tree was clean when the report branch `cc-01-baseline-record` was created. The measurements below concern the original 0.1.0 workspace. Its root lockfile differs from the 0.3.0 lockfile and from the plugin notice bundled in 0.1.0.

| Input | Bytes | Observed SHA-256 |
|---|---:|---|
| `content-creator-pro-0.1.0-source.zip` | 763,309 | `ec3f5d756108617c9181ee39cfe4e1d587c1220a5a1a19cb93940c2ff9a7b5ca` |
| Root `Cargo.lock` | 120,806 | `edac56f220c26326bea7b8cdd6a0f3d37a504f066bd8a37f6a4a67d7b28e4222` |
| `rust-toolchain.toml` | 77 | `f2517abc14a2f8eb63f06021f2d087d4bd7cd7b8ab2c3c55bd64f996365fadc2` |

To repeat the observations, compare the ZIP with the manifest's `kit` entry. From the original source root, compare the relative file names and SHA-256 values with `nested`. For this review, both inventories gave `ba57a1350569802a259c4782cf36325115a6edb00f3b6f566bfce7dd33b6138d` when hashed as byte-sorted lines of lowercase SHA-256, two spaces, relative path and LF. Then run the following commands from that root.

| Command | Observation |
|---|---|
| `rustup show active-toolchain` | The workspace selected `1.100.1-x86_64-unknown-linux-gnu` from its pin. No pin change was needed on this host. |
| `rustc -Vv` and `cargo -V` | rustc 1.100.1 (`20ddd0171`), Cargo 1.100.1 (`3acc79c0c`). |
| `cargo metadata --locked --no-deps --format-version 1` | Cargo listed `creator-core` (default) and `content-creator-pro`, both 0.1.0, edition 2021. The root lockfile hash was unchanged afterward. |
| `ffmpeg -version` and `ffprobe -version` | Both tools reported `7.1.6-0+deb13u1`. |

### CC-01.04–05 · Retained evidence and limits

The following records came from the original ZIP. No tests were created, changed or run for this report.

| Historical record under `validation/` | Coverage and limits |
|---|---|
| `rust-unit-tests.log` | Split and delete source mapping, optional camera and capture argument handling. Five media cases were deferred in this log. |
| `ffmpeg-integration-tests.log` | Separate historical run of those five cases, including cancellation, failed export, staging cleanup, cuts, splice, speed, audio fades and captions. |
| `frontend-summary.json` and `empty-state-ui.json` | Save and cancel behavior used a mocked native bridge. Native persistence remains unconfirmed by those observations. |
| `linux-packaging.json` | Original development DEB (4,797,118 bytes) and RPM (4,807,516 bytes). |
| `linux-revised-ui-packaging.json` | Revised development DEB (4,870,186 bytes) and RPM (4,879,206 bytes). Neither pair establishes release qualification. |

**Open evidence.** Immutable retention, clean-checkout reproduction, current regression evidence, a failed example and reviewer sign-off remain unconfirmed. [The Rust reviewer](../crates/creator-quality/src/cc_001.rs) checks file identity. This report records observations independently and does not establish acceptance.

## CC-35 and CC-36 · Relinking and portable projects

**Code completed to JIRA spec/req. · 10 December 2026 · Linux x86-64.** These changes continue the supplied 0.3.0 CC-34 source archive. They implement the original CC-35 and CC-36 checklists in their mapped functions and connect the required commands through the existing desktop dispatcher, project snapshot validator and transactional undo writer. Original JIRA instructions and acceptance requirements are unchanged. No installers were created.

### Source and build identity

- Input archive SHA-256: `dc449482f983104dfed1b1bd7d49070aac8f6ebf6ed5c09d3694e38a1b566cb3` (3,612,813 bytes).
- Workspace version: `0.3.0`. Rust: `1.100.1` (`20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`), target `x86_64-unknown-linux-gnu`, LLVM `23.1.5`.
- Source inventory SHA-256: `135a7e730f194af9298ec61835303ddcc5cdca424aac3fd96b382f3744d29277`. This hashes 395 sorted records consisting of lowercase SHA-256, two spaces, workspace-relative POSIX path and LF for every `.rs`, `Cargo.toml`, `Cargo.lock` and `rust-toolchain.toml`, excluding `target`.
- Real metadata fixture: `docs/media/hd.mp4`, SHA-256 `a724614f48670f2e2fa2c486c79c50b1b29ec5539bdd8f0ffc4220ae82300ab0`. Other test bytes are deterministic and defined in the included Rust regression sources.

### Required behavior implemented

| Checklist | Implementation and observed regression coverage |
|---|---|
| CC-35.01–02 | Presence status preserves the original reference. Locate and recursive Relink folder produce detached candidate previews. The desktop displays available metadata, content hashes, ambiguity and individual candidate choices before Apply. |
| CC-35.03–05 | Candidate verification narrows by length, available stream dimensions/duration and a versioned sampled fingerprint, then checks the full SHA-256. Reverification detects replacement or disappearance after preview. Same-name and identical-sample wrong-content files fail; matching duplicates remain choices; cancellation and links do not produce a reassignment. |
| CC-35.06 | Apply re-verifies selected files and submits one revision-checked, location-only undo command. Source IDs, streams, clips, time maps, linked graphics, layouts and audio survive closing/reopening the database, undo and redo. Stale or forged changes fail. Dependent backgrounds refresh even in title-only compositions. |
| CC-36.01–03 | Snapshots support all, selected or no embedded originals. Authored subtitle, graphic, permitted font and animation source files, logical source directories, credits and pinned versions round-trip. Export uses a consistent standalone SQLite backup with a versioned manifest and bounded content blocks. |
| CC-36.04–06 | Portable state replaces original locations with relative identities and removes capture device identifiers. Import checks supported schema, document and block digests, paths and declared dependencies in private staging before publishing a fresh local project. Traversal, corrupt content, foreign schema, unsafe links and existing destinations fail. Missing or unlicensed dependencies are reported before switching; explicitly selected originals can complete a subset or snapshot-only bundle. |

Native file dialogs and project actions remain asynchronous. Content hashing, search, storage and extraction run on the existing blocking executor, with cancellation scoped to the owning operation. A successfully published output with pending directory durability is reported as published with follow-up work, avoiding a misleading failure and duplicate retry.

### Commands actually run

Run these from the source root. `--offline` assumes the locked dependencies are already cached.

```console
cargo build --locked --offline -p creator-render
cargo check --locked --offline --workspace
cargo test --locked --offline -p creator-storage --tests
cargo build --locked --offline -p creator-desktop -p creator-render -p creator-analysis -p creator-capture -p creator-animation -p creator-mlx
target/debug/creator-desktop --self-check
```

The workspace check and the desktop plus worker executable build passed. The existing desktop self-check exited successfully and correctly reported metadata/analysis availability and the existing capture, animation and platform limitations.

| Included regression source | Result |
|---|---|
| `crates/creator-storage/tests/cc_035.rs` | 3 passed, 0 failed, 0 ignored. Real metadata inspection plus identity, candidate and failure cases. |
| `crates/creator-storage/tests/cc_035_history.rs` | 2 passed, 0 failed, 0 ignored. Durable location-only undo/redo, rejected stale/forged edits, dependent invalidation and compatibility with v2 documents lacking the new optional fields. |
| `crates/creator-storage/tests/cc_036.rs` | 1 passed, 0 failed, 0 ignored. Rich project round trips and positive/negative portable-storage scenarios, including forged traversal with recomputed outer hashes. |

The storage tests create private directories on the checkout's durable local volume. The host's `/tmp` is memory-backed and is correctly rejected by the existing project writer; the first history-fixture run exposed that environment constraint. The first portable round-trip also exposed that CC-32 requires WAL-mode live projects. CC-36 now keeps the bundle as a standalone backup and reconstructs a checkpointed live project on import. The final tests passed after both issues were resolved without weakening CC-32's storage checks.

### Acceptance boundary

These are code-completion and executed Linux regression results. Native picker interaction, physical drive removal, transfer between native Windows/macOS/Linux installations and human UAT were not performed. No human acceptance, full application completion, live recording, video playback or 4K MP4 export is claimed by this handoff. The remaining tickets retain their existing status, except CC-30's description now accurately records the dependency and fingerprint fields added for CC-35/CC-36.

## 11 December 2026 · CC-01, CC-05, CC-26, CC-35, CC-36 and CC-37

**Source** · Rust 0.3.0. This build starts from the uploaded CC-34 archive (SHA-256 `dc449482f983104dfed1b1bd7d49070aac8f6ebf6ed5c09d3694e38a1b566cb3`). It reuses the previous CC-35 and CC-36 implementation, desktop integration and ticket tests that were built on exactly those bytes. The implementation files for those two tickets are unchanged from that handoff. New logic is confined to the named CC-01, CC-05, CC-26 and CC-37 routines, including CC-26’s existing `time.rs` boundary routine.

The source inventory SHA-256 is `7528468e50fec72094905d8791c3700794dcd9d8aa93a36cc49847acdcae3ae1`. To reproduce it, sort paths for all Rust files, Cargo manifests, Cargo.lock and rust-toolchain.toml lexically by workspace-relative POSIX path. Hash the UTF-8 concatenation of lowercase file SHA-256, two spaces, relative path and LF for each file. Exclude the build directory.

**Linux validation** · Debian 13 x86-64, rustc 1.100.1 (20ddd0171), Cargo 1.100.1. The regression reviewers were automated. Human acceptance and platform certification remain separate. Use the pinned dependencies and provide melt, ffmpeg and ffprobe on the developer PATH for the MLT test.

```console
cargo build --locked --workspace
cargo test --locked --workspace
cargo run --locked -p creator-plan -- --write
target/debug/creator-desktop --self-check
```

The six existing storage tests cover identity, changed and ambiguous files, cancellation, undo and redo after reopening, compatibility and portable-bundle rejection. The desktop self-check is diagnostic. It does not demonstrate live recording, playback or export. No installer was built.

### CC-01 · Reproduce the supplied historical baseline

The [frozen archive](../planning/trace/content-creator-pro-0.1.0-source.zip) is retained in immutable compiled data. An external candidate must also match the original SHA-256. This is a software copy. No external retention service or original upstream Git history is claimed. The [run record](measurements/CC-01.json) identifies the local import commit, review branch, versions, 13 normal test passes and two additional FFmpeg passes. The full clean checkout contained the 82 pinned files. Historical UI and capture records are preserved.

To repeat the review, extract the archive separately. Create a clean local Git import, branch before edits and run the commands in the record at the original workspace root. Pass the ZIP FileRecord and a CC-01 Proof for the root Cargo.lock to `review_baseline_snapshot`. For the negative controls, change byte 381654 by XOR 1 in a separate ZIP copy while retaining the original FileRecord, then separately omit the root lockfile and change the pinned version. Each case returned Blocked. Untracked build scripts and Cargo configuration were excluded. A missing toolchain returned Pending and skipped Cargo. The successful run returns its findings for review and does not issue a human approval.

### CC-05 · HD and UHD timing

The [measured developer run](measurements/CC-05.json) records the exact invocation and results from the supplied engineering kit. The standalone lab ran under Python 3.12.16 with FFmpeg and ffprobe 7.1.6. The two rebuilt references matched the supplied files byte for byte. Both had 540 frames at 60 fps, flashes at frames 30, 225 and 450, and tones at samples 24,002, 179,141 and 360,002. The largest offset was 859 samples (17.90 ms) at 48 kHz. AAC decoding yielded 432,128 samples including 128 samples of padding. Both originals failed the edit check. Rebuilds into occupied directories failed without changing existing files. All nine independent structural cases passed using synthetic inputs.

`cargo test --locked -p creator-quality --doc -- cc_005` checks the included HD/UHD bytes and measured clocks, reversed and duplicate media, shifted events and digest tampering. The application does not invoke the Python lab.

### CC-26 · Exact clock conversion

`cargo test --locked -p creator-core --doc -- cc_026` covers 1,000 splits, 3,000 exact round trips, irregular presentation timestamps, duplicates, directed rounding, signed half ticks and overflow. The typed frame and sample paths now use the same nearest-even policy as the mapped converter. Consumer integration remains open.

### CC-37 · CPU compositor decision

`cargo test --locked -p creator-media --doc -- cc_037` runs the native MLT exercise. The [fixture measurements](measurements/CC-37.json) include version pins, commands, loaded native modules, concurrent seek results, decoded checks and rejected paths. The independent lab calls its graph fixture_mov.mlt. Its content is the GRAPH literal in the mapped function. The Rust test stages this as fixture.mlt in a private directory.

The lab rendered one second of two synthetic clips through MLT 7.30.0 and FFmpeg 7.1.6. Source trims of 7/60 and 13/60 seconds place the flash at output frame 24. The output was UHD 3840 × 2160 at 60 fps with 48,000 float samples per channel. It used MOV to preserve float PCM for analysis. Timings refer to file generation on this host, independent of playback speed. The Rust run took 5613 ms in serial mode and 3063 ms in parallel mode. Three concurrent four-frame seeks at 23/60, 24/60 and 25/60 seconds reproduced the reference PCM. The fixture checks a prescribed music gain envelope aligned with narration. It does not implement speech detection.

**Decision remains open.** Direct single-frame requests on this runtime emitted silent audio. The tested worker uses four-frame windows. A missing codec produced an audio-only file and a successful process exit. The Rust path rejected that case, rejected an absent MLT tool and returned cancellation on interruption. MLT also logged timestamp and color negotiation warnings. Linux results do not establish Windows or macOS coverage or redistribution rights. MLT remains provisional. This exercise does not ship a final editor or MP4 export path.


## CC-08 / CC-47 / CC-54 / CC-58 — Fullscreen creation and startup preparation

2026-12-13. The desktop enables an opt-in `initial-fullscreen` feature on a narrowly patched copy of pinned `iced_winit` 0.13.0. The first real native application window receives winit fullscreen attributes before creation, and mode changes apply fullscreen before visibility. Compositor bootstrap and later windows keep their existing behavior. The patch also updates two deprecated receiver calls with equivalent empty/closed handling; no package versions changed. See [patch details and platform limits](../vendor/iced_winit/PATCHES.md).

The native startup layer remains visible for the minimum 2.250-second brand interval and until hardware/device discovery, display preferences, editor Auto Save preferences, saved shortcuts and first-run calibration reach terminal results. These operations run on existing background workers. Returning users obtain the route for their saved policy; CPU-only behavior and device failure fallback remain intact. First-run calibration starts during loading and reuses the detected hardware snapshot. Its cancellation and worker watchdog remain in effect.

Saved shortcut completions previously could be discarded by the splash input guard. They now pass that guard and participate in readiness. Every preparation branch settles on success or its existing error/default path, so an error is not mistaken for an unfinished task. The loading line reflects preparation stages and the minimum interval; the status label identifies pending work. After the timed line settles, task completion drives handoff without an idle splash redraw timer. The logo has no scale animation, and File/Help remain visible.

Verification performed:

- `cargo build --locked --offline --workspace --profile preview` passed after the final changes, without warnings or errors.
- Existing `--startup-frames 0`, `--startup-frames 2000` and `--startup-frames 2250` paths rendered successfully. The [loading-screen preview](../../docs/screenshots/prod-startup.png) was converted from BGRA and inspected. These exports do not execute native asynchronous preparation.
- A bounded native Linux Wayland launch showed the first application configure at 2560 × 1440 logical pixels and the first attached buffer at 3840 × 2160. Fullscreen was requested before that configure/attachment; no smaller application configure appeared. The [protocol excerpt](measurements/CC-08-startup-fullscreen.txt) preserves the exact invocation and observed ordering. The app was stopped after 12 seconds by the diagnostic timeout (exit 124), with no observed panic. This run preceded only the equivalent deprecated-receiver cleanup and event-driven readiness finalization; fullscreen creation code was unchanged afterward.
- Reviewed readiness/error ordering and the existing cancellation paths. No new tests, test cases or installers were created. No media library scan, implicit project import, model download or eager recording/decoder startup was added.

Native Windows/macOS and X11 window-manager presentation remain unqualified. Pinned winit defers X11 fullscreen until visibility; source changes alone cannot guarantee every X11 compositor's first frame. Human UAT is still pending. Preparing startup dependencies does not prove application-wide zero latency, eliminate later media decode work or establish real-time 4K playback. No comparable before/after latency benchmark was run.

All register category counts remain unchanged: 32 CodeComplete, 36 Partial, 211 Remaining and 0 Human UAT, total 279. CC-47, CC-54, CC-55, CC-58, CC-61 and CC-133 retain their broader outstanding requirements.

## CC-47 — Project title and local clock, 2026-12-27

The shared desktop bar centers the project name, separator and local clock as one line. The clock is display-only and leaves saved project names unchanged. The locked preview build of creator-desktop and creator-capture with creator-capture/opencv-pip passed. In an isolated Linux Xvfb session, the title was centered at 1440×900 with fullscreen controls and at 820×600 after Restore. With no further input, the restored window advanced from Dec 27 8:31 AM to 8:32 AM. Windows, macOS and physical presentation remain unverified. No performance benchmark was run.

## CC-47 / CC-51 — Timeline navigation and fullscreen, 2026-12-27

The fullscreen-only clock supersedes the earlier windowed clock behavior. The locked preview build of creator-desktop and creator-capture with creator-capture/opencv-pip passed. In a private Linux Xvfb session with Fluxbox, the 1440 × 900 fullscreen editor restored to 1296 × 810 with the controls in view. After resizing to 820 × 570, the Settings toggle returned to fullscreen and the editor toggle restored the 820 × 570 window. The window manager confirmed fullscreen state. The centered title showed the date and time only in fullscreen. Logo navigation from Settings and the Export panel returned to the timeline and Tools. No active recording, submission, external monitor, Windows or macOS run was performed. No new tests, performance benchmark or human UAT.
