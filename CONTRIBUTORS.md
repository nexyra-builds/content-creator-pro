# Local development and UAT

The active Rust workspace is [`prod/`](prod/Cargo.toml). Run the commands below from the repository root, `content-creator-pro/`, unless stated otherwise. Local UAT uses the source-built desktop and its sibling workers. The user has now authorized [automatic installer CI/CD](prod/docs/INSTALLER_CI.md); local UAT commands below remain unchanged.

## Install local dependencies

### Linux / Ubuntu / Debian

Use a graphical desktop session with working audio and a session D-Bus. Install the native compiler, audio/capture headers, window-system libraries, file-dialog portal and media tools:

```bash
sudo apt update
sudo apt install -y \
  build-essential pkg-config clang libclang-dev \
  git curl ca-certificates python3 \
  libasound2-dev libpulse-dev \
  libpipewire-0.3-dev libspa-0.2-dev \
  libx11-dev libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev \
  xdg-utils shared-mime-info desktop-file-utils libgtk-3-bin \
  xdg-desktop-portal xdg-desktop-portal-gtk \
  ffmpeg
```

The capture workspace requires PipeWire 0.3.65 or newer. ALSA supports audio playback; PulseAudio and PipeWire headers support the capture adapters. Clang/libclang are used by the native binding build. Keep the portal backend appropriate to your desktop installed as well, such as GNOME or KDE's backend. Run the app as your normal desktop user.

Install Rust through [rustup](https://rust-lang.org/tools/install/) if it is not already installed:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
. "$HOME/.cargo/env"
```

The workspace pins Rust **1.100.1** and `rustfmt` in [`prod/rust-toolchain.toml`](prod/rust-toolchain.toml). Install that toolchain without changing the pin:

```bash
rustup toolchain install 1.100.1 --profile minimal --component rustfmt
```

### macOS / Apple silicon

Install the Xcode command-line tools, then [Homebrew's FFmpeg](https://formulae.brew.sh/formula/ffmpeg). The current ScreenCaptureKit dependency enables macOS 14 APIs; use a compatible macOS version and Apple SDK for the full workspace.

```bash
xcode-select --install
brew install pkg-config ffmpeg
```

Install rustup and the pinned toolchain using the Unix commands above. Before media UAT, copy the actual FFmpeg executables beside the preview binaries; the current resolver rejects sibling symlinks:

```bash
mkdir -p prod/target/preview
cp -L "$(command -v ffmpeg)" prod/target/preview/ffmpeg
cp -L "$(command -v ffprobe)" prod/target/preview/ffprobe
```

Keep Homebrew's dependent libraries installed. A loose local Cargo build uses CPU fallback when the optional MLX bundle requirements are not satisfied.

### Windows

Install Git, [Rust through rustup](https://rust-lang.org/tools/install/), and the [MSVC prerequisites](https://rust-lang.github.io/rustup/installation/windows-msvc.html): Visual Studio Build Tools with **Desktop development with C++** and a Windows SDK. Install the pinned toolchain above using the MSVC host target. Ensure `curl.exe` is available on `PATH` for Help's GitHub reporter.

Put compatible `ffmpeg.exe` and `ffprobe.exe`, along with any required DLLs, in `prod\target\preview\`. Use the PowerShell UAT command below for a native Windows build; a WSL build is a Linux build.

### Media and optional accelerators

Playback and analysis require **FFmpeg and FFprobe 7 or newer with the `fd` protocol** and the necessary media decoders. Distribution package versions vary; verify the installed binaries before media UAT:

```bash
ffmpeg -version
ffprobe -version
ffmpeg -hide_banner -protocols
ffprobe -hide_banner -protocols
```

Look for `fd` in the protocol lists. The desktop resolves real sibling executables first; on Linux it also supports `/usr/bin/ffmpeg` and `/usr/bin/ffprobe`. If the distribution's package is too old, use a compatible build and place its actual executables in `prod/target/preview/`. See the [FFmpeg protocol documentation](https://ffmpeg.org/ffmpeg-protocols.html#fd) and [local decoder requirements](prod/README.md#1-build-the-native-shell).

The default desktop build uses software rendering. GPU SDKs and MLX are optional for local startup; consult [the existing accelerator guide](prod/docs/ACCELERATORS.md) for the currently implemented device paths and CPU fallback.

## Build and launch for UAT from the repository root

Run this in Bash or Zsh from `content-creator-pro/`:

```bash
(cd prod && cargo build --locked --workspace --profile preview && RUST_BACKTRACE=full ./target/preview/creator-desktop --dev-unlimited-reports 2>&1 | tee ~/content-creator-pro-startup.log)
```

The subshell enters `prod/` so rustup selects the pinned toolchain, Cargo builds the complete workspace, and the desktop finds its sibling workers in `prod/target/preview/`. Your terminal stays at the repository root afterward. These paths assume Cargo's default workspace target directory, without a `CARGO_TARGET_DIR` override.

The app launches only after a successful build. Full Rust panic backtraces are enabled, and app stdout/stderr are shown in the terminal and written to `~/content-creator-pro-startup.log`. Each run replaces that log. Keep `~` unescaped so the shell expands your home directory. Build output remains in the terminal; the supplied pipeline logs the application run.

`--dev-unlimited-reports` enables unlimited local bug/feature submissions for human UAT during that application run. It bypasses the app's two-reports-per-rolling-hour quota and records UAT submissions separately in `github-issue-reports-uat.sqlite3`; normal quota history is preserved. The flag is not saved as a preference; omit it to launch with the normal limit. It can be combined with `--reduced-motion` in either order. GitHub permissions and service-side rate limits still apply.

For native Windows, run the equivalent from the repository root in PowerShell:

```powershell
Push-Location prod
try {
    cargo build --locked --workspace --profile preview
    if ($LASTEXITCODE -eq 0) {
        $env:RUST_BACKTRACE = "full"
        & .\target\preview\creator-desktop.exe --dev-unlimited-reports 2>&1 |
            Tee-Object -FilePath (Join-Path $HOME "content-creator-pro-startup.log")
    }
} finally {
    Pop-Location
}
```

These commands build and launch the local application; they do not run tests or invoke the packaging tool. Human UAT results must be recorded separately from a successful build. Follow [AGENTS.md](AGENTS.md) and the assigned JIRA ticket when contributing code.

## Optional native UI timing trace

For a local profiling run, set `CCPRO_UI_TRACE` to a new JSONL filename. From the
repository root, after the preview build above:

```bash
(cd prod && CCPRO_UI_TRACE="$HOME/content-creator-pro-ui-$(date +%Y%m%d-%H%M%S).jsonl" RUST_BACKTRACE=full ./target/preview/creator-desktop --dev-unlimited-reports 2>&1 | tee ~/content-creator-pro-startup.log)
```

The trace records native event processing, update, view, layout, draw and render
submission/return timings. It records neither typed text nor media contents.
A bounded nonblocking queue sends records to a local writer; `dropped_records`
reports overflow. The filename must not already exist, and its parent directory
must exist. Omit the variable for normal UAT.

Render return is not verified physical display presentation or the first
correct decoded frame. See [trace scope and retained evidence](prod/docs/UI_LATENCY.md)
before interpreting these values as user-visible latency.

## Project packets and double-click opening

Save and Save As create `{project_name}.ccpro`, containing the current project
state, media and permitted dependencies. Reopening restores that saved revision;
the previous session's undo stack is not part of the packet. See
[project packet behavior](prod/docs/CCPRO_PROJECTS.md).

File presents Auto Save with a right-aligned **On/Off** toggle. It defaults to
**On**; an explicitly saved off setting is respected. It saves
after active processing reaches a safe boundary. A white 3-pixel bar at the
bottom shows `Auto saving to {file name}.ccpro` while the save is in flight.
Unnamed projects receive an `Untitled project.ccpro` in the application profile;
use Save As to choose a permanent name and location.

**State Manager**, between File and Help, lists up to 12 retained
versions. Changed states are captured on a five-minute cadence from launch,
with busy periods coalesced into one pending snapshot. Restoration preserves
the current state before opening the selected version. The separate history
continues when Auto Save is off. See the [state and file inventory](docs/PROJECT_STATE_PERSISTENCE.md)
for what is portable, what is retained locally, and known restoration gaps.

After building, register the current development executable for `.ccpro` files
from the repository root. Re-run this command after this icon update, after
moving the build, and after rebuilding the macOS development app:

```bash
./prod/target/preview/creator-desktop --register-document-type
```

On Windows use PowerShell:

```powershell
& .\prod\target\preview\creator-desktop.exe --register-document-type
```

Registration is per user and does not build an installer. It associates saved
`.ccpro` projects with the approved **CC Pro icon**, using multiple native sizes.
On Linux it refreshes the MIME type, application entry and user icon cache.
Windows registers the application as an Open With choice and supplies its
document icon; if another default already owns the extension, select Content
Creator Pro in the operating system's Open With dialog. macOS registers a local
development `.app` with its application and document icons. Refresh the
file-manager view if it still shows a cached generic icon. Keep the referenced
development build available. Registration is explicit; saving a project does
not change operating-system settings.

You can also open a packet directly while retaining the UAT launch flag:

```bash
RUST_BACKTRACE=full ./prod/target/preview/creator-desktop --dev-unlimited-reports --open "/path/to/My project.ccpro" 2>&1 | tee ~/content-creator-pro-startup.log
```

File-manager launches use the regular report limit; the unlimited-submissions
flag applies only when explicitly included in the command.
