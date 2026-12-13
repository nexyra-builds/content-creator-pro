# Native macOS preview packaging

The merge-to-main installer request supersedes the earlier installer deferral
for this workflow. `package_macos.py` implements the native app/DMG staging
portion of CC-19, CC-20 and CC-22, plus conditional CC-24 app/DMG notarization.
It does not mark their full signing/native qualification checklists complete.
CC-21/23 managed PKGs and the original four-container/native acceptance scope
remain outstanding.

The automatic workflow targets **Apple silicon M1 and later, macOS 15 or
later**. This matches the selected native runner and FFmpeg bottle baseline;
it does not establish compatibility with macOS 14. The script also recognizes
native Intel runners and validates their x86_64 graph without MLX, but the
automatic workflow does not ship an Intel artifact. Intel qualification remains
outstanding under the original backlog.

```bash
python3 tools/ci/package_macos.py \
  --payload /absolute/staged-payload \
  --output /absolute/fresh-output \
  --version 0.3.0.123 \
  --source-sha 0123456789abcdef0123456789abcdef01234567 \
  --minimum-os 15.0
```

`--minimum-os` defaults to `MACOSX_DEPLOYMENT_TARGET`, or `15.0` when it is not
set. The script rejects a linked library with a newer deployment target. A
lower minimum therefore requires suitable dependencies, not just a changed
plist value. Apple's [minimum-system-version key](https://developer.apple.com/documentation/bundleresources/information-property-list/lsminimumsystemversion)
describes the runtime OS requirement independently of the build host.

The staged payload contract is:

- Real executables at its root: `creator-desktop`, `creator-analysis`,
  `creator-render`, `creator-animation`, `creator-capture`, `ffmpeg`, `ffprobe`,
  plus `creator-mlx` on arm64.
- `LICENSE`, a nonempty `notices/` directory, and
  `resources/icon.png` plus `resources/icon.icns`. Resource trees are preserved.
- `runtime-manifest.json` with schema `1`, exact `version`, `source_sha`, Rust
  `target` triple, `toolchain`, and `files` records containing relative `path`,
  SHA-256 `sha256` and byte `size`. Every real payload file except the manifest
  itself must be listed, including optional provenance and runtime resources.
- Optional `macho-origins.json`: executable filename to original absolute path.
  The original must hash-match its staged copy. This preserves resolution of
  relative loader paths after copying a Homebrew executable out of its prefix.
- Optional `Frameworks/`: pinned, redistributable extra runtime libraries and
  their resources. It is never populated by implicit downloads. Framework
  symlinks must stay inside their explicit source tree.

The packager verifies native architecture, refuses Rosetta, selects the native
slice of universal inputs, and resolves every non-system load dependency
recursively. It retains full framework resources, rejects conflicting library
names or context-dependent resolution, replaces dependencies with bundle-local
`@loader_path` references, and removes host run paths. Only `/usr/lib` and
`/System/Library` are left external. Missing libraries and incompatible versions
fail packaging. This follows Apple's distinction between
[loader-relative and run-path-dependent libraries](https://developer.apple.com/library/archive/documentation/DeveloperTools/Conceptual/DynamicLibraries/100-Articles/RunpathDependentLibraries.html).
Build Mach-O inputs with sufficient install-name header padding; the Mac build
uses `-Wl,-headerpad_max_install_names`. The script does not weaken verification
when an upstream binary lacks room for rewritten load commands.

Executables remain siblings in `Contents/MacOS`; dylibs live in
`Contents/Frameworks`; icons, licenses, notices and build metadata live in
`Contents/Resources`. `Info.plist` retains `com.nexyra.contentcreatorpro`,
camera/microphone usage descriptions and the existing `com.nexyra.ccpro-project`
document type. A four-part candidate such as `0.3.0.123` maps to short version
`0.3.0` and build `123`; the full candidate stays in `CCProCandidateVersion`,
`build.json` and the artifact name. This avoids Apple's ignored fourth build
component. See [CFBundleVersion](https://developer.apple.com/documentation/bundleresources/information-property-list/cfbundleversion)
and [CFBundleShortVersionString](https://developer.apple.com/documentation/bundleresources/information-property-list/cfbundleshortversionstring).

Default outputs are **ad-hoc-signed, unnotarized previews**, not trusted
Developer ID releases. The optional `CCPRO_MACOS_SIGN_IDENTITY` accepts an
available `Developer ID Application:` identity; it enables timestamped hardened
runtime signing for executable entry points. The desktop and capture worker
receive camera/audio-input entitlements; libraries receive no executable
entitlements. These entitlements do not grant the user's TCC consent. See
Apple's [camera entitlement](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.device.camera)
and [audio input entitlement](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.device.audio-input).
Libraries/helpers and frameworks are signed before the outer app; `--deep` is
used only for strict verification. The DMG gets a distinct signing identifier. These ordering rules
follow Apple's [distribution signing instructions](https://developer.apple.com/documentation/xcode/creating-distribution-signed-code-for-the-mac).
No Gatekeeper bypass or quarantine-removal instruction is provided.

To enable notarization, CI supplies `CCPRO_NOTARY_PROFILE` and the absolute
`CCPRO_SIGNING_KEYCHAIN` path alongside the Developer ID identity. The workflow
creates this temporary protected keychain/profile using its Apple credentials;
the packager never accepts an Apple ID/password on its command line or writes
them to command diagnostics. A configured profile without a signing identity
or keychain fails before packaging. Identity alone remains explicitly signed
but unnotarized.

With that profile, the packager submits a temporary signed-app ZIP using
`notarytool --wait --output-format json`, requires `Accepted`, downloads the
submission diagnostics, and staples/validates the app. It then creates/signs
the DMG from that stapled app, requires a second accepted submission, and
staples/validates the DMG. Rejection, authentication failure, timeout or failed
stapling prevents publication. After copying and ejecting, it checks the copied
app's staple and runs Gatekeeper assessments for the app and DMG. Final hashes
are calculated only after successful stapling. The immutable embedded build
record describes requested policy; the final external packaging JSON records
actual signing/notarization results and submission IDs. These steps use Apple's
[keychain-profile, accepted-status and stapling workflow](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow).

The existing MLX adapter requires `Frameworks/libmlxc.dylib` and an Apple-issued
bundle signature. Merely shipping `creator-mlx` does not enable MLX. Ad-hoc
previews retain the existing CPU fallback; a pinned runtime, its Metal resources,
proper signing and native qualification are still needed for MLX availability.

The script copies the signed app with `ditto`, adds an `/Applications` link,
creates a read-only UDZO DMG with `hdiutil`, and verifies it. It then mounts the
actual image read-only, copies the app to a separate directory, ejects the image,
and verifies the copied bundle and its complete load graph again. Existing
`creator-desktop --help`, `ffmpeg -version` and `ffprobe -version` run from that
copied bundle. These commands validate loading after relocation, not GUI,
document-event delivery, device permission prompts or physical-media UAT.
Apple documents this [packaging and copied-app verification sequence](https://developer.apple.com/documentation/xcode/packaging-mac-software-for-distribution).

Final files are `content-creator-pro-{version}-macos-arm64.dmg` (or `macos-x64`
on a separately invoked native Intel runner), a `.packaging.json` with final
artifact/code digests and explicit qualification gaps, and separate
`.commands.json` diagnostics. Existing candidates are never overwritten.
Configured signing also emits separate `.notary-app.json`, `.notary-dmg.json`
and submission-log files. Without the protected profile the artifact remains
explicitly unnotarized. Actual credentialed execution and physical target
acceptance are required before claiming that a published release passed these
gates.

Only Python compiler syntax validation has been performed in the Linux
development environment. Native `otool`, `install_name_tool`, `codesign`, DMG
mount/copy, live notarization and GUI qualification require the macOS CI run. No tests or test
cases were added, and no packaging-performance improvement is claimed.
