# Nexyra CC-47 / CC-49 / CC-58 — Fullscreen controls, consolidated source

This is **one consolidated application source tree**, based on the user's
`Nexyra-CC56-Font-Steps-Source(2).zip` plus the exact five-file
`Nexyra-CC51-CC53-CC55-Overlay.zip`. The overlay's earlier source changes
are retained. It is not a patch-only handoff.

The only new application changes are in the existing mapped desktop UI
functions (`apps/creator-desktop/src/main.rs`) and their existing Tokio
dependency feature (`apps/creator-desktop/Cargo.toml`).

### Fullscreen interaction

* On the native fullscreen application window, bring the pointer to the top
  4 logical pixels anywhere along the width.
* A 44-logical-pixel titlebar slides into the app over approximately 180 ms.
* It stays open while the pointer remains inside; a 650 ms one-shot delay
  after exit prevents inadvertent closure. Re-entry cancels a stale dismissal.
* Minimize requests OS minimization. Restore exits fullscreen to a resizable
  OS-decorated window. Close uses the original guarded Quit flow.
* No pointer polling, idle animation timer, or changed editor layout. Only
  resize events require an extra native mode query; ordinary focus and move
  retain the previous low-work path. When
  launched with the existing `--reduced-motion` option, it appears instantly.
* This UI is app-only; it is not part of recorded or exported media.

### Existing font assets

The user's original archive includes two existing font binaries. They are
not redistributed in this source ZIP. To restore these *unchanged, original*
files into the otherwise consolidated tree, run, from this project directory:

```bash
python3 restore_existing_assets.py "/path/to/Nexyra-CC56-Font-Steps-Source(2).zip"
```

The utility only reads the two original assets from your own uploaded archive,
checks their SHA-256 digests, rejects different existing files and writes them
in their original locations. It neither downloads nor generates fonts.

### Local compilation and native UAT

The environment that produced this source did not have the pinned Rust 1.100.1
toolchain and could not download it. Static checks passed; the changed Rust
module was **not compiled**, and physical Linux/Windows/macOS behavior remains
unverified. After the original fonts are restored, run the locked build and
the normal desktop and UAT checks on each target. Do not mark CC-47/49/58
code-complete on the basis of this source-only verification.

```bash
cargo build --locked --profile preview --workspace --exclude creator-pack
cargo test --locked --profile preview --workspace --exclude creator-pack
cargo run --locked --profile preview -p creator-desktop
```

No installers were created and no existing ticket statuses were changed.
