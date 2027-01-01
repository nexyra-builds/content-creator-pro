# File access across the editor and workers

Implementation review on 2027-01-01, covering CC-04, CC-19, CC-31, CC-32,
CC-35, CC-36, CC-50, CC-51, CC-84, CC-213, CC-214 and CC-221.

## Project and media access

- [Local volume checks](../crates/creator-resources/src/file_access.rs) operate on
  the resolved working directory. Linux keeps the existing descriptor-based
  filesystem allowlist under Snap. Darwin checks the open directory with
  `fstatfs` and `MNT_LOCAL`. Windows resolves the volume root using
  [GetVolumePathNameW](https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getvolumepathnamew)
  and allows fixed or removable disks reported by
  [GetDriveTypeW](https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-getdrivetypew).
  Unknown volumes fail closed for live SQLite WAL storage. Files still require
  successful OS opens. No wider Snap interfaces or Windows capabilities were added.
- [File jobs](../apps/creator-desktop/src/session.rs) retain the user selection
  through the transaction. In the signed Apple sandbox, Foundation resolves
  app-scoped bookmarks without UI or mounting missing volumes. Recent-project
  warmup holds a temporary scope per file and skips unavailable entries.
  Project data cannot request system permissions. Existing digest, revision,
  relink and recovery checks still control which originals a project can use.
  See the [persistence inventory](../../docs/PROJECT_STATE_PERSISTENCE.md).
- The [Store signing path](../../tools/ci/package_store.py) applies user-selected
  read/write and app-scoped bookmarks to the main app. It checks signed rights
  on the editor and the inherited media executables. The isolated animation
  renderer retains its independent sandbox. The generic CC-19 Rust signing
  entry point is still pending. Packaging and publishing were deferred.
- On macOS the [metadata client](../crates/creator-probe/src/lib.rs) opens a
  regular file for reading and passes the descriptor on stdin. The worker
  duplicates it and keeps its existing rewind and content probes. The
  [analysis supervisor](../workers/creator-analysis/src/supervisor.rs)
  transfers an implicit bookmark for external media through its control pipe.
  A four-byte little-endian length and up to 1 MiB of data precede cancellation
  monitoring. The event thread sends the frame while the supervisor continues
  checking its existing deadlines and cancellation flag. The receiver drops the
  scope after analysis. No bookmark bytes are carried in arguments or logs.
  Existing playback, thumbnail and proxy subprocesses use open files or staged
  inputs. Keep the desktop and helpers from the same build.
- Sandboxed video [export](../apps/creator-desktop/src/export.rs) uses
  Foundation's [temporary directory](https://developer.apple.com/documentation/foundation/nstemporarydirectory%28%29)
  for rendering. [Publication](../crates/creator-delivery/src/cc_221.rs)
  uses the existing rename path on the same volume. Across volumes the editor
  streams the encoded output in cancellable 1 MiB blocks into a temporary
  file in the approved destination, flushes it and verifies its digest before
  atomic publication. Inspection reports, locks and applicable credits also
  require destination folder access. Rendering, caching, CPU fallback,
  hardware preferences and keyboard shortcuts are unchanged.

Apple's [file-access documentation](https://developer.apple.com/documentation/security/accessing-files-from-the-macos-app-sandbox)
describes picker access, app-scoped bookmarks and implicit transfers. Its
[helper guidance](https://developer.apple.com/documentation/xcode/embedding-a-helper-tool-in-a-sandboxed-app)
covers sandbox inheritance. Native access can still be denied by privacy controls
or filesystem permissions.

## Evidence and limits

- The shared Rust crate passed locked checks for `aarch64-apple-darwin` and
  `x86_64-pc-windows-gnu`. The desktop, metadata and analysis workers passed
  locked Ubuntu checks and preview builds. The full Apple cross-check stopped
  in native dependency compilation on Linux without Apple's SDK and compiler.
- The CC-32 doctest, three CC-35 checks, two CC-35 history checks and the
  CC-36 round trip passed on Linux. Cargo placed the CC-35 binary under
  `target/debug/build/.../out`, where runtime inventory validation rejected
  the development worker. Running that same binary from the supported
  `target/debug/deps` layout passed all three checks with the rebuilt worker.
- The two history checks and CC-36 passed under the installed Nexyra 0.0.6
  revision 4 Snap profile with disposable test binaries. Core22 emitted a weak
  GLIBC_2.39 version warning. No installed runtime was changed. The rebuilt
  Store picker and end-to-end imports still need native qualification.
- Apple silicon qualification requires the signed sandboxed editor, its actual
  picker and bundled workers. Outstanding items include automatic grant release
  through rfd's path representation, revocation, relaunch, external-volume
  publication and recovery. Windows Store permissions also need native
  qualification. No installer, UAT acceptance or timing comparison is claimed.
