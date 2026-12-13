# `.ccpro` project packets

CC-30 / CC-32 / CC-36 / CC-84 filename restoration fix: newly imported assets
persist an optional original `display_name` independently of their storage path.
The packet keeps its validated content-addressed paths, while the workspace and
mapped project search use the retained label, such as `hd.mp4`. Labels are bounded
to 4,096 UTF-8 bytes and reject control characters; they never supply file grants
or extraction paths. Snapshot copying, portable relocation and relinking retain
the field. Older snapshots omit absent labels when re-encoded so their canonical
digests and undo endpoints remain compatible. A packet previously created without
the original label cannot recover that discarded text from its SHA-256 filename.
Existing test fixtures received only the required `display_name: None` structure
initializers; no new tests, cases or harnesses were added. Native round-trip
verification passed on Linux using Xvfb `:98`, a private D-Bus GTK portal and the
existing `docs/media/hd.mp4`: fresh import, Save As to
`target/export-profile/Named-Export.ccpro`, and reopen retain `hd.mp4` in both
the media tile and viewer. Retained evidence: [fresh save](measurements/export-workflow-2026-12-13/fresh-named-save.png)
and [reopened project](measurements/export-workflow-2026-12-13/fresh-named-reopen.png).
This is a native Linux workflow check, not human UAT or an all-platform claim.

The relevant existing checks passed after the field addition:

```bash
cd prod
cargo test --locked --offline -p creator-storage --doc cc_032
cargo test --locked --offline -p creator-storage --test cc_035 --test cc_035_history
```

Results: one CC-32 doctest, three CC-35 cases and two CC-35 history cases passed,
including `preexisting_v2_documents_keep_their_canonical_representation` and
`verified_locations_survive_restart_and_undo_without_replacing_edits`. The first
CC-35 attempt stopped at its existing stale-worker environment guard; refreshing
only the generated sibling `creator-render` copy from `target/debug` allowed
the unchanged checks to pass. No canonical byte/hash expectations were weakened.
No before/after runtime benchmark was run for the label change.

CC-08, CC-32, CC-36 and CC-50 — user-directed document integration, 2026-12-13.

Save and Save As use `{project_name}.ccpro`. The packet contains the current
authored project snapshot, all its media originals and its redistributable
dependencies: subtitles, source graphics, fonts, animation sources, credits
and version pins. The project title follows the packet filename without its
extension. Saved media references resolve to files inside the packet rather
than requiring the originals to stay in their former folders.

This integrates the existing CC-36 current-revision format. It does not claim
that pending editing features are implemented. The open session retains its
live undo history through Save and Save As; reopening a packet restores its
saved revision, without the undo stack from the previous session.

Auto Save now defaults to on while retaining a previously saved off setting.
It updates the working packet after processing reaches a safe boundary and
shows the white 3-pixel bottom indicator while saving. Independent five-minute
snapshots appear in **State Manager**. See [version history](PROJECT_VERSION_HISTORY.md)
for scheduling, retention and restoration, and [the persistence inventory](../../docs/PROJECT_STATE_PERSISTENCE.md)
for exactly which files and metadata are restored and which remain outstanding.

## Save and reopen behavior

The editor keeps a private working database separate from the public packet.
Edits remain dirty until the packet is saved, even when they have already
committed to the working database. Save As changes the public filename only
after publication succeeds. Background media tasks retain ownership of the
working files until they finish.

The working directory lives under the local application profile, rather than
the system temporary directory, and carries a process-held lease and an atomic
recovery record. An explicit Open checks abandoned workspaces against the
packet's canonical path, digest, size and project identity. A clean abandoned
copy is retired in favor of the packet's embedded files. A newer committed
head is recovered as dirty, with a visible notice. Conflicting recovery copies
or an invalid matching store stop the open and retain the recovery data.
Recovered external originals require explicit reauthorization; verified files
already extracted inside the recovered workspace can be used immediately.
Recovery files are deleted only after an accepted session is closed/discarded
and its last worker has released them. A crash leaves them available to reopen.

An explicit Add to the reusable library preserves packet-extracted media in
the library's own durable, digest-verified storage. Closing the project can
therefore release its extracted files without breaking that library entry.
Ordinary external originals keep their existing locations.

Packet work runs on the blocking executor. CC-36 streams media in bounded
chunks, checks digests, normalizes portable paths and excludes local caches,
credentials and device identifiers. Missing or unapproved files and restricted
dependencies stop the save. Reopening validates the packet before extracting
it into a private workspace and replacing the current project. Failed or
cancelled operations preserve the current project.

Repeated Save stages a complete packet beside its destination and replaces it
atomically after validation. It checks the previously opened packet identity
so another application's changes cannot be silently overwritten. The previous
packet survives failures before publication; disk durability warnings remain
visible if post-publication synchronization fails.

Legacy `.ccp`, `.ccplist` and `.ccpbundle` files remain openable. Legacy media
lists remain a separate format, rather than being mislabeled project packets.

## Opening from the desktop

The native application accepts a project filename or `--open PATH`. File drops
with a project extension use the same project-open route. Requests received
during startup or another operation wait for the normal Save/Discard/Cancel
guard. macOS Finder document events use an event-driven AppKit bridge.

Source builds need one local registration before the operating system knows
which application opens `.ccpro`. Run the build's `--register-document-type`
command; see [the contributor instructions](../../CONTRIBUTORS.md). This is
development registration, with installer work still deferred. Native platform
UAT is separate from compilation and the existing storage checks.

### Saved-project branding icon

The existing `--register-document-type` command also registers the approved
`assets/brand/cc-pro-v7` artwork for `.ccpro` files. Run the command again after
the icon update; the contributor instructions contain the exact root-relative
Linux/macOS and Windows invocations. An already-saved project does not need to
be rewritten. Saving does not silently change desktop preferences or handlers.

| Platform | Implemented per-user registration |
| --- | --- |
| Linux/Ubuntu/Debian | App and MIME icons in the user's hicolor theme, PNG sizes 16–512 and scalable SVG, an explicit project MIME icon, and refreshed MIME, application and icon caches. |
| Windows | Multi-size 16–256 ICO in the existing local application profile; the project ProgID and Open With application reference it through `DefaultIcon`. Shell association notification refreshes Explorer's cache. Existing UserChoice is preserved. |
| macOS M1 and later | The existing development `.app` includes an ICNS generated by Apple's `iconutil`, with standard and Retina representations through 1024 pixels. App, document-type and exported-UTI metadata reference it before Launch Services registration. |

The resources are generated from the already-approved embedded artwork only
during explicit registration. This adds no project-save or playback work and
does not create an installer. A different app chosen as the default may supply
its own document icon; select Content Creator Pro in the OS Open With controls
to use this handler. Native Explorer/Finder and Linux file-manager display
qualification is separate from source or build validation. Refresh the folder
view if it retains an older generic icon.

Implementation: `apps/creator-desktop/src/document_activation.rs::register` and
its existing atomic registration writer, under CC-08 / CC-50 and the explicitly
requested saved-project branding extension. The Windows build enables the ICO
encoder in the already-used `image` crate; no new runtime dependency is added.

The platform integrations follow the [freedesktop MIME icon mapping](https://specifications.freedesktop.org/shared-mime-info/latest/ar01s02.html),
[hicolor lookup and raster/vector conventions](https://specifications.freedesktop.org/icon-theme/latest/),
[Windows DefaultIcon registration](https://learn.microsoft.com/en-us/windows/win32/shell/how-to-assign-a-custom-icon-to-a-file-type),
[Shell association notification](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shchangenotify),
[Apple document-icon metadata](https://developer.apple.com/library/archive/documentation/General/Reference/InfoPlistKeyReference/Articles/CoreFoundationKeys.html),
and [Apple iconset conversion](https://developer.apple.com/library/archive/documentation/GraphicsAnimation/Conceptual/HighResolutionOSX/Optimizing/Optimizing.html).

Auto Save was also reviewed for this request: `Editor` initializes it to true;
missing `editor.json` loads true; a valid schema-1 `auto_save: false` loads false
unchanged. The toggle publishes a synced, atomically replaced preferences file,
and only a successful write changes the displayed state. This is source evidence,
not a recorded human restart/UAT acceptance. No new tests were added and no
runtime speedup is claimed for the document-icon registration change.

Linux verification on 2026-12-13 used the existing preview executable and
`--register-document-type` with isolated `XDG_DATA_HOME` and `XDG_CONFIG_HOME`
under `/tmp/ccpro-document-icons-final.jLztJpMA`. It did not register into the active
user profile. The rebuilt command successfully registered a fresh profile;
repeat registration had also succeeded in the earlier isolated profile.
`desktop-file-validate` and `gtk-update-icon-cache --validate` passed.
`xdg-mime query default` and `gio mime` resolved
`content-creator-pro-development.desktop`. GIO resolved a `.ccpro` filename to
`application/x-nexyra-ccpro`; GTK's actual hicolor resolver returned the generated
64px document PNG and app PNG. The SVG matched the approved source byte for byte,
and the 16px/512px PNGs retained RGBA format and their requested dimensions.

That existing-command check also exposed an `xdg-mime` first-run issue: with no
configuration directory, this host's script returned success without publishing
`mimeapps.list`. Registration now creates the resolved per-user configuration
directory before invoking it. The integrated preview build's fresh-profile
check confirmed that a single invocation created `config/mimeapps.list` with
`application/x-nexyra-ccpro=content-creator-pro-development.desktop` under
`[Default Applications]`. An inferred MIME fallback alone is not proof that a
default-handler preference was written. Native Windows/macOS display and Linux
physical file-manager presentation remain unverified by these resolver checks.

The existing commands used for that final check were:

```bash
XDG_DATA_HOME=/tmp/ccpro-document-icons-final.jLztJpMA/data \
XDG_CONFIG_HOME=/tmp/ccpro-document-icons-final.jLztJpMA/config \
XDG_CURRENT_DESKTOP=generic \
./prod/target/preview/creator-desktop --register-document-type

desktop-file-validate /tmp/ccpro-document-icons-final.jLztJpMA/data/applications/content-creator-pro-development.desktop
gtk-update-icon-cache --validate /tmp/ccpro-document-icons-final.jLztJpMA/data/icons/hicolor
```

The GTK/GIO API inspection returned:

```text
content_type: application/x-nexyra-ccpro
resolved_project_icon: /tmp/ccpro-document-icons-final.jLztJpMA/data/icons/hicolor/64x64/mimetypes/application-x-nexyra-ccpro.png
resolved_app_icon: /tmp/ccpro-document-icons-final.jLztJpMA/data/icons/hicolor/64x64/apps/content-creator-pro-development.png
```

Native registration follows the [freedesktop executable-field rules](https://specifications.freedesktop.org/desktop-entry/latest/exec-variables.html),
[Windows application registration](https://learn.microsoft.com/en-us/windows/win32/shell/app-registration)
and Apple's [document-type metadata](https://developer.apple.com/documentation/bundleresources/information-property-list/cfbundledocumenttypes)
and [document-open callback](https://developer.apple.com/documentation/appkit/nsapplicationdelegate/application(_:open:)).

## Verification of the original packet integration

The final workspace preview build and optional GPU UI compile check passed
without warnings:

```bash
cd prod
cargo build --locked --offline --workspace --profile preview
cargo check --locked --offline -p creator-desktop --features gpu-ui
```

The existing storage checks passed:

```bash
cd prod
cargo test --locked --offline -p creator-storage --test cc_036 --test cc_035_history
```

Three existing tests passed, covering portable authored-state round trips,
dependency and corruption handling, historical representation and relink/undo
preservation. They exercise storage contracts, not the newly connected desktop
save dialogs, document events or recovery selection. No tests or test cases
were added.

Linux registration was run for the source-built preview executable.
`xdg-mime query default application/x-nexyra-ccpro` returned
`content-creator-pro-development.desktop`; `desktop-file-validate` accepted its
entry. The native document bridge and registration module also passed isolated
`cargo check` compilation for `aarch64-apple-darwin` and
`x86_64-pc-windows-gnu`. Those checks did not build or run the full native app
on either platform.

Native Save/Save As, media portability, crash/recovery and double-click behavior
remain for human UAT. No comparable latency or throughput benchmark was run.
The planner validated 293 tickets and 786 owned files. Recorded totals remain
32 CodeComplete, 36 Partial, 225 Remaining and 0 human UAT.

The existing per-user `.ccpro` association on this Linux development host was
refreshed with the rebuilt executable after isolated verification. `gio info`
resolves a saved packet to `application/x-nexyra-ccpro` and the branded
`application-x-nexyra-ccpro` icon. Other users/build locations should use the
documented registration command; no installer was produced.
