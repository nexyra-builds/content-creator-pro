# Automatic installer builds and delivery

The [installer workflow](../../.github/workflows/installers.yml) calls the
[portable workflow](../../.github/workflows/portable-preview.yml) for pushes
and merges to `main`, pull requests targeting `main`, and manual runs.
Only successful main builds publish to
[GitHub Releases](https://github.com/nexyra-builds/content-creator-pro/releases).
The standalone portable workflow remains available for development builds.

| Installer | Native builds | Target |
|---|---|---|
| `.deb` | Ubuntu 22.04 and 26.04 | Ubuntu 22.04+ x64 with automatic runtime selection |
| `.snap` | Ubuntu 22.04, Snapcraft 8.14.5, strict confinement | Ubuntu 22.04+ x64 with snapd |
| `.exe` | Windows 2022, MSVC, NSIS 3.13 | Windows 10/11 x64, per user |
| `.msi` | Windows 2022, WiX 5.0.2 | Windows 10/11 x64, per machine |
| `.dmg` and `.pkg` | macOS 26 arm64 | Apple silicon M1 or newer on macOS 14+ |

The Snap keeps the Jammy runtime in `$SNAP/opt/nexyra` so its private
libraries stay separate from GNOME's GTK loaders. The workflow compares
the installed inventory with the DEB inventory and runs the desktop
self-check under confinement. If it fails, the Snap diagnostics artifact
includes the media worker output, binary hashes and available confinement
messages. Publication stays blocked. This check does not download or run AI models.

## Versions and downloads

The first release is **v0.0.1**. Main builds [queue in sequence](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency)
and increment the highest published `v0.0.N` tag. A new manual build on main
also advances the patch number. Only the publisher gets
[write access](https://docs.github.com/en/actions/tutorials/authenticate-with-github_token)
through the built-in GitHub token. Repository rules must permit release tags.

The publisher checks all six installers against packaging reports, runtime
manifests, version and commit. It streams release assets into a draft and
verifies the returned SHA-256 digests before publishing the version tag on
the built commit. Failed uploads leave a draft for the run. Builds are
marked **prerelease** pending native qualification. Use the Releases page
to find them, since the latest stable release link excludes previews.

## Build diagnostics

Open **Actions → Build and publish installers → run summary** for each
platform's status and error excerpts. Under **Artifacts**, download the
matching `diagnostics-<runner>-<attempt>` for command output, compiler errors,
worker checks and packaging logs. A runner that never starts cannot write
a log. Portable archives are retained for seven days. Diagnostics and
installer artifacts are retained for fourteen days. Signing setup runs
outside the captured build commands.

## Optional trusted signing

Without signing credentials the workflow produces clearly identified previews:
Windows unsigned, macOS ad-hoc signed and unnotarized. No trusted publisher
certificate can be manufactured by the workflow. Installing the following
secrets enables real signing automatically; a partial/invalid configuration or
failed verification fails the job instead of silently falling back.

| Platform | Source-repository Actions secrets |
|---|---|
| Windows | `WINDOWS_SIGNING_PFX_BASE64`, `WINDOWS_SIGNING_PASSWORD` |
| Apple | `MACOS_SIGNING_P12_BASE64`, `MACOS_SIGNING_PASSWORD`, `APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_PASSWORD` |

Windows expects an available valid publisher code-signing certificate/private
key in the PFX. The runner imports it into a temporary user certificate store,
uses the Windows SDK SignTool with SHA-256 and an RFC3161 timestamp, and verifies
the five publisher executables, embedded NSIS uninstaller, EXE and MSI.
FFmpeg's third-party executables retain their original provenance. The private
key is removed from the runner after packaging. A hardware-backed or hosted
signing service requires its vendor integration instead of this PFX import.
See [SignTool](https://learn.microsoft.com/en-us/windows/win32/seccrypto/signtool).

Apple expects a P12 containing **Developer ID Application** and **Developer ID Installer** identities for the same team, its password, and an Apple
Developer account/team plus app-specific password for notarization. A private
temporary keychain stores the identity and notary profile. Packaging signs
nested code first, notarizes and staples the app, then creates, notarizes and
staples the DMG and direct PKG. The keychain is removed afterward. Apple credentials never
enter recorded packaging command logs. See [Apple notarization](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow)
and the [Mac packager details](../../tools/ci/README-macos.md).

## Included runtime and provenance

- All required sibling Rust workers accompany the desktop; Apple silicon also
  includes its optional MLX helper. GPU drivers are not bundled or required.
- Windows/Linux media tools come from the digest-pinned GPL FFmpeg month-end
  build in [media-lock.json](../../tools/ci/media-lock.json). Upstream retains
  month-end builds for two years; refresh the lock before November 2028.
- macOS uses FFmpeg and FFprobe built from the pinned vcpkg revision for
  macOS 14. For Cairo, the [Pixman port patch](../../tools/ci/pixman-release.patch)
  pins the official 0.46.4 archive to its [published SHA-512](https://www.cairographics.org/releases/pixman-0.46.4.tar.gz.sha512).
  When updating vcpkg, check whether the upstream port still needs this patch.
  The disk image preserves the staged app signature. Packaging
  validates the relocated bundle after copying and ejecting the image.
- FFmpeg and FFprobe must expose the `fd` protocol; explicit nonfree builds
  and missing core H.264/HEVC/VP9/AAC/Opus encoders fail staging. Optional codec
  availability still follows the shipped runtime; no universal codec claim is
  made. MLX requires its separately qualified runtime and trusted app signature;
  shipping its helper alone does not enable acceleration.
- Each preview includes application source from the exact commit, runtime
  manifests, component/license inventories, package inspection/signing records,
  per-package checksums and a complete `SHA256SUMS`. The full CC-10 source,
  asset-rights and SBOM audit remains outstanding; the inventory is not a claim
  that this broader audit is complete.

Pinned Rust comes from `prod/rust-toolchain.toml`; Cargo always uses `--locked`.
Native architecture is checked and Actions are pinned to immutable revisions.

## Internal store candidates

Store jobs run after publication and upload only encrypted `.cms` artifacts. Set
`STORE_ARTIFACT_CERT_PEM` to the release team's public encryption certificate.
Keep the matching private key offline. To enable a job, configure its identity
as a repository variable and use the protected `store-packaging` environment.

- Windows MSIX uses variables `MS_STORE_IDENTITY`, `MS_STORE_PUBLISHER` and
  `MS_STORE_PUBLISHER_DISPLAY` from Partner Center. Version 0.0.N maps to 1.0.N.0.
- The sandboxed Apple silicon PKG uses variable `MAC_STORE_BUNDLE_ID` and secrets
  `APPLE_TEAM_ID`, `MAC_STORE_P12_BASE64`, `MAC_STORE_PASSWORD` and
  `MAC_STORE_PROFILE_BASE64`. Include both Store distribution identities in the P12.

These jobs prepare candidates. Submission and store review remain separate.

## Qualification and scope

This implements automatic preview delivery, with optional supplied signing
credentials. Windows setup checks include installation and removal, plus MSI repair. Both Mac packages use the same app bundle. The Mac target is Apple silicon only. Full clean-machine
install/upgrade/uninstall, hardware qualification, physical display/media UAT
and production release approval remain open under their existing tickets.

### Local verification on 2026-12-29

An isolated checkout based on `cab9b60` with the updated build scripts
stamped the workspace as `0.0.1` and built the Ubuntu 26.04 x64 preview
using `cmake -DPROFILE=preview -DJOBS=8 -P tools/ci/opencv.cmake`.
Staging used the local pinned media cache, native image tools and bundled
CUDA option. The worker self-check, MP4 probe, CPU and automatic hardware
checks and CPU analysis completed. Packaging this single runtime produced
`Ubuntu-26.04_64-bit-amd64_Nexyra-0.0.1.deb`. The archive inspection and
SHA-256 check passed. The same five checks passed after extraction outside
the repository with an empty home directory and only `/usr/bin:/bin` on PATH.
The local digest was `9a3bc7e46b3cb4de57505f7eceda79524e3d7e8389e666588e594781927ec144`.

The combined DEB, confined Snap, Windows EXE/MSI, Apple silicon DMG/PKG and
GitHub publication still need a hosted run. The local DEB was never installed.
