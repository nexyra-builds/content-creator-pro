# Nexyra Content Creator Pro

Content Creator Pro is a native desktop app for video creation and editing.

## Run from source

Install [Rust with rustup](https://rustup.rs/) and the [build dependencies for your OS](CONTRIBUTORS.md#install-local-dependencies). Open a terminal in the repository root. The commands enter `prod/`, where rustup selects the pinned toolchain, and build the desktop and its media workers together. The executable paths below use Cargo’s default target directory.

### Linux and macOS

```bash
(cd prod && cargo build --locked --workspace --profile preview && ./target/preview/creator-desktop)

# dev
(cd prod && ./target/preview/creator-desktop --dev-unlimited-reports)
```

### Windows PowerShell

```powershell
Push-Location prod
try {
    cargo build --locked --workspace --profile preview
    if ($LASTEXITCODE -eq 0) {
        & .\target\preview\creator-desktop.exe
    }
} finally {
    Pop-Location
}
```

On Ubuntu or Debian, install the build and desktop dependencies with the [APT commands](CONTRIBUTORS.md#linux--ubuntu--debian). Media import and playback require FFmpeg and FFprobe 7 or newer with the `fd` protocol. See [media setup](CONTRIBUTORS.md#media-and-optional-accelerators).

## Check the build

After building, run these from `prod/` to check worker availability and probe the bundled HD clip without opening the desktop window.

```bash
./target/preview/creator-desktop --self-check
./target/preview/creator-desktop --probe docs/media/hd.mp4
```

In PowerShell, use `.\target\preview\creator-desktop.exe` with the same arguments.

For startup logs, see the [local UAT launch commands](CONTRIBUTORS.md#build-and-launch-for-uat-from-the-repository-root). See the [workspace README](prod/README.md) for more development commands.

## Contributing

Before ticket work, follow [AGENTS.md](AGENTS.md) and consult the [project map](docs/PROJECT_CONTEXT.md) and [JIRA reference guide](docs/JIRA_REFERENCE.md). Run `python3 tools/jira_index.py task CC-xx --workspace prod` from the repository root. The original requirements are in [JIRA](JIRA/README.md).
