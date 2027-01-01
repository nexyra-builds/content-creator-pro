# CC-32.02 · Snap project workspace and media import

The Media panel routes an inventory import through the worker in
[session.rs](../../apps/creator-desktop/src/session.rs). Even without a named
project, the worker probes the file, stages a splice, allocates a private
workspace and calls [save_transactional_snapshot](../../crates/creator-storage/src/cc_032.rs)
with ProjectCommand::Create. The application rejects the whole change when
that call fails. Editor::finish logs JOB_FAILED without the local reason.
The wait recorded by Editor::begin also includes time in the picker.

On Ubuntu amd64, the installed nexyra 0.0.6 revision 4 had its home plug
connected. Both commands succeeded from the repository root.

    snap run nexyra --probe "$PWD/prod/docs/media/hd.mp4"
    snap run nexyra --probe "$PWD/prod/assets/brand/cc-pro-v7.png"

Under the same confinement profile, opening /proc/self/fdinfo for an open
workspace directory succeeded. Reading /proc/self/mountinfo returned
Permission denied. The workspace filesystem identifier was ef53.
The former mandatory mount table read returned Unavailable("CC-32") before
the database was created. Linux now uses [rustix fstatfs](https://docs.rs/rustix/latest/rustix/fs/fn.fstatfs.html)
on that open directory, matching [filesystem identifiers](https://man7.org/linux/man-pages/man2/statfs.2.html)
for local storage. Unknown and network filesystem types still fail closed
because of [SQLite WAL requirements](https://sqlite.org/wal.html).
The Linux-only dependency was already in the lockfile. No new Snap interfaces,
project schema, background work or media decoders are required.

## Existing checks

Used a disposable copy of the tracked prod tree under SNAP_USER_COMMON so
both the test executables and their temporary projects were accessible
inside the unmodified Snap profile. Built on the host from 44204b0, then
repeated with the storage source, manifest and lockfile changes. From the
copy's prod directory use the executable path from the corresponding cargo
output for each run.

    cargo test --offline --locked -p creator-storage --test cc_035_history --no-run
    snap run --shell nexyra -c '<absolute path to the cc_035_history test executable>'

Both history checks failed on 44204b0 at project creation (lines 128 and 313)
and passed with the change. The updated cc_036 test run the same way passed
the portable round trip and rejection checks. The host binaries produced a
weak GLIBC_2.39 version warning in core22 and ran to completion. The native
cargo test runs of both targets and the cc_032 doctest passed.

The installed Store binary and runtime pack were untouched. The new Snap
has yet to be built and qualified with the actual picker, import, save and
reopen. Files outside the Snap's permitted locations can fail independently.
Windows and macOS paths were unchanged and not run. No timing comparison
was made. No UI commands, shortcuts, performance settings or acceleration
backends changed.
