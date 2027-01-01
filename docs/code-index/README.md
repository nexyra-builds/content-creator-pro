# Content Creator Pro code index

**[Open the offline browser](index.html)** in a local browser. Pick a feature on the overview or search for a path, function, ticket or operation. The browser includes a copy of the source, so it works offline without a server. Treat it as a snapshot of the codebase.

| Question | Where to look |
| --- | --- |
| What exists in this checkout, including copies? | **File inventory** or [files.tsv](files.tsv). Compare SHA-256 values to find exact copies. |
| Where does an action go? | Search for an action such as `Import(path)` and select the dispatch branch. **File outline** opens its containing file. |
| Which callers might reach a function? | Use **Find possible callers** or **Call sites** with the last component of the name. Check the type, module and branch in the source. |
| Where is the actual logic? | [functions.tsv](functions.tsv) has source ranges, calls with line numbers, assignment targets, control-flow excerpts, Rust tail expressions and flags. **Source lines** also searches strings and macro arguments. |
| What was intended? | [tickets.tsv](tickets.tsv) puts the recorded status and intended outcome next to the mapped body. Use **Ticket mappings** and search for `placeholder body` to inspect direct stubs. |

## Coverage

This snapshot includes the [platform file access layer](../../prod/docs/FILE_ACCESS.md), Linux project-storage correction, [export timing changes](../../prod/docs/measurements/CC-89/README.md) and [camera editing changes](../camera-motion/README.md) on top of `44204b0`. The inventory covers every tracked or non-ignored new file except the four generated index products. The generator, HTML template and this guide are inputs. Archives retain each member at its own path using `!/`, even for identical copies.

| Scope | Files inventoried | Files with source, configuration or listings | Named function and method bodies |
| --- | ---: | ---: | ---: |
| Checkout | 2,182 | 584 | 1,445 |
| ZIP and tar members including nested archives | 871 | 158 | 541 |
| **Total** | **3,053** | **742** | **1,986** |

The 742 files have 614 distinct content hashes. All have a source or disassembly entry, including 187 without a named body. The parser covered 602 Rust files including 107 in archives. Other inputs include Python, JavaScript, Objective-C, shell scripts, PowerShell, NSIS, HTML, CSS, Cargo and toolchain manifests, CI workflows, Snap metadata, WiX, CMake and a build patch. The count includes 737 code and configuration files plus five files with embedded example code. The four Markdown listings contribute 56 example functions. Three escaped Python definitions in an animation broker JSON fixture are recorded as templates. Other documentation, screenshots, media, model weights, configuration data, traces and lockfiles appear in the inventory. Ignored local dependencies, runtime installations, build output, Git internals and incidental command snippets in prose are outside the source count.

The 12,634 index entries include named bodies, 868 named closures, 7,816 anonymous callbacks, 956 dispatch branches, declarations, macros, generated loaders, embedded scripts, config entries and disassembly. A single line can appear under a function and its closure or branch. Archive paths count separately. These are counts of source constructs, not independent features.

## Where the application actually runs

Paths below the desktop refer to [prod/apps/creator-desktop/src](../../prod/apps/creator-desktop/src). The active workspace is [prod/Cargo.toml](../../prod/Cargo.toml). The historical source ZIP, the media-panel HTML prototype and the EPIC2 workspace do not supply the current desktop executable.

### Import from Media and Library

1. [main.rs line 6631](../../prod/apps/creator-desktop/src/main.rs#L6631) sets `inventory_only` for the picker and calls `Editor::begin`. The [file access layer](../../prod/crates/creator-resources/src/file_access.rs) keeps Apple permissions outside project data. The operation timer starts before the user completes the picker. A 26-second job log alone cannot establish 26 seconds of decoding.
2. [session.rs line 883](../../prod/apps/creator-desktop/src/session.rs#L883) opens the multi-file picker. The `verified_source` closure validates the selection. [CC-84](../../prod/crates/creator-timeline/src/cc_084.rs#L26) streams the digest and fingerprint and checks that the file did not change. A bounded pool can overlap hashing with probing.
3. [creator-probe](../../prod/crates/creator-probe/src/lib.rs#L100) invokes [creator-render](../../prod/workers/creator-render/src/main.rs#L12). [Tool lookup](../../prod/crates/creator-probe/src/local.rs#L166) validates packaged tools against the runtime inventory. An unstaged Linux Cargo build can use certain tools in /usr/bin under the conditions near line 390. A missing or corrupt packaged tool fails validation.
4. [session.rs line 1550](../../prod/apps/creator-desktop/src/session.rs#L1550) sends inventory-only media through a staged project edit. The first import needs a writable private project even before Save. The installed Snap could probe both sample files but could not read the mount table required by the old database check. [CC-32](../../prod/crates/creator-storage/src/cc_032.rs#L1157) now checks the open directory on Linux. See the [confined before and after results](../../prod/docs/measurements/recording-2026-12-27/snap-storage-2027-01-01.md).
5. [Editor::finish](../../prod/apps/creator-desktop/src/main.rs#L1623) logs a generic JOB_FAILED and puts the local message in `self.info` near line 1750. The log omits the local error. A failed transaction keeps the previous session.

### Other paths where names can mislead

| Starting point | Observed path and boundary |
| --- | --- |
| Live viewer | [performance.rs](../../prod/apps/creator-desktop/src/performance.rs#L379) schedules work for selected sources and sequence playback. The similarly named [preview.rs](../../prod/apps/creator-desktop/src/preview.rs#L11) renders offscreen design frames. The acoustic files are included expressions inside the desktop handlers. |
| Export | [run_export](../../prod/apps/creator-desktop/src/export.rs#L696) handles grants, profiles and output. The splice branch runs [render_splices and capture](../../prod/apps/creator-desktop/src/export.rs#L1345), with device failure handling. A separate [simple scene branch](../../prod/apps/creator-desktop/src/export.rs#L1408) attempts the accelerated path for an eligible H.264 stream. The CPU compositor handles a scene without an encoded result. Hardware detection alone cannot establish which route ran. |
| Narration | [CC-107](../../prod/crates/creator-speech/src/cc_107.rs#L27) directly returns pending. The [desktop caption action](../../prod/apps/creator-desktop/src/main.rs#L1469) uses an OpenAI connection profile, [authorization](../../prod/crates/creator-broker/src/cc_157.rs#L135) and the [broker](../../prod/crates/creator-broker/src/cc_158.rs#L118) to send WAV data to the transcription endpoint. Translation batches use the broker too. No provider requests were made during the audit. |
| Animation | The [standalone animation binary](../../prod/workers/creator-animation/src/main.rs) calls the diagnostic entry point. Inspect [the pinned ManimGL renderer](../../prod/crates/creator-animation/src/cc_152.rs#L448), [community renderer](../../prod/crates/creator-animation/src/cc_153.rs#L25) and [Linux confinement](../../prod/crates/creator-animation/src/cc_149.rs#L28) for execution. |
| Linux distribution | [CC-13](../../prod/crates/creator-release/src/cc_013.rs#L27) directly returns pending. The [portable workflow](../../.github/workflows/portable-preview.yml#L259) runs [package_debian.py](../../tools/ci/package_debian.py). Its Snap smoke check invokes --self-check and misses first-project creation. [Snapcraft](../../snapcraft.yaml) accepts a staged payload or downloads the README-selected Debian release. |
| Publication | [installers.yml](../../.github/workflows/installers.yml) calls portable-preview and the README workflow. It has no call to [publish-snap.yml](../../.github/workflows/publish-snap.yml). That retained file supports a manual dispatch or a reusable workflow call. Its opening comment is insufficient to establish a caller. |
| Bug reports | [main.rs](../../prod/apps/creator-desktop/src/main.rs#L11197) handles GitHub reporting. [diagnostics.rs](../../prod/apps/creator-desktop/src/diagnostics.rs#L243) has separate redaction, local storage and formatting logic. |

## Crate map

All crate paths are relative to [prod/crates](../../prod/crates). Counts include tests and platform-gated definitions present in the source. The last column counts a sole pending or NotImplemented expression in a named body. A zero cannot establish runtime readiness.

| Crate | Primary logic or contract | Files | Bodies | Direct placeholders |
| --- | --- | ---: | ---: | ---: |
| creator-accelerate | Native session lifetime, CUDA and MLX library loading, plane operations | 6 | 33 | 0 |
| creator-animation | Drafts, revision archive, runtime validation, isolation and renderer calls | 12 | 14 | 0 |
| creator-audio | Narration enhancement and waveform placement. Inspect beat, ducking, stem and library stubs separately | 8 | 6 | 4 |
| creator-automation | Freeze recipe inputs and commit an automation pass | 10 | 8 | 6 |
| creator-broker | Consent, invocation scope, provider requests, responses and tool handling | 27 | 25 | 2 |
| creator-capture | Recorder state transitions, capture checks and take persistence | 19 | 17 | 0 |
| creator-compute | CPU plans, measured stage profiles and route selection | 17 | 20 | 6 |
| creator-contracts | Shared project, timing, media, settings, job and failure types | 3 | 4 | 0 |
| creator-core | Rational clock conversion, occurrence identity, maps and project edits | 9 | 33 | 0 |
| creator-delivery | Profiles, estimates, scene compilation, encoding and capture | 11 | 19 | 5 |
| creator-graphics | Pointer paths, focus, camera motion, placement and visual tools | 18 | 16 | 5 |
| creator-interchange | FCPXML and OpenTimelineIO entry points | 4 | 2 | 2 |
| creator-ipc | Worker names, diagnostics, protocol and recorder messages | 5 | 20 | 0 |
| creator-media | Scene, buffers, audio, playback clock, visible tiles, proxy and resource admission | 11 | 14 | 0 |
| creator-platform | Worker supervision, access policy and layer isolation | 6 | 4 | 0 |
| creator-probe | Runtime verification, child process invocation, media inspection and still decoding | 3 | 11 | 0 |
| creator-quality | Baseline reconciliation and acceptance review functions | 71 | 70 | 61 |
| creator-release | Build, distribution checks and offline staging contracts | 20 | 18 | 14 |
| creator-resources | File access, hardware inventory, platform budgets and settings | 7 | 39 | 0 |
| creator-speech | Speech, transcript, caption and related contracts. See the desktop broker route above | 14 | 12 | 12 |
| creator-storage | Migration, SQLite revisions, leases, digest relinking and portable bundles | 10 | 11 | 0 |
| creator-streams | Cache accounting, stream access and retained media data | 4 | 20 | 0 |
| creator-studio | Alternate takes, synchronization, presenter matte and other studio contracts | 26 | 24 | 19 |
| creator-timeline | Selection, trimming, import, placement, grouping, retiming and transitions | 11 | 9 | 0 |
| creator-ui | Theme, layout, search, keyboard and accessibility policies | 17 | 15 | 0 |

The [worker binaries](../../prod/workers) handle analysis, native capture, media inspection, animation diagnostics and an Apple MLX helper. [Patched Iced sources](../../prod/vendor) affect the renderer, window events and dialog parenting. The [workspace tools](../../prod/tools) build inventories and the project register. The [CI scripts](../../tools/ci) implement release operations outside Cargo.

## Interpretation and refresh

The active planner has 293 distinct tickets and 294 mappings because CC-214-sub-1 has two targets. Of the 138 active mappings with a direct placeholder, 137 belong to remaining tickets and one to partial CC-13. Eight remaining mappings point at bodies with other logic. Shared functions can implement an earlier requirement while leaving an additive ticket open. The 58 EPIC2 mappings are tracked separately and return NotImplemented. No status is assigned by inferring readiness from code length, function names or comments.

The reader shows syntax, recorded intent and full bodies. Calls include receiver text when available and are matched by name, so overloads and references across workspaces need inspection. Flow and assignment excerpts are bounded. Signals such as files, network and concurrency are search hints. Conditional builds, closure invocation, dynamic dispatch, subprocess success and external services require runtime evidence. This is a static inventory with selected call-path reviews. It does not certify every branch or expand arbitrary procedural macros.

The generator parses Rust, Python, Bash, JavaScript, Objective-C, HTML and PowerShell with Tree-sitter. It traverses YAML, TOML and WiX, and records NSIS blocks, CMake calls, the port patch, CSS selectors and desktop launch commands. It includes recognized embedded snippets and embedded UI scripts. It tracks the native table macro loaders, the macOS delegate and template methods separately. Parser-only adjustments preserve line positions for the delegate, a Rust include expression, shell and PowerShell grammar limitations and unescaped ampersands in an archived guide. Original source remains visible. Bytecode line numbers refer to disassembly of the pinned CPython cache. Its recorded source size differs from today's Python file. The reader never imports that module.

Run from the repository root in a clean checkout with CPython 3.14. The dependencies can live outside the application. Review new untracked files before generating a snapshot because source text is embedded. Do not publish a snapshot containing private local scripts.

```sh
python3.14 -m venv /tmp/nexyra-code-index
/tmp/nexyra-code-index/bin/python -m pip install PyYAML==6.0.5 tree-sitter==0.27.0 tree-sitter-rust==0.24.2 tree-sitter-bash==0.25.1 tree-sitter-powershell==0.26.4 tree-sitter-javascript==0.25.0 tree-sitter-objc==3.0.2 tree-sitter-python==0.25.0 tree-sitter-c==0.24.2 tree-sitter-cpp==0.23.4 tree-sitter-html==0.23.2
/tmp/nexyra-code-index/bin/python -B tools/code_index.py
/tmp/nexyra-code-index/bin/python -B tools/code_index.py --check
```

The [generator](../../tools/code_index.py) rebuilds the TSV files and the [reader template](../../tools/code_index.html) with a compressed source snapshot. The check compares those four products byte for byte. Revisit this guide's counts and findings after code changes. TSV columns use literal tabs and no CSV quoting. Read them as text.
