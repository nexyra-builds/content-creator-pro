# Content Creator Pro by Nexyra

**Engineering field guide · 10 December 2026 · Development baseline 0.1.0**

Build a screen recorder and video editor an inexperienced presenter can install, use offline and trust with a long recording. Start with one short edit that works from an installed copy on all three operating systems. Use that edit to catch regressions as you add automation.

> **Release rule.** Block publication if any required Linux, Windows or macOS package is absent, untrusted or untested. Every released operation needs a CPU path. NVIDIA and MLX are optional for the person using the app. Engineering still has to implement and qualify those options before claiming the agreed scope.

This plan distinguishes the development baseline from proposed engineering work. The runnable labs test media tools and release inventory independently. The signed native application and device acceptance tests still need implementation. Linked technical references were checked on 10 December 2026. Design choices and trial thresholds belong to this plan.


## Contents

- [00 · Start with one repeatable edit](#l00)
- [01 · Build installable packages first](#l01)
- [02 · Make every edit survive a restart](#l02)
- [03 · Use one picture and sound pipeline](#l03)
- [04 · Rebuild the reference workspace in Rust](#l04)
- [05 · Record a recoverable, editable take](#l05)
- [06 · Build selection, focus and direct manipulation](#l06)
- [07 · Turn narration into editable words and sound](#l07)
- [08 · Make one click safe to repeat](#l08)
- [09 · Qualify CPU, NVIDIA and Apple acceleration](#l09)
- [10 · Add custom animation without handing Python the editor](#l10)
- [11 · Turn professional workflows into small actions](#l11)
- [12 · Qualify delivery and block incomplete releases](#l12)
- [Acceptance register](#register)

<a id="l00"></a>

## 00 · Start with one repeatable edit

**First result.** On a clean machine, install a native build, import a clip, remove two seconds, speed up one interval, save, close, reopen and export the same nine seconds. This catches broken packaging, divergent clocks and settings lost at restart.

### Read the existing work in this order

1. `specs/README.md` resolves conflicts with older designs. The empty viewer displays the Nexyra logo. File → New Video clears media after resolving unsaved edits. The timeline chooser opens a closable, nested inspector. Branding and editor guides stay out of exports.
2. `specs/PRODUCT_SPEC.md` §§6–12 and `specs/DESIGN_SPEC.md` §§3–12 define the product and design. `specs/AUTOMATION_MATRIX.csv` supplies 56 actions and acceptance tests. Retain CCP-004 and CCP-B07 throughout. Keep the GPL-3.0-or-later application free with every included style and supported output. No trial, credits, activation, watermark, forced clip or artificial count, time or quality caps.
3. Use the production report and checklist together. Their 44 workflows organize the other 54 requirement IDs. The acceptance register at the end maps each workflow to a lesson, responsible role, task and test. `FEATURE_GAP_MATRIX.csv` and `VALIDATION.md` describe the baseline. The two Manim specifications define tools and runtime behavior. Copies of the inputs are in the kit.
4. Verify the 0.1.0 source archive against SHA-256 `ec3f5d756108617c9181ee39cfe4e1d587c1220a5a1a19cb93940c2ff9a7b5ca`. Preserve the baseline and develop on a branch. The new paths below are a migration plan.

| Existing location | Preserve | First correction |
|---|---|---|
| `crates/creator-core/src/model.rs` | Schema v1, split/delete tests, atomic writes | Replace floating edit time, rebuild cut captions and save project settings. |
| `frontend/app.js`, `styles.css` | Reference geometry, empty viewer and cancellation behavior | Move decisions in `savePreferences` and `retimeClip` into Rust. Retain a temporary comparison harness. |
| `src-tauri/src/capture.rs` | Device failure and argument tests | Add native adapters, clean screen and camera, separate audio and pointer data. |
| `src-tauri/src/commands.rs`, `jobs.rs` | Cancellation and staged writes | Replace one-frame probes and session-only jobs. |
| `crates/creator-core/src/export.rs` | FFmpeg regression cases | Feed preview and export from one composition and mix. |
| `.github/workflows/installers.yml`, `scripts/collect-installers.py` | Target matrix and manifest idea | Replace retired runners, loose file collection and Tauri-only packaging. |

Only development DEB/RPM packages have retained build evidence. The native GUI, Windows binaries, both Mac targets and AppImage still need proof. A mocked bridge cannot close those items.

### Engineering sequence

| Checkpoint | Work to merge | Exit demonstration |
|---|---|---|
| A · First native packages | 00–01. Start the UI and engine experiments in 03–04 in parallel. | Install a minimal Rust shell everywhere, see the logo, probe a clip offline. |
| B · Trust an edit | 02–04, basic edits from 06 and MP4 from 12 | The nine-second exercise passes from each installed build after restart. |
| C · Trust a take | 05–06 on the common clocks, storage and compositor | Record narration and optional live camera, cut, move the camera, pulse the pointer and replay the export. |
| D · Automate the demo | 07–09 and 12, with keyboard, recovery and performance checks throughout | Pass the seven mandatory capabilities, independent audio, social variants, subtitles and both transcripts on CPU. Repeat with optional hardware. |
| E · Specialist work | 10–11 plus batch delivery in 12 | Demonstrate custom animation, professional editing, color, interchange and format-specific tests. Track each exception. |
| F · Release review | Repeat 01 and 12 on the exact candidate | Verify signatures, upgrades, removal and evidence. Keep full scope open until every requirement passes. |

Start device procurement, signing access and packaging on day one. Platform engineers can develop capture probes while the edit team writes timing tests. Speech and animation teams can start with immutable fixtures. Their integration depends on the time map and versioned jobs. Never let an automation worker write directly to the legacy UI.

### Split the first iteration into reviewable changes

| Change | Owner and dependency | Merge only when |
|---|---|---|
| 01 · Baseline fixtures | QA, independent | Core tests are captured. The timing checker accepts both references and rejects an unedited source. |
| 02 · Native entry point | Desktop, independent | A signed-in OS user can open the Rust logo window, cancel a picker, probe a real file and close without indexing a library. No app sign-in exists. |
| 03 · Payload staging | Release, after 02 | Native jobs create all nine development containers. Preserve a separate production signing and validation step. |
| 04 · Source time map | Core, after 01 | Unit tests cover cut boundaries, repeat occurrences, sample 180,000 and variable-rate source timestamps. |
| 05 · Project storage | Storage, after 04 | A migrated project keeps settings, undo and media identity after a forced stop. |
| 06 · One render request | Media, after 04 | Frame 225 and the pre-encode audio agree across preview and file output. |
| 07 · Native range editor | Desktop, after 02, 05 and 06 | The user can perform the complete exercise with mouse or keyboard and reopen the result. |
| 08 · Repackage and rerun | Platform QA, after 03 and 07 | A new installation of the exact current revision passes both fixture sizes. The old shell cannot satisfy this check. |

The first milestone ends with working installers and one reliable edit. Keep capture spikes, model packaging and NVIDIA/MLX capability experiments running alongside it. If the render experiment fails, isolate the failure at the media boundary and retain the same fixtures and time model.


### Run the starter labs

**From the application checkout**, install the pinned Rust toolchain with rustup. Check `rust-toolchain.toml` and the committed lockfile before changing anything. Resolve unavailable pins in a reviewed change. See [Cargo workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html) and [locked builds](https://doc.rust-lang.org/cargo/commands/cargo-build.html).

```sh
rustup show active-toolchain
cargo metadata --locked --no-deps --format-version 1
cargo test --locked -p creator-core
ffmpeg -version
ffprobe -version
```

**From the extracted engineering kit**, use Python 3.10+ and a developer FFmpeg/ffprobe build with lavfi, libx264 and AAC. On Windows substitute `py -3` for `python3`. End users should never need this setup. Generated media is included. Use fresh directories to regenerate it.

```sh
python3 tools/test_inventory.py -v
python3 tools/timing_lab.py build work/hd
python3 tools/timing_lab.py build work/uhd --uhd
python3 tools/timing_lab.py check fixtures/hd/reference.mp4
python3 tools/timing_lab.py check fixtures/4k/reference.mp4 --uhd
```

1. Open `fixtures/hd/source.mp4` in the installed editor at source size, 60 fps and 48 kHz. Keep the full frame, unity gain and unprocessed audio. Disable framing, cleanup, transitions and overlays for this exercise.
2. Ripple-delete [2.000, 4.000). The project should last 10 seconds. Select **[3.000, 5.000) on the shortened timeline** and set 2× speed with pitch preservation. Those two seconds came from source [5.000, 7.000).
3. Save, quit and reopen. Export H.264/AAC MP4 at 1920×1080, 60 fps. Run `python3 tools/timing_lab.py check path/to/edited.mp4`. Repeat with the 3840×2160 fixture and `--uhd`.

| Measurement | Expected | Reason |
|---|---|---|
| Duration | 9.000 s · 540 frames · 432,000 logical samples per channel | 12 − 2 − 1. Allow one decoded AAC block of padding in this lab. |
| White square onset | Zero-based frames 30, 225, 450 | Original 0.50, 6.50, 10.50 s become 0.50, 3.75, 7.50 s. |
| Tone onsets | Within 20 ms of the new flash times | Catch rounding, pitch-processing delay and one-sided edits. |
| Negative control | Checking the unedited source must fail | Encoding alone cannot prove the edit. |

**Reference result.** Both synthetic FFmpeg 7.1.6 Linux runs yielded 540 frames, flashes at 30/225/450 and tones near 0.500, 3.732 and 7.500 seconds. The second tone leads by about 18 ms. Measure algorithmic delay before tightening this provisional threshold. This sparse pattern tests timing. Use real desktop motion for throughput and image quality. [FFprobe](https://ffmpeg.org/ffprobe.html) · [FFmpeg filters](https://ffmpeg.org/ffmpeg-filters.html)

<a id="l01"></a>

## 01 · Build installable packages first

**Release engineering + platform QA · PROD-06 · Start before feature completion**

Keep the original Windows EXE/MSI, two Mac DMGs and Linux DEB/RPM/AppImage. I propose an additional signed PKG for each Mac architecture for managed installation. The sample inventory check adopts this nine-file matrix. A DMG contains a drag-install app. A PKG runs Apple Installer. AppImage is a portable companion to the Linux installers.

| Initial test host | Rust target | Deliverables | Optional features to test |
|---|---|---|---|
| Ubuntu 24.04 LTS and supported Fedora x64 | `x86_64-unknown-linux-gnu` | DEB, RPM, AppImage | NVDEC, NVENC, selected GPU filters and CUDA inference |
| Windows 11 x64 | `x86_64-pc-windows-msvc` | Signed setup EXE and MSI | Same NVIDIA tests independently on Windows |
| macOS 14+ on M1 and newer Apple silicon | `aarch64-apple-darwin` | Signed, notarized DMG and PKG | VideoToolbox, Metal, MLX frame analysis and MLX Whisper |
| macOS 14+ on Intel | `x86_64-apple-darwin` | Signed, notarized DMG and PKG | VideoToolbox where available. Never require MLX. |

Use the product specification's initial qualification targets. Record exact OS builds, Fedora release, desktop, drivers and machine IDs at candidate freeze. Test the baseline and current supported OS. The historical build guide also names Windows 10 and macOS 11. Resolve those older systems separately against native API and dependency tests before advertising compatibility. A build host version does not define minimum end-user support.

### Stage one native payload per target

1. In a migration branch add `apps/creator-desktop` beside `crates/creator-core`. Implement a minimal native Rust app with the logo, File menu, chooser, file probe and `--self-check`. Use Iced for the first experiment. Add recorder, render and analysis executables as distinct packages. Retain the old app for comparison.
2. Create the first packages once. Check root workspace membership, replace the generated mains, add reviewed dependencies and commit the new lockfile. The existing workspace defaults to core alone, so name each package explicitly. Set `TARGET` from the table. Commands with shell variables below use a POSIX shell unless labeled PowerShell.

```sh
cargo new --bin apps/creator-desktop --name creator-desktop
cargo new --bin workers/creator-render --name creator-render
cargo test --locked -p creator-core
cargo build --locked --release -p creator-desktop -p creator-render --target "$TARGET"
```

3. Write a new `packaging/stage` tool that accepts a target, immutable revision, version and empty directory. Stage only matching executables, FFmpeg/ffprobe, chosen media libraries and plugins, fonts, icons, translations and licenses. Resolve helpers from the installation via verified absolute paths. Eliminate runtime dependence on PATH, developer Python, global plugins, WebKitGTK and WebView2. Inspect trusted binaries with `ldd`, `dumpbin /DEPENDENTS` or `otool -L`. Test with an empty user profile.
4. Record source URLs, recipes, flags, versions, digests and corresponding source. Review codecs, redistributable CUDA components, fonts, weights and sounds before packaging. Reject FFmpeg builds using `--enable-nonfree`. Prefer audited GPL-compatible CPU builds and dynamically detected vendor drivers. Keep open builds possible without proprietary drivers. [FFmpeg licensing](https://ffmpeg.org/doxygen/trunk/md_LICENSE.html)
5. In CI fail on a missing lockfile. Pin tooling and actions, isolate pull requests from release credentials and sign only on protected jobs. Both existing `macos-14` jobs use a retired image. Choose available native hosts such as `macos-15` and `macos-15-intel`, verify `uname -m` and recheck at freeze. Keep physical Intel and M1 acceptance machines. [Retirement notice](https://blog.github.com/changelog/2026-10-01-github-actions-macos-14-runner-image-retirement/) · [Runner matrix](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)

The following packaging snippets require new manifests, staging code and publisher credentials. They describe how to build the new native payload. The current `cargo tauri build` workflow still packages the development webview. Start each job with empty `stage/` and `dist/` directories. Set `V` to the same version everywhere. Fail on every nonzero tool result unless explicitly handled.

### Linux · DEB, RPM and AppImage

Build against the oldest qualified ABI. Install under a private library directory with a launcher under `/usr/bin`, desktop entry, icon and MIME metadata. Resolve workers relative to the executable. Leave host graphics drivers, the portal and session services on the host.

1. Populate `stage/deb/DEBIAN/control` with Package, Version, Architecture `amd64`, Maintainer, Description and verified dependencies. Set file modes. Supply an RPM spec with Name, Version, Release, License, Source, build requirements, %install and %files. Place sources in the configured RPM build tree.
2. Make `stage/AppDir` with executable `AppRun`, one root desktop entry, matching icon and `usr/` payload. Pin appimagetool and its runtime. Check relocation.
3. Run these commands on the appropriate build hosts. Resolve `RPM_FILE` to the single expected RPM generated by this job.

```sh
set -eu
B="dist/content-creator-pro-$V-linux-x64"
dpkg-deb --root-owner-group --build stage/deb "$B.deb"
dpkg-deb --info "$B.deb"
rpmbuild -bb packaging/linux/ccp.spec
rpmsign --addsign "$RPM_FILE"
rpm --checksig "$RPM_FILE"
cp "$RPM_FILE" "$B.rpm"
ARCH=x86_64 appimagetool stage/AppDir "$B.AppImage"
```

Sign release checksums with a protected key. Sign repository metadata if distributing via APT/DNF. Test `sudo apt install ./package.deb` and `sudo dnf install ./package.rpm` with actual filenames on clean snapshots. Test normal AppImage launch after `chmod +x`, FUSE and the extraction fallback. Verify desktop entries, X11 and Wayland sessions, paths with spaces and removal while keeping projects. [Debian](https://manpages.debian.org/bookworm/dpkg/dpkg-deb.1.en.html) · [RPM builds](https://rpm.org/docs/6.0.x/man/rpmbuild.1) · [RPM signing](https://rpm.org/docs/6.0.x/man/rpmsign.1) · [AppDir](https://docs.appimage.org/reference/appdir.html) · [appimagetool](https://github.com/AppImage/appimagetool)

### Windows · signed EXE and MSI

Use Visual Studio C++ Build Tools, Windows SDK, Rust MSVC, NSIS and a pinned WiX version. Review [WiX build terms](https://docs.firegiant.com/wix/osmf/) before choosing the toolchain. A free application can still have publisher expenses. Use a per-user NSIS flow and a managed MSI with stable UpgradeCode, component identities, architecture and explicit upgrade policy. Block conflicting installs or migrate them intentionally. Never delete projects during uninstall.

1. Author `packaging/windows/Product.wxs` and `setup.nsi` against the same staged file list. Resolve paths from each manifest. Configure NSIS output to accept `OUTFILE` and sign its uninstaller during generation. Bundle required redistributable runtimes. Sign publisher-owned binaries before packaging and verify vendor files separately.
2. In a protected PowerShell job, supply `$V`, an absolute list `$PublisherBinaries`, certificate thumbprint and timestamp service. Confirm the certificate subject. The thumbprint selects the certificate. SHA-256 is the file and timestamp digest.

```powershell
$ErrorActionPreference = 'Stop'
function Assert-ToolExit {
  if ($LASTEXITCODE -ne 0) { throw "Tool failed with $LASTEXITCODE" }
}
function Sign-CreatorFile([string]$Path) {
  signtool sign /sha1 $env:CERT_THUMBPRINT /fd SHA256 /tr $env:TSA_URL /td SHA256 $Path
  Assert-ToolExit
  signtool verify /pa /all /v $Path
  Assert-ToolExit
}
foreach ($file in $PublisherBinaries) { Sign-CreatorFile $file }
$base = Join-Path $PWD "dist\content-creator-pro-$V-windows-x64"
wix build -arch x64 -o "$base.msi" packaging\windows\Product.wxs
Assert-ToolExit
makensis "/DOUTFILE=$base.exe" packaging\windows\setup.nsi
Assert-ToolExit
Sign-CreatorFile "$base.exe"
Sign-CreatorFile "$base.msi"
```

3. On different clean snapshots exercise interactive EXE, silent EXE `/S` and `msiexec /i "package.msi" /qn /norestart /L*v "install.log"`. Wait for process completion. Record reboot-required codes separately. Launch as a normal user. Verify same-channel upgrades, rollback after an injected failure, MSI repair and removal via `/x`. Check ARP entries, uninstallers, paths with Unicode and a machine with no NVIDIA driver. [SignTool](https://learn.microsoft.com/en-us/windows/desktop/seccrypto/signtool) · [WiX](https://docs.firegiant.com/wix/tools/wixexe/) · [NSIS](https://nsis.sourceforge.io/Docs/Chapter3.html) · [msiexec](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/msiexec)

### macOS · separate arm64 and Intel builds

1. Create `stage/Content Creator Pro.app/Contents` with MacOS, Frameworks, Helpers and Resources in appropriate bundle locations. Preserve `com.nexyra.contentcreatorpro`. Set version, executable, deployment target, microphone and camera usage strings. Review hardened-runtime entitlements per executable. Prompt for screen recording at first use and camera only on opt-in. Inspect dependency architecture and run paths. Omit MLX completely from the Intel load graph.
2. Sign nested code inside out, using each helper's minimal entitlements, then the outer app with Developer ID Application. Sign the PKG separately with Developer ID Installer. Set `ARCH` to `arm64` or `x64` for filenames. `APP_ID` and `INSTALLER_ID` are signing identities. Configure `CCP` as a protected notarytool keychain profile. This example assumes nested signing is complete.

```sh
set -eu
APP="stage/Content Creator Pro.app"
B="dist/content-creator-pro-$V-macos-$ARCH"
codesign --force --timestamp --options runtime \
  --entitlements packaging/macos/Entitlements.plist --sign "$APP_ID" "$APP"
codesign --verify --deep --strict --verbose=2 "$APP"
mkdir -p stage/disk
ditto "$APP" "stage/disk/Content Creator Pro.app"
ln -s /Applications stage/disk/Applications
hdiutil create -srcfolder stage/disk -o "$B.dmg"
codesign -s "$APP_ID" --timestamp -i com.nexyra.contentcreatorpro.disk "$B.dmg"
productbuild --sign "$INSTALLER_ID" --component "$APP" /Applications "$B.pkg"
for f in "$B.dmg" "$B.pkg"; do
  xcrun notarytool submit "$f" --keychain-profile CCP --wait \
    --output-format json > "$f.notary.json"
  test "$(plutil -extract status raw -o - "$f.notary.json")" = Accepted
  xcrun stapler staple "$f"
  xcrun stapler validate "$f"
done
pkgutil --check-signature "$B.pkg"
spctl --assess --type install --verbose "$B.pkg"
```

3. Archive notary JSON and logs separately. Keep only the final containers in the inventory folder. Test a quarantined download through Finder on fresh Intel and M1 systems with networking off after download. Drag the DMG app to Applications, eject, start, deny and regrant permissions. On another machine install the PKG and inspect receipts. Verify signature and Gatekeeper on the installed app, upgrades, and documented removal of app-owned components. Never require a Gatekeeper override. [Signing](https://developer.apple.com/documentation/xcode/creating-distribution-signed-code-for-the-mac) · [Packaging](https://developer.apple.com/documentation/xcode/packaging-mac-software-for-distribution) · [Notarization requirements](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution/) · [Stapling](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow) · [Device permissions](https://developer.apple.com/documentation/bundleresources/requesting-authorization-for-media-capture-on-macos)

> **Checkpoint A.** Expect nine exact files after signing and stapling. A cross-compile, an application directory or a successful upload cannot establish that a user can install anything. Lesson 12 explains how to enforce this in CI.

<a id="l02"></a>

## 02 · Make every edit survive a restart

**Core + storage · PROD-04, 07, 23 · Start from the v1 project tests**

The source recording, edited sequence and monitor each have a clock. Mixing these up causes the classic failure where the picture moves after a cut but the caption and click stay behind. Solve this before adding more effects.

### Build the edit map

1. Introduce `crates/creator-core/src/time.rs`. Define a reduced rational rate, checked integer ticks and a time base. Use checked wide intermediates for multiplication. Store original presentation timestamps (PTS), including irregular frame intervals. Use exact 30000/1001 when supplied. Round at display or sample boundaries only, with a documented tie rule.
2. Give each source a stable asset ID and each appearance a clip-instance ID. Store sorted half-open ranges [start, end). An event at a cut belongs to the right interval once. Represent speed changes as pieces of a map. A repeated source can have several sequence occurrences.
3. For a forward segment at constant speed r, compute `source = source_in + (sequence − sequence_in) × r`. Invert for events with `sequence = sequence_in + (source − source_in) / r`. Integrate speed over ramps. A hold samples one frame. Reverse explicitly maps descending PTS with correct end exclusion. Define replay, hold, reverse speech and marker policy instead of dividing by zero.
4. Store screen-linked callouts, pointer, camera, masks, words and cues with their clip-instance anchors. Store a chapter locked to program time separately. If a cut removes an anchor, remove its managed objects in the same undo group and offer reassignment for a manual one. Make linked groups and compound scenes acyclic. Reject a cycle before mutation.

**Worked assertion.** In the exercise, source 6.5 s maps to 3 + (6.5 − 5) / 2 = 3.75 s. The click, caption start and snap belong at frame 225 and audio sample 180,000. A 0.6-second pointer pulse stays 36 output frames long unless source-relative timing is explicitly chosen. Removing its source event eliminates its managed pulse. Undo restores both.

### Migrate data without losing a project

- Add a versioned v2 document with media IDs, clips, time maps, audio roles, layouts, frame rate, background, subtitle, ducking, color and export intent. Persist a preferred backend separately from the actual machine used. Keep UI scale, recent files, key bindings and credentials outside the document.
- Import v1 into a copy. Record migration assumptions for preferences previously held only in local browser storage. Ask once before adopting uncertain values. Preserve manual caption text. Mark partially cut untimed cues for reconciliation. Do not silently invent word boundaries.
- Write an explicit command surface such as `apply(base_revision, command) → new_revision + inverse + affected_ranges`. Validate revision and locked items, then update document, inverse, journal and invalidations in one transaction. A continuous drag previews transient state and commits once at pointer-up. Escape discards it.

### Implement recovery and relinking

1. Use a local SQLite store with one serialized writer, transactions, periodic consistent snapshots, explicit sync policy, checkpoints and measured recovery time. Choose a supported patched build. Keep the live WAL on a local filesystem. Use the backup API for a portable image. Never copy just the database while a live WAL may still hold commits. [Transactions](https://www.sqlite.org/lang_transaction.html) · [SQLite WAL](https://www.sqlite.org/wal.html) · [Backup API](https://www.sqlite.org/backup.html)
2. Make a queue with `job_id, project_id, input_digest, revision, scope, config_digest, lease, attempt, state, temp_path`. Claim with an expiring lease. Update progress using a heartbeat. On reopening, verify expired work, resume independent verified chunks or restart an indivisible encode. Check revision again before applying a result. Keep stale results reviewable without replacing newer edits.
3. Fingerprint candidate media by size, metadata and sampled hash, then verify the full digest in the background before automatic relinking. Never silently substitute a name match. Offer Locate, Relink folder and Consolidate. Include selected originals, captions, source graphics, allowed fonts and manifests with relative references. Exclude secrets, machine paths and rebuildable caches. Reject traversal and unsafe symlinks on import.
4. Test two projects with conflicting settings. Open both in alternating order. Move one to a different OS, relink duplicate filenames, disconnect the drive during save and kill the worker mid-export. Preserve last committed data and previous destination bytes. Verify redo after reopening, edits beyond 40 undo steps and explicit retention settings.

<a id="l03"></a>

## 03 · Use one picture and sound pipeline

**Media engine + QA · PROD-02, 03, 28 · Requires the time map**

### Choose the engine with a comparison test

Prototype MLT in the isolated render worker. Compile the same two-clip project into producers, playlists, tracks, filters and transitions. Test fractional time, seeks, text, PiP, alpha, float audio, a ducked music track and 4K60 on each CPU build. Measure thread safety, dependency footprint and redistribution. If it cannot pass, evaluate a Rust compositor over FFmpeg or a GES adapter with the same fixtures. Record the decision and ship one implementation. [MLT framework](https://www.mltframework.org/docs/framework/) · [Time remapping](https://www.mltframework.org/plugins/LinkTimeremap/)

### Define one render request

```text
RenderRequest(project_digest, revision, sequence_id, [start,end),
              layout_id, source_policy, quality, output_profile, seek_generation)
VideoResult(sequence_pts, duration, surface, pixel_format, color_tags, alpha_mode)
AudioResult(first_sample, rate, channel_layout, role, float_samples)
```

1. Compile each immutable revision into a render plan with source choices, transforms, shaped text, layer order, privacy masks, color conversions and audio envelopes. Pin font files and shaping behavior. Use explicit alpha conventions and convert range/primaries/transfer functions at boundaries. Composite clean source, protected regions and source-attached graphics under one screen transform, then independent camera, frame overlays and captions. Keep editor-only controls outside the plan.
2. Preview can use smaller frames and proxies. Export resolves originals and fails visibly on missing media. Both use the same time sampling, layer evaluation and audio functions. Play only the selected interval and flush stale frame and sound queues on seek. Keep audio as playback master with measured device latency. Never let UI animations drive media time.
3. Convert inputs to a project mix rate, initially float 48 kHz. Process each role separately, then apply levels, fades, music ducking and final limiting in a single ordered graph. Compensate processing latency. The selected narration alone triggers default music ducking. SFX and system sound do not trigger it. Support gain above 100% consistently. Export pre-master stems with a written recombination policy for nonlinear master processing. [FFmpeg filters](https://ffmpeg.org/ffmpeg-filters.html)
4. Use bounded cross-process queues and a pool of reusable frame buffers. Define producer, consumer and release/fence ownership. On a worker crash reclaim its generation and invalidate handles. Do not pass raw native pointers in project data.

### Verify agreement before encoding

Use an uncompressed render tap at matching dimensions and times. First require identical CPU frame hashes and sample buffers from the same deterministic evaluation. For different qualified backends start with identical cue boundaries, no missing mask coverage, geometry within one output pixel and level differences ≤0.2 dB on test tones. Compare encoded media separately after compensating codec delay. Inspect text edges, contrast, lip sync, fades and clipped peaks. Tune proposed tolerances against a reviewed corpus. Zero exposed sensitive frames is mandatory.

### Build for long projects

- Key proxies by asset digest, stream, rotation, time base, color and preset. Store a proxy-frame-to-original-PTS index. Generate seek-friendly proxies in background chunks. Test a variable-rate screen capture with duplicated frames. Switching quality must preserve the same source moment.
- Index visible lane intervals and query the viewport plus overscan. Generate multiresolution min/max waveform tiles and sparse thumbnail pages incrementally. Invalidate only changed spans. Start with two or three preview frames and a byte-based least-recently-used cache. A single 3840×2160 RGBA8 surface uses about 31.6 MiB before alignment. Three such surfaces already consume about 95 MiB.
- Drop superseded scrub requests using a generation number. Prioritize capture and realtime playback, then visible tiles, then background work. Never drop required export frames silently. Bound active workers, memory and scratch space, leaving queued jobs intact. Keep audio callbacks free of blocking locks, file access and allocation.
- Run a 30-minute project with 1,000 clip/effect objects, then exceed it. Record peak and steady memory, GPU memory, disk growth, cache hits, time to first correct frame and audio underruns. Delete caches, reopen offline and regenerate. A benchmark size is never an application limit.

<a id="l04"></a>

## 04 · Rebuild the reference workspace in Rust

**Desktop + accessibility · PROD-01, 05, 21 · Start the shell alongside packaging**

### Qualify the toolkit before migrating every control

Build one vertical Rust UI prototype with a real media surface, virtual timeline, keyboard navigation, IME text entry, file drag/drop and screen-reader semantics. Iced offers wgpu and tiny-skia paths. Test its accessibility integration on each OS before committing. Budget a separate AccessKit bridge if needed. If the spike fails, select another native Rust solution using the same checklist. The production window must run without a browser shell. [Iced](https://github.com/iced-rs/iced) · [AccessKit](https://github.com/AccessKit/accesskit) · [Fluent localization](https://github.com/projectfluent/fluent-rs)

| Design view | Rail / assets / viewer / inspector | Spacing and timeline |
|---|---|---|
| 1440 × 900 | 52 / 188 / 836 / 244 logical px | 14 px gaps, 16 px outer margin, 284 px timeline |
| 1920 × 1080 | 60 / 230 / 1206 / 290 logical px | 16 px gaps, 20 px margin, 365 px timeline |

Match `#071521` shell, `#0c2030` panels, `#244761` outlines, 17 px panel corners, 23–27 px viewer radius and the blue gradient control. Keep the two-column assets, aqua focus, coral audio, violet graphics and gold cues. Always pair color with labels. Compare screenshots at both sizes, at 200% scaling, and with drawers on a short window. Capture and explain differences. No claim of pixel fidelity without comparison.

### Implement the exact interaction

1. Show Record and Import with a clean logo viewer and empty lanes. File → New Video offers Save, Discard and Cancel when dirty. Cancel, failed save, failed import and a cancelled file picker leave the live project untouched.
2. Drag the ruler to set a range. Click the timeline to open the chooser. Show **This moment · 00:18–00:25 · 7 seconds**. Offer Focus here, Add impact, Add music, Captions, Clean up and More. Show Whole video only as an explicit selection. Let a playhead-only action propose a duration.
3. Reuse the right inspector for nested choices. Back, Close and Escape preserve selection and committed edits. The viewer hand pans the viewport only. Dragging a clip body moves it. Its edge trims. A range drag never moves the clip. Test pointer capture and interrupted drags.
4. Give every command one ID shared by menu, chooser, keyboard and accessibility actions. Build rebinding, conflict detection, reset and OS-reserved key handling. Provide numeric range entry and position, frame nudges, visible focus, high contrast, reduced motion and keyboard alternatives. Test NVDA, VoiceOver and Orca with actual users.
5. Externalize strings with fallback English. Test en, de, es, fr, it, ja, nl, pt-BR, tr, sv, is, et, lt, sk and de-CH, fr-CH, it-CH. Run pseudo-localization and native review. Keep UI language, spoken language and subtitle language independent.

### Add the gel motion without slowing editing

Store position and velocity for decorative transforms. Integrate a damped spring toward the target using measured elapsed time, subdividing long frames. Redirect from current position and velocity on interruption. Stop scheduling frames when settled. Use a button scale near 0.98, press near 100 ms, drawer near 200 ms and card near 220 ms. Keep hit targets stable. Bind the playhead, trim edges, sliders and focus handles directly to input. Reduced motion snaps decoration to its end state. The recorded zoom remains a separate project effect.

**Measurement protocol.** Instrument input, state update, submit, present and first correct decoded frame. Use platform presentation traces or high-speed validation for actual display latency. Record queue delay separately. Run release builds cold and warm with media activity, three repeated sessions per machine, and at least 1,000 interactions per p99 report. Save raw traces, frame drops, CPU/GPU path and underrun counts. [Rust tracing](https://docs.rs/tracing/latest/tracing/)

| Proposed specification target | Test |
|---|---|
| Cold usable shell ≤2 s, warm ≤1 s | SSD reference systems. Start before loading models or indexing libraries. |
| Input p95 ≤50 ms, UI work p95 ≤2 ms | Measure event to first response and update alone. Common edit feedback ≤50 ms. |
| 60 Hz p95 ≤16.7 ms, p99 ≤33.3 ms | Animate, drag and scroll during render. Optional 120 Hz target 8.3 ms on qualified machines. |
| Cached scrub ≤100 ms, cold ≤300 ms | Require the correct timestamp. Show immediate playhead feedback. |
| No stall over 100 ms under load | Run export and transcription, track audio underruns, repeat in software mode. |

Publish per-machine results and separately qualify a minimum CPU-only test host. Failure means optimize or leave the row open. Simplify decorative drawing before affecting interaction or final output.

<a id="l05"></a>

## 05 · Record a recoverable, editable take

**Platform capture + audio · PROD-08–13 · Requires time and storage contracts**

### Define the recorder before adding devices

1. Create `creator-capture` with platform adapters implementing enumerate, request, preflight, start, pause, resume and stop. Use explicit states Idle → Selecting → Checking → Countdown → Recording ↔ Paused → Finalizing → Ready. Add permission denied, interrupted and recoverable failure outcomes. Releasing or cancelling a picker must release devices.
2. Send timestamped packets carrying take ID, stream ID, clock ID, PTS, unit, duration, sequence number, discontinuity flag and a releasable buffer. Track display origin, device-pixel scale, crop, rotation and geometry changes as events. Separate clean screen, optional camera, mic, computer audio and pointer data. Keep a recording manifest and optional composed playback file.
3. Start with Screen only, Screen + voice or Screen + voice + camera. Keep the camera off by default. Request only enabled devices. Verify decoded frames and sample counts with real meters. Let the user audition mic and system paths and confirm both. Distinguish intentional silence from a dead device. Preflight write permission, free space and estimated rate. Provide a visible recording indicator.

### Implement each capture backend

**Linux Wayland.** Query the portal's offered source types and cursor modes. Call `CreateSession → SelectSources → Start → OpenPipeWireRemote`, waiting for each asynchronous response and cancellation. Connect to the granted PipeWire remote only. Where supported use the returned serial to select the target, otherwise the scoped node ID. React to session closure. Renegotiate size, pixel format, stride and buffer type. Start with a mapped CPU buffer and qualify DMA-BUF separately.

Choose metadata cursor mode (4) if supported, otherwise embedded (2) or an explicitly supported hidden path (1). Metadata includes position and hotspot. It does not supply a reliable global button feed. If clicks are unavailable, offer dwell and user markers. With an embedded arrow, avoid redrawing another. Never require unrestricted raw input. Use a microphone stream and a separate monitor of the selected output sink. Request an approved global shortcut when supported and show the binding actually granted. Keep an on-screen alternative. [ScreenCast](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.ScreenCast.html) · [Cursor data](https://docs.pipewire.org/structspa__meta__cursor.html) · [Buffer timestamps](https://docs.pipewire.org/structspa__meta__header.html) · [PipeWire audio](https://docs.pipewire.org/1.2/audio-capture_8c-example.html) · [Global shortcuts](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)

**Linux X11.** Probe MIT-SHM for screen readback, XComposite for individual windows, XFixes for cursor shape and hotspot and XInput2 for permitted button events. Rebind window pixmaps on resize. Transform pointer positions into the captured region, discarding unrelated events. Use PipeWire or a qualified PulseAudio-compatible monitor and a separate mic. Test window occlusion, scaling, multiple displays and capture loss. Never substitute an XWayland-only view for full Wayland support. [X.Org extensions](https://www.x.org/guide/extensions/)

**Windows.** Check Windows.Graphics.Capture support and attach its picker to the native window. Allocate a frame pool, copy or retain frames safely, return buffers promptly and rebuild on resize or display loss. Disable cursor capture only with a functioning replacement. Record a selected WASAPI capture endpoint and separate shared-mode render loopback. Capture the camera through Media Foundation. Translate frame SystemRelativeTime and audio QPC values into common units. `IAudioCaptureClient::GetBuffer` reports the first sample position already converted to 100 ns units. Avoid converting it twice. Use device timestamps when valid, otherwise calibrate. Scope pointer-only input to the consented region and recording interval. [Screen capture](https://learn.microsoft.com/en-us/windows/uwp/audio-video-camera/screen-capture) · [Cursor switch](https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession.iscursorcaptureenabled) · [WASAPI loopback](https://learn.microsoft.com/en-us/windows/win32/coreaudio/loopback-recording) · [Packet time](https://learn.microsoft.com/en-us/windows/win32/api/audioclient/nf-audioclient-iaudiocaptureclient-getbuffer) · [Device timestamps](https://learn.microsoft.com/en-us/windows/win32/medfound/mfsampleextension-devicetimestamp)

**macOS.** Use ScreenCaptureKit to filter the chosen display/window and capture system audio. Exclude the application's preview where possible. Use AVFoundation for camera and microphone across the proposed macOS 14 baseline. Version-gate newer microphone capture and never open two mic paths simultaneously. Convert timestamps using the actual synchronization clock and Core Media host clock. Activate a permitted mouse-only event source only during the take. Revert to visible cursor or explicit focus if permission is denied. [ScreenCaptureKit](https://developer.apple.com/documentation/screencapturekit/capturing-screen-content-in-macos) · [AV synchronization clock](https://developer.apple.com/documentation/avfoundation/avcapturesession/synchronizationclock) · [Core Media conversion](https://developer.apple.com/documentation/coremedia/cmsyncconverttime(_:from:to:)) · [Quartz events](https://developer.apple.com/documentation/coregraphics/cgevent)

### Keep the webcam independent

When enabled, composite the camera into live preview **while recording** and write a playable composed take alongside clean synchronized sources. Preview the same layout in the editor. Import the clean sources with a linked camera layout and leave the flattened file out of that layer stack. If the desktop cannot exclude the preview, use a different monitor or hide the on-screen overlay and retain the compositor output. Explain the limitation. If the device disappears, mark the gap and let the user continue recording the screen. When camera is off verify **zero camera opens**.

### Manage long takes

- Fit `host_time = offset + rate × source_time` using paired timing samples per stream. Track residuals and correct slow drift with bounded audio resampling. Map the union of paused intervals out of sequence time once for all tracks. Keep raw PTS. Mark resets or gaps explicitly and recalibrate after reconnects.
- Provide countdown, minimized controls, Pause, Resume, Stop, Restart, confirmed Discard and a rebindable Ctrl+Alt+Z focus marker. Store local schedule time, time zone, daylight-saving ambiguity, permission state and planned duration. Preflight before starting. A sleeping or locked machine or outstanding picker leads to Missed or Needs permission. Never auto-bypass consent.
- Write short independently recoverable fragments beginning on keyframes. Start with a two-second target. Write to a temporary file, flush, validate, rename and publish its per-stream PTS range to the journal. Reserve room to finalize. Recover only verified fragments, scan orphans, report lost tail and avoid presenting a corrupt take as complete. [FFmpeg muxers and segments](https://www.ffmpeg.org/ffmpeg-formats.html)

**Lab.** Record 30 and 60 fps screen/window takes with all combinations of mic, system audio and camera. Use repeated visible flashes and looped tones at the beginning, every minute and the end. Test a two-hour run and an overnight soak, interrupt devices, suspend, revoke permission, resize, pause twice, fill a test volume and kill the recorder. Measure A/V residuals at each marker, discontinuities, dropped frames and recoverable tail. A proposed starting gate is ≤40 ms residual A/V offset across the long run and no unreported loss. The synthetic 20 ms edit test is a different measurement.

<a id="l06"></a>

## 06 · Build selection, focus and direct manipulation

**Editing + graphics · PROD-13–15, 21–27 · Depends on 02–05**

### Teach the timeline what a selection means

Implement one selection value carrying revision, sequence interval, target tracks, active object and attachment policy. Use it for drag, From/To fields, keyboard In/Out and transcript selection. Preview the affected time and tracks before changing them.

| Beginner action | Operation and assertion |
|---|---|
| Shorten this | Trim, split, ripple-delete, trim before/after, duplicate, reorder, join and frame-nudge. Roll changes a shared boundary, slip changes source in/out, slide moves a clip and adjusts its neighbors. Test handles and locked tracks. |
| Keep voice flowing | Link/unlink sound deliberately. J/L trims offset the sound boundary independently. Test three-point overwrite by computing the missing fourth endpoint. |
| Insert and continue | A three-second insert extends the program three seconds. Shift following connected content according to policy. |
| Replace this part | Replace exactly the chosen span. Show trim, fit or gap behavior when the source is too short. |
| Show over my narration | Add an independent video, still, transparent logo or sanitized SVG above picture. Preserve duration and voice. Secondary sound is opt-in. |
| Speed up waiting | Offer 0.25×–4× presets and supported custom rates. Preserve pitch, then add ramps, holds, reverse and replay. Inspect transitions for available handles and offer shorter blends when needed. |

### Recreate the sidebar example on moving video

1. Select 00:18–00:25. Choose **Focus here** and drag around the sidebar. Invert viewer fit, crop, screen zoom and HiDPI transforms so the target is stored in normalized source coordinates. A viewport magnifier only changes inspection.
2. Expand the target for reading context and compute the maximum zoom that keeps it visible within the safe area. If two controls must remain visible, frame their union. Shift or shrink the camera and reroute captions before obscuring a control. Let the user disable avoidance.
3. Start with 0.35 s ease-in, 6.30 s hold and 0.35 s return. Use smoothstep `3u² − 2u³` with clamped phase u. Shorten both ramps proportionally for short selections. Continue sampling live video. **Pan across** interpolates between two poses. **Follow** tracks the filtered pointer inside a dead zone and glides only when necessary.
4. For automatic suggestions, prioritize explicit markers, cluster meaningful clicks and dwells by location and time, suppress scroll jitter, size zoom by cluster spread and merge neighboring moves. Resolve manual targets before approved suggestions and inferred moves. Use one camera path. Never multiply independent zoom factors. A flattened import gets manual focus and optional visual analysis.
5. Save, reopen, switch aspect ratio and retime the source. Confirm the entire sidebar remains readable. Rerun suggestions. A manually adjusted focus remains unchanged and no second move appears.

### Animate the arrow and graphics

For each pointer event retain time, source position, visibility, hotspot, shape ID and optional click. Smooth movement without shifting click anchors. Draw each cursor vertex as `screen_transform(pointer + scale × (vertex − hotspot))`. Pulse 1.0× → 1.65× → 1.0× over 0.6 output seconds. The tip stays on the target. Keep ripple, halo, snap, idle fade and zoom independent. Merge overlapping pulses. Test a baked cursor with a halo only.

Drag a title, arrow, image, highlight, privacy region, caller label, shape or camera into the viewer. Store rest position, anchoring space, size, crop, rotation and z-order. Add align, lock, group, duplicate, numeric edit, reset, bring into view and nudge. Offer Enter, During and Exit. For Slide + fade interpolate offset and opacity together. Derive the path from the new rest pose after dragging. Fit phases to short clips. Keep draw, typewriter, rise, pop, pulse, drift and custom curves editable.

Build lower thirds, headlines, corner cards, split comparisons, steps, results, intro/outro and chapters as reusable groups. Test long names, emoji, right-edge collisions and overflow. Provide flat, gradient, wallpaper, imported still/motion, blur, border, padding, shadow, corner radius, crop, Fit/Fill, circle/square/wide camera, mirror, presenter-only, screen-only, side-by-side and independent aspect variants. Export a chapter list. The focus rectangle and resize handles never appear in output.

<a id="l07"></a>

## 07 · Turn narration into editable words and sound

**Speech + audio · PROD-16–20, 28–29 · Requires revisioned jobs and the shared mixer**

### Recognize and align locally

1. Package a CPU [whisper.cpp](https://github.com/ggml-org/whisper.cpp) worker with model choices Fast, Balanced and Accurate, plus language selection and detection. Keep a signed model manifest with model ID, language coverage, runtime version, license, digest, disk and memory estimates. Request consent before downloading or accept a local pack. Stage resumable transfers, verify bytes and load a short known phrase offline before activation.
2. Choose the narration stream explicitly. Convert a copy to mono 16 kHz for the recognizer. Retain the map to original sample numbers. Chunk with overlapping context and merge duplicates using time and word alignment. Store source word IDs, time bounds, language, uncertainty and speaker only if available. Treat word times as estimates. Test names, acronyms, accented speech and code terms.
3. Keep source words immutable. Track corrections separately. Deleting a sentence builds a reversible edit map. A manual cue containing only text cannot safely infer which words were deleted by a partial cut. Flag that cue for correction or align it against audio first. Test this legacy `words: []` case directly.

### Export what the audience actually hears

Rebuild finished words from approved clips and edits. Include repeated phrases when the source is reused and retime spoken inserts. Exclude removed sentences, silent graphics and music. For a reversed or ambiguous segment require transcript review. Offer UTF-8 TXT for Finished edit by default, Original recording separately, timestamps, optional speakers, Markdown chapters and timed JSON without rendering a video.

Generate corrected SRT and WebVTT with monotonic, positive cue ranges. Offer Plain, Dark plate, High contrast, Minimal, Large social, Phrase emphasis, Word highlight and Karaoke. Reflow after aspect changes. A rendered caption preserves style. SRT carries timed text. Qualify iTT and CEA-608 separately with container-aware validators and loss reports. [WebVTT specification](https://www.w3.org/TR/webvtt1/)

### Protect speech during cleanup

- Combine [speech activity detection](https://github.com/snakers4/silero-vad), transcript context, a dedicated acoustic hesitation detector and on-screen activity. VAD can locate speech and silence. It cannot identify a filler by itself. Build a consented, annotated test set that includes sounds omitted by the recognizer.
- Label uh, um, er, hmm, hmmm, mm, mmm and humm as candidates. Preserve meaningful “oh”, quoted examples, thinking sounds and time spent reading or waiting for a visible result. Test “Oh, that fixed it” and “type the word um” as protected examples.
- Start with Natural, offer Tighter. Use confidence bands calibrated per language. Auto-apply only validated low-risk edits. Send uncertain candidates to a short before/after loop. Leave unsupported languages in review mode. Track false removals separately from missed candidates and word error rate.
- Pad cuts around phonemes, prefer low-energy boundaries and crossfade audio over a few milliseconds. Apply one map to picture, voice, computer audio, camera, words and attached cues. Provide Restore here and Undo all. Require zero deletions in the protected regression set before automatic acceptance.

### Mix without burying the presenter

Build per-source bypassable hum removal, mild noise reduction, EQ, voice isolation, level matching and peak control. Compare an [RNNoise](https://github.com/xiph/rnnoise) prototype with bypass on quiet and noisy recordings, compensating delay. Check for lost consonants and pumping. Reject clipping and compare the mastered file with the same preview graph.

Show Voice clarity, Music level, Fade in, Fade out and Keep music below my voice first. Fit a bed to the selected range, use beat-aware loop points with crossfades, and recompute the ducking envelope after a cut. Mix narration, system, music and SFX independently with waveform trims, mute, solo, channels and stem export. A finger snap must never make the music duck unless explicitly routed that way.

Supply original or explicitly redistributable snap, pop, whoosh, impact, confirmation and riser sounds plus Calm focus, Serious tension and Confident progress beds. Track title, author, URL, license, hash, loudness and required attribution. Generate a credits sidecar. A license permitting finished-video use alone is insufficient for bundling raw audio. Test a transient aligned to a click, then move and trim that clip. The snap should stay with the event.

<a id="l08"></a>

## 08 · Make one click safe to repeat

**Automation + design · PROD-30 · Start with Focus here before Polish**

Each recipe generates ordinary editable timeline objects. Give it a stable identity using the recipe kind, target instance, source anchors and variant. Keep input revision and parameter hashes as separate validation metadata. Otherwise a tiny revision would create a duplicate recipe.

```text
resolve explicit selection and snapshot inputs
analyze immutable media, return candidates with reasons and source anchors
discard stale results or offer a fresh preview against current edits
preserve pinned objects and manually rejected suggestions
diff managed objects by stable identity, show additions and removals
validate timing, masks, audio continuity and scope
commit one undo group only if the base revision still matches
```

1. **Polish my recording.** Choose the narration, transcribe, protect meaningful actions, propose pause/filler cuts and resolve the new time map. Reflow captions, apply voice cleanup and place focus suggestions against final time. Show a concise summary such as “2 pauses shortened · 3 focus moves · 1 word to review.” Keep uncertain changes pending.
2. **Add impact.** Anchor one soft snap, an optional label and restrained emphasis to the same selected event. Preview the surrounding seconds. Expose Strength and Sound. A manually muted snap stays muted after reapplication.
3. **Add music.** Select one licensed bed, fit and fade it to scope, then duck against the approved speech track. An empty range must not silently add music to the whole project.
4. **Hide this.** Attach an opaque region before motion. If tracking fails, protect the uncertain frames or block the affected delivery for review. An unverified mask is a release risk.
5. **Make a short.** Propose source intervals that preserve meaning. Duplicate a layout, retain the original, place captions and camera away from controls and surface ambiguous crops. **Finish for LinkedIn / YouTube** creates files only.

**Regression exercise.** Run Polish twice, change one zoom by hand, reject one candidate, remove one sentence and rerun. Compare object IDs, pinned values, sound count and generated text. A no-change run adds no undo step. A changed run must undo once. Start a long analysis, open another project and verify the old result cannot land in it.

<a id="l09"></a>

## 09 · Qualify CPU, NVIDIA and Apple acceleration

**Media systems + ML · PROD-34 · Implement CPU first, test optional stages independently**

Expose Auto and CPU only. Let Advanced show preferred and actual execution per stage plus the reason for any fallback. CPU only disables optional compute and codec acceleration. Normal operating-system display and capture APIs can still require native graphics devices. Qualify a machine without a discrete GPU and a software-drawing path. Never disable editing or lower export settings because an accelerator is absent.

| Stage | CPU everywhere | Windows and Linux option | macOS option |
|---|---|---|---|
| Interface | Native software renderer | wgpu on compatible device | wgpu Metal |
| Capture and decode | Native acquisition to CPU frames, software decode | GPU surface transfer, NVDEC for supported streams | ScreenCaptureKit, VideoToolbox decode |
| Composition | Full CPU render plan | Qualified GPU kernels or filters | Qualified Metal effects |
| H.264 output | Reviewed software encoder | NVENC | VideoToolbox hardware session |
| Voice, music and fades | CPU mixer | Keep CPU path | Keep CPU path |
| Local speech | whisper.cpp CPU | Optional CUDA worker | Metal worker or separate MLX Whisper |
| Frame analysis | Rust luma comparison | Optional matching GPU compute | MLX array operations on Apple silicon |

### Replace the old hardware check

The 0.1.0 `encoder_works` function tests one 64×64 frame. An export with `-allow_sw 1` can also succeed using software. Instead cache a result per stage, OS, driver, device ID, worker digest, codec/profile, pixel format, dimensions and rational frame rate. Return supported, unavailable, busy, failed or untested. Invalidate on driver changes, memory failure or device loss.

1. Start with CPU and a cold cache. Probe optional workers asynchronously. For each requested profile, exercise real decode, transfer, filters, encode and mux separately. Verify a decodable result and actual device use. Compare elapsed time including copies against CPU.
2. In Auto, select only paths that passed. When a worker fails, reclaim resources and retry the failed operation once on CPU from immutable inputs. Restart a single-file encode in a fresh temporary file. Never append a different codec session to an unvalidated stream. Preserve the destination, quality, frame rate and audio. Disk-full, corrupt input and cancellation need their own handling.
3. For live recording, preflight sustainable throughput. On an accelerator fault close the last intact fragment, switch at a marked boundary if possible and report any gap. Never imply that lost live frames can be regenerated. Reserve memory for capture before running inference.

### Wire the choice into Rust

Put the selection logic in a platform-neutral crate. The provider-specific worker should implement probing and execution. Keep GPU SDKs out of the CPU binary. The following is a **design sketch** for the first tests. In production, attach a typed reason to every fallback and validate all requests against the output profile.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage { Decode, Compose, Encode, Speech, ShotScore }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Backend { Cpu, Nvdec, Nvenc, Cuda, VideoToolbox, Metal, Mlx }

struct Candidate {
    stage: Stage,
    backend: Backend,
    passed_profile_probe: bool,
    within_memory_budget: bool,
    faster_than_cpu: bool,
}

fn choose(stage: Stage, cpu_only: bool, ranked: &[Candidate]) -> Backend {
    if cpu_only { return Backend::Cpu }
    ranked.iter()
        .find(|c| c.stage == stage && c.passed_profile_probe
            && c.within_memory_budget && c.faster_than_cpu)
        .map(|c| c.backend)
        .unwrap_or(Backend::Cpu)
}
```

Build the ranked list from an allowlist of valid stage/backend combinations on the actual host. For example, MLX can enter ShotScore or Speech on arm64 macOS and never Encode. Pass only candidates with the exact request fingerprint. Never let the function load a vendor library. Add tests for an empty list, forced CPU, a failed NVDEC probe with working NVENC, a GPU that is slower after copies and a low-memory rejection. Validate the CPU profile first so a genuinely unsupported codec yields a useful error.


### NVIDIA experiment on both operating systems

Use the [NVIDIA support matrix](https://developer.nvidia.com/video-encode-and-decode-gpu-support-matrix-new) as a candidate list. Test the specific driver and shipped FFmpeg. `-hwaccels` and `-encoders` describe build options. Neither measures a device. Run these as individual commands from the kit. The decode probe assumes 8-bit 4:2:0 and uses NV12 for download. Use an appropriate format for other inputs.

```sh
ffmpeg -v error -xerror -f lavfi -i testsrc2=size=1920x1080:rate=60 -frames:v 120 -pix_fmt yuv420p -c:v h264_nvenc -f null -
ffmpeg -v error -xerror -hwaccel cuda -hwaccel_output_format cuda -i fixtures/hd/source.mp4 -vf hwdownload,format=nv12 -frames:v 120 -an -f null -
ffmpeg -n -v error -xerror -i fixtures/4k/reference.mp4 -c:v h264_nvenc -pix_fmt yuv420p -c:a copy probe-4k.mp4
python3 tools/timing_lab.py check probe-4k.mp4 --uhd
```

Confirm hardware surfaces, codec session, output count and driver telemetry in the worker. Test no driver, decode-only, encode-only, unsupported format, exhausted GPU memory, competing applications and loss during export. Run a separate local speech job to test CUDA. A working encoder says nothing about inference. A 6 GB laptop GPU is a useful pressure case. Record peak memory and whether CPU won. [NVIDIA FFmpeg guide](https://docs.nvidia.com/video-technologies/video-codec-sdk/13.0/ffmpeg-with-nvidia-gpu/index.html) · [FFmpeg hardware options](https://ffmpeg.org/ffmpeg.html#Advanced-Video-options) · [whisper.cpp](https://github.com/ggml-org/whisper.cpp)

### Mac experiment 1 · verify real codec acceleration

Use [VideoToolbox](https://developer.apple.com/documentation/videotoolbox) for supported H.264 decode and encode. Require a hardware session for the hardware probe and inspect [UsingHardwareAcceleratedVideoEncoder](https://developer.apple.com/documentation/videotoolbox/kvtcompressionpropertykey_usinghardwareacceleratedvideoencoder). In Auto allow explicit fallback and report the actual encoder. Repeat with Intel and M1, then force CPU. Keep app installation and all basic editing independent of MLX.

### Mac experiment 2 · detect scene changes with MLX

This proposed feature processes video frames locally. It produces **reviewable shot markers** without downloading weights. It gives MLX a real visual task as well as optional speech inference. Start with a Rust reference because copying tiny batches to the GPU may cost more than the calculation.

1. Build a signed, optional arm64 worker using pinned [MLX C bindings](https://ml-explore.github.io/mlx-c/build/html/overview.html) behind a small Rust ownership wrapper. Check the [MLX platform requirements](https://ml-explore.github.io/mlx/build/html/install.html) for the exact version. The researched Mac build targets Apple silicon and macOS 14+. Verify native architecture, library loading and resources on M1. No strong MLX linkage in the base executable.
2. Decode identical frames for both workers, preserving source PTS. Convert using the same color matrix and range into 160×90 full-range luma thumbnails. Batch 32 new frames plus the previous batch's last frame. Omit the predecessor only on the first batch. Clear it at discontinuities.
3. Convert to float **before subtraction** to prevent unsigned wraparound. The conceptual MLX operations below correspond to subtraction, absolute value and mean across height and width. Force evaluation before reading or timing the result. Release each handle once. [Array operations](https://ml-explore.github.io/mlx-c/build/html/ops.html) · [Lazy evaluation](https://ml-explore.github.io/mlx/build/html/usage/lazy_evaluation.html)

```python
# Pseudocode for the same calculation in the Rust and MLX workers
x = luma_u8.astype(float32) / 255.0
delta = mean(abs(x[1:] - x[:-1]), axis=(1, 2))
evaluate(delta)
emit(zip(frame_pts[1:], delta))
```

4. Flag local peaks above a calibrated rolling baseline. Compare the frames before and after a spike to reject one-frame flashes. Protect cursor movements, slides and scrolls from false cuts. Ask for human approval. A luma detector can miss equal-brightness changes. Evaluate a color histogram second pass on misses. [Adaptive detection background](https://www.scenedetect.com/docs/latest/api/detectors.html#adaptivedetector)
5. Compare black → white → white, expecting scores 1 and 0. Place a cut exactly across batches. Re-run on duplicate and variable-rate frames. Start with score tolerance 0.00001. Recheck borderline candidates on CPU and require identical accepted marker timestamps. Kill the worker mid-batch and verify one CPU retry with no duplicate markers.
6. Measure total wall time, warm-up, memory and battery impact on M1. If slower, leave Auto on CPU. Separately offer [MLX Whisper](https://github.com/ml-explore/mlx-examples/blob/main/whisper/README.md) with explicitly installed, verified local model paths. Never silently download a model or send narration to a provider on failure. Compare aligned output on a labeled speech set rather than requiring byte-identical wording across models.

**Exit check.** Record forced CPU results for every host. Attach actual Windows and Linux NVIDIA logs, Intel without MLX, and M1 with the helper present, absent and forcibly failed. Optional to use does not mean optional to test.

<a id="l10"></a>

## 10 · Add custom animation without handing Python the editor

**Animation runtime + security · PROD-31–33 · Requires isolated jobs and layer insertion**

### Work without a model first

1. Make `AnimationProject` hold engine, immutable runtime digest, selected scene, full revisioned source tree, fonts, authorized assets, dependencies, optional TeX, seed and render settings. Expose Describe, Preview, Add to timeline and expandable Code. Users may write arbitrary multi-file scenes or supply existing source without an API key.
2. Maintain separate adapters for [3b1b/ManimGL](https://github.com/3b1b/manim) using `manimlib` and [Manim Community](https://docs.manim.community/en/stable/guides/configuration.html) using `manim`. Probe each pinned version, CLI and actual backend. Provide a managed optional runtime, local import and a recovery path for failed dependencies. Existing scenes retain their pins. Do not run imported setup code automatically.
3. Make the first test a three-second transparent animated arrow and label over the selected range. Ask for 180 frames at 60 fps. Verify actual output, composite it over black and white and inspect the beginning, middle and end. Probe integer-only frame-rate handling and conform fractional rates explicitly. A MOV extension cannot prove alpha. A windowless renderer can still require a graphics context. Prove a software path per engine or keep that requirement open.
4. Render in a disposable workspace with a read-only runtime, approved inputs, a writable scratch area, no inherited secrets, network denied by default, controlled child processes and termination on cancel. Use argument arrays. Distinguish static syntax checks from executable imports and dynamic scene discovery. Qualify [Linux namespaces](https://github.com/containers/bubblewrap), [Windows AppContainer](https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation) and a [sandboxed macOS helper](https://developer.apple.com/documentation/security/app-sandbox). A separate process or virtual environment alone is insufficient. If isolation fails, block execution and retain source editing.

### Implement the 19 broker contracts

Treat `specs/MANIM_TOOLS.json` as a design contract. Generate typed Rust input/output validators and registry tests. Check project scope, host-issued IDs, path containment, symlinks, operation authorization and expected revision on the host for every call. Implement in the following order.

| Group | Exact tools |
|---|---|
| Discover | `manim_get_runtime`, `manim_search_reference`, `manim_read_selection` |
| Source | `manim_create_project`, `manim_inspect_project`, `manim_read_files`, `manim_apply_files`, `manim_restore_revision` |
| Validate | `manim_list_scenes`, `manim_discover_scenes`, `manim_validate_scene` |
| Render | `manim_render`, `manim_job_status`, `manim_cancel_job`, `manim_preview_frames` |
| Customize | `manim_propose_dependencies`, `manim_expose_controls` |
| Commit | `manim_insert_timeline`, `manim_update_timeline` |

### Connect providers last

Add adapters for [OpenAI function calls](https://platform.openai.com/docs/guides/function-calling), [Ollama with a compatible Qwen model](https://docs.ollama.com/capabilities/tool-calling) and [vLLM](https://docs.vllm.ai/en/stable/features/tool_calling/). Probe actual model, parser, tool-schema subset and vision support. Store keys in the OS credential store. Test connection, streaming, cancellation, history and error handling. Local-only mode denies external destinations and cloud fallback. For remote mode display the recipient and exact authorized text, files or frames before sending. Provider billing is external. Manual use stays free.

Run Describe → draft → validate → render → inspect frames → repair → verify output → insert. A text-only assistant receives diagnostics and human feedback. Preserve the last good render while revising. Stop repeated identical failures and offer a user-controlled continuation. Reject a completion from an older project revision. Inserting or replacing a clip is one undo group. Dragging the clip is native. Editing internal scene objects requires an exposed control or a source change and rerender.

**Fault tests.** Attempt path escape, unauthorized network access, unexpected subprocesses and a request for credentials. Deny each. Cancel a render with children, force missing fonts, stale revision, invalid JSON, quota failure at an external provider and no network. Existing editor functions and prior scene output must survive.

<a id="l11"></a>

## 11 · Turn professional workflows into small actions

**Specialist editing + imaging · PROD-35–41, 43 · Build on the same timeline**

Use [Apple's product description](https://www.apple.com/final-cut-pro/) and [release history](https://support.apple.com/en-us/102825) to maintain a versioned comparison. These are functional objectives. Each needs an independently implemented path, a beginner entry point, editable controls and an acceptance recording. Do not equate category coverage with complete Final Cut Pro parity.

### Build in dependency order

1. **Find this moment.** Index keywords, collections, ratings, alternate takes, word times, [OCR](https://github.com/tesseract-ocr/tesseract) and optional visual embeddings locally by source ID and PTS. Map hits back through every sequence occurrence. Test search after retiming and moving media. Rebuild an index without changing edits. A comparison view auditions takes without committing a replacement.
2. **Sync cameras.** Start with shared timecode, otherwise correlate waveform windows. Estimate offset and drift at multiple positions. Expose confidence and manual correction. Keep one chosen master microphone while switching video angles. Test mismatched frame rates, a dropped section, a manual angle override and an ambiguous automatic cut.
3. **Match the presenter.** Tag input primaries, transfer, range and bit depth. Use a pinned [color configuration](https://opencolorio.readthedocs.io/en/latest/) and a high-precision working space. Offer match, exposure, white balance, wheels, curves, LUTs and scopes. Keep the screen's UI colors protected from webcam fixes. Check grayscale ramps, color charts, 10-bit precision, HDR tags, display mapping and an SDR fallback using qualified displays.
4. **Keep this private.** Start with solid rectangles, ovals, blur and mosaic. Add [optical flow](https://docs.opencv.org/4.x/d4/dee/tutorial_optical_flow.html), keying, segmentation and background replacement. Preserve explicit correction keys on rerun. In an occlusion test sweep every output frame including blends, reframes and transitions for exposed target pixels. Use a conservative opaque cover or block export until corrected.
5. **Steady this shot.** Estimate camera path, smooth and show the required crop before applying. Offer bypass, rolling-shutter correction and independent motion blur. For retiming, compare nearest, blend and optical flow on screen text and occlusions. Reject a mode that makes a demonstrated label unreadable.
6. **Open camera footage.** Create a tested matrix for codec, container, camera profile, timecode, available RAW controls, depth and Cinematic metadata. Add separate 360 projection/seam and stereo eye-order tests. Publish exactly which operations survive each round trip. Offer an explicit flattened conversion when legal and feasible. Proprietary decoder access remains a dependency until verified.
7. **Save this look.** Provide reusable parameterized 2D/3D effects, adjustment layers, keyframes, curve editing, effect ordering, safe plugin hosts and versioned fallback renders. Remove an extension, reopen, inspect the fallback and restore the pin. A failing plugin cannot corrupt a project.
8. **Send to another editor.** Implement a documented subset of [FCPXML](https://developer.apple.com/documentation/professional-video-applications/fcpxml-reference) 1.15 and [OpenTimelineIO](https://opentimelineio.readthedocs.io/en/latest/tutorials/otio-timeline-structure.html). Start with source IDs, time bases, simple cuts, gaps, markers and transforms. Test import → export → independent editor → reimport. Compare frame positions, source handles, channels and layout. Emit a per-element loss report with Bake, Omit or Cancel for unsupported effects. Keep the original project.

### Judge beginner usability by observation

Give a first-time user a raw narrated recording. Ask them to protect a name, show a sidebar, remove a false start, add a quiet snap, change camera position and export a vertical version plus a transcript. Offer no editing terminology tutorial. Capture task completion, errors, scope mistakes, recovery attempts and time to first correct file. Repeat with keyboard-only and reduced motion. Use observed confusion to adjust defaults and labels, keeping advanced controls available.

<a id="l12"></a>

## 12 · Qualify delivery and block incomplete releases

**Release + QA · PROD-06, 34, 42–44 · Run early and repeat on final bytes**

### Create outputs from a frozen revision

1. Save independent layouts for source, 16:9, 9:16, 1:1, 4:5, 4:3 and custom. Begin with YouTube landscape 1920×1080, vertical 1080×1920, LinkedIn feed 1080×1350, square 1080×1080 and a small chat preset. These are editable starting choices. Check platform guidance at release time. Warn about upscale, crops, rate conversion, file size and expected processing time.
2. Qualify H.264/AAC MP4 first at source dimensions, 720p, 1080p, 1440p and UHD 3840×2160, including **1080p60 and 4K60 on CPU**. Cover 24, 30, 60 and supported rational rates. Distinguish source sampling, repeated frames and interpolated motion. Offline 60 fps output can take longer than real time. Real-time capture performance needs a separate test.
3. Add verified MOV and WebM codec combinations, looping GIF 360p–1080p presets and custom sizes, WAV, MP3, SRT, VTT, TXT, chapters, credits, stems and declared masters. Test unsupported choices before starting a job. Keep burned captions separate from clean versions and sidecars.
4. Freeze revision, sources, layout, settings and dependencies per variant. Write to a unique temporary path on the destination volume. Validate frame count, timestamps, color tags, audio, caption timing, duration and independent playback. Atomically promote only verified output using platform-safe replace behavior. Never overwrite an existing good file on failure. Provide cancellation, retry, playback and Open folder.
5. Queue variants durably. Interrupt one export, then resume verified segments or restart safely. Keep siblings intact. For optional remote workers require explicit opt-in, authenticated transport, authorized assets, pinned dependencies and signed results. Verify against local output. Disable remote delegation in local-only mode. Do not distribute stateful temporal effects until overlap, warm-up and boundary equivalence are proved.

### Test the candidate as a customer

| Run | Setup and expected evidence |
|---|---|
| Linux | Fresh Ubuntu DEB and supported Fedora RPM, plus AppImage on each declared host. Exercise GNOME/KDE Wayland and an X11 host. Repeat Linux CPU-only and NVIDIA. Record actual cursor capabilities per session. |
| Windows | Clean Windows 11 x64 for each EXE/MSI. Standard-user launch, managed install, mixed DPI, audio loopback and camera denial/regrant. Repeat CPU-only and on NVIDIA. |
| Apple silicon | M1 plus a newer Mac. Separate DMG and PKG runs. Native arm64, quarantined offline launch, permissions, CPU, VideoToolbox and MLX on/off/error. |
| Intel Mac | Native Intel hardware, DMG and PKG separately. Launch without MLX, exercise CPU, verify any claimed VideoToolbox mode. |
| Every format | No developer tools or system media utilities assumed. Verify install, application identity, permissions, real take, automatic cleanup, manual correction, save/reopen, 1080p60/4K60, subtitles, transcript, upgrade from the previous supported release and removal preserving projects. |

Start clean, install signed artifacts, import model packs locally or download once with permission, then block network access and complete the core flow. Test startup and recording without any models as well. Keep test harness utilities outside the clean app environment. Use independent QA tooling to inspect copied outputs. Virtual machines help with installation and upgrade checks. Real desktops and devices are required for capture, permission, audio, GPU and performance acceptance.

### Enforce exact artifact coverage

Replace recursive collection from old build directories with a CI job per matrix entry and one protected aggregation job. Use the same immutable source revision, version and dependency pins. Require a fresh artifact directory. Verify embedded executable architecture, bundle ID, installed version and signature before generating evidence. Hash **after** signing and stapling. Keep checksums, source, SBOM, licenses, logs, symbols, signed update metadata and attestations outside the nine-payload folder.

From the kit, set `REV` to the full immutable source commit and `V` to the version. Generate the template once. The `--folder` directory must contain only the final nine payloads named in that template.

```sh
python3 tools/release_inventory.py "$V" "$REV" > candidate.json
# Populate candidate.json from successful, independently verified CI jobs.
python3 tools/release_inventory.py "$V" "$REV" --folder payloads --report candidate.json
```

Put each payload's raw lowercase SHA-256 in `sha256`. Each `proofs` entry is `sha256:` followed by the digest of its separate signed test report. Include OS image, CPU, GPU/driver, stage backends, package hash, project fixture, test ID, expected and observed results, raw evidence location and reviewer in the report. The protected verifier must fetch the exact report, validate its signature and hash, match it to the candidate and require a passing outcome. Keep access-controlled logs free of private recordings, paths and API keys.

The supplied Python check enforces filenames, record count, nonempty regular files, unique payload digests, declared targets, source revision and evidence-digest shape. It **cannot authenticate reports, inspect machine code or verify signatures**. Nine synthetic unit tests cover success and structural failures. Keep the independent verification jobs mandatory. Check signed update metadata against replay, rollback and tampering. Test an interrupted update and recovery with a copy of the old project. [Update security principles](https://theupdateframework.github.io/specification/latest/)

### Troubleshoot before approval

| Symptom | First diagnostic | Corrective action |
|---|---|---|
| Installed build works only from a terminal | Compare resolved worker paths and dynamic libraries with a clean GUI launch | Fix relative loading and stage missing dependencies. |
| Pointer appears twice | Read actual cursor mode and inspect raw source | Disable replacement for embedded footage. |
| Caption contains deleted words | Inspect source word IDs and untimed legacy cues | Rebuild from the active map or require reconciliation. |
| Preview differs from export | Compare immutable plan digests, glyph runs, mix role routing and sample latency | Correct the shared evaluator before tuning codecs. |
| GPU listed but export fails | Inspect actual session initialization at requested profile and available memory | Retry on CPU in clean staging and report the fallback. |
| A platform is missing despite green CI | Compare expected artifact names, revision and signed report digests | Block the candidate, rebuild the affected target and regenerate evidence. |

> **Final decision.** No release with a missing OS, unverified install path, broken CPU baseline, lost edits, exposed protected frame or failed required workflow. If a specialist or optional backend still lacks evidence, keep that scope visibly open. Never advertise full parity based on a successful build or a count of completed tasks.


<a id="register"></a>

## Acceptance register

The reported baseline is the December 2026 development audit. Each row needs fresh release evidence. The owner roles and first assignments are proposed. The two product policies remain mandatory across all rows.

### PROD-01 · Native Rust interface, gel/water motion and measured responsiveness

[Lesson 04](#l04) · Desktop UI · Partial · architecture unmet

**First task** — Measure input-to-present latency during an interrupted panel transition and a busy 4K timeline.

**Acceptance** — Run the required native UI on all targets. interrupt animations and scrub/edit during rendering without blocked input, unstable hit targets or timeline movement. Meet the agreed performance budgets on named hardware, including reduced-motion and software-rendering cases.

**Trace** — CCP-046, CCP-047, CCP-050

### PROD-02 · Common preview/export rendering and audio behavior

[Lesson 03](#l03) · Media engine · Partial

**First task** — Capture the same plan at the preview and export boundaries, then compare frames and pre-encode PCM.

**Acceptance** — Preview and export the same edited ranges with matching timing, framing, typography, captions, alpha and audible mix behavior across supported formats/backends. Use declared visual/audio tolerances rather than claiming every encoder produces identical pixels.

**Trace** — CCP-002, CCP-028

### PROD-03 · Proxies, virtualized timelines, bounded caches and incremental media analysis

[Lesson 03](#l03) · Media engine · Missing for the required workflow

**First task** — Page a 1,000-object timeline and switch proxies back to originals before export.

**Acceptance** — Open and edit representative long/high-resolution projects while background analysis runs. keep memory and interaction within agreed budgets. Regenerate caches safely and render from originals without quality loss or broken source links.

**Trace** — CCP-029, CCP-051

### PROD-04 · Disk-backed history, durable jobs, relinking and portable projects

[Lesson 02](#l02) · Storage · Partial

**First task** — Restore a killed job and transfer a project with renamed and missing media.

**Acceptance** — Save/restart/crash-recover a complex project, restore its supported history, relink moved media and transfer it to another machine. Resume or safely restart interrupted jobs while preserving existing destination files.

**Trace** — CCP-003, CCP-029, CCP-045, CCP-051

### PROD-05 · Complete keyboard editing, accessibility, localization and workspace control

[Lesson 04](#l04) · Accessibility · Partial

**First task** — Complete one recording with keyboard alone and repeat with a screen reader in a translated interface.

**Acceptance** — Complete record-to-export tasks with keyboard and supported assistive technologies on every target. Verify translation coverage and layout for English, German, Spanish, French, Italian, Japanese, Dutch, Brazilian Portuguese, Turkish, Swedish, Icelandic, Estonian, Lithuanian and Slovak, plus the agreed Swiss locale variants.

**Trace** — CCP-030, CCP-050

### PROD-06 · Windows/macOS/AppImage releases and clean-machine acceptance

[Lesson 01](#l01) · Release engineering · Partial · platform acceptance unverified

**First task** — Build and independently install every package. Repeat final acceptance in lesson 12.

**Acceptance** — Install real release artifacts on each supported clean OS/architecture without developer tools. grant normal OS permissions, record/edit/export, upgrade without project loss and uninstall cleanly. Validate the actual shipped dependencies and signatures.

**Trace** — CCP-018

### PROD-07 · Project-owned settings, canonical timing and edit consistency

[Lesson 02](#l02) · Core editing · Partial

**First task** — Migrate a v1 project and verify the nine-second edit after reopening two projects.

**Acceptance** — Reopen two projects with different settings and preserve each exactly. Edit mixed-rate/variable-rate footage without drift, migrate older projects and apply all related time changes atomically through undo/redo.

**Trace** — CCP-001, CCP-003

### PROD-08 · Native whole-screen/window capture on all three platforms

[Lesson 05](#l05) · Capture · Partial · native capture unverified

**First task** — Exercise display and window selection, permission denial, resizing and session loss on each desktop.

**Acceptance** — Choose a real screen/window and capture it on qualified X11/Wayland/Windows/macOS desktops. move/resize windows or change displays and preserve intended framing, correct permission behavior and usable saved footage.

**Trace** — CCP-012

### PROD-09 · Device preflight, independent audio and synchronized source acquisition

[Lesson 05](#l05) · Audio capture · Partial · hardware behavior unverified

**First task** — Match flash and tone events across streams and prove independent mic and system levels.

**Acceptance** — Verify actual mic and computer-sound samples before recording, capture them separately, edit their levels independently and retain synchronization over long recordings and source interruptions. Avoid silently duplicating or dropping audio.

**Trace** — CCP-013

### PROD-10 · Countdown, pause/resume, take controls and recording shortcuts

[Lesson 05](#l05) · Capture · Partial

**First task** — Pause twice, mark focus, minimize and restart a take through the keyboard controls.

**Acceptance** — Operate recording from the keyboard or minimized controls, pause/resume without timestamp discontinuity, mark a focus point and restart/discard a take deliberately. Keep controller/camera-preview windows out of the recorded picture where supported.

**Trace** — CCP-014

### PROD-11 · Scheduled, overnight and interruption-recoverable recording

[Lesson 05](#l05) · Capture · Missing for the required workflow

**First task** — Run an overnight schedule and recover fragments after storage pressure or forced termination.

**Acceptance** — Schedule a take, handle a sleeping/blocked machine honestly, and recover usable synchronized segments after process failure, storage exhaustion or device loss. Normal OS permission requirements must remain respected.

**Trace** — CCP-015, CCP-029

### PROD-12 · Optional live webcam PiP with independent editing

[Lesson 05](#l05) · Capture + graphics · Partial · hardware behavior unverified

**First task** — Inspect clean camera and screen, then move the live inset after Stop. Check zero opens when off.

**Acceptance** — Record with or without a camera, then reposition/reshape/remove its independent synchronized layer. save/reopen and export the same composition. Support agreed screen/presenter/both/side-by-side layouts and imported-video insets.

**Trace** — CCP-013, CCP-026, CCP-048

### PROD-13 · Pointer telemetry, editable cursor and pulse/ripple effects

[Lesson 06](#l06) · Graphics · Missing

**First task** — Retiming must move a pointer event while its enlarged arrow tip remains on the target.

**Acceptance** — Record a pointer action, cut/retime/move its clip and preserve the event on the right frame and location. Change pointer size/style and export without a duplicate baked cursor or a jumping click target. label unsupported capture cases clearly.

**Trace** — CCP-B05, CCP-052

### PROD-14 · Manual focus, sidebar zoom and live-video Ken Burns/pan

[Lesson 06](#l06) · Graphics · Missing

**First task** — Animate the 18–25 second sidebar example and verify the moving content stays readable.

**Acceptance** — Select a time slice, point to the sidebar and apply a readable ease/hold/return zoom or pan. Refine it, undo it, save/reopen and export the same move without hiding the demonstrated control.

**Trace** — CCP-025

### PROD-15 · Automatic zoom suggestions and pointer-follow framing

[Lesson 06](#l06) · Automation · Missing

**First task** — Cluster a real capture into one focus path and protect a manual target on the second pass.

**Acceptance** — Generate sensible focus moves from a real recording, review/adjust them, rerun without duplicates and preserve manual decisions. Cuts and retiming must keep the focus on the action shown in the finished video.

**Trace** — CCP-B01

### PROD-16 · Offline speech recognition and model lifecycle

[Lesson 07](#l07) · Speech · Missing

**First task** — Verify a local model pack and run transcription offline after removal and reinstallation.

**Acceptance** — Install or import a model, disconnect the network, transcribe the intended source and produce usable timed words. Cancel/resume safely, handle model errors and keep CPU operation available without requiring a cloud account.

**Trace** — CCP-017, CCP-B02, CCP-016

### PROD-17 · Editable captions, eight styles and subtitle delivery

[Lesson 07](#l07) · Speech + graphics · Partial

**First task** — Round-trip eight caption styles and inspect SRT cue text after a mid-sentence edit.

**Acceptance** — Generate/import captions, correct/delete/retime words, choose a style and verify preview, burned output and sidecars after editing and reopening. Qualify VTT and broader iTT/CEA-608 workflows against the supported containers.

**Trace** — CCP-B02

### PROD-18 · Transcript export and editing the video through its transcript

[Lesson 07](#l07) · Speech · Partial

**First task** — Export original and finished text independently after a deleted line, insert and speed change.

**Acceptance** — Transcribe, delete or restore a sentence, splice/retime the video, then export original and finished transcripts that accurately reflect their respective media. Preserve the source words and timing across save/reopen.

**Trace** — CCP-023, CCP-049

### PROD-19 · Automatic pause and filler-sound removal

[Lesson 07](#l07) · Speech QA · Missing

**First task** — Build a protected speech corpus including quoted fillers and useful silent actions.

**Acceptance** — Clean a real narrated demo without truncating words or deleting necessary reading/loading/action time. Preview proposed cuts, restore individual ones and undo the whole pass while retaining synchronization with picture, camera, captions and focus.

**Trace** — CCP-B06

### PROD-20 · Voice denoise, hum removal, clarity and level matching

[Lesson 07](#l07) · Audio DSP · Missing

**First task** — Run a level-matched A/B test through noise reduction and check compensated latency.

**Acceptance** — Apply cleanup to the chosen narration, audition before/after and preserve intelligibility, natural pauses and sync. Hear the same cleanup in preview and export, with reversible per-source settings.

**Trace** — CCP-021

### PROD-21 · Drag-based and precision timeline editing

[Lesson 06](#l06) · Core editing · Partial

**First task** — Separate selection from move and trim. Verify one-frame nudges, ripple and independent audio edits.

**Acceptance** — Move/trim/insert clips with pointer and keyboard at frame precision, without selection/trim gesture conflicts. Keep connected content in sync and preserve edits through undo, save/reopen and export.

**Trace** — CCP-003, CCP-019

### PROD-22 · Importing, splicing and layering videos, images and graphics

[Lesson 06](#l06) · Core editing · Partial

**First task** — Insert, replace and overlay the same three seconds, comparing duration and narration.

**Acceptance** — Insert or replace a chosen interval and overlay an image/video while retaining intended narration. Verify duration, crop, alpha, source sound, save/reopen and final compositing.

**Trace** — CCP-022

### PROD-23 · Connected elements, grouped demo steps and nested scenes

[Lesson 02](#l02) · Core editing · Missing for the required model

**First task** — Move a grouped scene, verify source-attached versus fixed cues and reject a nested cycle.

**Acceptance** — Move or retime a demo step and have its narration, focus, camera, captions and cues follow according to their attachment policy. Edit a nested scene, restore it and preserve fixed events deliberately.

**Trace** — CCP-003, CCP-031

### PROD-24 · Advanced speed changes, holds, reverse and transitions

[Lesson 06](#l06) · Media engine · Partial

**First task** — Test holds, reverse, transitions and pitch through a variable-speed map.

**Acceptance** — Retime or hold a selected action while preserving linked source mappings and intelligible audio. Preview artifacts, adjust/revert and obtain the same timing and transitions in the exported file.

**Trace** — CCP-024, CCP-039

### PROD-25 · Broadcast graphics, annotations, title cards and chapters

[Lesson 06](#l06) · Graphics · Partial

**First task** — Build a reusable editable lower third and verify long text, safe areas and chapter output.

**Acceptance** — Choose a graphic for the selected slice, edit its text/style, position it, handle long text and reuse it. Preserve editable children, chapter metadata, timing and correct output after reopen.

**Trace** — CCP-B05, CCP-027

### PROD-26 · Direct placement and combined Enter/During/Exit animation

[Lesson 06](#l06) · Desktop UI · Partial

**First task** — Move a slide-and-fade object after animation and verify the new resting pose.

**Acceptance** — Drag any supported element into place, select independent entry/hold/exit behavior and adjust it visibly. Frame- versus recording-attached transforms must behave correctly through zooms, cuts, aspect changes and export.

**Trace** — CCP-053, CCP-043

### PROD-27 · Backgrounds, frames, crop and multi-aspect layouts

[Lesson 06](#l06) · Graphics · Partial

**First task** — Render the same camera and background across every aspect variant and verify independent layouts.

**Acceptance** — Change an edit between landscape and social layouts while keeping screen text, camera, captions and graphics readable. Save each layout independently and export the intended framing/background.

**Trace** — CCP-B04, CCP-026

### PROD-28 · Audio timeline editing, music fit, fades, ducking and stems

[Lesson 07](#l07) · Audio DSP · Partial

**First task** — Test a music loop, snap, fades, stems and voice-only ducking against the shared mixer.

**Acceptance** — Place music and effects on the selected range, fit and fade them, hear the true mix in preview and export without clipping or unexpected ducking. Export selected stems with an explicit recombination policy.

**Trace** — CCP-020, CCP-040

### PROD-29 · Licensed sound/music catalog, attention cues and beat/shot analysis

[Lesson 07](#l07) · Audio + content · Missing

**First task** — Audit source licenses, then attach a beat marker and snap across a ripple cut.

**Acceptance** — Select an appropriate reusable asset, audition it, attach it to the intended event and retain its provenance. Analyze beats/shots locally and make reviewable rhythm suggestions without damaging narration or promising engagement results.

**Trace** — CCP-020, CCP-027, CCP-033

### PROD-30 · One-click polish and range-scoped automation

[Lesson 08](#l08) · Automation · Missing for the promised outcomes

**First task** — Run Polish twice with a rejected candidate, pin one edit and undo the second pass.

**Acceptance** — Select a slice or project, run an action, inspect its changes, adjust ordinary timeline objects and undo once. Closing/reopening a panel must preserve selection, and repeating an action must not duplicate or overwrite newer manual work.

**Trace** — CCP-019, CCP-050, CCP-B01, CCP-B06

### PROD-31 · Full Manim authoring and managed rendering runtimes

[Lesson 10](#l10) · Animation runtime · Missing

**First task** — Render transparent scenes with both engines and reopen the exact multi-file source without a model.

**Acceptance** — Create or import a custom project, choose the exact engine, render and refine it without a model, then insert an alpha-capable result and reopen its source from the timeline. Preserve runtime and asset versions for reproducibility.

**Trace** — CCP-054

### PROD-32 · OpenAI API, Ollama/Qwen and vLLM connections

[Lesson 10](#l10) · Provider integration · Missing

**First task** — Run the same task across three adapters. Verify local-only mode and credential isolation.

**Acceptance** — Connect each qualified provider, generate/refine the same animation task and handle errors/cancellation. Keep keys out of projects/logs/workers and ensure local-only never switches to cloud. text-only models must not claim frame inspection.

**Trace** — CCP-055, CCP-017

### PROD-33 · Manim tools, generation/repair loop and safe timeline insertion

[Lesson 10](#l10) · Security + tools · Missing

**First task** — Validate 19 contracts, repair an invalid render and reject insertion against a stale revision.

**Acceptance** — Generate code, diagnose/fix a failed render, inspect verified frames, cancel safely and insert/update the intended range. Preserve last good output and reject stale completions. verify actual frame rate, duration, color and alpha before insertion.

**Trace** — CCP-056

### PROD-34 · Complete CPU operation and optional NVIDIA/Apple/MLX acceleration

[Lesson 09](#l09) · Compute systems · Partial · hardware acceptance unverified

**First task** — Force CPU and simulate a missing or failed accelerator on physical NVIDIA and Apple hardware.

**Acceptance** — Run every released feature on the qualified CPU baseline, then qualify optional acceleration per stage on real hardware. Handle low memory or backend failure without changing the requested result or blocking recording/playback.

**Trace** — CCP-016, CCP-017

### PROD-35 · Media organization, alternative takes and content search

[Lesson 11](#l11) · Media library · Partial

**First task** — Index spoken and visible text, then search and audition takes after relinking.

**Acceptance** — Find a spoken phrase or screen, compare takes, organize reusable media and seek to the correct source/sequence interval after cuts and relinking. Preserve organization and alternatives after reopening.

**Trace** — CCP-032, CCP-034

### PROD-36 · Multicam synchronization and angle switching

[Lesson 11](#l11) · Multicam · Missing

**First task** — Offset and drift a second camera, switch angles and maintain the master microphone.

**Acceptance** — Import several cameras and a master microphone, synchronize, switch angles, edit/retime the result and preserve sync and chosen audio through save/reopen/export.

**Trace** — CCP-035

### PROD-37 · Color correction, matching and end-to-end HDR

[Lesson 11](#l11) · Color science · Missing

**First task** — Grade camera footage without tinting UI colors and verify precision and HDR metadata.

**Acceptance** — Correct and match supported footage without distorting product-interface colors, preview in a declared display pipeline and deliver correctly tagged SDR/HDR at the promised precision. Save/reopen must preserve the grade.

**Trace** — CCP-036, CCP-038

### PROD-38 · Privacy masks, keying, background removal and object tracking

[Lesson 11](#l11) · Imaging + privacy · Missing

**First task** — Sweep all frames for uncovered test secrets after occlusion, motion and transitions.

**Acceptance** — Hide or isolate the selected target for the entire edited interval, correct tracking failures and verify no sensitive frame is exposed by cuts, transitions, motion or export. Preserve layer/alpha behavior and reversible controls.

**Trace** — CCP-037, CCP-B05

### PROD-39 · Stabilization, rolling-shutter repair and motion blur

[Lesson 11](#l11) · Imaging · Missing

**First task** — Review stabilization crop and optical-flow artifacts on moving software labels.

**Acceptance** — Analyze representative footage, show the framing/artifact tradeoff, allow strength/bypass changes and export the same reviewed result, including retimed footage.

**Trace** — CCP-039

### PROD-40 · Professional camera/RAW, depth/Cinematic, 360 and spatial media

[Lesson 11](#l11) · Formats · Missing as qualified workflows

**First task** — Build an import, edit and output matrix with camera samples, 360 seams and stereo order.

**Acceptance** — Publish and test an explicit supported-format matrix. Import, edit, preview and export each supported format with correct metadata and controls. identify unsupported formats without promising universal proprietary-format compatibility.

**Trace** — CCP-042, CCP-044

### PROD-41 · Advanced motion authoring, effect extensions and ecosystem equivalents

[Lesson 11](#l11) · Extensions · Missing

**First task** — Remove an effect extension and verify the fallback render and restored pin.

**Acceptance** — Author and reuse an effect/template, refine generated animation and reproduce it after reopen. Qualify extension failures and versioning. Treat ecosystem equivalents as independently implemented desktop capabilities, not access to another product’s proprietary assets.

**Trace** — CCP-043, CCP-027

### PROD-42 · Qualified 1080p/4K60 exports and destination-specific finishing

[Lesson 12](#l12) · Delivery QA · Partial · target throughput unverified

**First task** — Verify installed CPU 1080p60 and 4K60 output, subtitles, framing and target-player playback.

**Acceptance** — Export representative real projects at the promised dimensions/rates on qualified hardware, verify duration/sync/frames/audio and play the result in target players. Correctly apply captions/layouts and report conversion or unsupported output choices.

**Trace** — CCP-B03, CCP-028

### PROD-43 · FCPXML/OTIO editorial interchange

[Lesson 11](#l11) · Interchange · Missing

**First task** — Run FCPXML and OTIO through independent consumers, compare the edit and review the loss report.

**Acceptance** — Exchange a declared supported edit subset, verify source/timing/layout metadata and expose unsupported effects or fonts explicitly. Arbitrary lossless native-project interchange must not be inferred from XML parsing.

**Trace** — CCP-041

### PROD-44 · Batch variants, mastering and durable/distributed delivery

[Lesson 12](#l12) · Delivery systems · Missing for the required workflow

**First task** — Interrupt a batch of independent aspect variants, recover it and preserve existing outputs.

**Acceptance** — Queue multiple versions, restart or interrupt workers and recover without losing settings or overwriting good output. Verify every result, preserve job provenance and qualify any optional remote worker against the local render contract.

**Trace** — CCP-045, CCP-028, CCP-040


Sources are linked inline in lessons 00–12. Research checked 10 December 2026. Targets, proposed algorithms, code architecture and pass thresholds remain project decisions. See the accompanying input files for the historical baseline.
