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

## Record and share a video

1. Click **Record** and enter the four digits shown to confirm the listed access for this session. For individual choices, open **Settings → Security**, change any combination of switches and select **Apply access rights**. Enter the new PIN to apply all changes together. Cancel leaves current access unchanged. The OS can also prompt. Record skips the PIN while screen recording is allowed. Quit resets every grant.
2. In **Settings → Devices**, select the microphone and compare **Speech**, **Trade show** and **Bypass** with a replayable ten-second mic check. Check the left and right speakers. Preview the webcam to adjust framing, brightness and contrast. Choose Blur, a [scene](prod/docs/measurements/recording-2026-12-27/gallery-live.png) or your own JPG or PNG. The background fills the webcam frame with centered cropping. Keep logos away from the edges and check placement in the preview.
3. Adjustments apply to new recordings in every project. Click **Save defaults** to keep them after restarting. You still choose which inputs to record each time you launch the app.
4. In **Record**, pick a screen source, enable the audio inputs you want and optionally turn on the webcam and choose its corner. Click **Start recording** directly or use **Preview** first. The preview stays visible. After **Stop and save**, the verified HD take appears in the project. Working files stay in the local profile unless you choose a working folder.
5. Use **File → Save** or **Save As** for a portable `.ccpro`. Save, Save As and Auto-save keep the current project metadata and the HD MP4 for each new take, including PiP and sound. Older packets may still include raw originals. Use **Export** to create a separate video. The default is 1080p60 H.264 with 48 kHz stereo AAC.

Recording needs an FFmpeg build with libx264, AAC and FLAC. Windows uses the system capture picker, WASAPI, DirectShow and a gdigrab desktop fallback, macOS uses ScreenCaptureKit and AVFoundation, and Linux uses X11 or the Wayland portal plus PipeWire. See [verified platforms and limitations](prod/docs/measurements/recording-2026-12-27/README.md).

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


## Citations

 The Manim Community Developers. (2026). Manim – Mathematical Animation Framework (Version v0.22.1) [Computer software]. https://www.manim.community/
