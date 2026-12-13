# Automatic installer builds and delivery

CC-09/10/11/12/13/16/17/19/20/24. The user authorized installer CI/CD on
2026-12-13, overriding the earlier installer deferral for these packages.

The [GitHub Actions workflow](../../.github/workflows/installers.yml) builds on
pull requests to `main`, pushes to `main` (including merges), and manual runs.
Only successful main-branch runs publish. Pull requests receive no publishing,
Apple, or Windows signing credentials. A direct push to main also builds;
require pull requests in GitHub branch protection if all changes must be merged.

| Installer | Native build | Declared baseline |
|---|---|---|
| `.deb` | Debian 12 amd64 container on Ubuntu runner | Debian 12+ / Ubuntu 24.04+ amd64; actual ELF dependencies recorded |
| `.exe` | Windows 2025 x64, MSVC, NSIS 3.13 | Windows 10/11 x64; native installer/GUI qualification still required |
| `.dmg` | macOS 15 arm64 | Apple silicon M1 onward, macOS 15+ |

The target repository is the public
[nexyra-builds/content-creator](https://github.com/nexyra-builds/content-creator).
The publisher uploads installers as **GitHub Release assets**, not binary Git
commits. It initializes a README/default branch if that repository is empty.
Each version is `{workspace-version}.{Actions-run-number}`, bound to one full
source commit. Reruns retain the version and refuse to replace a published set
with different bytes. New main commits produce new versioned preview releases.

All three platform jobs must succeed before publication. The publisher checks
the expected installer set, version/source bindings and corresponding source
archive, creates a draft, streams uploads, checks returned SHA-256 digests,
and only then publishes it. A failed upload leaves a resumable draft. It never
overwrites an existing public candidate. Releases remain marked **prerelease**
even when signed; this workflow does not certify unfinished product features or
human UAT. Use the destination's Releases page, since `/releases/latest` excludes
prereleases.

## One-time GitHub setup

In the **source** repository `nexyra-builds/content-creator-pro`, open
Settings → Secrets and variables → Actions → New repository secret:

| Secret | Required value |
|---|---|
| `INSTALLER_PUBLISH_TOKEN` | Fine-grained token restricted to `nexyra-builds/content-creator`, with repository **Contents: Read and write** and the automatically granted Metadata access |

Authorize the token for the organization if required. Keep the token in Actions
secrets. It is consumed only by the final main-branch publisher and is never
embedded in the application. The existing application's reporting mechanism is
unchanged, as explicitly requested. Do not reuse its reporting token for CI.

The repository's normal `GITHUB_TOKEN` covers source checkout and Actions
artifacts; it does not grant cross-repository release access. See GitHub's
[token scope documentation](https://docs.github.com/en/actions/tutorials/authenticate-with-github_token)
and [fine-grained token setup](https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/managing-your-personal-access-tokens).

Commit and merge the workflow and its scripts to main after setting that secret.
No separate deployment click is required on subsequent merges. To rebuild the
same commit, use Actions → Build and publish installers → Run workflow on main.
Actions must be enabled in the source repository, with the pinned official
checkout/cache/artifact/Python actions allowed by organization policy.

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
the five publisher executables, embedded NSIS uninstaller and outer setup EXE.
FFmpeg's third-party executables retain their original provenance. The private
key is removed from the runner after packaging. A hardware-backed or hosted
signing service requires its vendor integration instead of this PFX import.
See [SignTool](https://learn.microsoft.com/en-us/windows/win32/seccrypto/signtool).

Apple expects a **Developer ID Application** P12, its password, and an Apple
Developer account/team plus app-specific password for notarization. A private
temporary keychain stores the identity and notary profile. Packaging signs
nested code first, notarizes and staples the app, then creates, notarizes and
staples the DMG. The keychain is removed afterward. Apple credentials never
enter recorded packaging command logs. No Developer ID Installer certificate
is needed for a DMG. See [Apple notarization](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow)
and the [Mac packager details](../../tools/ci/README-macos.md).

## Included runtime and provenance

- All required sibling Rust workers accompany the desktop; Apple silicon also
  includes its optional MLX helper. GPU drivers are not bundled or required.
- Windows/Linux media tools come from the digest-pinned GPL FFmpeg month-end
  build in [media-lock.json](../../tools/ci/media-lock.json). Upstream retains
  month-end builds for two years; refresh the lock before November 2028.
- Mac uses Homebrew `ffmpeg@8` at or above the recorded minimum. Installed
  formulas, versions, source checksums, recipes and dependency origins are
  captured. The packager recursively embeds and relocates non-system dylibs,
  rejects newer deployment targets, and verifies a copied/ejected bundle.
  Homebrew bottles are recorded inputs, not a fully reproducible input lock.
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
Native architecture is checked. Actions and the Debian image are pinned to
immutable digests. Dependency/build caches are separated by platform, Rust
version and lockfile. Every payload and output directory starts fresh. No new
tests or test cases were added.

## Qualification and scope

This implements automatic preview delivery, with optional supplied signing
credentials. It does not implement an in-app updater, APT repository, managed
MSI/PKG, RPM/AppImage, or automatic Intel Mac delivery. Full clean-machine
install/upgrade/uninstall, hardware qualification, physical display/media UAT
and production release approval remain open under their existing tickets.

Local verification and remaining activation requirements are recorded below
after the current build checks complete. No CI speedup benchmark is claimed.
