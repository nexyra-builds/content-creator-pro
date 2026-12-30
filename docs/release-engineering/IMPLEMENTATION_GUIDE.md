# NEXYRA CONTENT CREATOR PRO
## Cross-platform release engineering and app-store deployment
**Technical implementation guide · JIRA EPIC REL-001 · Revision 1.0 · 29 December 2026**

**Scope:** Free Apache-2.0 desktop distribution, GitHub Actions, Microsoft Store, Mac App Store, Ubuntu App Center/Snap Store, GitHub Releases, and secondary Flathub, WinGet and Homebrew distribution.

**Execution directive:** Implement this as a separate release-engineering EPIC after the existing 293 product implementation tickets (unless product leadership explicitly changes that sequencing). Do not replace the application codebase, rewrite the UI framework, change the business model, or add unrelated product features. All paths and ticket IDs below are proposed; use the actual repository and product identifiers discovered in REL-01. This guide is a tutorial and implementation specification, not a claim that Nexyra has already built or passed certification.

---

# 1. Objective and non-negotiable release policy

Every eligible push/merge to protected main automatically allocates its next patch version and attempts a complete signed release. Begin with **v0.0.1**; subsequent eligible main commits are v0.0.2, v0.0.3, etc. No engineer manually edits a version or pushes a release tag. A release is not public merely because a compilation succeeded.

**No known broken packages may be published.** No CI design can guarantee that a compiler, network, signing service, hosted runner or external store never fails. The production guarantee is fail-closed publication: required failures prevent release, retries are bounded, and an already verified release remains available. There must be no skipped required check, ignored nonzero exit code, placeholder installer, automatic force-push, or "green" workflow hiding a failure.

### Definition of done
- An approved release commit builds from a clean checkout with locked dependencies on every required architecture.
- Every required installer passes package inspection, actual installation, startup, feature smoke validation, upgrade/uninstall checks where applicable, license checks, and appropriate signature/notarization verification.
- A complete exact-inventory manifest, SHA-256 checksums, release notes, provenance and dependency inventory describe the final bytes.
- The GitHub Release becomes public only after all required gates pass. No unsigned direct Windows EXE or unnotarized macOS DMG is labeled production-ready.
- Store submission jobs promote the verified artifacts, not new builds. The store's own transformation/signing or Flathub's source build is recorded separately.
- Store certification, review and availability are tracked separately; neither an upload nor an HTTP success is interpreted as publication.
- A failed store submission is repaired and retried using the same verified candidate where possible; it never destroys the prior live store version or silently replaces an immutable GitHub asset.
- Desktop recording/editing/local export remains free, usable offline, and Apache-2.0. Optional paid cloud publishing is not a prerequisite for the free release.

# 2. Proposed release matrix

Initial support baseline is a recommendation to be confirmed against Nexyra's actual dependencies and support policy, not a promise of already working platforms.

| Channel | Architecture / initial target | Required deliverable | Signature / publication |
|---|---|---|---|
| GitHub Releases Windows | x64 Windows 10/11 (only versions actually tested) | Nexyra-0.0.1-windows-x64-setup.exe | Authenticode, trusted timestamp |
| GitHub Releases Windows | x64 | Nexyra-0.0.1-windows-x64.msi | Authenticode, stable upgrade identity, trusted timestamp |
| Microsoft Store | x64 | Nexyra-0.0.1-windows-x64-store.msix | Partner Center identity; Store signs delivered package |
| GitHub Releases Linux | amd64 Ubuntu 22.04/24.04 (confirm compatibility) | Nexyra-0.0.1-linux-amd64.deb | SHA-256 + release provenance; no promise of APT repository signing |
| Ubuntu App Center | amd64 | Nexyra-0.0.1-linux-amd64.snap | Canonical Snap Store |
| GitHub Releases macOS | Apple Silicon arm64 + Intel x86_64 | Nexyra-0.0.1-macos-arm64.dmg and Nexyra-0.0.1-macos-x64.dmg | Developer ID, hardened runtime, notarized, stapled |
| Mac App Store | arm64 + x86_64 universal if dependencies permit | Nexyra-0.0.1-macos-universal-store.pkg | Mac App Store distribution identities, sandboxed |
| GitHub Releases Linux optional | amd64 | Nexyra-0.0.1-linux-amd64.AppImage | Provenance/checksum; smoke test FUSE and supported distros |
| Flathub | x86_64 initially; aarch64 when verified | Human-maintained Flatpak source manifest, AppStream metadata | Flathub builds, review, AI policy |
| WinGet | x64 | Version-specific manifest referencing signed EXE | Community review |
| Homebrew | arm64/x86_64 | Cask referencing corresponding notarized DMG | Tap or upstream review |

**GitHub public release contract:** EXE, MSI, DEB, SNAP, two DMGs, SHA256SUMS, release-manifest.json, release notes and SBOM(s) are required for the proposed initial matrix. The MSIX and Mac App Store PKG are internal store candidates, not direct-install deliverables; the latter is not interchangeable with a Developer ID installer. They may be archived privately or as access-controlled CI artifacts for promotion. Optional formats only join the required inventory after the owners have tested and approved them. If macOS universal store packaging proves incompatible with a native dependency, resolve it before enabling that store; do not advertise universal support without evidence. Add Linux/Windows ARM64 as separate architecture expansion tickets, not untested aliases.

# 3. Architecture: one commit, separate trust boundaries

```text
PR -> secretless native checks / package rehearsal -> protected main
    -> automatic main-commit queue -> reserve v0.0.1
    -> release candidate: native build -> package -> unsigned inspection
    -> restricted signing jobs -> post-sign validation / install tests
    -> exact inventory + SHA256 + SBOM + provenance + release evidence
    -> create protected tag -> GitHub draft -> upload entire verified inventory -> auto-publish
    -> promotion jobs (same source and recorded package hashes)
       |-> Microsoft Store -> certification -> live
       |-> Mac App Store -> processing -> review -> live
       |-> Snap Store -> beta -> stable -> live
       |-> WinGet / Homebrew -> manifests -> review
       `-> Flathub human-managed submission / source rebuild
```

Do not publish independent partial platform releases from build jobs. Avoid a cross-store all-or-nothing promise: Apple, Microsoft and Canonical are independent services with different review schedules. The GitHub Release may be live while a store is pending or rejected. State that explicitly in the release ledger; users retain the validated direct-download version. If product owners require simultaneous launch, hold GitHub publication and coordinate approved store release controls manually; atomic publication across third-party stores is not technically available.

## 3.1 Repository implementation structure

```text
.github/
  workflows/
    ci.yml                  # PR + main; no secrets
    candidate.yml           # main push + recovery; packages + evidence
    promote-stores.yml      # approved dispatch for immutable release
    reconcile-stores.yml    # scheduled and manual status reconciliation
    dependency-maintenance.yml
  CODEOWNERS
  dependabot.yml
docs/release/
  platform-support.md
  onboarding.md
  permissions.md
  recovery.md
  store-listings.md
  release-ledger/           # durable records in separate protected location
  toolchain.lock.json
  artifact-contract.json
  build-identity.json
packaging/
  common/
    LICENSE, NOTICE, icons, metadata, THIRD_PARTY_NOTICES
  windows/
    setup.iss              # Inno Setup proposed, or existing EXE tool
    Product.wxs            # WiX MSI recipe or existing MSI tool
    AppxManifest.xml
    Assets/
  linux/
    deb/DEBIAN/control.in
    deb/DEBIAN/postinst    # only if indispensable
    deb/usr/share/applications/
    deb/usr/share/metainfo/
    snap/snapcraft.yaml
  macos/
    Info.plist.in
    entitlements-direct.plist
    entitlements-store.plist
    entitlements-helpers.plist
    distribution/
  winget/
  homebrew/
scripts/release/
  validate-version.py
  build.sh
  build.ps1
  stage.py
  package-deb.sh
  package-windows.ps1
  package-macos.sh
  package-snap.sh
  sign-windows.ps1
  sign-macos.sh
  verify.py
  smoke-linux.sh
  smoke-windows.ps1
  smoke-macos.sh
  assemble-manifest.py
  verify-manifest.py
  publish-github.sh
  promote-apple.sh
  promote-windows.ps1
  promote-snap.sh
  reconcile.py
release-base.json          # approved first release commit and mapping policy
CHANGELOG.md
Cargo.lock
rust-toolchain.toml
```

Use existing equivalents instead of duplicating working scripts. The Flatpak/Flathub manifest must be human-authored under the applicable Flathub policy; this guide does not supply one.

## 3.2 Release version contract

Release versions are generated from an immutable first-parent main history baseline, not a version-bump commit. At cutover designate the approved commit BASE_SHA as the first eligible public release; store in a protected policy record or repository variable RELEASE_BASE_SHA. Calculate for eligible first-parent main commit C:

```bash
git fetch origin main --tags
# Require BASE_SHA and C on origin/main first-parent ancestry before calculation.
N=$(( $(git rev-list --first-parent --count "$BASE_SHA..$C") + 1 ))
VERSION="0.0.$N"
TAG="v$VERSION"
```

Enforce squash or merge to main, no force-push. A merge or one-commit push creates one eligible first-parent commit. If a batch pushes several first-parent commits, each is queued. Retries reuse C and version. Patch overflow above 65535 stops and requires a reviewed mapping epoch change, never wraps. Major/minor version changes similarly require new reviewed epoch and increasing Windows package version.

Generate version metadata in an ephemeral build checkout: update actual Cargo package/workspace-inherited version, any frontend metadata, Cargo.lock as required for local package version, installer manifests, app About and release notes. Implement TOML-aware rendering; compare rendered Cargo.lock to source, allowing ONLY expected local package version changes, never dependency graph changes. Build with cargo build --locked after rendering. Record source commit, generated patch hash and rendered lock digest. Never commit or push generated version changes to main (prevents infinite loops). Check embedded version in artifacts.

| Item | v0.0.1 example | Rule |
|---|---|---|
| Git tag, release title | v0.0.1 | Created only after mandatory gates pass; immutable annotated tag |
| Rendered version / Cargo / app About | 0.0.1 | Derived SemVer |
| EXE product/file metadata | 0.0.1.0 | Four numeric components |
| MSI ProductVersion | 0.0.1 | Three numeric components; validate Windows Installer bounds |
| MSIX identity | 1.0.1.0 | Map (major+1).minor.patch.0; first >0, last 0 |
| Debian package | 0.0.1-1 | Debian package revision fixed for candidate |
| Snap | 0.0.1 | Store revision separate |
| Apple CFBundleShortVersionString | 0.0.1 | ASC marketing version |
| Apple CFBundleVersion | 1 | Durable monotonic build integer independent of app version |
| WinGet, Homebrew, Flathub | 0.0.1 | Upstream version |

MSIX maps v0.0.2 to 1.0.2.0 and v0.1.0 to 1.1.0.0; keep mapping after first submission. Validate platform bounds (MSI ProductVersion major/minor <=255, build <=65535). Reserve Apple build number durably before signing; changed store binary needs a new number, identical retry must reconcile remote state. Reject downgrade and collision.

### Durable queue: no lost main merges

GitHub Actions concurrency groups allow at most one running and one pending run; bursts can replace a pending run. Do not assume one workflow run per merge is guaranteed. Reconciliation enumerates ALL eligible first-parent commits from BASE_SHA through origin/main. The push event is a wake-up, scheduled reconciliation and manual dispatch are recovery triggers. Use one global release-worker concurrency group with cancellation off; each wake-up discovers all work rather than treating github.sha as the only candidate.

Persist state in a protected release ledger (transactional service or separate protected deployment metadata branch written by scoped GitHub App; no writes to main). Each entry: commit SHA, sequence, version, state, attempt, artifact digest, timestamps, tag/release ID, store states and reason. Reserve via compare-and-swap or unique key on commit/version; one worker can claim candidate. Recheck remote state before irreversible changes. Process oldest nonterminal candidate per run with bounded duration; scheduled reconciliation or trusted explicit dispatch continues queue. For high cadence use external durable queue or GitHub App dispatcher; never discard commits because Actions coalesced wake-ups.

States: QUEUED -> BUILDING -> VERIFIED -> GITHUB_DRAFT -> GITHUB_PUBLISHED. FAILED retains diagnosis and reserved version. Automatically retry transient failures; deterministic failures block promotion. A human may mark an irreparably broken commit SUPERSEDED when a fix is merged, with reason; next version advances leaving an honest gap. Never reuse a published or superseded version for another commit. Keep published versions accessible. Every eligible push is accounted for; every successful candidate publishes automatically. First cutover must be a known-green release.

A manual rehearsal targets a protected commit without public release; no tag or version consumption.

# 4. GitHub repository and security setup (one-time)

1. Ensure the org owns the source repo and release accounts; maintain at least two recovery-capable human admins with MFA/hardware security keys where supported.
2. Settings > Actions > General: default workflow token read-only; restrict allowed actions; require trusted actions pinned to full upstream commit SHA. Do not invent SHA values; resolve approved action releases in a review PR and record them.
3. Enable protected main, no unreviewed direct pushes, required PR approvals, required successful checks, no force-pushes, branch up-to-date checks or merge queue where supported. CODEOWNERS must cover workflows, release scripts, packaging and security policy. Protect v* tags: only dedicated release bot may create; no update/delete. Enable immutable releases if supported.
4. Create environments: signing-windows, signing-macos, github-production, microsoft-production, apple-production, snap-production, secondary-production. Restrict deployments to protected main and authorized workflows. Require initial onboarding/security review, but no per-commit human approval for routine automated signing and GitHub publication; use independently reviewed workflows, branch gates, locked credentials. Store approval may remain necessary for first publication or exceptional promotions. Document any plan limitations and enforce via equivalent protected manual process; never assume a protection exists.
5. On public repo PRs, run untrusted code only on ephemeral hosted runners; never use pull_request_target to execute PR code with secrets. Build jobs get contents:read. Signing and publishing use approved commit only and minimal permissions. Avoid caching signed packages, keychains, secrets or signing-session credentials. Signer consumes exact candidate artifacts authenticated against run ID/commit and hash, not arbitrary PR content.
6. Set up artifact retention long enough for store review (e.g., 90 days subject to plan); additionally archive the signed store candidates and manifest in controlled retention storage so review can outlive CI retention.
7. Use explicit runner labels; confirm Xcode SDK requirement and installed tool versions. Use native Linux, Windows, Apple Silicon and Intel runners; if Intel runner deprecates, migrate with a new validation PR. On public repos standard hosted runner compute is generally free; storage/capacity and external service costs may apply.

### Environment variables and secrets

| Environment | Secret / variable | Purpose |
|---|---|---|
| signing-windows | WINDOWS_SIGNING_* | Approved cloud/HSM signing service identity, or provider-supported credentials; no plaintext key |
| signing-windows | WIN_TIMESTAMP_URL (variable) | Trusted RFC3161 timestamp endpoint |
| signing-macos | MAC_DEVID_P12_B64, MAC_DEVID_P12_PASSWORD | Developer ID Application outside-store signing |
| signing-macos | MAC_APP_STORE_P12_B64, MAC_APP_STORE_P12_PASSWORD | Store distribution app certificate |
| signing-macos | MAC_INSTALLER_P12_B64, MAC_INSTALLER_P12_PASSWORD | Store installer signing certificate |
| signing-macos / apple-production | APPLE_KEY_ID, APPLE_ISSUER_ID, APPLE_API_P8_B64 | Scoped App Store Connect key; separate role/key for notarization where feasible |
| signing-macos | APPLE_TEAM_ID (variable) | Verified Apple team |
| microsoft-production | MS_TENANT_ID, MS_CLIENT_ID, MS_CLIENT_SECRET | Microsoft Entra service principal; least supported role |
| microsoft-production | MS_SELLER_ID, MS_PRODUCT_ID (variables) | Verified Partner Center product |
| snap-production | SNAPCRAFT_STORE_CREDENTIALS | Restricted exported credentials, name/channels/permissions as supported |
| secondary-production | CHANNEL_BOT_TOKEN (if needed) | Narrow GitHub App/fork identity for secondary PRs; no Flathub AI automation |
| GitHub Release | GITHUB_TOKEN | Only publish job gets contents:write |

Do not reuse user passwords, log secrets or pass signing keys through artifacts. Base64 is encoding, not encryption. Import Apple private keys into a temporary keychain and delete it in an always-run cleanup. Prefer short-lived federated credentials where the signing provider supports them. Keep secure signing outside untrusted build steps. Schedule expiration checks (60/30/14 days), rotate with overlap, test and revoke old credentials.

# 5. Build and packaging baseline (tutorial)

## 5.1 Lock dependencies and configure builds
- Inspect the existing Rust crates, FFI, C/C++ helpers, codecs, UI framework/build pipeline, FFmpeg/other media tools, GPU/CPU feature use, external downloads and embedded assets. Use the project's actual framework (Tauri, egui, Qt, GTK, etc. only if already present). Do not introduce Tauri solely to generate installers.
- Commit Cargo.lock and rust-toolchain.toml with the exact approved Rust toolchain. Lock compiler/linker, SDK, package tools, frontend lockfiles if any, dependencies and native binary hashes. Record runner image, compiler versions, Xcode build, SDK, and package tool versions. Hosted labels still roll; a label is not an exact image pin.
- Linux: compile against oldest supported ABI (e.g., Ubuntu 22.04 container if compatible); test on oldest and newest supported systems. Building on a newer glibc and claiming compatibility with older ones is prohibited. Pin container digest. Do not use target-cpu=native for public binaries; dispatch optimized kernels at runtime.
- Windows: native MSVC, approved Windows SDK, correct VC runtime redistribution or static linkage as audited; verify x64. macOS: native arm64 and x86_64, explicitly approved MACOSX_DEPLOYMENT_TARGET and SDK.
- Prefer deterministic inputs and sorted staging. Signed/timestamped packages are not necessarily bit-for-bit reproducible; record final hashes and build provenance rather than claiming impossible deterministic signatures.
- On the development workstation reproduce each platform's build on equivalent OS or VM. Never attempt to compile/sign macOS Store packages on a Linux runner.

Illustrative commands (use discovered actual package/bin name):
```bash
cargo fmt --all -- --check
cargo fetch --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release --locked --package ACTUAL_DESKTOP_CRATE
```
Do not introduce blanket lint rules that invalidate unrelated existing product code without an approved baseline. Honor existing project test policy; release smoke and packaging verification are mandatory even if earlier product tickets did not require new unit tests.

## 5.2 CI workflow contract

Create ci.yml with pull_request and push to main, cancellation of stale runs, read-only token, native build matrix, lock validation, linter/test baseline, package rehearsal, and one final required gate that fails if any matrix job was skipped, canceled or failed. Example skeleton (not a drop-in workflow; substitute real upstream action SHAs and implement scripts first):

```yaml
name: CI
on:
  pull_request:
  push:
    branches: [main]
permissions:
  contents: read
concurrency:
  group: ci-${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: true
jobs:
  native:
    strategy:
      fail-fast: false
      matrix:
        include:
          - {os: ubuntu-22.04, platform: linux-amd64}
          - {os: windows-2022, platform: windows-x64}
          - {os: macos-15, platform: macos-arm64}
          - {os: macos-15-intel, platform: macos-x64}
    runs-on: ${{ matrix.os }}
    timeout-minutes: 60
    steps:
      - uses: actions/checkout@REPLACE_WITH_VERIFIED_COMMIT_SHA
      - name: Rehearse native build and package (Linux/macOS)
        if: runner.os != 'Windows'
        shell: bash
        run: bash scripts/release/ci.sh "${MATRIX_PLATFORM}"
        env:
          MATRIX_PLATFORM: ${{ matrix.platform }}
      - name: Rehearse native build and package (Windows)
        if: runner.os == 'Windows'
        shell: pwsh
        run: ./scripts/release/ci.ps1 -Platform $env:MATRIX_PLATFORM
        env:
          MATRIX_PLATFORM: ${{ matrix.platform }}
  gate:
    if: always()
    needs: [native]
    runs-on: ubuntu-24.04
    steps:
      - name: Require native matrix success
        env:
          RESULT: ${{ needs.native.result }}
        run: test "$RESULT" = success
```

Add actual job for actionlint/YAML, shell lint, manifest validation and version checks; include it in gate needs. Every native script must explicitly fail for external process failures (PowerShell check $LASTEXITCODE; bash set -euo pipefail). Use artifact upload/download official actions at verified SHAs, unique names including run ID, OS, architecture and stage. Verify absence of unsupported paths, secret files and symlinks before upload. Cache only dependency/compiler caches keyed by OS, arch, toolchain, lock digest and recipe. Always support a clean no-cache path.

## 5.3 Linux direct installer
Use existing package builder if available; otherwise dpkg-deb assembly. Stage executable under /usr/bin or /usr/lib/nexyra plus /usr/bin launcher; shared icons and .desktop under appropriate /usr/share locations; license and notices under /usr/share/doc/nexyra. No root-run application and no postinstall network downloads. Explicit dependencies from actual linked libraries; inspect with readelf/ldd and dh_shlibdeps where appropriate. Package control template:

```text
Package: nexyra
Version: 0.0.1-1
Architecture: amd64
Maintainer: VERIFIED ORGANIZATION <VERIFIED SUPPORT EMAIL>
Section: video
Priority: optional
Depends: DISCOVERED_AND_VERIFIED_DEPENDENCY_LIST
Description: Nexyra Content Creator Pro
 Desktop screen recording, editing and local export.
```

On Linux runner (staging paths are examples):
```bash
dpkg-deb --root-owner-group --build stage/deb dist/Nexyra-0.0.1-linux-amd64.deb
dpkg-deb --info dist/Nexyra-0.0.1-linux-amd64.deb
dpkg-deb --contents dist/Nexyra-0.0.1-linux-amd64.deb
lintian dist/Nexyra-0.0.1-linux-amd64.deb
sudo apt-get install -y ./dist/Nexyra-0.0.1-linux-amd64.deb
```
Test application as an unprivileged user; launch from desktop, verify offline, export sample video. Install previous release before upgrade once v0.0.2 exists, check migration and removal. Never purge user projects on uninstall.

## 5.4 Windows direct installer and MSIX
Use existing Windows installer solution if present; Inno Setup is a reasonable direct EXE option and WiX a native MSI option. Build direct setup with stable AppId, architecture restrictions, versioned display name, Start Menu entry and uninstall registration. Prefer per-user install unless requirements justify admin. Validate silent install/uninstall modes and exit codes. Stage runtime libraries and media helpers; check DLL architecture, no unexpected network fetch. Add file version resources before signing.

MSI is mandatory as a distinct native enterprise installer (not a renamed EXE). Use pinned WiX Toolset or existing MSI generator. Define stable UpgradeCode, stable component GUIDs/paths, unique ProductCode per major-upgrade release strategy, derived ProductVersion, MajorUpgrade rules preventing downgrade, and documented installation scope (per-machine MSI recommended for enterprise). Test migration/detection between EXE and MSI; prevent conflicting installs with actionable guidance. Use the same audited staged payload for EXE and MSI. Sign required binaries before packaging and final EXE and MSI. Example WiX v4+ CLI after authoring Product.wxs and checking exact toolchain:
```powershell
wix build packaging/windows/Product.wxs -arch x64 -d ProductVersion=0.0.1 -o dist/Nexyra-0.0.1-windows-x64.msi
if ($LASTEXITCODE -ne 0) { throw 'MSI build failed' }
# Use Start-Process -Wait -PassThru and check ExitCode for msiexec.
msiexec.exe /i dist\Nexyra-0.0.1-windows-x64.msi /qn /norestart /l*v msi-install.log
```
Verify ICE validation using chosen tools, Authenticode and timestamp. Test silent install, upgrade previous MSI, uninstall, repair where supported, and user-data retention. Capture verbose installer logs. Handle exit 3010 explicitly as reboot necessary and complete validation after reboot; never ignore nonzero exit code.

MSIX is a separate packaging profile: exact Package/Identity Name and Publisher from Partner Center, mapped version, processorArchitecture, application ID, icons, required capabilities, supported Windows target family. A full-trust Win32 desktop entry may need runFullTrust and justification. Do not declare UWP capabilities blindly. Test packaged app file/registry behavior, process launch and capture. Never write to the read-only package location. Do not rely on a self-update service in the Store build.

Use MakeAppx and SignTool from approved Windows SDK (resolve exact path):
```powershell
& $MakeAppx pack /d stage\msix /p dist\Nexyra-0.0.1-windows-x64-store.msix
if ($LASTEXITCODE -ne 0) { throw 'MSIX packaging failed' }
& $SignTool verify /pa /all /v dist\Nexyra-0.0.1-windows-x64-setup.exe
if ($LASTEXITCODE -ne 0) { throw 'Authenticode verification failed' }
```

Store MSIX can be submitted unsigned for Microsoft signing as allowed by the Store route. For local install testing create a separate signed test copy with matching publisher and test certificate installed only in disposable VM; never promote test-signed MSIX to public or trust its certificate on production machines. Run Windows App Certification Kit (WACK) using the installed SDK and archive reports. For direct EXE and MSI, obtain production Authenticode signing via a trusted CA/cloud signing service, timestamp the final package and verify all executable components as required. Do not use a self-signed certificate for public EXE. Validate clean Windows, install without developer tooling, open project, record/export, upgrade/uninstall. Physical Windows capture/GPU test may need dedicated clean test machine.

## 5.5 macOS direct distribution and Store
Build Nexyra.app with Contents/MacOS executable, Resources, Frameworks and signed helper bundles. Generate Info.plist with real bundle ID, display name, icon, architecture/deployment info, CFBundleShortVersionString, CFBundleVersion, microphone/camera usage descriptions where relevant. Inspect Mach-O architecture with file/lipo, dependency paths with otool -L; no references to runner home or Homebrew prefixes. Use @rpath/@loader_path when bundling permitted libraries. Ensure all native libraries are license-compatible.

Direct DMG: sign nested executable code inside-out with Developer ID Application, hardened runtime, required entitlements only; sign outer bundle last. Avoid using codesign --deep for signing (verification can use --deep). Create DMG, sign it, submit to notarytool using approved API authentication, wait for Accepted, staple, verify. Example commands after staging/signing nested helpers:
```bash
codesign --force --options runtime --timestamp --sign "$DEVID_IDENTITY" \
  --entitlements packaging/macos/entitlements-direct.plist stage/Nexyra.app
codesign --verify --deep --strict --verbose=2 stage/Nexyra.app
hdiutil create -volname Nexyra -srcfolder stage -ov -format UDZO "$DMG"
codesign --force --timestamp --sign "$DEVID_IDENTITY" "$DMG"
xcrun notarytool submit "$DMG" --key "$KEY_PATH" --key-id "$APPLE_KEY_ID" \
  --issuer "$APPLE_ISSUER_ID" --wait --output-format json > notarization.json
# Parse JSON and require status Accepted. Fetch log for rejection.
xcrun stapler staple "$DMG"
xcrun stapler validate "$DMG"
spctl -a -t open --context context:primary-signature -vv "$DMG"
```
Ensure stage contains only app plus intentional Applications link; no key or temp file. Mount DMG read-only, copy to Applications, verify app/launch on actual supported OS and architecture without Xcode. Test Gatekeeper on clean user environment.

Mac App Store: separate sandbox profile with only required entitlements. ScreenCaptureKit, OS privacy prompts, user-selected file access/security-scoped bookmarks, microphone/camera, app group/keychain sharing if genuinely necessary, helper inheritance correctly configured. No arbitrary executable downloads, self-updater or privileged helper circumventing sandbox. Use Apple Store distribution identity and installer identity accepted by current Apple tools; sign nested code and outer app. For universal build, merge each compatible Mach-O binary per architecture before signing and ensure resources and helpers are consistent. Package Store app:
```bash
productbuild --component stage-store/Nexyra.app /Applications \
  --sign "$MAC_INSTALLER_IDENTITY" "$STORE_PKG"
pkgutil --check-signature "$STORE_PKG"
```
Verify entitlements and provisioning requirements for actual app; don't reuse Developer ID signatures for Store build. Mac App Store review replaces the separate direct distribution notarization process. Test sandboxed release configuration with appropriate development/test signing and subsequently via approved Apple distribution testing. Archive certificates' public metadata, not private keys.

## 5.6 Ubuntu Snap
Use strict confinement; start with a supported base appropriate to tested ABI (e.g., core24 if compatible). The actual build recipe must stage the same commit; use a pinned approved Snapcraft tool and native runner. Prefer the currently maintained Canonical craft-actions Snapcraft pack action (verify full SHA and inputs) or a pinned supported build host. Validate recipe/schema and build locally before CI. Avoid old deprecated actions. Include app launcher, icon, metadata and only discovered plugs: desktop, desktop-legacy if needed, wayland, x11, opengl, audio-playback, audio-record, camera, home/network if justified. Confirm each interface's autoconnect status; explain manual permissions to users and request approval only when necessary. Screen capture under Wayland should use XDG Desktop Portal/PipeWire with explicit user consent; do not bypass sandbox. Use actual runtime checks and support deny/revoke. Snap classic confinement requires exceptional approval; it is not fallback for broken permissions.

```bash
snapcraft
sudo snap install --dangerous ./Nexyra-0.0.1-linux-amd64.snap
snap connections nexyra
snap run nexyra
```
Local unsigned installation is only for disposable test hosts. The public Snap Store handles assertions and approved channels. GitHub-distributed unsigned snap requires explicit local unsigned installation and is not a replacement for store signing; label clearly. Where publishing the raw local snap publicly is undesirable, record it as a CI-only candidate and make Ubuntu App Center the documented normal path after product approval.

# 6. Release workflow mechanics

## 6.1 Candidate orchestration
Create candidate.yml triggered by push to main, scheduled reconciliation and workflow_dispatch for recovery/rehearsals. Use one global release-worker concurrency group with cancel-in-progress false; separate lock per store app. Preflight selects oldest eligible candidate from durable queue, not merely event SHA. Validate commit is on protected main first-parent ancestry, generate version, and pass commit/version outputs to every checkout. Required job graph:

| Job | Needs | Runner / permissions | Output |
|---|---|---|---|
| preflight | none | Linux read | canonical version, commit, release ID, reservations |
| linux-build | preflight | Linux read | DEB, Snap, staged SBOM |
| windows-build | preflight | Windows read | unsigned EXE/MSI components/setup recipes, MSIX |
| mac-build (matrix) | preflight | native macOS read | unsigned app trees, universal inputs |
| windows-sign | windows-build | Windows protected environment | final signed EXE and MSI, Store candidate |
| mac-sign | mac-build | macOS protected environment | final two DMGs, Store PKG |
| verify-linux | linux-build | clean Linux VM | install and smoke reports |
| verify-windows | windows-sign | clean Windows VM | signature, WACK, install report |
| verify-mac | mac-sign | clean arm64 and Intel macOS | notarization, Gatekeeper, smoke evidence |
| assemble | all verify jobs | Linux read | exact inventory, manifest, SHA256SUMS |
| attest | assemble | approved permissions id-token:write, attestations:write, contents:read if using GitHub attest | verified provenance |
| publish | attest, all required jobs | github-production; contents:write | complete public release |
| release-gate | all | read | strict final status |

Use names and matrix output IDs rather than shell glob publishing. Preserve application-bundle executable bits and symlinks when transporting between mac jobs by using a safe archive (e.g. ditto zip) and verifying hashes before extraction. Never edit a signed application bundle. Recalculate hashes after signing, notarization and stapling. Use explicit timeouts, no continue-on-error for required steps. Do not expose production secrets on dispatch for untrusted refs. Rehearsals must not publish, even if everything passes.

## 6.2 Manifest and verification
Implement assemble-manifest.py and verify-manifest.py. Contract file declares exact public artifact names for platform/version and required internal candidates. Manifest schema fields: schema_version, product, version, git_tag, commit_sha, GitHub workflow run ID/attempt, build number, version mapping, generated UTC, platform entries (filename, byte_size, sha256, architecture, OS baseline, signing identity public metadata, signature/notary status, test evidence IDs), toolchain digest, SBOM identifiers, release notes SHA. Internal store artifacts belong in a restricted companion manifest if their binaries are not public. Do not include private credentials or signing paths. SHA256SUMS use sorted names and standard sha256sum format. Reject missing, zero-byte, unexpected, duplicate or wrong-version packages. Validate MIME/magic and actual package internals, not extension alone; check names are base filenames (no traversal). Validate manifest strictly, then compute hash by reading each file in chunks. Treat a missing evidence file as failure.

Example public SHA256SUMS verification:
```bash
cd final
sha256sum --check --strict SHA256SUMS
```
Document how users can use Get-FileHash -Algorithm SHA256 on Windows and shasum -a 256 on macOS. Generate SBOM in CycloneDX or SPDX for sources and redistributed native components, separately audit codec/FFmpeg licensing, patent/redistribution questions and notices before release. Apache 2.0 for Nexyra does not automatically license every bundled binary.

## 6.3 Atomic-at-the-release-level GitHub publication
After all gates pass, create annotated protected tag using narrowly scoped release bot and verify tag resolves to exact selected source commit (or verify matching tag after interruption). Use a draft, upload all required files, requery exact inventory and compare sizes/digests (download-and-rehash if needed), then publish. Enable immutable releases. Never gh release upload --clobber on a public release. Refuse to publish if an existing release for tag is public with different manifest; if it matches, report idempotent success. A preexisting draft may only be resumed if manifest and source commit match, otherwise require human investigation. Do not create tags implicitly via gh release create.

```bash
# Only in trusted publish job, after all required gates
set -euo pipefail
python3 scripts/release/verify-manifest.py final/release-manifest.json final
# The script must check tag existence, tag SHA, existing draft/public state first.
gh release create "$TAG" --verify-tag --draft --title "$TAG" \
  --notes-file final/RELEASE_NOTES.md
# Iterate an allowlist produced by verify-manifest.py, including checksum and manifest,
# not every file in a directory. Upload exact names and fail on a collision.
# gh release upload "$TAG" "$asset"
# Requery release assets; download to empty directory; verify exact hashes.
gh release edit "$TAG" --draft=false
```
This is an intentionally abbreviated recipe: implement the comment-described guards before running against production. Persist manifest, GH release ID, asset IDs and final verification. Store promotion runs automatically downstream after publication; also offer recovery dispatch using release tag, approved workflow ref and target selection. Do not rely on a release event emitted via GITHUB_TOKEN to trigger downstream workflows; same-workflow jobs, explicit supported workflow_dispatch API or scheduled reconciliation avoid event suppression. No secrets or publish API calls on pull_request. Verify selected immutable release, exact tag and stored store-candidate hashes before each promotion. Keep store-specific artifact files retrievable beyond short-lived Actions retention.

## 6.4 Candidate workflow wiring

The following is a wiring specification, not a runnable YAML until REL-02 through REL-15 implement the referenced scripts, action pins and outputs. It ensures main pushes are the release trigger. Use a main-only dispatcher and a separate reusable workflow for each candidate; each build job explicitly checks out candidate SHA from preflight, never default branch tip.

```yaml
name: Nexyra automatic release
on:
  push:
    branches: [main]
  schedule:
    - cron: '*/15 * * * *'
  workflow_dispatch:
    inputs:
      rehearsal:
        type: boolean
        default: false
permissions:
  contents: read
concurrency:
  group: nexyra-release-worker
  cancel-in-progress: false
jobs:
  preflight:
    runs-on: ubuntu-24.04
    outputs:
      has_candidate: ${{ steps.reserve.outputs.has_candidate }}
      commit: ${{ steps.reserve.outputs.commit }}
      version: ${{ steps.reserve.outputs.version }}
      tag: ${{ steps.reserve.outputs.tag }}
    steps:
      - uses: actions/checkout@REPLACE_WITH_VERIFIED_COMMIT_SHA
        with:
          fetch-depth: 0
      - id: reserve
        run: python3 scripts/release/queue.py reserve-next
        env:
          RELEASE_BASE_SHA: ${{ vars.RELEASE_BASE_SHA }}
          REHEARSAL: ${{ inputs.rehearsal || false }}
  candidate:
    needs: preflight
    if: needs.preflight.outputs.has_candidate == 'true'
    uses: ./.github/workflows/build-candidate.yml
    with:
      commit: ${{ needs.preflight.outputs.commit }}
      version: ${{ needs.preflight.outputs.version }}
      tag: ${{ needs.preflight.outputs.tag }}
      rehearsal: ${{ inputs.rehearsal || false }}
  finalize:
    needs: [preflight, candidate]
    if: always()
    runs-on: ubuntu-24.04
    steps:
      - name: Reconcile outcome
        env:
          PREFLIGHT_RESULT: ${{ needs.preflight.result }}
          HAS_CANDIDATE: ${{ needs.preflight.outputs.has_candidate }}
          CANDIDATE_RESULT: ${{ needs.candidate.result }}
        run: |
          test "$PREFLIGHT_RESULT" = success
          if [ "$HAS_CANDIDATE" = true ]; then
            test "$CANDIDATE_RESULT" = success
          else
            test "$HAS_CANDIDATE" = false
          fi
```

In implementation: add a trusted checkout for actual reconciliation, ledger-specific authentication scoped to queue job, explicit job outputs validated against schema, reusable workflow permissions and environment secrets at signing jobs, no secrets: inherit blanket. Implement finalize to persist failed or skipped outcomes, check ledger against actual remote release and schedule recovery. A no-candidate run is legitimate success; if candidate exists, skipped or failed is not success. Consider GitHub's newer optional concurrency queue support only after checking actual plan/runtime; durable reconciliation remains necessary.

Recommended store dispatcher: independent scheduled workflow and post-publish invocation; retries remote status before uploading. The product should automatically queue every published release for each active store, subject to provider limits and pending review. Never submit two versions simultaneously to one store. If backlog accumulates, configurable policy can promote latest validated version and mark intermediate versions SKIPPED_SUPERSEDED with explicit reasons; default strict order, not silent dropping. GitHub must retain every successful release regardless of store lag.

# 7. App-store account onboarding and automation

## 7.1 Apple Mac App Store

**One time, human administrator:** enroll organization at https://developer.apple.com/programs/ (normally $99/year, D-U-N-S/business verification), configure agreements, create bundle identifier and application record at https://appstoreconnect.apple.com/. Confirm free price, territories, category, privacy policy and support URL, screenshots, age rating, data use declarations, encryption/export compliance and reviewer instructions. Supply demo access to any login-only functionality. Set up distinct App Store distribution app/installer certificates and a Developer ID Application cert for direct DMG. Create appropriate API key roles; export private key once and store in environment secret. Set up revocation, renewal and backup ownership. If optional paid cloud is added, separately verify Apple commerce rules before enabling in Store edition.

**Pipeline:** verify hash and signature of Store PKG from candidate archive; confirm app ID, marketing version and reserved build number. On macOS job materialize .p8 securely under a temporary key directory accepted by the chosen upload tool, permissions 0600, delete after use. Use Xcode's supported altool **for App Store upload** or Transporter; notarytool is for direct notarization, not Store upload. Example (check installed tool help and API key lookup before enabling):

```bash
xcrun altool --validate-app -f "$STORE_PKG" -t macos \
  --apiKey "$APPLE_KEY_ID" --apiIssuer "$APPLE_ISSUER_ID"
xcrun altool --upload-app -f "$STORE_PKG" -t macos \
  --apiKey "$APPLE_KEY_ID" --apiIssuer "$APPLE_ISSUER_ID"
```

Use App Store Connect API official version/build/review resources with JWT signed ES256, correct issuer and key, short expiry, least supported role. Look up app, list existing build/version; upload only if not already present, poll until processed/valid; create or reuse matching macOS version; attach exact build, update approved metadata and required declarations, submit review. Implement against current OpenAPI schema rather than guessed endpoints. Record version ID, build ID, submission ID, response state, request IDs. Initial app review may require human answers; configure automatic release after approval only once authorized, otherwise mark READY_FOR_MANUAL_RELEASE. Keep processing/review time separate from job timeout; scheduled reconciler checks pending builds, review issues and availability. Do not assume successful upload is a live Mac App Store listing.

## 7.2 Microsoft Store

**One time:** register organization at https://storedeveloper.microsoft.com/ using new free enrollment flow; in https://partner.microsoft.com/dashboard reserve name and create MSIX app. Record Identity Name/Publisher and product ID exactly. Complete listing, privacy/support, screenshots, pricing free, distribution, permitted restricted-capability explanations, age ratings and certification instructions. Upload initial validated MSIX and publish manually. The documented Store CLI update automation requires an already live free product. Associate Microsoft Entra tenant with Partner Center, register dedicated app, assign Manager or required supported permissions, record tenant/client/seller/product IDs, create credential and rotate.

**Subsequent releases:** pin official microsoft/microsoft-store-apppublisher action at validated full upstream SHA and its compatible CLI version. Use verified immutable MSIX. Reconcile pending submissions and live version before calling CLI. Example PowerShell commands based on Microsoft's official update tutorial, run only on trusted release runner with secret env mapping:

```powershell
msstore reconfigure --tenantId $env:MS_TENANT_ID --sellerId $env:MS_SELLER_ID --clientId $env:MS_CLIENT_ID --clientSecret $env:MS_CLIENT_SECRET
if ($LASTEXITCODE -ne 0) { throw 'Store configuration failed' }
msstore publish "$env:STORE_MSIX_PATH" -id "$env:MS_PRODUCT_ID"
if ($LASTEXITCODE -ne 0) { throw 'Store submission failed' }
```

Use a nonpersistent runner; don't emit CLI debug traces or configuration with secrets; remove any local credential cache. Store accepted submission ID / status from CLI or Store submission API, poll certification asynchronously. Use package flighting or test audience where product supports it. A platform package rejected for identity, version, restricted capability or certification is not retried unchanged until diagnosed. Microsoft Store signs the distributed MSIX; the directly downloaded EXE/MSI are signed by Nexyra's signing provider and not submitted to the Store under this route. Keep direct installer signatures independently validated.

## 7.3 Ubuntu App Center / Snap Store

**One time:** human publisher at https://dashboard.snapcraft.io/ with Ubuntu One, register globally unique snap name, ideally nexyra if available. Reserve brand identity, configure listing, icon, description, license Apache-2.0, source/support links, channels, interfaces and required approvals. Validate actual package under strict confinement.

```bash
snapcraft login
snapcraft register nexyra
# On trusted workstation export credentials; use snapcraft export-login --help
# to limit app scope, channels, ACLs and expiration for installed version.
snapcraft export-login snap-credentials
# Put file contents in SNAPCRAFT_STORE_CREDENTIALS protected secret; delete local file securely.
```

**CI:** use pinned compatible Snapcraft. Set SNAPCRAFT_STORE_CREDENTIALS as documented for that version; no interactive login. Verify exact SNAP hash and version. Upload once to beta, record returned revision, check Store review state, validate installing from beta channel on disposable test host, then promote **same revision** to stable:

```bash
snapcraft upload --release=beta "$SNAP_PATH"
# Persist the actual numeric returned revision; never infer from version.
snapcraft status nexyra
# Once beta validation and any review are complete:
snapcraft release nexyra "$SNAP_REVISION" stable
snapcraft status nexyra
```

Test clean installation using sudo snap install nexyra --channel=stable after confirmation. Snap Store status and actual installable stable revision are evidence. Ubuntu App Center automatically surfaces listed Snap packages; no second Ubuntu App Center upload is needed. If approval or interface autoconnect pending, leave state pending and keep last-known good stable.

## 7.4 WinGet and Homebrew
WinGet: create publisher/package identifier in community repo https://github.com/microsoft/winget-pkgs. Use official WingetCreate to create first manifest from the public immutable GitHub direct EXE and/or MSI according to installer-type and upgrade rules. Validate manifest architecture, installer URL, installer SHA-256, type, silent switches, publisher/license, uninstall and upgrade. On subsequent versions automate manifest update/PR with scoped identity (e.g. wingetcreate update using documented parameters, validate, then submit). Do not overwrite same version asset or point to latest mutable URL. Verify PR merged and winget show/install resolves expected version. MSI may be selected instead of EXE as preferred enterprise installer; avoid ambiguous same-architecture duplicate installer selection without verified manifest rules.

Homebrew: begin with an organization-owned tap if not yet accepted to upstream Casks; use separate cask with architecture-specific DMG URL/hash, version, app artifact, homepage, license info where appropriate, uninstall stanza only if necessary. Validate using brew audit --cask and installation on both architectures; verify Gatekeeper. Update tap deterministically after GitHub release; use brew bump-cask-pr for existing upstream Cask only where permitted. Initial upstream acceptance is external and not guaranteed. Do not bypass reviewer policy or automatically delete data with zap. Confirm new version resolves after tap/PR update.

## 7.5 Flathub: important exception to end-to-end automated submissions
Current Flathub rules prohibit AI-generated or AI-assisted manifests, and AI tools/agents must not open or automate submission PRs or write their messages/reviews. A human engineer authors the Flatpak manifest and review submissions independently; disclose known AI-generated material in the Nexyra app/packaging including extent and affected parts as required. Reviewers can reject on that basis. No generated Flatpak manifest or automated PR instructions are provided here. Read the current policy before beginning. Human maintains app ID, metainfo, permissions, runtime version, exact tagged source/archive hash; build and install locally, complete Flathub review. For an approved app, use Flathub's own official External Data Checker to propose eligible updates, subject to its policy and human maintenance/review. GitHub Actions may supply verified upstream releases and internal release evidence, but never impersonate Flathub submitter or automate prohibited submission activities. Record Flathub source-built revision separately from GitHub binary hashes.

# 8. Reliability engineering and release runbook

### Build acceptance matrix
| Gate | Required evidence |
|---|---|
| Source | PR checks, protected main ancestry, deterministic version and generated metadata |
| Compilers | Native OS/arch, locked dependency graph, SDK record, CPU baseline |
| Package | correct architecture, identity/version, license files, dependencies and manifest |
| Trust | EXE/MSI trusted signature + timestamp, macOS DMG notarized/stapled, store package identity/signature per route |
| Install | fresh OS profile/VM, no developer dependency; launch and About/version |
| Media | permission grant/deny/revoke, screen/audio/camera as implemented, short record/edit/export, playable generated test video |
| Data | offline basic use, no implicit network transfer, project files retained on upgrade/uninstall |
| Upgrade | previous public version -> candidate, downgrade protection, retry/reboot handling |
| Security | secrets absent, dependency/license audit, approved vulnerability policy, SBOM |
| Evidence | exact inventory, verified SHA, provenance, logs, UAT/attestation as applicable |

Headless automated smoke checks must not pretend to test real display/camera/GPU access. Use virtual display/media fixtures for deterministic automation and an isolated physical QA rig for platform-specific capture, permissions and hardware. Automate machine enrollment on trusted branches only; never run untrusted fork code there. Initial release and every change to capture/backend/installer permission surfaces require actual interactive environment validation, ideally automated on dedicated devices. If a required device test cannot run, block publication; decide which required gates can genuinely run unattended before enabling fully automatic release. No always-green placeholder checks.

### Retry / recovery
- Network timeout, 429, transient 5xx: bounded exponential backoff with jitter, honor Retry-After; query remote state first. Max attempts defined in toolchain policy. Authentication, incompatible version, signing rejection, integrity mismatch, deterministic build or review rejection: fail without retry storm.
- Failure before publication: no public release; retain sanitized logs, mark failed state and surface ticket/run URL. Resume candidate from preserved validated artifacts or rebuild same source only if not yet published. If bytes differ invalidate old evidence and re-verify.
- Broken immutable GitHub release discovered after publication: communicate defect, deprecate or hide only through approved incident policy, retain immutable record, build a new version fixing or reverting code. Do not mutate old asset. Store rollback: use supported channel rollback if permitted; otherwise publish higher version containing reverted code. Snap stable can promote a previous approved revision when supported and compatible; data migrations may prevent rollback.
- Store review backlog: keep existing live app. Poll with bounded interval, report state and oldest pending version; handle requests for additional info humanly. Never cancel a review automatically unless product policy authorizes and remote state checked.
- Credentials expired: alert before expiry; pause affected publish/sign path, rotate, verify, resume same candidate.
- Store outages never delete a verified GitHub release. Release ledger distinguishes GITHUB_PUBLISHED from STORE_LIVE.

### Runbook: first automatic release
1. Core packaging and release tickets must meet acceptance before cutover; complete account identity and credential prerequisites in parallel, then initial Store publication and routine promotion after the verified first release.
2. Set protected baseline SHA at known-green main commit; ensure no production tag collision. Run non-public rehearsal including EXE, MSI, DEB, Snap and both DMGs, plus store candidates.
3. Use a staging draft/private test channel and validate every package. Verify hardware and permissions. Confirm credentials and artifact retention.
4. Enable main release workflow and wake up reconciliation. It selects baseline commit, allocates v0.0.1, validates signed candidate, writes tag, complete draft and automatically publishes.
5. Download all packages from GitHub Releases on fresh machines and verify manifest/checksums; record URL and release ID.
6. Complete manual initial Microsoft app publication and remaining Apple/Snap onboarding as needed, using verified v0.0.1 or latest approved candidate; set channel status. Enable routine store automation only after live/approved prerequisites.
7. Merge next small verified change. Observe v0.0.2 automatic release, upgrade tests and independent store submissions.
8. Exercise three rapid main commits and simulated package/signing failure. Confirm queue does not lose commits, no partial release appears and failure record retains version.
9. Confirm release operations alerting, ledger reconciliation, owner handoff and recovery instructions.

# 9. JIRA implementation EPIC and detailed tickets

**EPIC:** REL-001 — Automated Nexyra desktop distribution and release assurance.
**Story:** As a Nexyra release engineer, every eligible push/merge to protected main automatically generates a new version and complete cross-platform release without manual version changes, with proven installers and tracked store submissions.
**Priority:** P0 core pipeline; P1 secondary distribution where noted. Ticket IDs are proposed logical IDs, not existing Jira records. Use project-assigned IDs and preserve cross-reference. Estimates deliberately omitted until repository and hardware audit. Each ticket requires peer review and executable validation evidence. No ticket is considered done by creating a TODO or a skeleton alone.

### REL-01 · Audit baseline and establish platform contract
**Depends:** Existing 293-ticket feature baseline.
**Implement:** Inventory workspace crates, native codecs/FFI, app framework, external tools, operating systems, minimum SDKs, existing installers/CI, version metadata, dependencies and product privacy promises. Build existing baseline natively on four runners and record exact commands/errors before editing. Determine supported Ubuntu/Windows/macOS versions, CPU SIMD minimum, direct and Store package profiles, actual executable/crate names and paths. Confirm source and commercial redistribution rights of bundled codecs/assets; create dependency inventory and identify signable helper components. Record actual bundle ID, publisher, snap name or placeholders awaiting account confirmation. Make hardware/test environment ownership explicit.
**Files:** docs/release/platform-support.md, build-identity.json, toolchain.lock.json.
**Acceptance:** Engineer can reproduce baseline commands and see actual support limitations; all initial matrix entries have tested feasibility or named blocker; no invented package paths; no scope expansion; no unresolved redistribution blocker treated as passed.

### REL-02 · Harden GitHub repository and main workflow trust
**Depends:** REL-01.
**Implement:** Configure branch protection, required checks, merge rules, tag creation restricted to release bot, immutable releases, CODEOWNERS and approved action SHA policy. Configure environments, permissions and credential ownership as Section 4. Create dedicated GitHub App if ruleset bypass is needed; grant only needed access; keep short-lived credentials outside PR context. Create secret inventory by scope, rotation owner and expiry without values. Set branch rules so release control files require infrastructure/security review. Test with a fork PR and unauthorized tag attempt. Configure routine release to proceed without manual approval after gates; keep approvals for onboarding/exceptional store changes.
**Files:** CODEOWNERS, docs/release/onboarding.md, .github/dependabot.yml, documented settings.
**Acceptance:** Untrusted PR cannot access signing/store keys or write Release; unauthorized user cannot create/replace release tag; required checks cannot be bypassed by standard contributors; automation can create correct protected tag; all actions pinned to verified SHA.

### REL-03 · Implement automatic patch version, queue and ledger
**Depends:** REL-02.
**Implement:** Configure BASE_SHA known first eligible main commit. Write version calculator using Git first-parent sequence; validate input SHA, ancestry, exact version bounds, collision and mapping. Implement durable ledger with conditional updates and unique commit/version keys; separate metadata branch or service, never main. Add queue reconciliation scanning main ancestry in order; recover stale BUILDING leases using remote/run status; reconcile prior tags/releases; preserve superseded reasons. Stage version metadata in ephemeral checkout; use TOML-aware updates, check lock semantic diff only local versions; no generated commits. Reserve Apple build numbers transactionally. Create unit-level validation cases for version and queue or equivalent executable release checks.
**Files:** scripts/release/queue.py, validate-version.py, render-version.py, ledger schema, release-base.json.
**Acceptance:** baseline -> 0.0.1, next -> 0.0.2; concurrent wakeups and three rapid commits never allocate duplicate/dropped versions; same retry gets same version; unauthorized/rewritten ancestry fails; no version bump commit; queue persists on cancellation; MSI/MSIX and Apple mappings valid; superseded candidate not reused.

### REL-04 · Pin Rust and native dependency build environment
**Depends:** REL-01.
**Implement:** Check Cargo.lock, set exact Rust toolchain, lock frontend/native deps, compiler/linker and SDK versions. Build Linux against agreed minimum ABI, Windows MSVC and macOS native targets, no native CPU-only flags. Record all tool versions and source hashes. Adopt caching only dependency artifacts keyed by OS/arch/toolchain/lock. Add clean no-cache build and compare package dependency lists; ensure missing native libraries produce immediate clear failures.
**Files:** rust-toolchain.toml, Cargo.lock as approved, toolchain.lock.json, build.sh/build.ps1.
**Acceptance:** Four clean native builds compile same approved source; locked dependency graph unchanged; runners and production package executable architectures verified; cache miss pass; no hidden developer workstation dependency.

### REL-05 · PR and main secretless continuous integration
**Depends:** REL-02, REL-04.
**Implement:** Create CI matrix and gate per §5.2. Use real crate/package commands, version/manifest checks, actionlint, script checks and existing tests. Run package rehearsals without signing production secrets. Capture sanitized build logs and test reports, fail every required job on nonzero exit. Configure required gate branch check; test cancellation/skipped result and toolchain failure. For main check, the release workflow must wait for required applicable CI result for exact selected commit or independently rerun equivalent checks before publication.
**Files:** .github/workflows/ci.yml, ci.sh, ci.ps1.
**Acceptance:** Green PR and native matrix succeed; broken dependency/invalid manifest/missing job necessarily fails required gate; no leaking credentials from PR; cached and clean paths pass; no continue-on-error on required checks.

### REL-06 · Build common release staging, notices and metadata
**Depends:** REL-01, REL-03, REL-04.
**Implement:** Create stage.py to copy explicit audited file allowlist into per-OS architecture staging; validate path traversal, symlinks, executable mode, file count, dependencies, licenses and version metadata. Include icons and desktop integration, LICENSE, NOTICE, third-party notices and appropriate user-data location. Separate direct vs Store capability profiles; disable self-updater in store builds without disabling free features. Generate SBOM from Cargo plus native redistributed component inventory, retain license evidence. Never fetch an unversioned media binary during install.
**Files:** packaging/common, stage.py, artifact-contract.json.
**Acceptance:** Missing executable/library/icon/license fails stage; no private files or credentials staged; identical functional source with documented packaging-specific flags; SBOM reflects actual payload.

### REL-07 · Windows EXE installer
**Depends:** REL-06.
**Implement:** Adopt existing EXE tool or pinned Inno Setup, author setup recipe using stable identity, generated version and x64 constraints. Package complete runtime, icons, clean uninstall entry and optional shortcuts. Specify silent switches and privilege policy. Build installer from verified staged payload; verify version resource and app startup; test standard user install where scope permits, silent mode, upgrade and uninstall. Handle collision with MSI installation through tested conflict detection/migration instructions; preserve user projects.
**Files:** packaging/windows/setup.iss, package-windows.ps1.
**Acceptance:** exact filename Nexyra-0.0.1-windows-x64-setup.exe; clean VM install and launch with no development tools; silent documented installer flags work; upgrade retains user data; failed script exits nonzero; production signature verified in REL-10.

### REL-08 · Windows MSI enterprise installer
**Depends:** REL-06, coordinated REL-07.
**Implement:** Use pinned WiX or existing MSI generator. Define real Product.wxs, UpgradeCode permanent, ProductCode changes per major-upgrade release, PackageCode unique, stable component GUIDs and key paths. Generate ProductVersion 0.0.N within bounds, use MajorUpgrade/downgrade protection and appropriate install scope. Include all dependencies and stable feature/component IDs. Build x64 MSI, run ICE validation; document msiexec /i, /x, /qn and verbose log commands. Test install in clean VM, repair where applicable, upgrade from previous version, uninstall and handling of EXE/MSI coexistence. Handle Windows Installer return codes and reboot explicitly.
**Files:** packaging/windows/Product.wxs, package-windows.ps1, docs/release/windows-install.md.
**Acceptance:** mandatory signed Nexyra-0.0.1-windows-x64.msi in final inventory; not wrapper/renamed EXE; ICE check passed or documented approved exception; silent install/uninstall, version increase and downgrade prevention pass; project data retained; correct package code and upgrade identity.

### REL-09 · Microsoft Store MSIX packaging
**Depends:** REL-06; Microsoft account identity from REL-19.
**Implement:** Export Name/Publisher and Store product ID. Author manifest with x64, matching Identity and mapped version, Win32 full-trust entry and minimal capabilities, icons, minimum OS, file/registry access compatible with MSIX. Pack with current Windows SDK; unpack and inspect identity and payload. Create separate local test-signed copy with matching test publisher certificate isolated to test VM; use WACK and package startup, recorder/export, upgrade tests. Preserve unsigned eligible Store candidate separate from direct signed installers and test copy.
**Files:** AppxManifest.xml, Assets, package-windows.ps1.
**Acceptance:** v0.0.1 maps to 1.0.1.0; Store identity exact, WACK report retained, package installs in test VM; no write to package install directory; correct cert route; test-signed MSIX never published as production payload.

### REL-10 · Windows secure signing and post-sign verification
**Depends:** REL-02, REL-07, REL-08, REL-09.
**Implement:** Procure approved organization Authenticode service/certificate, scope access to secure environment, choose timestamp service. Configure provider-specific CLI/action at pinned version. Sign staged required PE payloads before final packaging as applicable; sign final EXE/MSI with SHA-256 and trusted timestamp; verify signatures using SignTool, fail on incorrect signer/trust/timestamp, scan actual installer and inspect unpacked executable signatures. Preserve exact final hash; signing changes require rehash. Rotate and test credentials in staging; record cert public thumbprint/expiry.
**Files:** sign-windows.ps1, docs/release/windows-signing.md.
**Acceptance:** EXE and MSI verify trusted issuer, correct publisher and timestamp; expired/revoked/untrusted signature fails gate; no PFX/private key in artifacts/logs; test cert not accepted for public binaries; signing service unavailable prevents publication.

### REL-11 · Linux Debian installer and optional AppImage
**Depends:** REL-06.
**Implement:** Render DEBIAN/control, set amd64 and generated Debian version, construct /usr/bin or /usr/lib payload, freedesktop launcher/icon/metainfo, correct permissions and doc licenses. Discover dependencies and verify ABI on oldest Ubuntu. Build dpkg-deb --root-owner-group, inspect/lint, test apt install on clean supported versions. Exercise upgrade/uninstall and project retention. Optional AppImage is separate opt-in; build and verify desktop integration/FUSE behavior before claiming support.
**Files:** packaging/linux/deb, package-deb.sh, smoke-linux.sh.
**Acceptance:** required DEB installs via apt on verified matrix, no postinstall downloads, dependency and architecture checks pass; previous version upgrade works; lint errors not ignored; optional AppImage not advertised if absent.

### REL-12 · Snap build and confined application permissions
**Depends:** REL-06; account name from REL-20.
**Implement:** Create snapcraft.yaml with approved base, Rust build strategy and exact source. Use current Canonical pack action or pinned Snapcraft environment. Declare necessary plugs only, permission UX and documentation; test Portal/PipeWire Wayland and X11, audio-record, camera, GPU, user-selected file locations and offline basic use. Capture snap connections and reject unjustified classic confinement. Locally install unsigned candidate in disposable machine only; test from beta after Store upload; record store revision.
**Files:** packaging/linux/snap/snapcraft.yaml, package-snap.sh, permissions.md.
**Acceptance:** strict snap built and version correct; no unauthorized resource access; requested permissions support actual features or blocker documented; Store review restrictions reconciled; local launch and recording/export validated.

### REL-13 · macOS native app bundles and store sandbox
**Depends:** REL-06; Apple identity from REL-18.
**Implement:** Build arm64 and Intel binaries with validated deployment target. Construct .app staging with Info.plist, resources, icon, Frameworks/helpers, correct Mach-O architecture and relocatable link paths. Create separate direct/Store entitlements and helper inheritance; implement minimal platform adapter fixes for OS permission prompts and user-selected filesystem access, if existing APIs insufficient (product changes require review). For universal Store bundle merge every architecture-specific Mach-O before signing and verify with lipo. Test sandboxed profile with development signing; disable self-update and arbitrary subprocess behaviors inconsistent with Store policy.
**Files:** packaging/macos/Info.plist.in, entitlement files, package-macos.sh.
**Acceptance:** both architectures launch; no build-host paths; universal Store bundle actually universal for executable/helper libs; permissions deny/revoke handled; direct and sandbox profiles recorded; unresolved sandbox issue blocks Store packaging rather than weakening it.

### REL-14 · macOS Developer ID DMG notarization
**Depends:** REL-02, REL-13, Apple Developer ID.
**Implement:** Import scoped cert into temporary keychain. Sign libraries, helper code, app outer bundle, then DMG with hardened runtime and correct entitlements. Build architecture-specific DMGs, submit using notarytool, require Accepted JSON, staple, spctl/codesign verify. Retain logs and notarization ID. Mount and launch on native clean OS; do not modify signed bytes after verification. Cleanup keychain/private key always.
**Files:** sign-macos.sh, verify-macos.sh, packaging/macos/distribution.
**Acceptance:** two mandatory DMGs exact names, valid signature and stapled notarization, Gatekeeper acceptance on Apple Silicon and Intel; rejection stops release; no unsigned alternative or private cert artifact.

### REL-15 · Mac App Store signed PKG
**Depends:** REL-13, REL-18.
**Implement:** Configure Apple distribution and installer certs, reserved build number, bundle ID, provisioning if required. Sign nested Store helper code and outer sandboxed app, use productbuild to create signed PKG. Verify signature/entitlements, archive PKG and restricted manifest, validate with Apple tooling and approved test workflow; do not distribute to GitHub as a direct installer. Compare direct/store flags and ensure no functionality removed unintentionally; record reviewer instructions. Reconcile existing build number before upload.
**Files:** package-macos.sh, sign-macos.sh, store entitlement files.
**Acceptance:** Store PKG valid and sandbox signed under correct team; marketing version and build number correct; archived hash matches submission; security prompts work; no Developer ID/Store identity confusion.

### REL-16 · Automated installer smoke and upgrade matrix
**Depends:** REL-07 through REL-15.
**Implement:** Stand up ephemeral native test runners and dedicated capture-device QA machine where necessary. Script fresh install/uninstall, startup timeout, About/version check, project creation, deterministic fixture recording/edit/export, sample playable output, offline check and user-data persistence. Exercise deny/revoke camera/mic/display and install upgrade from previous release. Test both Windows EXE/MSI paths and package-specific direct/store profiles. Capture only synthetic fixtures; no personal data. Record hardware/OS, installer hash and result in machine-readable evidence. v0.0.1 fresh-install only for previous-version upgrade, then mandatory from v0.0.2.
**Files:** smoke-linux.sh, smoke-windows.ps1, smoke-macos.sh, evidence schema, device runbook.
**Acceptance:** required installer and features validated on actual supported targets; fail/skipped/missing evidence blocks publication; hardware gaps visible; previous-release upgrade/uninstall pass and project data retained.

### REL-17 · Candidate assembly, signed evidence and automatic GitHub Releases
**Depends:** REL-03, REL-05, REL-16.
**Implement:** Wire candidate main push/schedule/dispatch workflow, protected signing jobs, native matrix, artifact transport, job gate. Assemble exact public/internal inventories; recompute SHA-256 after final signing, create SBOM and provenance/attestation and release notes. Validate every artifact/evidence. Use scoped bot to create protected tag at selected commit; stage draft with gh release create --verify-tag, upload allowlisted assets and re-download/re-hash; publish automatically after pass. Handle existing identical public release or matching draft idempotently, refuse mismatch. Trigger store dispatcher and record release URL/asset IDs. Pre-publication error leaves no public release.
**Files:** candidate.yml, build-candidate.yml, assemble-manifest.py, verify-manifest.py, publish-github.sh.
**Acceptance:** first successful commit automatically creates v0.0.1 with EXE, MSI, DEB, SNAP, two DMGs and evidence; second creates v0.0.2 without manual tags/PR version edits; no partial releases; damaged/missing asset fails gate; retry no duplication; exact commit and hashes traceable.

### REL-18 · Apple organization onboarding and automation credentials
**Depends:** REL-01, REL-02 (parallel account task; initial metadata/identity before REL-13/15).
**Implement:** Enroll verified organization; create macOS app record/bundle ID, certs and scoped API key; complete free listing and privacy/permissions/age/export/review metadata, demo instructions, screenshots. Verify actual allowed Xcode/SDK and current app review guidelines. Configure keychain import and notary account credentials; document team/bundle IDs, cert expiry and owner handoff. Verify via trusted minimal auth/validation job, no production upload until signed candidate approved.
**Acceptance:** account active, listing IDs and signing identities verified, secret access controlled, direct notarization and Store validator authenticate; first submission checklist complete; missing legal agreement or review metadata blocks promotion.

### REL-19 · Microsoft Partner Center and first store publication
**Depends:** REL-02; account identity before REL-09; first publication after REL-17 candidate.
**Implement:** Enroll company using current no-fee registration flow, reserve Store product identity, associate Entra tenant, register dedicated principal and Partner Center Manager role where required, configure scoped secret/IDs. Complete free product listing and capability justification; upload verified MSIX and complete initial manual certification/publication. Validate CLI auth/read-only status, pin action and CLI version. Document publisher name and exact product identifiers.
**Acceptance:** app is live free listing before enabling CLI update, credentials authenticated and rotated; correct MSIX identity and initial certification recorded; no fake API app creation or first-publish automation claim.

### REL-20 · Ubuntu Snap publisher onboarding
**Depends:** REL-02; name before REL-12; stable release after REL-17 candidate.
**Implement:** Create organization publisher, reserve verified snap name, complete metadata, license and support/source links. Export narrowly scoped expiring credentials, store protected secret. Confirm channels/required interfaces and exceptions; upload verified beta candidate, install from Store and review release readiness. Promote verified revision stable and check install via App Center/snap CLI.
**Acceptance:** beta and stable revision IDs recorded; stable listing installable; credentials restricted and rotated; pending review not misreported as live; no alternative unsigned distribution advertised as trusted Store.

### REL-21 · Store promotion automation and state reconciliation
**Depends:** REL-17 through REL-20.
**Implement:** Create promote-stores.yml triggered after successful GitHub publication and recoverable dispatch, reconcile-stores.yml scheduled. Implement Apple validate/upload/process/attach/review/publish state machine, Microsoft CLI update and submission status, Canonical beta upload/validation/stable promotion. Verify exact internal artifact digest and upstream release ID, serialize per product/store, persist remote identifiers before next state, reconcile before retry. Support explicit release selection and non-mutating dry-run. Bound retry/timeouts, honor API rate limits, protect credentials, report queue backlog. Do not block GitHub Release on external review.
**Acceptance:** subsequent v0.0.2+ updates queued automatically for active stores; simulated 429/timeout safe retry, existing upload recognized, rejected build not called live; stable only after certification/beta check; human initial onboarding exception supported; independent stores resume without rebuilding artifacts.

### REL-22 · WinGet distribution
**Priority:** P1. **Depends:** REL-17.
**Implement:** Create first community manifest from immutable direct EXE or MSI, use actual installer architecture/type/silent switches and SHA-256, test winget validate/install. Configure scoped bot/WinGetCreate follow-on manifest updates from published version with PR and review; no mutable latest URL. Record PR ID/merged/eventual catalog version; maintain migration/uninstall behavior.
**Acceptance:** approved manifest resolves exact signed version, automated subsequent manifest update validates and PR status reconciled; installation and upgrade correct; no false Store equivalence.

### REL-23 · Homebrew distribution
**Priority:** P1. **Depends:** REL-14, REL-17.
**Implement:** Create organization-owned tap/cask from immutable arch-specific DMG hashes, human review formula/cask semantics, audit, install on both machines. For upstream Cask submit first PR through approved process and use official update tooling for accepted entry; confirm current policy. Update tap only after successful GitHub release, maintain version/hash and PR status, avoid broad destructive zap actions.
**Acceptance:** brew installation resolves notarized DMG on supported architecture, hash verified, cask update tracks release and upgrade passes; external acceptance separately tracked.

### REL-24 · Flathub compliance and distribution
**Priority:** P1, human-led. **Depends:** REL-17.
**Implement:** Assign human maintainer to independently author Flatpak manifest and submission under current policy. Review disclosure needs for AI-generated app code/docs/packaging; submit accurate disclosure. Human builds, installs, verifies permissions and issues PR under Flathub rules. Once accepted, configure approved External Data Checker/human-maintained update flow for upstream tagged source; reconcile resulting official build. Internal release workflow supplies verified upstream version/source, not AI-authored Flathub manifest or automated submission.
**Acceptance:** human-led manifest and submission verified, disclosures complete, Flathub response recorded, app installs on supported systems after acceptance; no prohibited PR automation or promise of acceptance.

### REL-25 · Incident response, observability, release cutover
**Depends:** REL-17, REL-21 (secondary channels optional).
**Implement:** Implement durable release dashboard/log summary (GitHub summary/status acceptable), alert failures, queue age, expiry, store rejection and missing evidence. Create recovery drill: broken build, mismatched hash, corrupted installer, network timeout, duplicate event, signing expiry, pending review, interrupted draft and rapid merges. Verify source queue recovery and tag immutability. Document rollback/revert using new version, store-specific recovery, ownership and escalation. Execute first release dry run then set cutover baseline, enable automatic release, merge next small verified change, confirm v0.0.1 and v0.0.2.
**Acceptance:** first two releases automatic and complete, all expected artifacts downloadable including MSI, no unreconciled queue entries, failure test publishes nothing, live stores correctly differentiated from pending, handoff accepted. No claims of zero possible CI failures.

# 10. Execution sequence and acceptance sign-off

| Wave | Tickets | Exit condition |
|---|---|---|
| 1 — baseline/trust | 01–05; start 18–20 account setup | clean native builds, protected main, version/queue tested |
| 2 — formats | 06–15 | EXE/MSI/DEB/Snap/DMG/store profiles package, sign, validate |
| 3 — validation/release | 16–17 | trusted v0.0.1 complete auto-release and exact hashes |
| 4 — primary stores | 18–21 | initial onboarding/live prerequisites; automated update flow |
| 5 — secondary channels | 22–24 | manifests/source tracked, external review state honest |
| 6 — operational acceptance | 25 | v0.0.2 and burst/recovery drills pass |

Account onboarding prerequisites are sub-milestones: obtain identity/certificates first; perform initial manual Store publication only after verified artifact; then enable subsequent update automation. Do not interpret ticket numbering as strictly serial when independent work can proceed safely.

### Release operator evidence checklist
- [ ] Source and calculated version correct; main history and ledger reconciled.
- [ ] Required six public installer files: EXE, MSI, DEB, SNAP, arm64 DMG, x64 DMG.
- [ ] Private Store MSIX and Mac PKG valid; candidate hashes saved.
- [ ] All native smoke/upgrade/security/signature gates pass.
- [ ] Exact asset manifest, SHA256SUMS, SBOM and provenance present and verified.
- [ ] Tag resolves to correct commit; GH release public and complete.
- [ ] Store queue states show explicit submitted/review/live/rejected.
- [ ] Release notes and privacy disclosures current, no leaking keys or test data.
- [ ] Follow-up failure/superseded entries have owners and reason.

# 11. Official implementation references

Consult the live documentation at implementation time; exact action versions, SDK deadlines, pricing and provider policy can change. Sources checked 29 December 2026.

- GitHub hosted runner labels: https://docs.github.com/en/actions/reference/runners/github-hosted-runners
- GitHub workflow concurrency: https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency
- GitHub workflow syntax: https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax
- GitHub security/pinning: https://docs.github.com/en/actions/reference/security/secure-use
- GitHub Releases and immutable drafts: https://docs.github.com/en/repositories/releasing-projects-on-github/managing-releases-in-a-repository
- Microsoft free developer registration: https://learn.microsoft.com/en-us/windows/uwp/publish/account-types-locations-and-fees
- Microsoft Store first submission: https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/create-app-submission?pivots=store-installer-msix
- Microsoft Store MSIX package-version rules: https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/app-package-requirements?pivots=store-installer-msix
- Microsoft Store GitHub Actions/CLI updates: https://learn.microsoft.com/en-us/windows/apps/publish/msstore-dev-cli/github-actions?tabs=msix
- Microsoft code signing options: https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options
- MSI ProductVersion: https://learn.microsoft.com/en-us/windows/win32/msi/productversion
- MSI major upgrades: https://learn.microsoft.com/en-us/windows/win32/msi/major-upgrades
- Apple developer program: https://developer.apple.com/programs/
- Apple distribution: https://developer.apple.com/macos/distribution
- Apple build versions: https://developer.apple.com/documentation/bundleresources/information-property-list/cfbundleshortversionstring
- Apple notarization: https://developer.apple.com/documentation/security/customizing-the-notarization-workflow
- Apple sandbox: https://developer.apple.com/documentation/security/app-sandbox
- Apple upload: https://developer.apple.com/help/app-store-connect/manage-builds/upload-builds/
- Apple review: https://developer.apple.com/app-store/review/guidelines/
- Apple API submission: https://developer.apple.com/documentation/appstoreconnectapi/app-store-version-submissions
- Canonical publish Snap: https://snapcraft.io/docs/releasing-your-app/
- Canonical authentication: https://snapcraft.io/docs/snapcraft-authentication/
- Canonical interfaces: https://snapcraft.io/docs/explanation/interfaces/all-about-interfaces/
- Ubuntu package distribution: https://ubuntu.com/desktop/docs/en/latest/explanation/snap-and-deb-packages/
- WinGet manifest submission: https://learn.microsoft.com/en-us/windows/package-manager/package/repository
- Homebrew PR workflow: https://docs.brew.sh/How-To-Open-a-Homebrew-Pull-Request
- Flathub requirements and AI policy: https://docs.flathub.org/docs/for-app-authors/requirements
- Flathub submission/maintenance: https://docs.flathub.org/docs/for-app-authors/submission and https://docs.flathub.org/docs/for-app-authors/maintanance/
- WiX documentation: https://docs.firegiant.com/wix/

**Limitations:** No Nexyra repository, credentials, actual platform package IDs, signing identities or platform hardware was supplied with this request. This is an implementation tutorial with concrete contracts, commands and proposed files; example workflow references, action pins and package metadata require repository-specific implementation and validation. Neither actual native builds nor store submissions were performed. Auto-release policy was updated to match main-triggered version increments and mandatory signed MSI. External store approval and Flathub human submission restrictions are real constraints; they cannot be eliminated by CI.
