# Content Creator Pro by Nexyra

Engineering backlog · 10 December 2026

All issues are proposed work. The release decision depends on evidence from all 44 workflow gates.

# CC-01 · Freeze and reproduce the 0.1.0 development baseline

CC-01  /  Qualification  /  Rust build engineering  /  Lesson 00 · Start with one repeatable edit

## What this covers

Preserve the delivered source and its historical evidence before any native migration changes.

## Intended outcome

A contributor can reproduce the baseline tests and distinguish development evidence from release qualification.

## Code-complete checklist

- [ ] Verify the source SHA-256 against the specified digest and keep an immutable copy.
- [ ] Branch before editing and inspect the pinned toolchain with rustup.
- [ ] Run locked Cargo metadata and creator-core tests and record FFmpeg and ffprobe versions.
- [ ] Preserve split, delete, save, cancellation, capture argument and FFmpeg regression cases.
- [ ] Flag a broken toolchain pin for reviewed resolution and keep the old DEB and RPM identified as development packages.

## Acceptance and failure test

Produce the baseline report from a clean checkout. Changing one source archive byte or losing the lockfile must block the run.

## Evidence required to close

Archive the source revision, repeatable review procedure, report, failed example and reviewer. Keep unresolved findings visible.

## Prerequisites

None

## Source references

- Requirements · CCP-001, CCP-018, CCP-046
- Production · PROD-06, PROD-07
- content-creator-pro-engineering-guide.html#l00
- content-creator-pro-engineering-plan.md · L1–9, 35–51, 70, 82–92
- FEATURE_GAP_AUDIT.md · L1, 3, 5, 7, 9, 11, 13, 15, 17–23, 25, 27, 29–30, 301, 318, 346, 358, 360, 366–369, 371, 373
- content-creator-pro-production-gaps.md · L1, 3, 5, 7, 9, 11–14, 16, 19, 76, 78, 80, 82, 84, 86, 90, 92, 94, 96, 98, 100, 533, 535, 545, 547–552, 554
- Full source crosswalk · trace/tickets.json → CC-01


---

# CC-02 · Bind release decisions to the requirements register

CC-02  /  Qualification  /  Engineering QA  /  Lesson 00 · Start with one repeatable edit

## What this covers

Keep the guide, plan, two capability matrices, production checklist and animation manifest aligned through migration.

## Intended outcome

An engineer can see the owning test and actual evidence behind each milestone decision.

## Code-complete checklist

- [ ] Apply the later decisions in specs/README.md over historical prototypes.
- [ ] Track all 56 IDs including two standing policies, 44 workflows and 19 Manim contracts.
- [ ] Preserve proposed versus verified status and distinguish partial from untested work.
- [ ] Record the A–F checkpoints and review order for the first eight changes.
- [ ] Require native execution evidence before replacing a development-only finding.
- [ ] Verify the archive digest and record every input version.
- [ ] Record proposals separately from approved decisions and historical observations.
- [ ] Keep seven mandatory capabilities and professional scope on the same free roadmap.
- [ ] Fail the trace audit if a requirement or tool loses its owner during a schema or plan revision.
- [ ] Reconcile the final Jira export against stable CC references and block duplicate or missing keys before importing dependencies.

## Acceptance and failure test

Trace a capture requirement from the matrix to the installed-app proof. Remove that proof and confirm the requirement stays open even when a mocked UI test passes. Resolve conflicting sample-state instructions and verify File → New shows only the logo. Deliberately remove one requirement mapping and fail the audit.

## Evidence required to close

Archive the source revision, repeatable review procedure, report, failed example and reviewer. Keep unresolved findings visible.

## Prerequisites

CC-01

## Source references

- Requirements · CCP-004, CCP-018, CCP-046, CCP-050
- Production · PROD-01, PROD-06, PROD-30
- content-creator-pro-engineering-guide.html#l00
- content-creator-pro-engineering-plan.md · L1–79
- PRODUCT_SPEC.md · L1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23–24, 427, 429, 431–432, 448, 459, 469, 471, 473–474, 640, 642
- DESIGN_SPEC.md · L1, 3, 5, 7, 9, 11, 13, 15
- FEATURE_GAP_AUDIT.md · L1, 3, 5, 7, 9, 11, 13, 15, 17–23, 25, 27, 29–30, 246, 248, 279, 281, 283–284, 293, 295, 297, 299–300, 304, 318, 346, 350, 366–369, 371, 373
- README.md · L1, 3, 5, 7–10, 12, 26, 28
- content-creator-pro-production-gaps.md · L1, 3, 5, 7, 9, 11–14, 16, 19, 21, 23, 25, 27, 29, 31, 76, 78, 80, 82, 84, 86, 88, 157, 193, 251, 352, 354, 356, 358, 360, 362, 364, 411, 545, 547–552, 554
- Full source crosswalk · trace/tickets.json → CC-02


---

# CC-03 · Keep the engineering acceptance guide usable and auditable

CC-03  /  Qualification  /  QA tooling  /  Lesson 00 · Start with one repeatable edit

## What this covers

The supplied guide is a developer reference with a local status register that needs a real browser review.

## Intended outcome

A reviewer can locate an item, enter evidence and transport notes without losing a record.

## Code-complete checklist

- [ ] Validate 13 lesson links, 44 workflow links and cited references.
- [ ] Verify text, lesson and status filters together.
- [ ] Require an evidence reference before counting a row as verified.
- [ ] Exercise JSON save and load, cancellation and local storage failure.
- [ ] Preserve data on invalid JSON and inspect print and narrow layouts.

## Acceptance and failure test

In a browser mark one row verified without evidence, then add proof, export and reload. Confirm the original spreadsheet remains byte-identical. Treat saved notes as review input only.

## Evidence required to close

Archive the source revision, repeatable review procedure, report, failed example and reviewer. Keep unresolved findings visible.

## Prerequisites

CC-02

## Source references

- Requirements · CCP-018
- Production · PROD-06
- content-creator-pro-engineering-guide.html#l00
- content-creator-pro-engineering-plan.md · L12–27, 683, 685–687, 1130
- FEATURE_GAP_AUDIT.md · L318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86
- Full source crosswalk · trace/tickets.json → CC-03


---

# CC-04 · Define typed Rust commands and supervision across workers

CC-04  /  Engineering  /  Rust platform  /  Lesson 00 · Start with one repeatable edit

## What this covers

Keep desktop state authoritative in Rust while capture, render, analysis and animation processes work independently.

## Intended outcome

Worker failure has a defined owner and cannot corrupt edits or block interface input.

## Code-complete checklist

- [ ] Separate the app, creator-core, media, capture, storage and analysis modules.
- [ ] Version request, result and error types with project and job IDs.
- [ ] Make request queues bounded and define cancellation and deadlines per stage.
- [ ] Confine native pointers to audited worker FFI wrappers with explicit destruction and thread rules.
- [ ] Implement handshake, health report and supervised restart.
- [ ] Keep file selection and access scoped to authorized media.
- [ ] Reconnect a restarted worker to a persisted job only after a validated lease and revision check.

## Acceptance and failure test

Kill one busy worker and send an incompatible message on restart. Confirm a typed error, released buffers, a responsive UI and no cross-project write.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-02

## Source references

- Requirements · CCP-001, CCP-002, CCP-046
- Production · PROD-01, PROD-02, PROD-04
- content-creator-pro-engineering-guide.html#l00
- content-creator-pro-engineering-plan.md · L44–51, 134–146, 277–289
- PRODUCT_SPEC.md · L279, 281, 283, 285, 287, 307, 309–316
- DESIGN_SPEC.md · L238, 240
- FEATURE_GAP_AUDIT.md · L301–302, 346
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31–32, 34, 36, 38, 40, 42, 54, 56, 58, 60, 62, 64
- Full source crosswalk · trace/tickets.json → CC-04


---

# CC-05 · Reproduce the HD and UHD timing fixtures

CC-05  /  Qualification  /  Media QA  /  Lesson 00 · Start with one repeatable edit

## What this covers

Keep a standalone reference for comparing timeline output against known frame and sample positions.

## Intended outcome

The development harness checks the included timing pairs and rejects outputs that contain the wrong edit.

## Code-complete checklist

- [ ] Use Python 3.10 or later and trusted FFmpeg and ffprobe with lavfi, libx264 and AAC in the developer environment.
- [ ] Run tools/timing_lab.py build for HD and with --uhd for 4K in empty output folders.
- [ ] Check both included references and record manifests, version and decoded onsets.
- [ ] Run tools/test_inventory.py separately and retain the nine structural test results.
- [ ] Keep media test dependencies outside the customer environment.

## Acceptance and failure test

Both reference clips must yield 540 decoded frames. Pass each unedited source to check and require failure, then verify that build refuses a nonempty destination.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-01

## Source references

- Requirements · CCP-018, CCP-028, CCP-B03
- Production · PROD-06, PROD-42
- content-creator-pro-engineering-guide.html#l00
- content-creator-pro-engineering-plan.md · L70, 82–115
- PRODUCT_SPEC.md · L27
- FEATURE_GAP_AUDIT.md · L33, 307, 318, 328
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-05


---

# CC-06 · Enforce free local operation without artificial quotas

CC-06  /  Engineering  /  Product QA  /  Lesson 00 · Start with one repeatable edit

## What this covers

Maintain the existing free application policy as a regression contract across every included tool and package.

## Intended outcome

A user can install, record, edit and export at all supported settings without a seat, trial or online entitlement.

## Code-complete checklist

- [ ] Keep login, billing, credits and activation out of ordinary workflows.
- [ ] Verify access to every included effect, background, pointer and caption style.
- [ ] Remove arbitrary count, quality, history and duration guards across media, projects, tracks, layers, camera insets, jobs and installations.
- [ ] Expose genuine device, memory, storage and codec failures with recovery options.
- [ ] Keep telemetry disabled by default and diagnostics separate from media upload.
- [ ] Check recording, project, asset, layer, track, history, model run and export counts for hard stops.
- [ ] Test custom values beyond beginner controls.
- [ ] Queue work within measured device and disk limits without discarding pending operations.
- [ ] Distinguish actual capacity or format errors from license decisions.
- [ ] Keep source, build recipes and third-party notices accessible.

## Acceptance and failure test

Run offline above starter presets with many layers and queued jobs. Simulate disk exhaustion and confirm a recoverable warning preserves data instead of opening a payment or activation prompt. Run offline past every old demonstration count and 40 undo operations. Inject disk pressure and prove recoverable warning with no paywall.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-004 · Shared capability test

Release source matches binaries. No account, payment or trial check blocks an included feature or export.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-01, CC-02

## Source references

- Requirements · CCP-004, CCP-017, CCP-051
- Production · PROD-03, PROD-04, PROD-34
- content-creator-pro-engineering-guide.html#l00
- content-creator-pro-engineering-plan.md · L5–7, 37–39, 60, 296–300, 479, 649–651
- PRODUCT_SPEC.md · L35, 37, 39, 41, 43, 415, 417, 419, 421, 423, 425, 475
- DESIGN_SPEC.md · L272
- MANIM_INTEGRATION.md · L166
- FEATURE_GAP_AUDIT.md · L304, 317, 351
- README.md · L15
- content-creator-pro-production-gaps.md · L43, 45, 47, 49, 51, 53–54, 56, 58, 60, 62, 64, 399, 401, 403, 405, 407, 409, 543
- Full source crosswalk · trace/tickets.json → CC-06


---

# CC-07 · Keep publisher branding out of every export

CC-07  /  Engineering  /  Output QA  /  Lesson 00 · Start with one repeatable edit

## What this covers

Prevent empty-viewer assets, editor handles and promotional content from leaking into user media.

## Intended outcome

Every output contains only the user's approved composition and sound, with required third-party credits available separately.

## Code-complete checklist

- [ ] Keep the Nexyra empty state and guides outside the render scene.
- [ ] Exclude forced intro, outro, resolution labels, watermarks, spoken marks and trial badges.
- [ ] Preserve user-inserted brand assets and explicitly chosen titles.
- [ ] Check clean, burned-caption, animated and audio-only outputs.
- [ ] Make asset credits available as a separate file.
- [ ] Model editor chrome outside the scene tree.
- [ ] Block automatic intro or outro insertion.
- [ ] Exercise software and accelerated exports across supported containers.
- [ ] Retain intentional user logos.
- [ ] Emit asset credits separately when applicable.

## Acceptance and failure test

Render a plain synthetic clip at each supported quality and inspect its edges, first and last frame and audio. Insert a deliberate user logo and verify only that logo appears. Compare clean pure-color source frames with exports under all presets. Add a user logo, verify it survives and verify the application logo never appears.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-B07 · Shared capability test

Inspect video frames and audio at all quality settings. No forced Content Creator Pro branding or trial restriction.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-01, CC-02

## Source references

- Requirements · CCP-004, CCP-028, CCP-050, CCP-B07
- Production · PROD-01, PROD-02, PROD-42
- content-creator-pro-engineering-guide.html#l00
- content-creator-pro-engineering-plan.md · L37–39, 60, 289, 635–638
- PRODUCT_SPEC.md · L31, 415, 417, 419, 421, 423, 425, 629
- FEATURE_GAP_AUDIT.md · L37, 304, 311, 328, 350
- README.md · L15, 18
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31–32, 34, 36, 38, 40, 42, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-07


---

# CC-08 · Create native desktop and worker entry points

CC-08  /  Engineering  /  Rust desktop  /  Lesson 01 · Build installable packages first

## What this covers

Introduce a Rust workspace that can package a real editor independently of the legacy Tauri webview.

## Intended outcome

An installed native window can show the Nexyra logo, cancel a picker, probe media offline and run self-check.

## Code-complete checklist

- [ ] Add apps/creator-desktop and workers/creator-render as explicit Cargo packages and register the capture and analysis worker boundaries.
- [ ] Keep creator-core independent of the UI and platform SDKs.
- [ ] Use the Iced experiment for native File and chooser actions, leaving the old shell as a comparison harness.
- [ ] Implement --self-check and report worker availability without a startup library scan.
- [ ] Review workspace membership and dependencies, commit the lockfile and use explicit package names for release builds.
- [ ] Use Content Creator Pro by Nexyra in the title, help, publisher attribution, project metadata and packaging. Remove obsolete working names from new artifacts while retaining legacy import support.

## Acceptance and failure test

Build the native packages on a clean target and open a real clip. Cancel the picker or supply an unreadable path and verify the previous viewer and project survive.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-01, CC-04

## Source references

- Requirements · CCP-018, CCP-046, CCP-050
- Production · PROD-01, PROD-06
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L45, 57, 71, 76, 134–146
- PRODUCT_SPEC.md · L1, 3, 5, 7, 9, 478
- DESIGN_SPEC.md · L81
- FEATURE_GAP_AUDIT.md · L318, 346, 350
- README.md · L14
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31, 76, 78, 80, 82, 84, 86
- Full source crosswalk · trace/tickets.json → CC-08


---

# CC-09 · Build each supported Rust target on a native runner

CC-09  /  Engineering  /  CI engineering  /  Lesson 01 · Build installable packages first

## What this covers

Replace retired build hosts and prevent unsigned or stale development outputs from entering protected release jobs.

## Intended outcome

The same immutable revision and version compile across all four native target triples.

## Code-complete checklist

- [ ] Define Linux x86_64-unknown-linux-gnu, Windows x86_64-pc-windows-msvc, aarch64-apple-darwin and x86_64-apple-darwin jobs.
- [ ] Replace macos-14 runners, recheck supported labels and assert native machine architecture.
- [ ] Pin actions and toolchains, require Cargo.lock and stop on unhandled nonzero exits.
- [ ] Use fresh staging and distribution directories with one version and revision.
- [ ] Separate pull request credentials from protected signing jobs.
- [ ] Reserve physical test targets and document OS support decisions separately from runner versions.

## Acceptance and failure test

Inspect four target logs. Remove the lockfile or inject a mismatched Mac architecture and verify the job fails before signing. A pull request must lack release credentials.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-01

## Source references

- Requirements · CCP-018, CCP-046
- Production · PROD-06
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L49, 51, 57, 64, 72, 121–150, 655
- PRODUCT_SPEC.md · L399, 401–402, 409, 411
- FEATURE_GAP_AUDIT.md · L318, 346, 365
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86
- Full source crosswalk · trace/tickets.json → CC-09


---

# CC-10 · Audit distributable media runtimes and publish corresponding source

CC-10  /  Engineering  /  Open source compliance  /  Lesson 01 · Build installable packages first

## What this covers

Verify licensing and provenance for the actual binary and asset set so a free application can be rebuilt from declared inputs.

## Intended outcome

Each published release has matching GPL-3.0-or-later application source, notices and audited third-party components.

## Code-complete checklist

- [ ] Record source URLs, licenses, versions, flags, digests and recipes for Rust, native adapters, FFmpeg, engine modules, encoders and optional CUDA helpers.
- [ ] Separately inventory model weights, fonts, icons, sounds, music, templates, LUTs and permitted test assets.
- [ ] Reject --enable-nonfree FFmpeg builds and unresolved redistribution rights.
- [ ] Keep proprietary host drivers and frameworks separate from open components.
- [ ] Publish source, schemas, native adapters, effect definitions, build and packaging instructions, dependency notices and SBOM for the candidate.

## Acceptance and failure test

Build the CPU distribution without a proprietary driver and compare its manifest with staged files. A nonfree FFmpeg build or missing asset permission must stop packaging of the affected payload.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-01

## Source references

- Requirements · CCP-004, CCP-016, CCP-018, CCP-020
- Production · PROD-06, PROD-29, PROD-34
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L38, 146–147, 176, 655
- PRODUCT_SPEC.md · L256, 258, 260, 413, 415, 417, 419, 421, 423, 425, 594, 662, 675–676
- FEATURE_GAP_AUDIT.md · L304, 316, 318, 320
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86, 341, 343, 345, 347, 349, 351, 399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-10


---

# CC-11 · Stage a self-contained native payload for each target

CC-11  /  Engineering  /  Release tooling  /  Lesson 01 · Build installable packages first

## What this covers

Replace development PATH lookup and Tauri bundling with a target-aware installation layout.

## Intended outcome

GUI launch locates the correct runtime and workers from a clean profile without developer utilities.

## Code-complete checklist

- [ ] Implement packaging/stage with target, revision, version and empty-directory inputs.
- [ ] Select matching editor, workers, FFmpeg, ffprobe, libraries, plugins, fonts, icons, translations and notices.
- [ ] Verify digests and resolve executable paths relative to the installed application.
- [ ] Inspect trusted dynamic dependencies using ldd, dumpbin or otool.
- [ ] Exclude webview dependencies and avoid reliance on global plugins or Python for normal operation.
- [ ] Isolate optional helpers so their absence never breaks CPU startup.

## Acceptance and failure test

Launch from the desktop with developer PATH stripped. A substituted worker or wrong architecture must fail integrity checks without silently executing a system copy.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-08, CC-09, CC-10

## Source references

- Requirements · CCP-017, CCP-018, CCP-046
- Production · PROD-01, PROD-06, PROD-34
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L49, 57, 71–72, 136–150, 651, 673
- PRODUCT_SPEC.md · L413
- FEATURE_GAP_AUDIT.md · L317–318, 346, 365
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31, 76, 78, 80, 82, 84, 86, 399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-11


---

# CC-12 · Prepare a relocatable Linux runtime and launcher

CC-12  /  Engineering  /  Linux packaging  /  Lesson 01 · Build installable packages first

## What this covers

Stage common Linux resources against the oldest qualified ABI and preserve desktop session integration.

## Intended outcome

The same verified payload can be installed or relocated without bundling the host graphics and desktop services.

## Code-complete checklist

- [ ] Check linked symbols and dependency versions against the supported Linux baseline.
- [ ] Install private libraries, a launcher under /usr/bin for installed formats, desktop entry, icons and MIME data.
- [ ] Resolve workers from the executable even when paths contain spaces.
- [ ] Leave host drivers, session portals and PipeWire outside the application payload.
- [ ] Verify architecture and modes for each staging tree.

## Acceptance and failure test

Start a staged GUI on the baseline and a newer distribution. Simulate a missing host service and verify it reports the affected capture path while imported clips remain editable.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-11

## Source references

- Requirements · CCP-012, CCP-018
- Production · PROD-06, PROD-08
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L127, 132, 152–158, 172, 645
- FEATURE_GAP_AUDIT.md · L312, 318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86, 101, 103, 105, 107, 109, 111
- Full source crosswalk · trace/tickets.json → CC-12


---

# CC-13 · Produce the Ubuntu and Debian amd64 DEB

CC-13  /  Engineering  /  Linux packaging  /  Lesson 01 · Build installable packages first

## What this covers

Generate the Linux package from the staged binary and measured dependency list.

## Intended outcome

APT installs a versioned desktop application with correct ownership and dependencies.

## Code-complete checklist

- [ ] Generate DEBIAN/control with package name, release version, amd64, maintainer, description and dependencies.
- [ ] Set file ownership and permissions and invoke dpkg-deb --root-owner-group --build.
- [ ] Inspect the finished DEB and installed file manifest.
- [ ] Use the inventory filename and include the final digest in signed release checksums.
- [ ] Sign APT metadata when distributed through a repository.
- [ ] Emit content-creator-pro-{version}-linux-x64.deb using the exact version in the candidate inventory. Bind its SHA-256 to the tested binary and target.

## Acceptance and failure test

Install the DEB on a fresh Ubuntu snapshot and launch from the desktop. A missing required library or malformed control record must fail package validation.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-12

## Source references

- Requirements · CCP-018
- Production · PROD-06
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L72, 123–127, 154–156, 158–164, 172, 645
- PRODUCT_SPEC.md · L403
- FEATURE_GAP_AUDIT.md · L318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86
- Full source crosswalk · trace/tickets.json → CC-13


---

# CC-14 · Produce the signed Fedora x86-64 RPM

CC-14  /  Engineering  /  Linux packaging  /  Lesson 01 · Build installable packages first

## What this covers

Package the supported Linux runtime in a reproducible RPM with verified vendor identity.

## Intended outcome

DNF can install and verify the intended version from a single fresh build.

## Code-complete checklist

- [ ] Author the RPM spec with identity, source, license, build requirements, dependencies, install section and file list.
- [ ] Stage the declared sources in the configured build tree and run rpmbuild -bb.
- [ ] Resolve exactly one expected RPM and reject stale or ambiguous results.
- [ ] Sign with rpmsign and verify with rpm --checksig before collecting.
- [ ] Include signed release checksums and repository metadata where applicable.
- [ ] Emit content-creator-pro-{version}-linux-x64.rpm using the exact version in the candidate inventory. Bind its SHA-256 to the tested binary and target.

## Acceptance and failure test

Install with DNF on the selected Fedora baseline. Modify a signed copy and confirm the signature or digest verifier blocks release.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-12

## Source references

- Requirements · CCP-018
- Production · PROD-06
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L72, 123–127, 154–156, 158–168, 172, 645
- PRODUCT_SPEC.md · L404
- FEATURE_GAP_AUDIT.md · L318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86
- Full source crosswalk · trace/tickets.json → CC-14


---

# CC-15 · Produce the portable x86-64 AppImage

CC-15  /  Engineering  /  Linux packaging  /  Lesson 01 · Build installable packages first

## What this covers

Provide a movable Linux application in addition to distribution-specific installers.

## Intended outcome

The portable binary resolves its own resources when launched on each declared Linux host.

## Code-complete checklist

- [ ] Build an AppDir with executable AppRun, one root desktop entry, icon and usr payload.
- [ ] Pin appimagetool and its runtime and set ARCH=x86_64.
- [ ] Resolve paths after relocation and set executable permissions.
- [ ] Verify the final AppImage digest with signed checksums.
- [ ] Exercise ordinary FUSE startup and the supported extraction fallback.
- [ ] Emit content-creator-pro-{version}-linux-x64.AppImage using the exact version in the candidate inventory. Bind its SHA-256 to the tested binary and target.

## Acceptance and failure test

Move the file into a path containing spaces and launch after chmod +x. On a system without FUSE, verify the documented fallback or report the unsupported environment explicitly.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-12

## Source references

- Requirements · CCP-018
- Production · PROD-06
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L72, 123–127, 154–159, 169–172, 645
- PRODUCT_SPEC.md · L405
- FEATURE_GAP_AUDIT.md · L318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86
- Full source crosswalk · trace/tickets.json → CC-15


---

# CC-16 · Sign and verify publisher-owned Windows binaries

CC-16  /  Engineering  /  Windows release  /  Lesson 01 · Build installable packages first

## What this covers

Create the protected Windows signing routine used for installer payloads and containers.

## Intended outcome

Every shipped publisher binary has a verified Authenticode signature and secure timestamp.

## Code-complete checklist

- [ ] Pin MSVC, Windows SDK, NSIS and a reviewed WiX toolchain.
- [ ] Use absolute publisher asset lists, bundle required redistributable runtimes and verify vendor files separately.
- [ ] Select the approved certificate by thumbprint, confirm its subject and use SHA-256 file and timestamp digests.
- [ ] Check native command exit codes and run signtool verify /pa /all /v.
- [ ] Keep signing material outside untrusted jobs and logs.

## Acceptance and failure test

Sign a test payload in the protected job and verify it. A mismatched certificate, broken timestamp service or changed byte must prevent promotion.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-11

## Source references

- Requirements · CCP-004, CCP-018
- Production · PROD-06
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L128, 174–193, 198–202
- FEATURE_GAP_AUDIT.md · L304, 318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86
- Full source crosswalk · trace/tickets.json → CC-16


---

# CC-17 · Build a signed per-user NSIS setup EXE

CC-17  /  Engineering  /  Windows packaging  /  Lesson 01 · Build installable packages first

## What this covers

Support ordinary Windows installation and silent deployment from the verified stage.

## Intended outcome

The Windows x64 EXE installs one discoverable application with a signed uninstaller.

## Code-complete checklist

- [ ] Author setup.nsi against the common staged list and accept an explicit OUTFILE.
- [ ] Install per user and handle Unicode paths and desktop registration.
- [ ] Sign the generated uninstaller and final EXE and verify both.
- [ ] Support interactive and /S flows with recorded completion codes.
- [ ] Prevent or explicitly migrate an existing managed install without removing projects.
- [ ] Emit content-creator-pro-{version}-windows-x64.exe using the exact version in the candidate inventory. Bind its SHA-256 to the tested binary and target.

## Acceptance and failure test

Run interactive and silent installs on separate snapshots and launch as a standard user. Install over a conflicting MSI and confirm the documented safe behavior without data loss.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-16

## Source references

- Requirements · CCP-018
- Production · PROD-06
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L72, 123–128, 176–179, 192–193, 196–202, 646
- PRODUCT_SPEC.md · L408
- FEATURE_GAP_AUDIT.md · L318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86
- Full source crosswalk · trace/tickets.json → CC-17


---

# CC-18 · Build a signed managed MSI with repair and rollback

CC-18  /  Engineering  /  Windows packaging  /  Lesson 01 · Build installable packages first

## What this covers

Support Windows Installer lifecycle management for enterprise users.

## Intended outcome

Administrators can install, repair, upgrade and remove the same version used in the desktop channel.

## Code-complete checklist

- [ ] Author Product.wxs with stable UpgradeCode, component identity, x64 architecture and explicit upgrade rules.
- [ ] Build with pinned WiX against the verified shared payload.
- [ ] Sign and verify the MSI, checking all external process exits.
- [ ] Support quiet installation with logs, reboot-required results, repair and removal.
- [ ] Protect per-user data and handle conflicts with an EXE installation.
- [ ] Emit content-creator-pro-{version}-windows-x64.msi using the exact version in the candidate inventory. Bind its SHA-256 to the tested binary and target.

## Acceptance and failure test

Run msiexec with /qn /norestart and verbose logs. Inject an upgrade failure and verify rollback restores the usable old app and preserves previous projects.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-16

## Source references

- Requirements · CCP-018
- Production · PROD-06
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L72, 123–128, 176–179, 192–195, 199–202, 646
- PRODUCT_SPEC.md · L408
- FEATURE_GAP_AUDIT.md · L318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86
- Full source crosswalk · trace/tickets.json → CC-18


---

# CC-19 · Stage and sign native Mac app bundles inside out

CC-19  /  Engineering  /  macOS release  /  Lesson 01 · Build installable packages first

## What this covers

Prepare separate Mach-O bundles with minimal entitlements and normal device permission flows.

## Intended outcome

Each Mac architecture loads the proper signed libraries and helpers without security overrides.

## Code-complete checklist

- [ ] Populate Contents/MacOS, Frameworks, Helpers and Resources and retain com.nexyra.contentcreatorpro.
- [ ] Set version, deployment target, executable and camera and microphone usage descriptions.
- [ ] Inspect architecture and run paths and exclude MLX from the Intel load graph.
- [ ] Request screen capture on first use and camera only after opt-in.
- [ ] Sign nested code before the outer bundle using Developer ID Application, timestamps, hardened runtime and per-executable entitlements.
- [ ] Run strict deep signature verification.

## Acceptance and failure test

Launch each app on native hardware and decline camera access. An altered nested library or missing architecture slice must fail validation before packaging.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-11

## Source references

- Requirements · CCP-013, CCP-016, CCP-018
- Production · PROD-06, PROD-09, PROD-34
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L129–132, 204–215, 233, 647–648
- FEATURE_GAP_AUDIT.md · L313, 316, 318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86, 112, 114, 116, 118, 120, 122, 399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-19


---

# CC-20 · Build the arm64 drag-install DMG

CC-20  /  Engineering  /  macOS packaging  /  Lesson 01 · Build installable packages first

## What this covers

Package the native Apple silicon application for Finder installation on M1 and newer hardware.

## Intended outcome

The DMG contains one properly signed arm64 app that launches after copying to Applications.

## Code-complete checklist

- [ ] Stage a clean disk directory and use ditto to preserve the signed bundle.
- [ ] Provide the Applications link and build the image with hdiutil.
- [ ] Sign the DMG using Developer ID Application and a distinct disk identifier.
- [ ] Verify the arm64 payload, version and matrix filename before notarization.
- [ ] Emit content-creator-pro-{version}-macos-arm64.dmg using the exact version in the candidate inventory. Bind its SHA-256 to the tested binary and target.

## Acceptance and failure test

Mount and inspect the image on M1. Reject an Intel-only embedded executable or an app that resolves libraries from the mounted image after copying.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-19

## Source references

- Requirements · CCP-018
- Production · PROD-06
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L72, 123, 129, 206–220, 233, 647
- PRODUCT_SPEC.md · L406
- FEATURE_GAP_AUDIT.md · L318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86
- Full source crosswalk · trace/tickets.json → CC-20


---

# CC-21 · Build the arm64 managed PKG

CC-21  /  Engineering  /  macOS packaging  /  Lesson 01 · Build installable packages first

## What this covers

Implement the engineering plan's additional managed installation format for Apple silicon.

## Intended outcome

Apple Installer deploys the signed arm64 app to Applications with a verifiable receipt.

## Code-complete checklist

- [ ] Use the same arm64 app as the matching DMG.
- [ ] Invoke productbuild with Developer ID Installer and /Applications as the destination.
- [ ] Inspect component paths and version and isolate the arm64 PKG filename.
- [ ] Verify the PKG signature and preserve the receipt for lifecycle testing.
- [ ] Emit content-creator-pro-{version}-macos-arm64.pkg using the exact version in the candidate inventory. Bind its SHA-256 to the tested binary and target.

## Acceptance and failure test

Install on a clean M1 user environment and inspect the installed architecture. Reject a wrong signing identity or a package containing a different revision.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-19

## Source references

- Requirements · CCP-018
- Production · PROD-06
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L72, 123, 129, 206–207, 221, 229–233, 647
- PRODUCT_SPEC.md · L406
- FEATURE_GAP_AUDIT.md · L318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86
- Full source crosswalk · trace/tickets.json → CC-21


---

# CC-22 · Build the Intel drag-install DMG

CC-22  /  Engineering  /  macOS packaging  /  Lesson 01 · Build installable packages first

## What this covers

Prepare an independently qualified Finder distribution for Intel Macs.

## Intended outcome

An Intel user can install a native x86-64 app without any dependency on MLX.

## Code-complete checklist

- [ ] Copy the Intel signed bundle into clean image staging with ditto.
- [ ] Add an Applications link, generate the DMG and sign its distinct disk identifier.
- [ ] Verify all required x86-64 slices and reject mandatory Apple silicon helpers.
- [ ] Use the macos-x64 artifact name and record the exact version.
- [ ] Emit content-creator-pro-{version}-macos-x64.dmg using the exact version in the candidate inventory. Bind its SHA-256 to the tested binary and target.

## Acceptance and failure test

Copy from the mounted DMG and eject it on Intel hardware. A missing x86-64 helper or an MLX loader dependency must fail the check.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-19

## Source references

- Requirements · CCP-016, CCP-018
- Production · PROD-06, PROD-34
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L72, 123, 130, 206–220, 233, 648
- PRODUCT_SPEC.md · L407
- FEATURE_GAP_AUDIT.md · L316, 318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86, 399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-22


---

# CC-23 · Build the Intel managed PKG

CC-23  /  Engineering  /  macOS packaging  /  Lesson 01 · Build installable packages first

## What this covers

Add the plan's proposed Apple Installer option for managed x86-64 systems.

## Intended outcome

The Intel PKG installs the native Intel application without needing an Apple silicon runtime.

## Code-complete checklist

- [ ] Choose the verified x86-64 signed payload and check deployment target.
- [ ] Build with productbuild and Developer ID Installer targeting /Applications.
- [ ] Verify the managed package's signature, component identity and declared version.
- [ ] Keep its macos-x64 name distinct from arm64 and record its receipt.
- [ ] Emit content-creator-pro-{version}-macos-x64.pkg using the exact version in the candidate inventory. Bind its SHA-256 to the tested binary and target.

## Acceptance and failure test

Install on an Intel Mac without MLX and inspect the resulting application. Supplying an arm64-only payload must fail before promotion.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-19

## Source references

- Requirements · CCP-018
- Production · PROD-06
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L72, 123, 130, 206–207, 221, 229–233, 648
- PRODUCT_SPEC.md · L407
- FEATURE_GAP_AUDIT.md · L318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86
- Full source crosswalk · trace/tickets.json → CC-23


---

# CC-24 · Notarize and staple all four Mac containers

CC-24  /  Engineering  /  macOS release  /  Lesson 01 · Build installable packages first

## What this covers

Automate the Apple notary workflow independently for each shipped image and managed installer.

## Intended outcome

Each final Mac file has an accepted notary outcome, valid stapled ticket and traceable log.

## Code-complete checklist

- [ ] Use a protected notarytool profile and submit each DMG and PKG with --wait and JSON output.
- [ ] Require explicit Accepted status before stapling.
- [ ] Validate the staple and the relevant container signature and package assessment.
- [ ] Keep JSON and diagnostics separate from final payloads and hash only final stapled bytes.
- [ ] Never provide a Gatekeeper bypass as a remedy.

## Acceptance and failure test

Submit a rejected or unstapled fixture to the release workflow and confirm it blocks that candidate. Verify each valid container's offline trust on the corresponding native Mac.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-20, CC-21, CC-22, CC-23

## Source references

- Requirements · CCP-018
- Production · PROD-06
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L207, 222–235, 647–648, 655
- FEATURE_GAP_AUDIT.md · L318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86
- Full source crosswalk · trace/tickets.json → CC-24


---

# CC-25 · Install the first native shell on all targets

CC-25  /  Qualification  /  Platform QA  /  Lesson 01 · Build installable packages first

## What this covers

Run the local development packaging recipes on the staged shell first. Production signature and installer qualification remain separate release gates.

## Intended outcome

Nine development containers from one revision have independent installation and offline launch records.

## Code-complete checklist

- [ ] Collect DEB, RPM, AppImage, EXE, MSI and both DMG and PKG for each Mac architecture in a separate development location. Never promote these shell builds.
- [ ] Open the native logo window from each installed location without webview or development prerequisites.
- [ ] Probe a real local file and exercise picker cancellation, self-check and clean shutdown.
- [ ] Record architecture, revision and screenshots and repeat on refreshed editing builds.
- [ ] Keep development smoke results distinct from release trust and full acceptance.

## Acceptance and failure test

Omit one target or substitute the legacy Tauri application and verify checkpoint A stays open. Confirm that a freshly installed native shell probes a file offline on every target.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-11, CC-12

## Source references

- Requirements · CCP-018, CCP-046, CCP-050
- Production · PROD-01, PROD-06
- content-creator-pro-engineering-guide.html#l01
- content-creator-pro-engineering-plan.md · L51–58, 71–72, 76–79, 117–132, 150, 235, 673, 678
- PRODUCT_SPEC.md · L409, 411
- FEATURE_GAP_AUDIT.md · L318, 346, 350
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31, 76, 78, 80, 82, 84, 86
- Full source crosswalk · trace/tickets.json → CC-25


---

# CC-26 · Represent source, sequence and sample clocks exactly

CC-26  /  Engineering  /  Rust core  /  Lesson 02 · Make every edit survive a restart

## What this covers

Replace floating edit positions in creator-core with typed rates and timestamps so long and mixed-rate projects cannot accumulate rounding drift.

## Intended outcome

All workers resolve the same source frame and sample from one edit timestamp.

## Code-complete checklist

- [ ] Create crates/creator-core/src/time.rs with checked integer ticks and reduced rational rates.
- [ ] Preserve each source time base and irregular presentation timestamps including duplicate pictures.
- [ ] Use checked wide multiplication and explicit rounding rules at display or sample conversion only.
- [ ] Reject zero denominators and overflow with a typed error.

## Acceptance and failure test

Round-trip 30000/1001, 60 fps, variable-rate footage and 48 kHz positions through repeated splits. Verify exact boundaries and a clean overflow error.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-001 · Shared capability test

Cut, reorder, retime, save and reopen mixed-rate media. Every worker and UI view resolves the same synchronized edit.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-01

## Source references

- Requirements · CCP-001
- Production · PROD-07
- content-creator-pro-engineering-guide.html#l02
- content-creator-pro-engineering-plan.md · L44, 73, 237–241, 243–247
- PRODUCT_SPEC.md · L299, 301, 303, 305
- FEATURE_GAP_AUDIT.md · L45, 47, 49, 51, 285, 301
- content-creator-pro-production-gaps.md · L90, 92, 94, 96, 98, 100
- Full source crosswalk · trace/tickets.json → CC-26


---

# CC-27 · Identify media separately from timeline occurrences

CC-27  /  Engineering  /  Rust core  /  Lesson 02 · Make every edit survive a restart

## What this covers

Define immutable source identity, stream identity and separate IDs for each edit instance with sorted half-open spans.

## Intended outcome

A source can appear repeatedly without duplicating a cut-boundary event or losing its distinct edits.

## Code-complete checklist

- [ ] Assign persistent asset and clip-instance IDs.
- [ ] Index each occurrence by source and sequence.
- [ ] Enforce valid sorted start-inclusive and end-exclusive intervals per lane.
- [ ] Resolve events at a shared boundary to the right span exactly once.
- [ ] Preserve source handles through split and reorder.

## Acceptance and failure test

Use the same source three times, split on a click and reorder the occurrences. Verify each occurrence retains its own pointer association and reject invalid spans.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-26

## Source references

- Requirements · CCP-001, CCP-003
- Production · PROD-07, PROD-23
- content-creator-pro-engineering-guide.html#l02
- content-creator-pro-engineering-plan.md · L73, 248
- PRODUCT_SPEC.md · L299, 301, 303, 305
- FEATURE_GAP_AUDIT.md · L301, 303
- content-creator-pro-production-gaps.md · L90, 92, 94, 96, 98, 100, 275, 277, 279, 281, 283, 285
- Full source crosswalk · trace/tickets.json → CC-27


---

# CC-28 · Map source events through constant and variable retiming

CC-28  /  Engineering  /  Rust core  /  Lesson 02 · Make every edit survive a restart

## What this covers

Compile source and sequence ranges into bidirectional time maps shared by picture, speech and effects.

## Intended outcome

Cuts, speed changes, replay, freeze and reverse place all retained events at predictable positions.

## Code-complete checklist

- [ ] Translate both directions with exact segment offsets and rates.
- [ ] Integrate speed ramps and resolve inverse positions per occurrence.
- [ ] Sample one held frame without division by zero.
- [ ] Traverse reverse PTS with correct endpoint exclusion.
- [ ] Define marker and speech handling during holds, reverse and replay.
- [ ] Preserve output-relative effect durations unless source-relative timing was chosen.

## Acceptance and failure test

Run the nine-second edit. Source 6.5 s must land at 3.75 s, frame 225 and sample 180000. Check a 36-frame pulse and a removed anchor, then replay, reverse and freeze without duplicates.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-27

## Source references

- Requirements · CCP-001, CCP-024, CCP-052
- Production · PROD-07, PROD-13, PROD-24
- content-creator-pro-engineering-guide.html#l02
- content-creator-pro-engineering-plan.md · L58, 73, 104–114, 249–252
- PRODUCT_SPEC.md · L299, 301, 303, 305, 318, 320–327, 329, 670
- FEATURE_GAP_AUDIT.md · L301, 324, 352
- content-creator-pro-production-gaps.md · L90, 92, 94, 96, 98, 100, 159, 161, 163, 165, 167, 169, 286, 288, 290, 292, 294, 296
- Full source crosswalk · trace/tickets.json → CC-28


---

# CC-29 · Connect timeline elements and nested scenes to their anchors

CC-29  /  Engineering  /  Rust core  /  Lesson 02 · Make every edit survive a restart

## What this covers

Represent linked clips, secondary storylines, reusable scenes and deliberate fixed-time placements as an editable attachment graph.

## Intended outcome

Moving a demo step carries its linked layers while a fixed chapter stays in place.

## Code-complete checklist

- [ ] Attach camera, narration, masks, cursor, words, labels, focus and sound to clip-instance anchors.
- [ ] Support nested compound scenes, independent sequence pins and intentional gaps.
- [ ] Propagate move, trim, ripple and retime through linked children.
- [ ] Remove generated children with deleted anchors and offer reassignment of manual children.
- [ ] Check cycles before mutation.
- [ ] Retain group structure and edited children after save.

## Acceptance and failure test

Move a nested scene then remove its anchor. Verify the fixed cue, reassignment prompt and one-step restoration. Reject a cycle without changing any item.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-003 · Shared capability test

Delete and move a scene. All connected items follow correctly. One Undo restores the complete change.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-27, CC-28

## Source references

- Requirements · CCP-003, CCP-031
- Production · PROD-07, PROD-23
- Comparison · FCP-01
- content-creator-pro-engineering-guide.html#l02
- content-creator-pro-engineering-plan.md · L250–252
- PRODUCT_SPEC.md · L171–172, 299, 301, 303, 305, 435, 487, 532, 647
- DESIGN_SPEC.md · L135, 266
- FEATURE_GAP_AUDIT.md · L45, 47, 49, 51, 199, 221, 223, 225, 303, 331
- content-creator-pro-production-gaps.md · L90, 92, 94, 96, 98, 100, 275, 277, 279, 281, 283, 285
- Full source crosswalk · trace/tickets.json → CC-29


---

# CC-30 · Define a project-owned v2 document

CC-30  /  Engineering  /  Rust core  /  Lesson 02 · Make every edit survive a restart

## What this covers

Move editing state from frontend preferences into the serialized Rust model so portable projects carry their intended output.

## Intended outcome

Two projects can use different layouts, output and audio settings without contaminating each other.

## Code-complete checklist

- [ ] Version the document and validate references and time maps.
- [ ] Persist assets, effects, captions, audio roles, layouts, backgrounds, color and output profiles.
- [ ] Store ducking, burn-in, target rate and preferred backend separately from detected devices.
- [ ] Preserve automation provenance, locks, model IDs and pinned choices.
- [ ] Exclude personal UI scale, shortcuts, credentials and recent-file data.

## Acceptance and failure test

Alternate two projects with conflicting settings on different hosts. Reopen with a missing GPU and verify the saved intent and local fallback remain distinct. Reject broken references.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-04, CC-29

## Source references

- Requirements · CCP-001, CCP-003
- Production · PROD-07
- content-creator-pro-engineering-guide.html#l02
- content-creator-pro-engineering-plan.md · L44–45, 74, 254–256, 265
- PRODUCT_SPEC.md · L299, 301, 303, 305
- FEATURE_GAP_AUDIT.md · L301, 303, 363
- content-creator-pro-production-gaps.md · L90, 92, 94, 96, 98, 100
- Full source crosswalk · trace/tickets.json → CC-30


---

# CC-31 · Migrate v1 projects without altering the originals

CC-31  /  Engineering  /  Rust core  /  Lesson 02 · Make every edit survive a restart

## What this covers

Import legacy floating times and incomplete browser-owned settings into a separate, validated v2 copy.

## Intended outcome

People can open old projects, see uncertain settings and retain manually typed captions.

## Code-complete checklist

- [ ] Read existing v1 fixtures without writing to their path.
- [ ] Convert times with documented assumptions.
- [ ] Ask once before adopting uncertain legacy browser defaults.
- [ ] Retain manual cues and flag partial untimed cuts for alignment or correction.
- [ ] Validate the new document before adopting it.
- [ ] Leave the open project intact on cancellation or failure.

## Acceptance and failure test

Load an old project with an empty word list, make a partial sentence cut and inspect its reconciliation warning. Cancel another migration and compare original hashes.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-30

## Source references

- Requirements · CCP-001, CCP-023, CCP-049
- Production · PROD-07, PROD-18
- content-creator-pro-engineering-guide.html#l02
- content-creator-pro-engineering-plan.md · L44–45, 74, 257
- FEATURE_GAP_AUDIT.md · L301, 323, 349
- content-creator-pro-production-gaps.md · L90, 92, 94, 96, 98, 100, 217, 219, 221, 223, 225, 227
- Full source crosswalk · trace/tickets.json → CC-31


---

# CC-32 · Create a transactional local project and snapshot store

CC-32  /  Engineering  /  Storage  /  Lesson 02 · Make every edit survive a restart

## What this covers

Use a patched SQLite build with a serialized writer, local WAL and consistent backups to support durable edits.

## Intended outcome

Restart recovers the last committed state without reading a partial save.

## Code-complete checklist

- [ ] Define versioned project, revision and journal tables.
- [ ] Enforce local WAL placement and an explicit sync and checkpoint policy.
- [ ] Serialize writes and transactionally publish valid revisions.
- [ ] Create periodic consistent snapshots via the backup API.
- [ ] Validate snapshot integrity and retain the previous good copy.
- [ ] Measure recovery duration and surface failures.

## Acceptance and failure test

Interrupt a checkpoint and unplug the destination during backup. Recover the last committed revision, including WAL-resident changes, and verify the previous backup still opens.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-30

## Source references

- Requirements · CCP-001, CCP-029, CCP-051
- Production · PROD-04, PROD-07
- content-creator-pro-engineering-guide.html#l02
- content-creator-pro-engineering-plan.md · L74, 260–262, 265
- PRODUCT_SPEC.md · L175, 491
- FEATURE_GAP_AUDIT.md · L265, 267, 301, 329, 351
- content-creator-pro-production-gaps.md · L54, 56, 58, 60, 62, 64, 90, 92, 94, 96, 98, 100
- Full source crosswalk · trace/tickets.json → CC-32


---

# CC-33 · Commit edits through one reversible Rust command path

CC-33  /  Engineering  /  Rust core  /  Lesson 02 · Make every edit survive a restart

## What this covers

Centralize timeline and automation writes behind a revision-checked transaction that records inverse operations and invalidations.

## Intended outcome

Undo and redo survive restart, and a completed drag or automation pass appears as one logical edit.

## Code-complete checklist

- [ ] Validate expected revision, locks, scope and graph invariants.
- [ ] Apply model change, inverse, affected ranges and journal entry atomically.
- [ ] Preview continuous gestures transiently and commit once at release.
- [ ] Discard cancelled gestures and skip no-op revisions.
- [ ] Persist undo and redo with explicit retention and no fixed action quota.
- [ ] Invalidate only dependent preview and analysis regions.

## Acceptance and failure test

Perform more than 40 edits, restart, undo and redo. Force a failed write and a stale automation completion. Neither may partly update the project or its history.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-32

## Source references

- Requirements · CCP-001, CCP-003, CCP-051
- Production · PROD-04, PROD-07, PROD-23
- content-creator-pro-engineering-guide.html#l02
- content-creator-pro-engineering-plan.md · L45, 74, 250–252, 258, 262, 265
- PRODUCT_SPEC.md · L299, 301, 303, 305, 318, 320–327, 329
- DESIGN_SPEC.md · L82
- FEATURE_GAP_AUDIT.md · L45, 47, 49, 51, 265, 267, 301, 303, 351
- content-creator-pro-production-gaps.md · L54, 56, 58, 60, 62, 64, 90, 92, 94, 96, 98, 100, 275, 277, 279, 281, 283, 285
- Full source crosswalk · trace/tickets.json → CC-33


---

# CC-34 · Persist worker jobs and recover expired leases

CC-34  /  Engineering  /  Storage  /  Lesson 02 · Make every edit survive a restart

## What this covers

Replace session-only job state with restartable work records for analysis, proxies and delivery.

## Intended outcome

Closing the app or losing a worker leaves valid work recoverable and prevents stale output from replacing fresh edits.

## Code-complete checklist

- [ ] Persist IDs, input and configuration digests, revision, scope, lease, attempt, state and temporary path.
- [ ] Claim jobs atomically and renew with heartbeats.
- [ ] Expose progress, cancellation and retry.
- [ ] Revalidate expired leases and resume verified independent chunks only.
- [ ] Restart indivisible encodes in fresh staging.
- [ ] Check project revision before committing and retain stale results for review.

## Acceptance and failure test

Kill an export mid-file and an analysis job mid-chunk. Reopen and resume safely, reject a late duplicate result and preserve the previous destination bytes and queued siblings.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-32, CC-33

## Source references

- Requirements · CCP-029, CCP-045, CCP-051
- Production · PROD-04, PROD-44
- content-creator-pro-engineering-guide.html#l02
- content-creator-pro-engineering-plan.md · L47, 263, 265, 638–639
- PRODUCT_SPEC.md · L307, 309–316
- DESIGN_SPEC.md · L200
- FEATURE_GAP_AUDIT.md · L265, 267, 329, 345, 351
- content-creator-pro-production-gaps.md · L54, 56, 58, 60, 62, 64, 512, 514, 516, 518, 520, 522
- Full source crosswalk · trace/tickets.json → CC-34


---

# CC-35 · Relink missing originals by verified identity

CC-35  /  Engineering  /  Media library  /  Lesson 02 · Make every edit survive a restart

## What this covers

Resolve moved media by content instead of relying on platform paths and names.

## Intended outcome

Users can locate a file or reconnect a folder without replacing edits with lookalike footage.

## Code-complete checklist

- [ ] Detect missing assets while keeping original references.
- [ ] Offer Locate and Relink folder with candidate previews.
- [ ] Narrow by length, stream metadata and sampled hash.
- [ ] Verify full digests off the UI thread before automatic reassignment.
- [ ] Report ambiguous, changed or inaccessible files.
- [ ] Commit successful reassignment with undo.

## Acceptance and failure test

Move the project onto another OS beside a different clip with the same name. Verify only the matching digest relinks, and unplug the drive mid-search without losing edits.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-30, CC-33

## Source references

- Requirements · CCP-001, CCP-029
- Production · PROD-04, PROD-07
- Comparison · FCP-07
- content-creator-pro-engineering-guide.html#l02
- content-creator-pro-engineering-plan.md · L264–265
- DESIGN_SPEC.md · L196
- FEATURE_GAP_AUDIT.md · L65, 67, 205, 265, 267, 301, 329
- content-creator-pro-production-gaps.md · L54, 56, 58, 60, 62, 64, 90, 92, 94, 96, 98, 100
- Full source crosswalk · trace/tickets.json → CC-35


---

# CC-36 · Create and reopen portable project bundles

CC-36  /  Engineering  /  Storage  /  Lesson 02 · Make every edit survive a restart

## What this covers

Consolidate the current revision and allowed assets into a relocatable project using transactionally consistent backing data.

## Intended outcome

A collaborator can reopen the project offline on another platform, retaining timing, effects, media identity and credits.

## Code-complete checklist

- [ ] Offer snapshot and consolidation of selected originals with relative references.
- [ ] Bundle subtitles, source graphics, allowed fonts, animation sources, credits and dependency versions.
- [ ] Capture a consistent database backup and hash manifest.
- [ ] Exclude credentials, host-specific paths and regenerated caches.
- [ ] Reject traversal, unsafe symlinks and corrupt contents.
- [ ] Report missing or unlicensed dependencies before switching projects.

## Acceptance and failure test

Transfer Linux to Windows to macOS and compare edits, links and export. Attempt import with a path escape and broken hash. Confirm no extraction outside the destination and no live-project replacement.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-029 · Shared capability test

Interrupt capture and export. Recover valid media and edits. Move project and relink without substituting wrong files.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-32, CC-35

## Source references

- Requirements · CCP-003, CCP-029, CCP-051
- Production · PROD-04
- Comparison · FCP-07
- content-creator-pro-engineering-guide.html#l02
- content-creator-pro-engineering-plan.md · L262, 264–265
- PRODUCT_SPEC.md · L33, 175, 581
- FEATURE_GAP_AUDIT.md · L65, 67, 205, 265, 267, 303, 329, 351
- content-creator-pro-production-gaps.md · L54, 56, 58, 60, 62, 64
- Full source crosswalk · trace/tickets.json → CC-36


---

# CC-37 · Qualify one CPU-capable composition engine

CC-37  /  Engineering  /  Media engine  /  Lesson 03 · Use one picture and sound pipeline

## What this covers

Prototype MLT in an isolated worker and compare fallback options only if the same fixture fails agreed integration or packaging checks.

## Intended outcome

A recorded engineering decision identifies one sustainable shared render engine for every OS.

## Code-complete checklist

- [ ] Compile producers, playlists, tracks, filters and transitions from a two-clip fixture.
- [ ] Exercise fractional seeks, text, PiP, alpha, float audio and ducking.
- [ ] Measure CPU 4K60 file output, thread safety, native plugin footprint and redistribution on all OS targets.
- [ ] If necessary repeat with a Rust compositor over FFmpeg or GES.
- [ ] Document the chosen adapter, dependency pins and unresolved blockers.

## Acceptance and failure test

Publish matching fixture results for each CPU platform and a failure record for rejected paths. A missing required codec or incompatible runtime must leave the decision open.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-26, CC-28

## Source references

- Requirements · CCP-002, CCP-016, CCP-B03
- Production · PROD-02, PROD-34, PROD-42
- content-creator-pro-engineering-guide.html#l03
- content-creator-pro-engineering-plan.md · L57, 75, 79, 267–271, 273–275
- PRODUCT_SPEC.md · L27, 289, 291, 293, 295, 297, 450, 666–668
- FEATURE_GAP_AUDIT.md · L33, 302, 307, 316
- content-creator-pro-production-gaps.md · L32, 34, 36, 38, 40, 42, 399, 401, 403, 405, 407, 409, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-37


---

# CC-38 · Define the typed Rust render-worker boundary

CC-38  /  Engineering  /  Media engine  /  Lesson 03 · Use one picture and sound pipeline

## What this covers

Use versioned requests and owned media buffers to communicate with the isolated compositor safely.

## Intended outcome

The desktop can request frames and samples asynchronously and recover from a worker fault.

## Code-complete checklist

- [ ] Represent project digest, revision, sequence, interval, layout, media policy, quality, profile and seek generation in requests.
- [ ] Return frame PTS, duration, surface, pixel format, color and alpha.
- [ ] Return first audio sample, rate, channel layout, role and float buffers.
- [ ] Bound queues and pool buffers with producer, consumer and fence ownership.
- [ ] Check native ownership and thread rules inside audited FFI wrappers.
- [ ] Invalidate dead-worker handles, reclaim buffers and restart cleanly.
- [ ] Keep native pointers outside serializable state.

## Acceptance and failure test

Kill a worker with frames in flight, replay a stale buffer and submit an invalid handle. The UI must remain responsive, reject stale data and decode the next valid frame.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-04, CC-30, CC-37

## Source references

- Requirements · CCP-002, CCP-046
- Production · PROD-01, PROD-02
- content-creator-pro-engineering-guide.html#l03
- content-creator-pro-engineering-plan.md · L64, 75, 277–284, 289
- PRODUCT_SPEC.md · L289, 291, 293, 295, 297, 307, 309–316
- FEATURE_GAP_AUDIT.md · L302, 346
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31–32, 34, 36, 38, 40, 42
- Full source crosswalk · trace/tickets.json → CC-38


---

# CC-39 · Compile an immutable scene plan for preview and export

CC-39  /  Engineering  /  Media engine  /  Lesson 03 · Use one picture and sound pipeline

## What this covers

Retire divergent webview and file-rendering decisions by using one evaluator for geometry, effects and typography.

## Intended outcome

Preview and exported files agree on composition, layer order and timing without editor guides or a watermark.

## Code-complete checklist

- [ ] Freeze source decisions, time maps, transforms, effect versions, audio envelopes and layout per revision.
- [ ] Resolve fonts and shape text consistently.
- [ ] Declare alpha conventions and convert primaries, range and transfer at boundaries.
- [ ] Apply protection and source-attached graphics before the shared screen transform.
- [ ] Composite independent camera, frame overlays and captions afterward.
- [ ] Exclude handles, selection, empty-state logo and all app marks.
- [ ] Require original media for final render.

## Acceptance and failure test

Compare a cropped, transparent multi-layer captioned scene at identical times in preview and render. Delete an original and verify export stops with a relink option even if a proxy exists.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-002 · Shared capability test

CPU and supported GPU output preserve effect and audio timing. Crashed or stalled worker leaves the Rust UI and project responsive.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-38

## Source references

- Requirements · CCP-002, CCP-028, CCP-B07
- Production · PROD-02, PROD-42
- Comparison · FCP-12
- content-creator-pro-engineering-guide.html#l03
- content-creator-pro-engineering-plan.md · L37, 48, 75, 286–287
- PRODUCT_SPEC.md · L31, 318, 320–327, 329, 627
- DESIGN_SPEC.md · L244
- FEATURE_GAP_AUDIT.md · L37, 57, 59, 210, 285, 302, 311, 328, 363
- content-creator-pro-production-gaps.md · L32, 34, 36, 38, 40, 42, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-39


---

# CC-40 · Synchronize transport, bounded playback and scrubbing

CC-40  /  Engineering  /  Playback  /  Lesson 03 · Use one picture and sound pipeline

## What this covers

Drive the native viewer from the shared media clock and reject stale seeks during rapid navigation.

## Intended outcome

Playback begins and ends at the selected range, showing the correct frame and matching sound on every qualified input format.

## Code-complete checklist

- [ ] Use the measured audio-device clock for playback and an explicit timeline clock for silent footage.
- [ ] Implement play, pause, mute, previous/next, scrubbing, fullscreen and current/total time.
- [ ] Separate viewer magnification and pan from video transforms.
- [ ] Flush superseded audio and frames on generation changes.
- [ ] Stop at the exclusive range end and update playhead immediately.
- [ ] Report buffering, missing or unsupported media without backward jumps.

## Acceptance and failure test

Scrub backward through a queued seek, switch to a silent clip and play a short selection. Verify no stale sound, out-of-order frame, leaked next-range content or dependence on UI animation timing.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-39

## Source references

- Requirements · CCP-002, CCP-019, CCP-028
- Production · PROD-02, PROD-21
- content-creator-pro-engineering-guide.html#l03
- content-creator-pro-engineering-plan.md · L287, 299, 323, 338
- FEATURE_GAP_AUDIT.md · L302, 319, 328
- content-creator-pro-production-gaps.md · L32, 34, 36, 38, 40, 42, 253, 255, 257, 259, 261, 263
- Full source crosswalk · trace/tickets.json → CC-40


---

# CC-41 · Build one role-aware mixer and stem contract

CC-41  /  Engineering  /  Audio engine  /  Lesson 03 · Use one picture and sound pipeline

## What this covers

Replace preview-only gain caps and export-only ducking with a common, delay-compensated audio graph.

## Intended outcome

The user hears the finished voice, system, music and effects mix in the editor and can export its stems.

## Code-complete checklist

- [ ] Convert streams into float project-rate buffers starting at 48 kHz.
- [ ] Route roles and subroles to named buses and declared channel layouts.
- [ ] Apply independent cleanup, gain above unity, mute, solo, pan, fades, ducking and final limiting in a fixed order.
- [ ] Use only selected narration to duck music by default.
- [ ] Compensate filter latency and preallocate realtime buffers.
- [ ] Export pre-master stems with metadata and a documented nonlinear master recombination policy.

## Acceptance and failure test

Test 150 percent gain, music, spoken words, a loud system tone and a finger snap. Only narration may duck music. Recombine stems and verify no doubled channels, clipping or silent route.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-38, CC-39

## Source references

- Requirements · CCP-002, CCP-020, CCP-040
- Production · PROD-02, PROD-28
- Comparison · FCP-05, FCP-17
- content-creator-pro-engineering-guide.html#l03
- content-creator-pro-engineering-plan.md · L48, 75, 283, 288, 299, 637
- PRODUCT_SPEC.md · L318, 320–327, 329, 372, 510, 576
- FEATURE_GAP_AUDIT.md · L203, 215, 302, 320, 340
- content-creator-pro-production-gaps.md · L32, 34, 36, 38, 40, 42, 330, 332, 334, 336, 338, 340
- Full source crosswalk · trace/tickets.json → CC-41


---

# CC-42 · Compare preview and export before and after encoding

CC-42  /  Qualification  /  Media QA  /  Lesson 03 · Use one picture and sound pipeline

## What this covers

Instrument the shared pipeline with pre-encode frame and PCM captures plus independent output decoding.

## Intended outcome

Regression reports distinguish compositor errors from codec delay or lossy compression.

## Code-complete checklist

- [ ] Match resolution, time, source policy and renderer settings for deterministic CPU comparisons.
- [ ] Assert identical hashes and PCM for identical CPU evaluation.
- [ ] Compare cue boundaries and mask coverage across backends.
- [ ] Measure geometry and level deltas against proposed one-pixel and 0.2 dB tone thresholds.
- [ ] Compensate codec delay when validating decoded files.
- [ ] Record glyph edges, contrast, lip sync, peaks and fades.

## Acceptance and failure test

Run the nine-second acceptance fixture and a captioned PiP mix, then inject a one-frame cue error, clipped samples and exposed mask pixel. Each fault must fail its comparison.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-39, CC-40, CC-41

## Source references

- Requirements · CCP-002, CCP-028, CCP-037, CCP-040
- Production · PROD-02, PROD-28, PROD-38
- Comparison · FCP-16
- content-creator-pro-engineering-guide.html#l03
- content-creator-pro-engineering-plan.md · L58, 75, 252, 291–293
- PRODUCT_SPEC.md · L318, 320–327, 329, 439, 451, 627
- DESIGN_SPEC.md · L244
- FEATURE_GAP_AUDIT.md · L57, 59, 214, 285, 302, 328, 337, 340
- content-creator-pro-production-gaps.md · L32, 34, 36, 38, 40, 42, 330, 332, 334, 336, 338, 340, 446, 448, 450, 452, 454, 456
- Full source crosswalk · trace/tickets.json → CC-42


---

# CC-43 · Generate time-indexed proxies and optimized media

CC-43  /  Engineering  /  Media engine  /  Lesson 03 · Use one picture and sound pipeline

## What this covers

Create background, seek-friendly derivatives while retaining original source PTS and identity for accurate edits.

## Intended outcome

Changing preview quality preserves the current source moment and export always uses originals.

## Code-complete checklist

- [ ] Key each proxy by digest, stream, orientation, time base, color and preset.
- [ ] Build in cancellable chunks and publish verified ranges.
- [ ] Map each proxy frame to its original presentation timestamp and duplicate occurrence.
- [ ] Allow original and proxy switching with a stable playhead.
- [ ] Regenerate invalid or missing derivatives without touching originals.
- [ ] Disallow proxy substitution at final delivery.
- [ ] Select a proxy preset from measured source cost, display needs, storage and decoder availability. Explain overrides and retain a manual choice.

## Acceptance and failure test

Switch repeatedly on a variable-rate capture with duplicate images and rotation. Delete the proxy cache and regenerate offline. Remove the original and verify final render requests relinking.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-34, CC-39

## Source references

- Requirements · CCP-002, CCP-029, CCP-051
- Production · PROD-02, PROD-03
- Comparison · FCP-07
- content-creator-pro-engineering-guide.html#l03
- content-creator-pro-engineering-plan.md · L287, 295–297, 300
- PRODUCT_SPEC.md · L195, 350, 352–359
- FEATURE_GAP_AUDIT.md · L205, 302, 329, 351
- content-creator-pro-production-gaps.md · L32, 34, 36, 38, 40, 42–43, 45, 47, 49, 51, 53
- Full source crosswalk · trace/tickets.json → CC-43


---

# CC-44 · Virtualize visible lanes, thumbnails and waveform tiles

CC-44  /  Engineering  /  Desktop performance  /  Lesson 03 · Use one picture and sound pipeline

## What this covers

Replace rebuilding all timeline nodes with interval queries and incremental analysis pages.

## Intended outcome

Long projects scroll and zoom while thumbnail and waveform analysis progresses in the background.

## Code-complete checklist

- [ ] Index lanes by sequence interval and query viewport plus overscan.
- [ ] Build multiresolution min/max audio tiles and sparse video thumbnail pages.
- [ ] Prioritize currently visible pages and coalesce duplicate requests.
- [ ] Invalidate only affected spans after each command.
- [ ] Reject stale tiles by content identity and generation.
- [ ] Release offscreen nodes and unused players.

## Acceptance and failure test

Scroll a 1000-object timeline while moving one clip, then close the source during analysis. Check visible tiles, affected-span rebuilds and release of obsolete player handles.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-33, CC-38

## Source references

- Requirements · CCP-029, CCP-051
- Production · PROD-03
- content-creator-pro-engineering-guide.html#l03
- content-creator-pro-engineering-plan.md · L298–300
- PRODUCT_SPEC.md · L350, 352–359
- DESIGN_SPEC.md · L98, 242
- FEATURE_GAP_AUDIT.md · L329, 351
- content-creator-pro-production-gaps.md · L43, 45, 47, 49, 51, 53
- Full source crosswalk · trace/tickets.json → CC-44


---

# CC-45 · Budget workers, frame pools and cache bytes without quotas

CC-45  /  Engineering  /  Runtime performance  /  Lesson 03 · Use one picture and sound pipeline

## What this covers

Coordinate realtime and background workloads so growing projects do not exhaust RAM, VRAM or scratch storage.

## Intended outcome

Capture and playback remain responsive while lower-priority jobs wait safely under resource pressure.

## Code-complete checklist

- [ ] Use a measured byte-based LRU with GPU surface and alignment costs.
- [ ] Start with two or three preview frames and protect in-flight buffers.
- [ ] Prioritize recording and playback, visible tiles, then background work.
- [ ] Bound active threads, memory, GPU reservations and scratch usage while retaining queued work.
- [ ] Keep realtime callbacks free of allocation, I/O and blocking locks.
- [ ] Coalesce scrub work but preserve all required export frames.
- [ ] Report pressure and recover after resources return.

## Acceptance and failure test

Simulate low RAM, a busy GPU and low disk while exporting and scrubbing. Verify backpressure, no silently dropped export frames, no lost queued jobs and normal recovery.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-051 · Shared capability test

Exceed starter presets and exercise large disk-backed projects without count, duration or license gates. Exhausted resources produce clear recoverable failures while preserving sources, edits and queued work.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-34, CC-38, CC-41

## Source references

- Requirements · CCP-016, CCP-029, CCP-051
- Production · PROD-03, PROD-04, PROD-34
- content-creator-pro-engineering-guide.html#l03
- content-creator-pro-engineering-plan.md · L289, 298–300
- PRODUCT_SPEC.md · L35, 37, 39, 41, 43, 350, 352–359
- DESIGN_SPEC.md · L242
- FEATURE_GAP_AUDIT.md · L316, 329, 351
- content-creator-pro-production-gaps.md · L43, 45, 47, 49, 51, 53–54, 56, 58, 60, 62, 64, 399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-45


---

# CC-46 · Measure long-project behavior and offline cache recovery

CC-46  /  Qualification  /  Performance QA  /  Lesson 03 · Use one picture and sound pipeline

## What this covers

Turn the reference scale scenario into a repeatable instrumented workload across desktop and software paths.

## Intended outcome

A release report quantifies cold and warm behavior at and above the stated fixture scale.

## Code-complete checklist

- [ ] Create a 30-minute recording with 1000 clip and effect objects and a larger run.
- [ ] Run concurrent navigation, transcription, proxy analysis and delivery.
- [ ] Record peak and steady RSS, GPU memory, disk growth, hit rate, latency and underruns.
- [ ] Measure time to the first correct frame separately for cold and cached seeks.
- [ ] Purge rebuildable caches and regenerate offline.
- [ ] Check that no fixed object-count gate blocks growth.

## Acceptance and failure test

Repeat workloads with and without caches on named hardware. Capture budget misses, corrupted tile recovery and resource trends rather than passing an unmeasured run.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## Prerequisites

CC-40, CC-43, CC-44, CC-45

## Source references

- Requirements · CCP-029, CCP-047, CCP-051
- Production · PROD-01, PROD-03
- content-creator-pro-engineering-guide.html#l03
- content-creator-pro-engineering-plan.md · L298–300, 331–341
- PRODUCT_SPEC.md · L35, 37, 39, 41, 43, 331, 333, 335, 337–346, 348, 350, 352–359, 476
- DESIGN_SPEC.md · L272
- FEATURE_GAP_AUDIT.md · L259, 261, 263, 329, 347, 351
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31, 43, 45, 47, 49, 51, 53
- Full source crosswalk · trace/tickets.json → CC-46


---

# CC-47 · Qualify the native Rust UI on every platform

CC-47  /  Engineering  /  Rust desktop  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

A native window and real media surface must replace the current Tauri webview while preserving the editor interaction model.

## Intended outcome

Desktop users launch and edit without a browser runtime on Linux, Windows and both Mac architectures.

## Code-complete checklist

- [ ] Pin and evaluate a released Iced version with wgpu and tiny-skia.
- [ ] Mount a live media surface and virtual timeline.
- [ ] Exercise native file drop, keyboard navigation, IME input and accessibility semantics.
- [ ] Test an AccessKit bridge if needed and compare alternatives against the same contract if qualification fails.
- [ ] Keep Rust in charge of application state and worker supervision.
- [ ] Record toolkit decision and remove browser runtime from the production window.

## Acceptance and failure test

Launch the installed native shell without web dependencies and force software drawing. Reject the toolkit if input or assistive controls stop working.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-046 · Shared capability test

Installers launch the Rust UI without a web shell. Editing commands cross typed worker boundaries and cannot corrupt shared project state.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-08

## Source references

- Requirements · CCP-046, CCP-050
- Production · PROD-01, PROD-05
- content-creator-pro-engineering-guide.html#l04
- content-creator-pro-engineering-plan.md · L302, 304–310
- PRODUCT_SPEC.md · L11, 13, 15, 17, 19, 279, 281, 283, 285, 287, 367, 450, 663–665
- DESIGN_SPEC.md · L1, 3, 5, 7, 9, 11, 13, 15, 238, 240
- FEATURE_GAP_AUDIT.md · L39, 41, 43, 285, 346, 350
- README.md · L21
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31, 65, 67, 69, 71, 73, 75
- Full source crosswalk · trace/tickets.json → CC-47


---

# CC-48 · Implement the Nexyra visual tokens and type system

CC-48  /  Engineering  /  Design systems  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

A shared Rust theme keeps the supplied workspace recognizable across drawing backends.

## Intended outcome

Controls, text and timeline items retain their identity across scale and theme changes.

## Code-complete checklist

- [ ] Apply shell #071521, panel #0c2030, outline #244761 and text #e7f0f8 with #9bb0c3 secondary.
- [ ] Define the blue primary gradient, aqua focus, violet graphics, coral audio and gold cue badges with textual distinctions.
- [ ] Use the 4 px spacing grid, 29 px shell, 17 px panels, 23–27 px viewer and 6–9 px cards.
- [ ] Implement the dark rim, fine inner borders, pill controls and separate 2 px focus ring.
- [ ] Qualify licensed fonts or metric-compatible fallbacks with tabular time numerals and readable scale.
- [ ] Preserve 44 px touch targets and 12 px trim hit zones.

## Acceptance and failure test

Review fixed-size theme snapshots on GPU and software renderers. Substitute an unavailable font and ensure no labels disappear or lose contrast.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-47

## Source references

- Requirements · CCP-030, CCP-047, CCP-050
- Production · PROD-01, PROD-05
- content-creator-pro-engineering-guide.html#l04
- content-creator-pro-engineering-plan.md · L312–317
- PRODUCT_SPEC.md · L45, 47, 49, 51–64, 66, 644
- DESIGN_SPEC.md · L17, 19, 21, 23, 25, 27, 29, 41, 43, 45–52, 54, 56–65, 67, 69, 71, 73
- FEATURE_GAP_AUDIT.md · L330, 347, 350
- README.md · L16
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31, 65, 67, 69, 71, 73, 75
- Full source crosswalk · trace/tickets.json → CC-48


---

# CC-49 · Build the reference workspace and adaptive layouts

CC-49  /  Engineering  /  Rust desktop  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

The viewer, tools and timeline must retain the source proportions when resized or moved between monitors.

## Intended outcome

Users can resize the workspace, reopen their layout and recover panels after disconnecting a screen.

## Code-complete checklist

- [ ] At 1440×900 lay out 52/188/836/244 px columns with 14 px gaps, 16 px margins and 284 px timeline.
- [ ] At 1920×1080 lay out 60/230/1206/290 px columns with 16 px gaps, 20 px margins and 365 px timeline.
- [ ] Match header, workspace, status and inset heights in the design spec.
- [ ] Support a movable divider and virtual scrolling.
- [ ] Adapt the 1024 px layout and provide drawers for short windows and 200% scale.
- [ ] Save custom workspace positions independently of project content and recover inaccessible windows.

## Acceptance and failure test

Resize during a selection and unplug the secondary monitor. Verify reachable scope, viewer and timeline with unchanged selection, object coordinates and undo history.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-48

## Source references

- Requirements · CCP-030, CCP-046, CCP-050
- Production · PROD-01, PROD-05
- content-creator-pro-engineering-guide.html#l04
- content-creator-pro-engineering-plan.md · L312–317, 323–324
- PRODUCT_SPEC.md · L11, 13, 15, 17, 19, 68, 70, 72, 74–82, 84
- DESIGN_SPEC.md · L1, 3, 5, 7, 9, 11, 13, 15, 31, 33, 35, 37, 39, 75, 77, 79–80, 104, 106, 108, 110, 112, 114, 263
- FEATURE_GAP_AUDIT.md · L330, 346, 350
- README.md · L16
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31, 65, 67, 69, 71, 73, 75
- Full source crosswalk · trace/tickets.json → CC-49


---

# CC-50 · Restore the brand-only viewer and safe New Video flow

CC-50  /  Engineering  /  Rust desktop  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

Opening or clearing a project must never fabricate footage or discard unsaved changes silently.

## Intended outcome

An empty project displays the approved Nexyra logo, clean timeline and usable Record and Import actions.

## Code-complete checklist

- [ ] Show the approved logo outside the composition only when no video is loaded.
- [ ] Remove sample artwork, dummy clips and simulated camera frames.
- [ ] Bind File actions for New Video, Open, Save and Import.
- [ ] Prompt Save, Discard or Cancel before abandoning dirty edits.
- [ ] Stage replacements until import or required save succeeds.
- [ ] Reset playback, selection and transient project state only after success.

## Acceptance and failure test

Test fresh launch, dirty New Video, cancelled picker, save failure and invalid import. Confirm the previous project survives failures and a real export contains no automatic branding.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-33, CC-49

## Source references

- Requirements · CCP-001, CCP-050, CCP-B07
- Production · PROD-01, PROD-07
- content-creator-pro-engineering-guide.html#l04
- content-creator-pro-engineering-plan.md · L10–21, 319–321
- PRODUCT_SPEC.md · L31, 68, 70, 72, 74–82, 84, 478, 690, 692
- DESIGN_SPEC.md · L1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31, 33, 35, 37, 39, 198, 278, 280, 282, 284
- FEATURE_GAP_AUDIT.md · L37, 39, 41, 43, 301, 311, 350, 362
- README.md · L18–19
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31, 90, 92, 94, 96, 98, 100, 537
- Full source crosswalk · trace/tickets.json → CC-50


---

# CC-51 · Wire header, rail and searchable two-column assets

CC-51  /  Engineering  /  Rust desktop  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

Existing reference slots must launch real editing actions rather than unrelated dashboards.

## Intended outcome

Users reach project commands and browse local assets without leaving the workspace.

## Code-complete checklist

- [ ] Wire identity, project chooser, save state, Select, Pan, Undo, Redo, Record and Export in the header.
- [ ] Implement Media, Text, Captions, Focus, Background, Video, Audio and Clean up in the narrow rail.
- [ ] Provide accessible tooltips, selected states and optional label expansion.
- [ ] Search Project and Library separately and show thumbnail titles and durations.
- [ ] Bind context buttons including Add graphic, Add sound, Import and Record.
- [ ] Distinguish importing, ready, missing and unsupported assets and offer Relink.

## Acceptance and failure test

Search identically named project and library assets. Remove a source and confirm the edit survives with Relink instead of a false ready state.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-49, CC-50

## Source references

- Requirements · CCP-029, CCP-032, CCP-050
- Production · PROD-01, PROD-04, PROD-35
- content-creator-pro-engineering-guide.html#l04
- content-creator-pro-engineering-plan.md · L317, 321–323
- PRODUCT_SPEC.md · L68, 70, 72, 74–82, 84
- DESIGN_SPEC.md · L81–89, 102, 196
- FEATURE_GAP_AUDIT.md · L329, 332, 350
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31, 54, 56, 58, 60, 62, 64, 413, 415, 417, 419, 421, 423
- Full source crosswalk · trace/tickets.json → CC-51


---

# CC-52 · Connect playback transport and inspection-only navigation

CC-52  /  Engineering  /  Playback UI  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

Viewport controls need to inspect the edited picture without adding camera effects or drifting into neighboring footage.

## Intended outcome

The presenter can check a moment at high magnification without changing the exported composition.

## Code-complete checklist

- [ ] Implement play/pause, elapsed/total time, mute, previous/next, scrub and fullscreen.
- [ ] Play bounded selections with a visible endpoint.
- [ ] Apply the hand tool and viewer zoom capsule only to the inspection transform.
- [ ] Distinguish paused, playing, buffering, missing source and target-picking states.
- [ ] Ignore obsolete seek frames and maintain monotonic playhead progress during buffering.
- [ ] Show microphone and camera status only in relevant contexts.

## Acceptance and failure test

Scrub rapidly and zoom the viewer while paused. Verify no project mutation or exported zoom, then disconnect media and confirm missing-source feedback and no stale playback.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-40, CC-49

## Source references

- Requirements · CCP-002, CCP-050
- Production · PROD-01, PROD-02
- content-creator-pro-engineering-guide.html#l04
- content-creator-pro-engineering-plan.md · L287, 323
- PRODUCT_SPEC.md · L68, 70, 72, 74–82, 84
- DESIGN_SPEC.md · L90–91, 198
- FEATURE_GAP_AUDIT.md · L302, 350
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31–32, 34, 36, 38, 40, 42
- Full source crosswalk · trace/tickets.json → CC-52


---

# CC-53 · Implement the timeline chooser and nested inspector

CC-53  /  Engineering  /  Rust desktop  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

A contextual chooser replaces the older always-visible action strip and retains the reference Tools and Export inspector.

## Intended outcome

A user can invoke an edit, inspect options and close the panel without losing work.

## Code-complete checklist

- [ ] Open the chooser on a timeline click with Focus here, Add impact, Add music, Captions, Clean up and More.
- [ ] Show Pan across, Picture in picture, Insert clip, Add graphic, pointer and advanced actions in context.
- [ ] Display This moment, This clip, At playhead or Whole video with affected time and explicit duration.
- [ ] Never expand an empty selection to the full project automatically.
- [ ] Reuse Tools and Export with Add Elements, Position, Aspect, Background and Stroke controls.
- [ ] Keep Back, Close and Escape local to the current panel and preserve committed changes.
- [ ] Show mixed values for multi-selection.

## Acceptance and failure test

Select 18–25 s and open and close nested panels by mouse and keyboard. Confirm the duration stays seven seconds and an empty range cannot trigger a global edit.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-51, CC-52

## Source references

- Requirements · CCP-019, CCP-050
- Production · PROD-05, PROD-21, PROD-30
- content-creator-pro-engineering-guide.html#l04
- content-creator-pro-engineering-plan.md · L319–324, 387
- PRODUCT_SPEC.md · L11, 13, 15, 17, 19, 68, 70, 72, 74–82, 84, 86, 88, 90, 113, 115, 117, 119, 121, 123, 125, 127, 129–142, 144
- DESIGN_SPEC.md · L92–93, 100, 115, 117, 119, 121–122, 278, 280, 282, 284
- FEATURE_GAP_AUDIT.md · L319, 350, 362
- README.md · L17
- content-creator-pro-production-gaps.md · L65, 67, 69, 71, 73, 75, 253, 255, 257, 259, 261, 263, 352, 354, 356, 358, 360, 362
- Full source crosswalk · trace/tickets.json → CC-53


---

# CC-54 · Surface asynchronous jobs and recoverable UI errors

CC-54  /  Engineering  /  Rust desktop  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

Long jobs and missing prerequisites must remain visible without blocking editing or misreporting success.

## Intended outcome

Users can inspect, cancel and recover work while editing elsewhere.

## Code-complete checklist

- [ ] Model idle, hover, pressed, focus, selected, busy and unavailable control states.
- [ ] Explain unavailable actions and preserve readable labels during work.
- [ ] Show a compact tray for capture finalization, proxy, transcription and export jobs with progress and cancellation.
- [ ] Bind each result to the originating project and revision.
- [ ] Keep save errors persistent with retry and recovery while successful saves remain quiet.
- [ ] Mark pending suggestions with dashed boundaries and selected, locked or muted tracks with non-color indicators.

## Acceptance and failure test

Cancel an in-progress export and open another project while analysis finishes. Ensure no stale result or false completion enters the new project.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-34, CC-49

## Source references

- Requirements · CCP-029, CCP-045, CCP-050
- Production · PROD-01, PROD-04, PROD-44
- content-creator-pro-engineering-guide.html#l04
- content-creator-pro-engineering-plan.md · L317, 321–324, 458–462
- DESIGN_SPEC.md · L192, 194, 198, 200
- FEATURE_GAP_AUDIT.md · L329, 345, 350
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31, 54, 56, 58, 60, 62, 64, 512, 514, 516, 518, 520, 522
- Full source crosswalk · trace/tickets.json → CC-54


---

# CC-55 · Centralize commands and editable keyboard shortcuts

CC-55  /  Engineering  /  Input engineering  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

Mouse, keyboard, menus and assistive actions must use the same command validation and undo code.

## Intended outcome

Users can finish the workflow by keyboard and customize application shortcuts.

## Code-complete checklist

- [ ] Assign stable command IDs and shared enabled states to menu, chooser, keyboard and accessibility routes.
- [ ] Implement complete edit and transport key bindings with context-aware text entry.
- [ ] Rebind, persist, restore defaults and show conflicts.
- [ ] Check system-reserved keys and display the granted recording shortcut or an alternative.
- [ ] Route keyboard range entry, numeric positioning and nudges through the same operations as dragging.

## Acceptance and failure test

Rebind Split and Ctrl+Alt+Z, restart and verify the bindings. Refuse conflicting or OS-denied bindings without losing a working route or intercepting IME input.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-53

## Source references

- Requirements · CCP-014, CCP-019, CCP-030
- Production · PROD-05, PROD-10, PROD-21
- Comparison · FCP-21
- content-creator-pro-engineering-guide.html#l04
- content-creator-pro-engineering-plan.md · L324, 359, 374, 387
- PRODUCT_SPEC.md · L513, 580
- FEATURE_GAP_AUDIT.md · L219, 275, 277, 314, 319, 330
- content-creator-pro-production-gaps.md · L65, 67, 69, 71, 73, 75, 123, 125, 127, 129, 131, 133, 253, 255, 257, 259, 261, 263
- Full source crosswalk · trace/tickets.json → CC-55


---

# CC-56 · Expose semantic navigation and assistive editing

CC-56  /  Engineering  /  Accessibility  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

Custom-drawn Rust controls need explicit accessible roles, state changes and usable alternatives to precision dragging.

## Intended outcome

A keyboard or screen-reader user can record, edit and export independently.

## Code-complete checklist

- [ ] Publish names, values, roles and states for the canvas, timeline objects, dialogs and virtual rows.
- [ ] Keep traversal order, panel focus return and visible focus deterministic.
- [ ] Announce scope, tracking errors, recording state and job outcomes without continuous playback chatter.
- [ ] Support high contrast, enlarged controls and non-color feedback.
- [ ] Provide keyboard alternatives for targeting, moving, resizing and recording.
- [ ] Document actual NVDA, VoiceOver and Orca tests with users.

## Acceptance and failure test

Complete the same edit in each reader at 200% scale. Close a drawer after an error and verify focus returns to an available control without a keyboard trap.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-030 · Shared capability test

Complete core editing without precise dragging. Non-color labels work. Supported locales have no missing primary controls.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-49, CC-54, CC-55

## Source references

- Requirements · CCP-019, CCP-030, CCP-050
- Production · PROD-05, PROD-21
- Comparison · FCP-21
- content-creator-pro-engineering-guide.html#l04
- content-creator-pro-engineering-plan.md · L310, 317, 324, 625
- PRODUCT_SPEC.md · L631, 636–637
- DESIGN_SPEC.md · L102, 192, 194, 271
- FEATURE_GAP_AUDIT.md · L219, 275, 277, 291, 319, 330, 350
- content-creator-pro-production-gaps.md · L65, 67, 69, 71, 73, 75, 253, 255, 257, 259, 261, 263
- Full source crosswalk · trace/tickets.json → CC-56


---

# CC-57 · Externalize and qualify multilingual UI catalogs

CC-57  /  Engineering  /  Localization  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

The user interface needs complete language coverage independent of speech or caption language.

## Intended outcome

Changing UI language updates every visible and accessible label without rewriting project words.

## Code-complete checklist

- [ ] Extract messages, plurals, tooltips, diagnostics and accessible strings with English fallback.
- [ ] Supply en, de, es, fr, it, ja, nl, pt-BR, tr, sv, is, et, lt and sk.
- [ ] Provide de-CH, fr-CH and it-CH locale variants.
- [ ] Handle local numerals, date formats, keyboard layouts and Unicode input while preserving canonical timing.
- [ ] Run pseudo-localization, missing-key checks and native review in narrow layouts.
- [ ] Persist UI language independently of spoken and subtitle choices.

## Acceptance and failure test

Use Japanese IME and switch to German Swiss formatting with Portuguese captions. Simulate a missing translation and confirm fallback text and valid timing.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-48, CC-55

## Source references

- Requirements · CCP-030, CCP-B02
- Production · PROD-05, PROD-17
- content-creator-pro-engineering-guide.html#l04
- content-creator-pro-engineering-plan.md · L310, 324–325
- PRODUCT_SPEC.md · L26, 555, 631, 633–635
- FEATURE_GAP_AUDIT.md · L32, 275, 277, 306, 330
- content-creator-pro-production-gaps.md · L65, 67, 69, 71, 73, 75, 206, 208, 210, 212, 214, 216
- Full source crosswalk · trace/tickets.json → CC-57


---

# CC-58 · Implement interruptible liquid transitions in Rust

CC-58  /  Engineering  /  UI motion  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

Elastic decoration must not change edit times, hit targets or video playback.

## Intended outcome

Buttons, pills, panels and focus changes settle smoothly and react immediately to interruption.

## Code-complete checklist

- [ ] Track position and velocity using elapsed-time damped springs with bounded transforms and long-frame subdivision.
- [ ] Redirect interrupted transitions from current motion and stop redraws after settling.
- [ ] Start tuning near 0.98 scale and 100 ms press, 160–220 ms selection, 200 ms drawers, 220 ms cards and 140–220 ms undo.
- [ ] Keep labels crisp, stable hit regions and direct manipulation of playhead, sliders, boundaries and focus handles.
- [ ] Avoid full-window blur and idle animation loops.
- [ ] Honor reduced motion and simplify decoration on software drawing without changing exported effects.

## Acceptance and failure test

Rapidly reverse a panel transition during a precise trim. Validate no overshoot of edit coordinates, no idle redraw loop and identical rendered video with reduced motion enabled.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-047 · Shared capability test

Proposed reference target: p95 UI frame time at most 16.7 ms and input acknowledgment at most 50 ms during export. Reduced motion removes nonessential movement.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-48, CC-49

## Source references

- Requirements · CCP-030, CCP-046, CCP-047
- Production · PROD-01, PROD-05
- content-creator-pro-engineering-guide.html#l04
- content-creator-pro-engineering-plan.md · L327–329
- PRODUCT_SPEC.md · L92, 94, 96, 98–105, 107, 109, 111, 433
- DESIGN_SPEC.md · L212, 214, 216, 218
- FEATURE_GAP_AUDIT.md · L259, 261, 263, 330, 346–347
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31, 65, 67, 69, 71, 73, 75
- Full source crosswalk · trace/tickets.json → CC-58


---

# CC-59 · Measure native frame pacing and editing latency

CC-59  /  Qualification  /  Performance engineering  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

A responsive interface requires traceable measurements on real hosts during media activity.

## Intended outcome

The team can diagnose slow input, stale scrubbing, stalls and audio starvation by host and backend.

## Code-complete checklist

- [ ] Trace input, update, queue, submit, actual present and first correct decoded frame separately.
- [ ] Validate presentation with platform traces or high-speed capture.
- [ ] Collect cold and warm release runs, three sessions per machine and at least 1,000 interactions for each p99 report.
- [ ] Check proposed SSD startup ≤2 s cold and ≤1 s warm, input p95 ≤50 ms, update p95 ≤2 ms and common edit feedback ≤50 ms.
- [ ] Check 60 Hz p95 ≤16.7 ms and p99 ≤33.3 ms plus optional 120 Hz target 8.3 ms.
- [ ] Measure correct cached and uncached scrub targets of 100 and 300 ms and stalls over 100 ms.
- [ ] Publish raw traces, dropped frames and audio underruns per CPU and accelerated host.

## Acceptance and failure test

Drag, scrub and animate during simultaneous export and speech work. Repeat with software drawing and projects exceeding the 1,000-object benchmark. Leave failed budgets visibly open.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## Prerequisites

CC-44, CC-52, CC-54, CC-58

## Source references

- Requirements · CCP-046, CCP-047, CCP-051
- Production · PROD-01, PROD-03
- content-creator-pro-engineering-guide.html#l04
- content-creator-pro-engineering-plan.md · L298–300, 331–341
- PRODUCT_SPEC.md · L92, 94, 96, 98–105, 107, 109, 111, 331, 333, 335, 337–346, 348, 433, 492
- DESIGN_SPEC.md · L212, 214, 216, 218
- FEATURE_GAP_AUDIT.md · L259, 261, 263, 291, 346–347, 351
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31, 43, 45, 47, 49, 51, 53
- Full source crosswalk · trace/tickets.json → CC-59


---

# CC-60 · Create deterministic upright visual regression checks

CC-60  /  Qualification  /  Visual QA  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

Tilted screenshots require aligned reference regions and explicit comparison conditions.

## Intended outcome

A new native build can be compared consistently at both approved desktop sizes.

## Code-complete checklist

- [ ] Capture 1440×900 and 1920×1080 with fixed scale, Tools tab, settled motion, no hover and deterministic playhead.
- [ ] Exercise both logo-only and explicitly loaded owned test footage.
- [ ] Compare header, rail, asset cards, viewer rim, inspector, timeline, gradients and borders separately.
- [ ] Record deviations and approve upright baselines before applying proposed 2 logical px edge tolerance.
- [ ] Repeat at 1024 px, compact drawers, 200% scaling and forced software rendering.

## Acceptance and failure test

Shift a major panel beyond the proposed tolerance and confirm the review reports it. Exclude surrounding chat chrome and never substitute sample art into the default viewer.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-050 · Shared capability test

Compare native screens with approved design screenshots at the same size: panel bounds, typography, density, borders and timeline geometry match. Every automation displays its scope and never silently changes the whole project.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-49, CC-50, CC-51, CC-53, CC-58

## Source references

- Requirements · CCP-047, CCP-050
- Production · PROD-01, PROD-05
- content-creator-pro-engineering-guide.html#l04
- content-creator-pro-engineering-plan.md · L312–317, 329–341
- PRODUCT_SPEC.md · L450, 477, 690, 692
- DESIGN_SPEC.md · L17, 19, 21, 23, 25, 27, 29, 31, 33, 35, 37, 39, 104, 106, 108, 110, 112, 114, 258, 260–263, 278, 280, 282, 284
- FEATURE_GAP_AUDIT.md · L347, 350
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31, 65, 67, 69, 71, 73, 75
- Full source crosswalk · trace/tickets.json → CC-60


---

# CC-61 · Teach first-time users one reversible edit

CC-61  /  Engineering  /  Product UX  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

Novices need contextual help without a mandatory tutorial or front-loaded device jargon.

## Intended outcome

A beginner can select a range, apply an effect, preview it and undo it unaided.

## Code-complete checklist

- [ ] Offer Record a demo and Import a video plus a deliberately selected sample only, never implicit media.
- [ ] Explain select a moment, choose a contextual action and Preview selection.
- [ ] After the first successful edit point out Undo once without obscuring the timeline or stealing keyboard focus.
- [ ] Use editing vocabulary and move model or codec details into contextual setup.
- [ ] Observe novice tasks for sidebar focus, name protection, false-start removal, quiet snap, PiP positioning and vertical export with transcript.
- [ ] Record completion, time to first correct file, wrong scope and recovery using keyboard and reduced motion too.
- [ ] Use the actual Nexyra asset on cold start and File → New.
- [ ] Open a separate example only after Try the sample.
- [ ] Wait until a destination choice affects the edit before offering LinkedIn or YouTube defaults.
- [ ] Keep the onboarding dismissal in user preferences across sessions and use an explicit help command to replay it.
- [ ] Explain model size and purpose before any optional download. Let a user decline and complete manual edits.
- [ ] Preserve the prior document if sample import is cancelled.

## Acceptance and failure test

Dismiss guidance and restart, then run an uncoached task session. A failed task remains a documented issue even when the underlying command ran successfully. Test a fresh profile. Skip guidance, choose an example explicitly, return to New and restart. Assert empty tracks and no automatic webcam or sample opening.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-04, CC-50, CC-53, CC-56, CC-58

## Source references

- Requirements · CCP-019, CCP-030, CCP-050
- Production · PROD-01, PROD-05, PROD-21, PROD-30
- content-creator-pro-engineering-guide.html#l04
- content-creator-pro-engineering-plan.md · L319–325, 623–625
- DESIGN_SPEC.md · L250, 252, 254, 256
- FEATURE_GAP_AUDIT.md · L319, 330, 350
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31, 65, 67, 69, 71, 73, 75, 253, 255, 257, 259, 261, 263, 352, 354, 356, 358, 360, 362
- Full source crosswalk · trace/tickets.json → CC-61


---

# CC-62 · Support searchable commands and workspace layouts

CC-62  /  Engineering  /  UX engineering  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

The default panel proportions must survive changes to advanced and multi-display layouts.

## Intended outcome

A novice can restore the reference workspace from any custom view without altering the edit.

## Code-complete checklist

- [ ] Keep Simple as the reference layout.
- [ ] Expose Detailed with nested tools and searchable editing labels.
- [ ] Save layout and secondary viewer per display profile.
- [ ] Rehome windows when unplugged.
- [ ] Reset workspace independently of project data.

## Acceptance and failure test

Detach a secondary display while editing a nested inspector and restore Simple. Verify selection, undo state and primary commands remain reachable at 200% scale.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-04, CC-55

## Source references

- Requirements · CCP-030, CCP-050
- Production · PROD-05
- Comparison · FCP-21
- content-creator-pro-engineering-guide.html#l04
- content-creator-pro-engineering-plan.md · L308–325
- FEATURE_GAP_AUDIT.md · L219, 330, 350
- content-creator-pro-production-gaps.md · L65, 67, 69, 71, 73, 75
- Full source crosswalk · trace/tickets.json → CC-62


---

# CC-63 · Create the native recorder state machine

CC-63  /  Engineering  /  Capture platform  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Define a shared creator-capture service that coordinates asynchronous device ownership and permission prompts.

## Intended outcome

Each platform exposes predictable recording, cancellation, interruption and recovery behavior.

## Code-complete checklist

- [ ] Give adapters typed enumerate, request, preflight, start, pause, resume and stop methods.
- [ ] Transition through Idle, Selecting, Checking, Countdown, Recording, Paused, Finalizing and Ready.
- [ ] Represent denied, interrupted and recoverable failure states.
- [ ] Guard transitions against duplicate requests and stale asynchronous callbacks.
- [ ] Release devices and picker resources on every exit.
- [ ] Retain existing command and error regression tests.

## Acceptance and failure test

Cancel at selection, deny permission, issue Stop twice and trigger an interruption during finalization. Verify no leaked streams or false Ready outcome.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-012 · Shared capability test

Record display and window on supported Windows, Linux X11/Wayland and macOS systems. Report dropped frames.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-04, CC-26

## Source references

- Requirements · CCP-012, CCP-014
- Production · PROD-08, PROD-10
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L46, 64, 343, 345–351
- PRODUCT_SPEC.md · L384, 386, 388–389, 500, 502, 504, 506
- FEATURE_GAP_AUDIT.md · L61, 63, 312, 314, 364
- content-creator-pro-production-gaps.md · L101, 103, 105, 107, 109, 111, 123, 125, 127, 129, 131, 133
- Full source crosswalk · trace/tickets.json → CC-63


---

# CC-64 · Preflight the selected sources and recording destination

CC-64  /  Engineering  /  Capture UX  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Replace device availability flags with live sample validation, clear consent and a short demonstration checklist.

## Intended outcome

A presenter knows what will be recorded, whether inputs work and how much storage is available before starting.

## Code-complete checklist

- [ ] Offer screen only, screen with voice and screen with voice and camera, with independent mic and system toggles.
- [ ] Keep webcam off by default and request only enabled devices.
- [ ] Check real frames, audio counts and meters with separate mic and output audition.
- [ ] Distinguish silence from a missing sample stream.
- [ ] Verify writable destination, free bytes, expected rate and finalization reserve.
- [ ] Expose frame size, 30 and 60 fps and other sustainable source settings.
- [ ] Provide optional script notes and reminders about demo data, notifications and chosen window.

## Acceptance and failure test

Test camera off with zero capture opens, a silent but delivering mic, missing loopback, blocked camera and unwritable volume. Verify accurate readiness and explicit recovery choices.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-63

## Source references

- Requirements · CCP-012, CCP-013, CCP-015, CCP-048
- Production · PROD-08, PROD-09, PROD-11, PROD-12
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L353, 374–377
- PRODUCT_SPEC.md · L384, 386, 388–389, 479, 500, 502, 504, 508, 515
- DESIGN_SPEC.md · L202, 204, 206, 208, 210
- FEATURE_GAP_AUDIT.md · L69, 71, 73–77, 79, 312–313, 315, 348
- content-creator-pro-production-gaps.md · L101, 103, 105, 107, 109, 111–112, 114, 116, 118, 120, 122, 134, 136, 138, 140, 142, 144–145, 147, 149, 151, 153, 155
- Full source crosswalk · trace/tickets.json → CC-64


---

# CC-65 · Persist independent stream packets and geometry events

CC-65  /  Engineering  /  Capture platform  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Define a common take manifest and typed packets so native backends can change geometry or recover devices without losing media identity.

## Intended outcome

Each camera, screen, mic, system and pointer source can be edited independently with its timing and capture context intact.

## Code-complete checklist

- [ ] Tag packets with take, stream and clock IDs, timestamp units, PTS, duration, sequence and discontinuity.
- [ ] Own and release buffers deterministically.
- [ ] Record native dimensions, display origin, scale, crop, rotation and geometry-change times.
- [ ] Store separate stream descriptors and optional composed file identity.
- [ ] Keep an explicit ledger of gaps, dropped frames and source changes.
- [ ] Validate packet integrity before publication.

## Acceptance and failure test

Replay mixed-DPI window moves, a reconnect and a missing sequence number. Verify correct geometry for each packet, reported gaps and no buffer reuse before release.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-27, CC-63

## Source references

- Requirements · CCP-012, CCP-013, CCP-B05
- Production · PROD-08, PROD-09, PROD-13
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L352, 373
- PRODUCT_SPEC.md · L29, 509, 540
- FEATURE_GAP_AUDIT.md · L35, 309, 312–313
- content-creator-pro-production-gaps.md · L101, 103, 105, 107, 109, 111–112, 114, 116, 118, 120, 122, 159, 161, 163, 165, 167, 169
- Full source crosswalk · trace/tickets.json → CC-65


---

# CC-66 · Synchronize device clocks through pauses and reconnects

CC-66  /  Engineering  /  Capture timing  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Estimate offset and drift from each device to a common monotonic clock, retaining original timestamps.

## Intended outcome

Recorded sound, webcam, cursor events and screen remain aligned across pause, resume and source loss.

## Code-complete checklist

- [ ] Collect paired source and host time samples per clock.
- [ ] Fit offset and rate and track residuals over time.
- [ ] Correct slow audio drift with bounded resampling.
- [ ] Subtract the union of completed pause intervals once for every stream.
- [ ] Preserve raw PTS and mark gaps on resets.
- [ ] Recalibrate after reconnects without silently moving earlier media.

## Acceptance and failure test

Inject different sample clock drifts, invalid timestamps, overlapping pause events and a device reset. Confirm stable earlier markers, no doubled pause deduction and an explicit discontinuity.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-013 · Shared capability test

Long recording with pauses stays within the agreed sync tolerance. Mute or adjust each audio source independently.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-26, CC-65

## Source references

- Requirements · CCP-013, CCP-014
- Production · PROD-09, PROD-10
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L352, 373, 377
- PRODUCT_SPEC.md · L511
- FEATURE_GAP_AUDIT.md · L313–314
- content-creator-pro-production-gaps.md · L112, 114, 116, 118, 120, 122–123, 125, 127, 129, 131, 133
- Full source crosswalk · trace/tickets.json → CC-66


---

# CC-67 · Implement native Wayland portal and PipeWire video

CC-67  /  Engineering  /  Linux capture  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Replace the existing Wayland rejection with a permission-scoped display and window adapter.

## Intended outcome

GNOME and KDE users can select an authorized source, record through the portal and handle revocation.

## Code-complete checklist

- [ ] Read source types and cursor mode capabilities.
- [ ] Await CreateSession, SelectSources, Start and OpenPipeWireRemote with cancellation.
- [ ] Use only the granted remote and returned serial or scoped node ID.
- [ ] Handle session closure and renegotiate size, format, buffer type and stride.
- [ ] Support mapped CPU buffers and qualify DMA-BUF separately.
- [ ] Expose post-capture crop and native region selection only when reliable.
- [ ] Never pass off XWayland as full native capture.

## Acceptance and failure test

Record display and window on GNOME and KDE Wayland. Resize, cancel the chooser and revoke sharing. Verify selected pixels, prompt release and no unauthorized stream or silent fallback.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-63, CC-65, CC-66

## Source references

- Requirements · CCP-012, CCP-B05
- Production · PROD-08, PROD-13
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L355, 357–359, 377, 645
- PRODUCT_SPEC.md · L29, 392, 395, 506–507, 674
- FEATURE_GAP_AUDIT.md · L35, 69, 71, 73–77, 79, 309, 312
- content-creator-pro-production-gaps.md · L101, 103, 105, 107, 109, 111, 159, 161, 163, 165, 167, 169
- Full source crosswalk · trace/tickets.json → CC-67


---

# CC-68 · Implement X11 screen and window recording

CC-68  /  Engineering  /  Linux capture  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Capture X11 displays and selected windows with correctly scaled coordinates and a resilient resize path.

## Intended outcome

Users can move or obscure a recorded window and still identify the intended source and any loss of capture.

## Code-complete checklist

- [ ] Probe MIT-SHM screen readback and XComposite individual-window support.
- [ ] Bind and release selected-window pixmaps safely.
- [ ] Rebind after resize and track monitor scaling and origins.
- [ ] Clip input and image coordinates to the selected region.
- [ ] Expose unavailable extensions and lost-window states.
- [ ] Verify optional region capture independently of later cropping.

## Acceptance and failure test

Run 30 and 60 fps on a multi-display X11 desktop, resize an occluded window, remove a display and close the source. Confirm no unintended desktop substitution.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-63, CC-65, CC-66

## Source references

- Requirements · CCP-012
- Production · PROD-08
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L355, 361, 377, 645
- PRODUCT_SPEC.md · L393, 506–507
- FEATURE_GAP_AUDIT.md · L69, 71, 73–77, 79, 312
- content-creator-pro-production-gaps.md · L101, 103, 105, 107, 109, 111
- Full source crosswalk · trace/tickets.json → CC-68


---

# CC-69 · Capture Linux microphone, monitor audio and optional camera independently

CC-69  /  Engineering  /  Linux capture  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Build separate device routes for X11 and Wayland with actual data validation.

## Intended outcome

Voice and computer output can be muted independently, while camera capture remains opt-in.

## Code-complete checklist

- [ ] Enumerate authorized microphone, camera and output routes.
- [ ] Open a PipeWire mic stream and distinct monitor for the selected sink.
- [ ] Qualify a PulseAudio-compatible route where needed on X11.
- [ ] Acquire a camera stream only when explicitly enabled and permissions allow.
- [ ] Preserve stream IDs, clock units and reconnect gaps across route changes.
- [ ] Release media nodes on Stop or cancellation.

## Acceptance and failure test

Play a tone into the selected sink while speaking, mute the two tracks separately and unplug the webcam. Check the surviving screen stream, distinct audio and zero camera opens in off mode.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-64, CC-66

## Source references

- Requirements · CCP-013, CCP-048
- Production · PROD-09, PROD-12
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L353, 359, 361, 369, 377
- PRODUCT_SPEC.md · L392–393, 510
- FEATURE_GAP_AUDIT.md · L69, 71, 73–77, 79, 313, 348
- content-creator-pro-production-gaps.md · L112, 114, 116, 118, 120, 122, 145, 147, 149, 151, 153, 155
- Full source crosswalk · trace/tickets.json → CC-69


---

# CC-70 · Capture desktop windows through Windows.Graphics.Capture

CC-70  /  Engineering  /  Windows capture  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Use the native picker and managed frame pool for consented Windows screen and application capture.

## Intended outcome

A selected display or window remains correctly framed under resize, DPI changes and device loss.

## Code-complete checklist

- [ ] Check OS capability and attach the picker to the application HWND.
- [ ] Copy or retain each frame safely and return pool buffers promptly.
- [ ] Recreate the pool on geometry or display-device changes.
- [ ] Convert SystemRelativeTime to the common clock.
- [ ] Respect the granted capture bounds.
- [ ] Disable the system cursor only when a replacement path is active.

## Acceptance and failure test

Move a window between monitors with different scaling, revoke access and unplug a display. Verify frame ownership, timing, cursor count and an actionable interruption state.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-63, CC-65, CC-66

## Source references

- Requirements · CCP-012, CCP-B05
- Production · PROD-08, PROD-13
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L355, 363, 377, 646
- PRODUCT_SPEC.md · L29, 390, 506
- FEATURE_GAP_AUDIT.md · L35, 69, 71, 73–77, 79, 309, 312
- content-creator-pro-production-gaps.md · L101, 103, 105, 107, 109, 111, 159, 161, 163, 165, 167, 169
- Full source crosswalk · trace/tickets.json → CC-70


---

# CC-71 · Separate WASAPI recording and Media Foundation camera sources

CC-71  /  Engineering  /  Windows capture  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Capture microphone, system loopback and user-enabled webcam through their native Windows APIs.

## Intended outcome

Mic, system audio and webcam remain independent, synchronized and permission-aware.

## Code-complete checklist

- [ ] Select a WASAPI capture endpoint and distinct shared-mode render loopback.
- [ ] Interpret GetBuffer QPC packet positions once in 100 ns units.
- [ ] Acquire camera samples through Media Foundation on consent.
- [ ] Use valid device timestamps and calibrate relative times when missing.
- [ ] Handle silent, discontinuous and disconnected buffers explicitly.
- [ ] Ensure release on denial or take termination.

## Acceptance and failure test

Compare QPC and frame markers against known packet offsets. Revoke camera permission, change the render device and verify distinct audio survives without double conversion or duplication.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-64, CC-66

## Source references

- Requirements · CCP-013, CCP-048
- Production · PROD-09, PROD-12
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L363, 369, 373, 377, 646
- PRODUCT_SPEC.md · L390, 510
- FEATURE_GAP_AUDIT.md · L69, 71, 73–77, 79, 313, 348
- content-creator-pro-production-gaps.md · L112, 114, 116, 118, 120, 122, 145, 147, 149, 151, 153, 155
- Full source crosswalk · trace/tickets.json → CC-71


---

# CC-72 · Implement ScreenCaptureKit content filters and system sound

CC-72  /  Engineering  /  macOS capture  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Select a Mac display or window and keep system audio separate from the clean screen.

## Intended outcome

Mac users can record the intended window while handling display changes and sharing permissions.

## Code-complete checklist

- [ ] Enumerate authorized shareable content and install a display or window filter.
- [ ] Subscribe to timestamped screen and independent system-audio samples.
- [ ] Exclude the recorder preview and controls where supported.
- [ ] Handle source changes, mixed scale, display resets and permission revocation.
- [ ] Keep a visible cursor if replacement telemetry is unavailable.
- [ ] Release the stream on cancellation and termination.

## Acceptance and failure test

Exercise window and display recording on Intel and M1. Deny and regrant sharing, move between displays and verify no duplicate preview, exposed unrelated window or false success.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-63, CC-65, CC-66

## Source references

- Requirements · CCP-012, CCP-013, CCP-B05
- Production · PROD-08, PROD-09, PROD-13
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L355, 365, 369, 377, 647–648
- PRODUCT_SPEC.md · L29, 391, 506
- FEATURE_GAP_AUDIT.md · L35, 69, 71, 73–77, 79, 309, 312–313
- content-creator-pro-production-gaps.md · L101, 103, 105, 107, 109, 111–112, 114, 116, 118, 120, 122, 159, 161, 163, 165, 167, 169
- Full source crosswalk · trace/tickets.json → CC-72


---

# CC-73 · Synchronize AVFoundation camera and microphone samples

CC-73  /  Engineering  /  macOS capture  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Bridge AVFoundation device timing to the screen and host clocks for the planned Mac baseline.

## Intended outcome

A Mac take retains separate voice and camera tracks with no duplicate microphone source.

## Code-complete checklist

- [ ] Use AVFoundation mic and camera capture on the proposed macOS 14 baseline.
- [ ] Gate newer microphone APIs by availability and choose exactly one mic path.
- [ ] Convert session synchronization times to the Core Media host clock.
- [ ] Open enabled devices on consent only.
- [ ] Publish gaps on loss and reacquire calibration on return.
- [ ] Stop and release observers and sessions deterministically.

## Acceptance and failure test

Test microphone alone, camera alone, both and neither on Intel and Apple silicon. Deny and regrant access, interrupt the session and confirm no double audio or camera activation when disabled.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-64, CC-66

## Source references

- Requirements · CCP-013, CCP-048
- Production · PROD-09, PROD-12
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L365, 369, 373, 647–648
- PRODUCT_SPEC.md · L391, 510
- FEATURE_GAP_AUDIT.md · L69, 71, 73–77, 79, 313, 348
- content-creator-pro-production-gaps.md · L112, 114, 116, 118, 120, 122, 145, 147, 149, 151, 153, 155
- Full source crosswalk · trace/tickets.json → CC-73


---

# CC-74 · Record consent-scoped pointer metadata and fallback capabilities

CC-74  /  Engineering  /  Capture platform  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Collect cursor positions, shapes, hotspots and available clicks independently from video for downstream pointer effects.

## Intended outcome

Each take accurately states whether the cursor is replaceable and which emphasis events are available.

## Code-complete checklist

- [ ] Timestamp positions, visibility, shape, hotspot and permitted buttons using the take geometry and clock.
- [ ] Use Wayland metadata mode 4 when offered, otherwise embedded 2 or supported hidden 1 with a working alternative.
- [ ] Use XFixes and permitted XInput2 on X11.
- [ ] Limit Windows input to the granted region and current interval.
- [ ] Use a permitted mouse-only source on macOS and release it at Stop.
- [ ] Expose dwell and manual focus markers when click telemetry is absent.
- [ ] Never collect unrestricted raw input or redraw over a baked arrow.

## Acceptance and failure test

Move and crop a window on mixed-DPI monitors, deny click permission and record with embedded cursor. Check no events outside the take, no fabricated clicks and exactly one arrow.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-67, CC-68, CC-70, CC-72

## Source references

- Requirements · CCP-052, CCP-B01, CCP-B05
- Production · PROD-13, PROD-15
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L352, 359, 361, 363, 365
- PRODUCT_SPEC.md · L25, 29, 395, 509, 534, 536
- DESIGN_SPEC.md · L220, 222, 224, 226, 228
- FEATURE_GAP_AUDIT.md · L31, 35, 90, 92–96, 98, 305, 309, 352
- content-creator-pro-production-gaps.md · L159, 161, 163, 165, 167, 169, 181, 183, 185, 187, 189, 191
- Full source crosswalk · trace/tickets.json → CC-74


---

# CC-75 · Implement countdown, pause and compact recording controls

CC-75  /  Engineering  /  Capture UX  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Give users a visible, rebindable control surface for live takes and deliberate focus marking.

## Intended outcome

Users can control an active recording while the editor is minimized and preserve synchronized marker timing.

## Code-complete checklist

- [ ] Provide configurable countdown, start shortcut, pause, resume, stop, restart and confirmed discard.
- [ ] Show elapsed time and enabled device indicators.
- [ ] Journal actual pause boundaries across streams.
- [ ] Offer rebindable Ctrl+Alt+Z where available and an on-screen marker.
- [ ] Use the approved Wayland global shortcut and show the actual binding.
- [ ] Keep controls out of captured pixels where supported and explain exceptions.
- [ ] Preserve the active take if discard is cancelled.

## Acceptance and failure test

Change the shortcut, restart the app, record while minimized, pause twice and mark focus. Deny a global binding and confirm controls remain usable and markers align after reopening.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-014 · Shared capability test

Pause and resume repeatedly. Source timing and markers remain aligned. Shortcut changes persist.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-63, CC-66, CC-74

## Source references

- Requirements · CCP-014, CCP-030
- Production · PROD-05, PROD-10
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L351, 353, 359, 374, 377
- PRODUCT_SPEC.md · L512–513, 517
- FEATURE_GAP_AUDIT.md · L69, 71, 73–77, 79, 314, 330
- content-creator-pro-production-gaps.md · L65, 67, 69, 71, 73, 75, 123, 125, 127, 129, 131, 133
- Full source crosswalk · trace/tickets.json → CC-75


---

# CC-76 · Run local scheduled and overnight recordings with explicit consent

CC-76  /  Engineering  /  Capture scheduling  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Persist the planned time and preflight state so unattended starts succeed only under genuine desktop availability.

## Intended outcome

A user sees the local start time and an accurate started, missed or permission-required outcome.

## Code-complete checklist

- [ ] Persist local date, time zone, planned duration, chosen sources and permission state.
- [ ] Resolve ambiguous and nonexistent daylight-saving times visibly.
- [ ] Recheck devices, disk and access before the start.
- [ ] Prevent duplicate starts across restart or clock changes.
- [ ] Report missed runs on sleep or lock and expose outstanding sharing prompts.
- [ ] Never bypass permission dialogs or claim unavailable media was recorded.

## Acceptance and failure test

Run a ready schedule and repeat while asleep, with a disconnected camera and an outstanding Wayland picker. Verify one take for a valid run and explicit blocked outcomes for unavailable ones.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-015 · Shared capability test

Ready system starts at scheduled time. Blocked start gives a clear failure state and never claims recording occurred.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-34, CC-64, CC-75

## Source references

- Requirements · CCP-015, CCP-029
- Production · PROD-11
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L353, 374, 377
- PRODUCT_SPEC.md · L397, 514
- FEATURE_GAP_AUDIT.md · L69, 71, 73–77, 79, 315, 329
- content-creator-pro-production-gaps.md · L134, 136, 138, 140, 142, 144
- Full source crosswalk · trace/tickets.json → CC-76


---

# CC-77 · Journal independently recoverable recording fragments

CC-77  /  Engineering  /  Capture storage  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Keep validated media and a continuous index during the take so a failed finalization does not lose the recording.

## Intended outcome

After a crash or a full volume, the editor can reopen the verified portion and report any missing tail.

## Code-complete checklist

- [ ] Start video fragments on keyframes with a two-second initial target.
- [ ] Record each stream range and discontinuity.
- [ ] Stage, flush, validate and rename before journal publication.
- [ ] Reserve finalization space and warn before storage exhaustion.
- [ ] Scan orphaned fragments on restart and verify before recovery.
- [ ] Report missing tail and incomplete stream ranges honestly.
- [ ] Support long takes without a fixed duration quota.

## Acceptance and failure test

Kill the recorder before and after rename, corrupt the final fragment and fill a disposable volume. Verify only intact synchronized portions reopen and missing time is reported.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-32, CC-65, CC-66

## Source references

- Requirements · CCP-015, CCP-029, CCP-051
- Production · PROD-04, PROD-11
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L375–377
- PRODUCT_SPEC.md · L397, 491, 516
- FEATURE_GAP_AUDIT.md · L69, 71, 73–77, 79, 315, 329, 351
- content-creator-pro-production-gaps.md · L54, 56, 58, 60, 62, 64, 134, 136, 138, 140, 142, 144
- Full source crosswalk · trace/tickets.json → CC-77


---

# CC-78 · Record live picture-in-picture while retaining independent originals

CC-78  /  Engineering  /  Capture compositor  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Compose the optional webcam into the live preview and saved playback take while preserving a clean screen and synchronized editable camera.

## Intended outcome

Stop yields a playable inset recording immediately and later edits can remove or reposition the camera without a second copy.

## Code-complete checklist

- [ ] Use the chosen live layout for both preview and composed take.
- [ ] Keep independent clean streams and prefer them in the editor layer stack.
- [ ] Exclude the camera preview from captured content or move or hide it with an explanation.
- [ ] Permit screen continuation with a marked gap on webcam loss.
- [ ] Maintain separate audio levels through pauses and edits.
- [ ] Retain an editable camera layout through reopen and export.
- [ ] Ensure disabled mode never opens the camera.

## Acceptance and failure test

Record with PiP, inspect the raw screen, raw camera and composed file, then hide and reposition the camera after reopening. Test webcam removal and disabled mode with zero camera opens.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-048 · Shared capability test

Press Record, narrate, then Stop: playable take already has one PiP inset and synchronized voice. Resize or swap views and export from separate sources without drift or duplicate camera capture.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-39, CC-41, CC-64, CC-66, CC-69, CC-71, CC-73, CC-77

## Source references

- Requirements · CCP-013, CCP-026, CCP-048
- Production · PROD-09, PROD-12
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L59, 352–353, 367–369, 377
- PRODUCT_SPEC.md · L33, 146, 148, 150, 152, 154, 156, 434, 451, 480, 509, 614
- DESIGN_SPEC.md · L202, 204, 206, 208, 210, 267
- FEATURE_GAP_AUDIT.md · L81, 83–86, 88, 286, 313, 326, 348
- README.md · L20
- content-creator-pro-production-gaps.md · L112, 114, 116, 118, 120, 122, 145, 147, 149, 151, 153, 155
- Full source crosswalk · trace/tickets.json → CC-78


---

# CC-79 · Keep presenter notes and capture warnings out of the take

CC-79  /  Engineering  /  Capture UX  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Expose local script, notes and preparation checklist alongside recording controls for a beginner.

## Intended outcome

A presenter can follow notes and notice capture problems without embedding private text into the demo.

## Code-complete checklist

- [ ] Store notes separately from the composition.
- [ ] Allow a preflight checklist and compact notes display.
- [ ] Detect whether the controller can be excluded.
- [ ] Offer a separate display or hide sensitive notes when exclusion is unavailable.
- [ ] Surface dropped frames, overload and remaining disk while minimized.

## Acceptance and failure test

Record a test window with a distinctive note and induce overload. Check captured pixels and audio for the note and confirm a visible warning.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-04, CC-64

## Source references

- Requirements · CCP-012, CCP-013, CCP-014
- Production · PROD-08, PROD-09, PROD-10
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L349–353, 367–377
- PRODUCT_SPEC.md · L518
- FEATURE_GAP_AUDIT.md · L312–314
- content-creator-pro-production-gaps.md · L101, 103, 105, 107, 109, 111–112, 114, 116, 118, 120, 122–123, 125, 127, 129, 131, 133
- Full source crosswalk · trace/tickets.json → CC-79


---

# CC-80 · Run real-device capture, drift and recovery acceptance

CC-80  /  Qualification  /  Platform QA  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Exercise the installed recorder on physical desktops under sustained load and recoverable faults.

## Intended outcome

Evidence shows which OS, source, device and rate combinations genuinely stay synchronized and recover correctly.

## Code-complete checklist

- [ ] Cover 30 and 60 fps for displays and windows with every mic, system and camera combination.
- [ ] Run GNOME and KDE Wayland, X11, Windows, M1 and Intel sessions.
- [ ] Capture two-hour and overnight runs with flash and tone markers at start, every minute and end.
- [ ] Interrupt devices and permissions, suspend, resize, pause twice, exhaust test storage and terminate the recorder.
- [ ] Measure marker residuals, frame loss, gaps, recovered duration and missing tail.
- [ ] Report against the proposed 40 ms long-take target independently from the 20 ms edit fixture.
- [ ] Archive host and actual capability records.

## Acceptance and failure test

Review first and last sync plus all intermediate markers. A missed device interruption or unreported drop must fail acceptance even when the file decodes.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## Prerequisites

CC-67, CC-68, CC-70, CC-72, CC-74, CC-75, CC-76, CC-77, CC-78, CC-79

## Source references

- Requirements · CCP-012, CCP-013, CCP-014, CCP-015, CCP-029, CCP-048
- Production · PROD-08, PROD-09, PROD-10, PROD-11, PROD-12
- content-creator-pro-engineering-guide.html#l05
- content-creator-pro-engineering-plan.md · L59, 377, 645–651
- PRODUCT_SPEC.md · L381, 384, 386, 388–389, 451, 479, 508
- FEATURE_GAP_AUDIT.md · L61, 63, 69, 71, 73–77, 79, 286, 312–315, 329, 348
- content-creator-pro-production-gaps.md · L101, 103, 105, 107, 109, 111–112, 114, 116, 118, 120, 122–123, 125, 127, 129, 131, 133–134, 136, 138, 140, 142, 144–145, 147, 149, 151, 153, 155
- Full source crosswalk · trace/tickets.json → CC-80


---

# CC-81 · Unify selection, snapping and drag interpretation

CC-81  /  Engineering  /  Timeline engineering  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Each gesture must resolve to a single edit intent against the correct project revision.

## Intended outcome

Ruler, numeric, keyboard and transcript selections target the same edited interval and lanes.

## Code-complete checklist

- [ ] Carry revision, half-open interval, target tracks, active object and attachment policy in one Rust selection.
- [ ] Resolve ruler and empty-band drags, From/To fields, keyboard In/Out and transcript ranges consistently.
- [ ] Map toolbar commands to Select range, Snap, Split, Measure duration and Link.
- [ ] Use hit testing and pointer capture to separate body moves, edge trims and range gestures.
- [ ] Provide frame nudges, real snapping guides and bypass.
- [ ] Preview scope and cancel interrupted drags without mutation.

## Acceptance and failure test

Select seconds 18–25 through all four paths. Drag over a trim edge and release outside the window, then confirm no unintended range or duplicate operation.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-019 · Shared capability test

Novice focuses a sidebar, adds music and a snap, inserts a clip and exports using the visible actions.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-28, CC-33, CC-53, CC-55

## Source references

- Requirements · CCP-003, CCP-019, CCP-050
- Production · PROD-21, PROD-30
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L76, 322–324, 379, 381–391
- PRODUCT_SPEC.md · L86, 88, 90, 123, 125, 127, 129–142, 144, 482, 570, 572, 637
- DESIGN_SPEC.md · L97–98, 115, 117, 119, 121–122
- FEATURE_GAP_AUDIT.md · L111, 113–118, 303, 319, 350
- content-creator-pro-production-gaps.md · L253, 255, 257, 259, 261, 263, 352, 354, 356, 358, 360, 362
- Full source crosswalk · trace/tickets.json → CC-81


---

# CC-82 · Implement precise trims and magnetic assembly

CC-82  /  Engineering  /  Timeline engineering  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Basic shortening and assembly must move attached narration and effects consistently.

## Intended outcome

Users can rearrange material without manually repairing timeline gaps or losing linked cues.

## Code-complete checklist

- [ ] Perform trim, split, range delete and one-command cuts before or after playhead.
- [ ] Offer ripple closure with a visible preview of shifted items.
- [ ] Duplicate, join and reorder with distinct occurrence IDs.
- [ ] Recalculate linked captions, camera, audio, masks, pointer and cues through the shared time map.
- [ ] Validate source handles and locked tracks before committing once.
- [ ] Keep the edit reversible across save and reopen.

## Acceptance and failure test

Cut through a linked group and compare voice and pointer timing after reopening. A locked dependent track must prevent partial edits.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-29, CC-81

## Source references

- Requirements · CCP-003, CCP-019
- Production · PROD-21, PROD-23
- Comparison · FCP-01, FCP-02
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L58, 76, 387–392
- PRODUCT_SPEC.md · L171, 173, 570, 573, 647
- DESIGN_SPEC.md · L97, 135, 266
- FEATURE_GAP_AUDIT.md · L45, 47, 49, 51, 111, 113–118, 199–200, 303, 319
- content-creator-pro-production-gaps.md · L253, 255, 257, 259, 261, 263, 275, 277, 279, 281, 283, 285
- Full source crosswalk · trace/tickets.json → CC-82


---

# CC-83 · Implement roll, slip, slide and split-audio edits

CC-83  /  Engineering  /  Timeline engineering  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Expert trims need exact handle constraints while simple controls keep speech continuous.

## Intended outcome

Users can refine a cut or move picture relative to a voice without accidental duration changes.

## Code-complete checklist

- [ ] Roll a shared boundary while retaining combined duration.
- [ ] Slip source in/out without moving the sequence span.
- [ ] Slide a clip by adjusting neighboring handles.
- [ ] Expose deliberate link/unlink and independent J/L sound boundaries.
- [ ] Resolve the fourth endpoint for three-point overwrite and display the affected tracks.
- [ ] Reject insufficient handles or illegal locked edits atomically.

## Acceptance and failure test

Apply each trim to a known three-clip project and compare frame and sample positions. Reject a slip past source end with no history entry.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-82

## Source references

- Requirements · CCP-003, CCP-019
- Production · PROD-21
- Comparison · FCP-02
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L391–392
- PRODUCT_SPEC.md · L173, 573
- FEATURE_GAP_AUDIT.md · L111, 113–118, 200, 303, 319
- content-creator-pro-production-gaps.md · L253, 255, 257, 259, 261, 263
- Full source crosswalk · trace/tickets.json → CC-83


---

# CC-84 · Import video, audio, images and safe graphics

CC-84  /  Engineering  /  Media ingest  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Media availability must reflect actual streams and preserve source fidelity through editing.

## Intended outcome

Dragging files into the library or viewer creates usable references with accurate capabilities.

## Code-complete checklist

- [ ] Probe supported movie, audio, still, animated illustration, logo and SVG inputs.
- [ ] Retain stream IDs, original dimensions, orientation, rate, time base, alpha and blend information.
- [ ] Sanitize SVG and prevent unauthorized external resource resolution.
- [ ] Identify baked camera and cursor imagery as flattened when metadata is absent.
- [ ] Stage multi-file drag and drop with per-file errors and no phantom successful assets.
- [ ] Reuse the original media identity for relinking.

## Acceptance and failure test

Load transparent media and a flattened MP4, then drop a malformed or externally referencing SVG. Preserve the valid project and never offer a fabricated camera track.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-022 · Shared capability test

Insert adds expected duration. Overlay preserves narration. Mixed-media sequence survives save/reopen and export.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-27, CC-35, CC-51

## Source references

- Requirements · CCP-022, CCP-029
- Production · PROD-04, PROD-22
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L321, 393–395, 410
- PRODUCT_SPEC.md · L490, 541, 574
- DESIGN_SPEC.md · L89, 268
- FEATURE_GAP_AUDIT.md · L65, 67, 111, 113–118, 322, 329
- README.md · L19
- content-creator-pro-production-gaps.md · L54, 56, 58, 60, 62, 64, 264, 266, 268, 270, 272, 274
- Full source crosswalk · trace/tickets.json → CC-84


---

# CC-85 · Distinguish insert, replacement and picture-over-voice

CC-85  /  Engineering  /  Timeline engineering  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Three commonly confused assembly operations must state their duration and audio consequences in advance.

## Intended outcome

A user can insert time, overwrite an exact interval or layer footage over uninterrupted narration.

## Code-complete checklist

- [ ] Insert and continue shifts downstream objects according to attachment policy.
- [ ] Replace this part preserves the span and offers trim, fit or explicit gap on duration mismatch.
- [ ] Show over my narration adds independent picture and keeps voice selected.
- [ ] Make secondary clip sound an explicit choice.
- [ ] Support layered video, stills and logos with previewable crop, alpha, ordering and blend.
- [ ] Revert all affected lanes together.

## Acceptance and failure test

Use one three-second clip in all modes. Only insert extends the sequence by three seconds. Cancel a short-source replacement and verify no gap was created.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-82, CC-84

## Source references

- Requirements · CCP-003, CCP-022
- Production · PROD-21, PROD-22, PROD-23
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L393–395
- PRODUCT_SPEC.md · L486, 575–576
- FEATURE_GAP_AUDIT.md · L111, 113–118, 303, 322
- content-creator-pro-production-gaps.md · L253, 255, 257, 259, 261, 263–264, 266, 268, 270, 272, 274–275, 277, 279, 281, 283, 285
- Full source crosswalk · trace/tickets.json → CC-85


---

# CC-86 · Expose connected groups and nested demo steps

CC-86  /  Engineering  /  Timeline engineering  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Users need to move a whole demonstration step while retaining deliberately fixed cues.

## Intended outcome

A grouped scene moves, opens for child edits and returns to its parent with attachments intact.

## Code-complete checklist

- [ ] Provide Follow this moment and Stay at this time choices separate from visual anchoring.
- [ ] Link narration, camera, graphics, music, markers and pointer cues by clip instance.
- [ ] Group and ungroup compound scenes and secondary storylines with visible local time.
- [ ] Explain deleted anchors and allow reassignment of manual items.
- [ ] Preserve locked and fixed events on reorder and retime.
- [ ] Refuse ancestor cycles before changing the graph.

## Acceptance and failure test

Move and retime a nested step, then undo and reopen it. Verify connected items follow, a fixed chapter stays put and a self-reference is rejected.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-031 · Shared capability test

Move nested scene with effects. Fixed cue stays at its chosen time. Save/reopen preserves both behaviors.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-82, CC-85

## Source references

- Requirements · CCP-003, CCP-031
- Production · PROD-23
- Comparison · FCP-01, FCP-03
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L387, 391–395
- PRODUCT_SPEC.md · L172, 174, 435, 487
- FEATURE_GAP_AUDIT.md · L111, 113–118, 199, 201, 303, 331
- content-creator-pro-production-gaps.md · L275, 277, 279, 281, 283, 285
- Full source crosswalk · trace/tickets.json → CC-86


---

# CC-87 · Add pitch-preserving speed presets and editable waiting segments

CC-87  /  Engineering  /  Media timing  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

The user should shorten waiting while retaining intelligible presentation audio.

## Intended outcome

A selected interval can change speed with timing reflected across all attached media.

## Code-complete checklist

- [ ] Offer 0.25×–4× beginner presets and custom positive rates supported by the backend.
- [ ] Preserve pitch and compensate audio processing delay.
- [ ] Preview resulting duration, sampling and attached events.
- [ ] Make Speed up waiting find idle intervals and protect narration and useful screen actions.
- [ ] Let users retain, shorten or accelerate the proposed span.
- [ ] Report unsupported rate processing without silent clamping.

## Acceptance and failure test

Run the nine-second timing lab, inspect the 3.75 s marker and speech pitch. Reject a zero-speed request and offer a hold instead.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-024 · Shared capability test

Output duration matches the selected speed. Voice pitch stays stable. Linked events land at expected times.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-41, CC-82

## Source references

- Requirements · CCP-003, CCP-024
- Production · PROD-21, PROD-24
- Comparison · FCP-11
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L58, 76, 391–396
- PRODUCT_SPEC.md · L193, 577, 650
- FEATURE_GAP_AUDIT.md · L111, 113–118, 209, 303, 324
- content-creator-pro-production-gaps.md · L253, 255, 257, 259, 261, 263, 286, 288, 290, 292, 294, 296
- Full source crosswalk · trace/tickets.json → CC-87


---

# CC-88 · Map ramps, freezes, reverse and replay

CC-88  /  Engineering  /  Media timing  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Nonlinear time changes require explicit event and audio behavior.

## Intended outcome

The presenter can freeze, replay or slow one action and inspect the result before committing.

## Code-complete checklist

- [ ] Integrate speed ramps over edited time and expose editable controls.
- [ ] Implement a hold as a fixed sampled frame with a declared audio policy.
- [ ] Reverse using descending timestamps with explicit word and cue review.
- [ ] Create independent replay occurrences while preserving source references.
- [ ] Offer nearest, blended and qualified optical-flow sampling with artifact preview.
- [ ] Preserve the prior time map on unsupported conversion.

## Acceptance and failure test

Reverse an uneven-rate span, replay a click and freeze its ending. Check no duplicated cut-boundary event and no misleading automatic transcript in reversed speech.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-87

## Source references

- Requirements · CCP-024, CCP-039
- Production · PROD-24, PROD-39
- Comparison · FCP-11
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L396, 428
- PRODUCT_SPEC.md · L193, 650
- FEATURE_GAP_AUDIT.md · L111, 113–118, 209, 324, 339
- content-creator-pro-production-gaps.md · L286, 288, 290, 292, 294, 296, 457, 459, 461, 463, 465, 467
- Full source crosswalk · trace/tickets.json → CC-88


---

# CC-89 · Make cut transitions and jump-cut smoothing reviewable

CC-89  /  Engineering  /  Media effects  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Smooth edits can otherwise duplicate source frames, cover UI text or reveal a masked area.

## Intended outcome

Users choose and shorten a transition while checking its actual effect on picture and sound.

## Code-complete checklist

- [ ] Inspect outgoing and incoming handles before offering a transition.
- [ ] Show overlap, timing and affected audio.
- [ ] Offer a shorter blend or hard cut if handles are insufficient.
- [ ] Preview and bypass jump-cut smoothing with small text and moving objects.
- [ ] Retain source masks and linked events through overlap.
- [ ] Make the approved choice reversible.

## Acceptance and failure test

Try a long blend at the source boundary, then shorten and export. Check for duplicate frames, audio pops and leaked masked pixels and block unsafe output.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-82, CC-88

## Source references

- Requirements · CCP-024, CCP-037, CCP-039
- Production · PROD-24, PROD-38, PROD-39
- Comparison · FCP-11
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L293, 396, 468
- PRODUCT_SPEC.md · L190
- FEATURE_GAP_AUDIT.md · L111, 113–118, 209, 324, 337, 339
- content-creator-pro-production-gaps.md · L286, 288, 290, 292, 294, 296, 446, 448, 450, 452, 454, 456–457, 459, 461, 463, 465, 467
- Full source crosswalk · trace/tickets.json → CC-89


---

# CC-90 · Reconstruct editable pointer movement in source space

CC-90  /  Engineering  /  Pointer graphics  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Cursor replacement requires reliable coordinates and clean input pixels through every transformation.

## Intended outcome

The pointer stays on the demonstrated control after a mixed-DPI move, crop, zoom or retime.

## Code-complete checklist

- [ ] Consume timed position, shape, visibility, hotspot and optional click events per source occurrence.
- [ ] Translate window origin, display scale, crop, orientation and sequence time before output mapping.
- [ ] Smooth motion while pinning meaningful click coordinates and times.
- [ ] Provide original shape, clean arrow, large arrow, dot, size and idle fade.
- [ ] Support screen-scaled and steady output-size drawing.
- [ ] Offer manual halo or spotlight only for baked arrows and avoid double rendering.

## Acceptance and failure test

Move across mixed-scale displays during capture and zoom a cropped clip. Check alignment on click frames, then import a baked pointer and confirm no second arrow appears.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-B05 · Shared capability test

Pointer remains on the clicked control during zoom/crop. All included styles export freely. Masks cover the full interval.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-74, CC-81, CC-84

## Source references

- Requirements · CCP-052, CCP-B05
- Production · PROD-13
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L352, 359–365, 408, 674
- PRODUCT_SPEC.md · L29, 490, 534, 537–541
- DESIGN_SPEC.md · L220, 222, 224, 226, 228
- FEATURE_GAP_AUDIT.md · L35, 90, 92–96, 98, 309, 352
- content-creator-pro-production-gaps.md · L159, 161, 163, 165, 167, 169
- Full source crosswalk · trace/tickets.json → CC-90


---

# CC-91 · Pulse the actual arrow around its pointing hotspot

CC-91  /  Engineering  /  Pointer graphics  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

The pointer must enlarge, follow the motion and shrink while the tip remains anchored.

## Intended outcome

A native pointer emphasis can be placed manually, on selected clicks or on suggested important events.

## Code-complete checklist

- [ ] Evaluate pointer + scale × (vertex − hotspot) before applying the screen transform.
- [ ] Start with an editable 1.0× to 1.65× to 1.0× curve over 0.6 output seconds.
- [ ] Allow explicit source-relative timing and merge nearby triggers without runaway scaling.
- [ ] Support At this moment, On clicks in this range and individually removable suggestions using markers, clicks or dwell.
- [ ] Toggle ripple, glow, halo, click bounce, snap and zoom independently.
- [ ] Render on CPU and compare qualified acceleration without requiring a model.

## Acceptance and failure test

Pulse a moving click at frame 225 of the 60 fps exercise. Verify 36 output frames of default pulse, fixed tip and no duplicated pulse on reapplication. Delete the source click and check its linked effect disappears.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-052 · Shared capability test

Pointer tip stays on target through crop/zoom/retiming. Source triggers remap after cuts. Repeated suggestions do not duplicate.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-90

## Source references

- Requirements · CCP-052, CCP-B05
- Production · PROD-13
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L59, 406, 408
- PRODUCT_SPEC.md · L29, 263, 265, 267, 445, 534, 537
- DESIGN_SPEC.md · L131, 220, 222, 224, 226, 228, 274
- FEATURE_GAP_AUDIT.md · L35, 90, 92–96, 98, 309, 352
- content-creator-pro-production-gaps.md · L159, 161, 163, 165, 167, 169
- Full source crosswalk · trace/tickets.json → CC-91


---

# CC-92 · Build Focus here for a selected sidebar

CC-92  /  Engineering  /  Camera motion  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

A camera move must preserve enough UI context to explain the action while footage keeps playing.

## Intended outcome

Selecting a sidebar produces an editable zoom, hold and return over the chosen seconds.

## Code-complete checklist

- [ ] Invert viewer Fit, crop, inspection zoom and HiDPI transforms into a normalized target rectangle.
- [ ] Accept a dragged or resized target and ask for one only if ambiguous.
- [ ] Expand for context and fit a union of required controls inside the safe area.
- [ ] Evaluate clamped smoothstep easing with initial 0.35 s, 6.30 s and 0.35 s phases for 18–25 s.
- [ ] Shorten ramps proportionally for short ranges and expose strength, target, duration and easing.
- [ ] Attach the path to the source and omit editor outlines in export.

## Acceptance and failure test

Focus the sidebar for 18–25 s and scrub its live controls. Verify unchanged surrounding footage and a correct return after a short selection, retime and reopen.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-025 · Shared capability test

Sidebar zoom and pan reach chosen regions after crop and aspect changes. Preview and export agree.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-52, CC-81

## Source references

- Requirements · CCP-019, CCP-025
- Production · PROD-14, PROD-30
- Comparison · FCP-09
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L398–404
- PRODUCT_SPEC.md · L184, 210, 483, 520, 524, 531
- DESIGN_SPEC.md · L123, 264
- FEATURE_GAP_AUDIT.md · L90, 92–96, 98, 143, 207, 319, 325
- content-creator-pro-production-gaps.md · L170, 172, 174, 176, 178, 180, 352, 354, 356, 358, 360, 362
- Full source crosswalk · trace/tickets.json → CC-92


---

# CC-93 · Add live Ken Burns pan and pointer-follow modes

CC-93  /  Engineering  /  Camera motion  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Smooth movement must react to meaningful changes rather than cursor jitter.

## Intended outcome

Users can pan between two areas on moving footage or follow a recorded pointer automatically.

## Code-complete checklist

- [ ] Store editable start and destination rectangles with interpolation in content coordinates.
- [ ] Keep sampling live footage throughout the move.
- [ ] Filter pointer-follow targets with a dead zone, hysteresis and configurable strength.
- [ ] Glide to the next target without losing context or exceeding crop bounds.
- [ ] Limit motion blur to preserve small text and allow bypass.
- [ ] Offer fixed or manual pan when telemetry is missing.

## Acceptance and failure test

Pan from menu to result and replay jitter near a dead-zone edge. Verify no shaking, frozen frames or claim of recorded clicks on flattened media.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-90, CC-92

## Source references

- Requirements · CCP-025, CCP-039, CCP-B01
- Production · PROD-14, PROD-15, PROD-39
- Comparison · FCP-09
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L400–404
- PRODUCT_SPEC.md · L25, 184, 523, 525–526, 530–531
- DESIGN_SPEC.md · L124
- FEATURE_GAP_AUDIT.md · L31, 90, 92–96, 98, 143, 207, 305, 325, 339
- content-creator-pro-production-gaps.md · L170, 172, 174, 176, 178, 180–181, 183, 185, 187, 189, 191, 457, 459, 461, 463, 465, 467
- Full source crosswalk · trace/tickets.json → CC-93


---

# CC-94 · Suggest useful zooms and resolve a single camera path

CC-94  /  Engineering  /  Automation  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Generated zooms must avoid click-by-click jumps and conflicting manual moves.

## Intended outcome

A presenter can accept, change and rerun focus suggestions without losing approved work.

## Code-complete checklist

- [ ] Prioritize explicit focus markers and cluster clicks and dwells in space and time.
- [ ] Suppress incidental scrolling and infer framing strength from target spread.
- [ ] Merge nearby moves and retain readable holds and wider context.
- [ ] Apply manual then approved then inferred targets through one camera path.
- [ ] Preserve rejected suggestions and require explicit consent before replacing manual focus.
- [ ] Label reviewed visual estimates separately from recorded events.

## Acceptance and failure test

Run suggestions twice on a recording with several clicks and a manual override. Confirm no multiplied zoom, duplicate path or replaced manual decision after retiming.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-B01 · Shared capability test

Click-cluster demo produces stable focus without zooming on every click. Edits preserve manual regions. No paywall.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-92, CC-93

## Source references

- Requirements · CCP-025, CCP-B01
- Production · PROD-14, PROD-15, PROD-30
- Comparison · FCP-09
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L401–404, 471
- PRODUCT_SPEC.md · L25, 436, 520, 522, 527–529, 532
- FEATURE_GAP_AUDIT.md · L31, 90, 92–96, 98, 143, 207, 288, 305, 325
- content-creator-pro-production-gaps.md · L170, 172, 174, 176, 178, 180–181, 183, 185, 187, 189, 191, 352, 354, 356, 358, 360, 362
- Full source crosswalk · trace/tickets.json → CC-94


---

# CC-95 · Enable direct drag, selection and resize for all overlays

CC-95  /  Engineering  /  Viewer tools  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Users need free placement on the actual image without entering coordinate values or authoring keyframes.

## Intended outcome

Library drops and one-click additions produce independently movable on-canvas objects.

## Code-complete checklist

- [ ] Handle text, callout, arrow, shape, highlight, privacy region, picture, camera and video targets.
- [ ] Link viewer and timeline selection with a bounding box and Position, Animate, Duplicate, Delete and More.
- [ ] Preserve image and video proportions on default corner resize.
- [ ] Commit a drag once for the entire visible interval and cancel transient state with Escape.
- [ ] Keep viewport pan distinct from object movement and never auto-keyframe on seek.
- [ ] Hide bounding boxes, snapping marks and handles from delivery.

## Acceptance and failure test

Drag a logo between arbitrary positions, then cancel a second drag. Verify one undo item, identical output across viewer magnifications and no exported guides.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-053 · Shared capability test

Move a timed overlay after adding slide+fade. Start/end positions update. Resize output. Save/reopen and Undo preserve intended placement.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-39, CC-81, CC-84

## Source references

- Requirements · CCP-053, CCP-B05
- Production · PROD-25, PROD-26
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L323, 410–412
- PRODUCT_SPEC.md · L29
- DESIGN_SPEC.md · L137, 139, 141, 143, 145
- FEATURE_GAP_AUDIT.md · L35, 120, 122–127, 309, 353
- content-creator-pro-production-gaps.md · L297, 299, 301, 303, 305, 307–308, 310, 312, 314, 316, 318
- Full source crosswalk · trace/tickets.json → CC-95


---

# CC-96 · Edit placement, layer order and attachment space

CC-96  /  Engineering  /  Viewer tools  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

A source-linked callout should follow a zoom while a frame title remains still.

## Intended outcome

Users can select overlapping objects, switch attachment and recover offscreen content.

## Code-complete checklist

- [ ] Store composition-space rest pose, anchor, size, crop, angle and layer order.
- [ ] Expose element list, lock, group, individual child selection, arrange, duplicate and remove.
- [ ] Offer numeric editing, nudge, optional snapping, alignment and safe-area guides.
- [ ] Switch Stay on screen and Attach to recording while preserving visible pose.
- [ ] Default captions, titles and PiP to the frame and distinguish object tracking from coordinate attachment.
- [ ] Provide Reset position and Bring back into view.

## Acceptance and failure test

Place an arrow over a sidebar and a title above it. Zoom, change anchor, lock the foreground and select the lower layer. Confirm no pose jump and recovery of an offscreen object.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-92, CC-95

## Source references

- Requirements · CCP-043, CCP-053, CCP-B05
- Production · PROD-25, PROD-26
- Comparison · FCP-12
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L286, 400–401, 410
- PRODUCT_SPEC.md · L29, 602
- DESIGN_SPEC.md · L94, 96, 137, 139, 141, 143, 145
- FEATURE_GAP_AUDIT.md · L35, 120, 122–127, 210, 309, 343, 353
- content-creator-pro-production-gaps.md · L297, 299, 301, 303, 305, 307–308, 310, 312, 314, 316, 318
- Full source crosswalk · trace/tickets.json → CC-96


---

# CC-97 · Provide independent Enter, During and Exit animation

CC-97  /  Engineering  /  Motion graphics  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

A beginner should be able to combine a slide and fade while keeping the chosen resting position.

## Intended outcome

One action applies an editable preset with live preview and no manual keyframes.

## Code-complete checklist

- [ ] Supply Enter choices None, Fade, Slide, Slide + fade, Pop and Gentle zoom.
- [ ] Supply During choices Still, Drift, Pulse and Move A to B.
- [ ] Supply Exit choices None, Fade, Slide, Slide + fade and Shrink.
- [ ] Support rise, draw and typewriter where applicable with direction, intensity, speed and duration.
- [ ] Interpolate offset and opacity together relative to rest pose with ghost start and draggable endpoints.
- [ ] Expose advanced curves and keyframes plus Remove animation and use the same CPU render evaluation in preview and export.

## Acceptance and failure test

Apply Slide + fade to a label, drag its resting position and reopen. Verify the new endpoint persists, removing motion keeps position and exported effects ignore UI reduced-motion settings.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-96

## Source references

- Requirements · CCP-043, CCP-053
- Production · PROD-26, PROD-41
- Comparison · FCP-09
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L329, 406, 410
- PRODUCT_SPEC.md · L192, 601, 605
- DESIGN_SPEC.md · L147, 149, 151–155, 157, 159, 161, 163
- FEATURE_GAP_AUDIT.md · L120, 122–127, 207, 221, 223, 225, 343, 353
- content-creator-pro-production-gaps.md · L308, 310, 312, 314, 316, 318, 479, 481, 483, 485, 487, 489
- Full source crosswalk · trace/tickets.json → CC-97


---

# CC-98 · Fit animation handles to the visible interval

CC-98  /  Engineering  /  Motion graphics  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Silently clamping entry and exit durations makes short graphics difficult to control.

## Intended outcome

One timeline clip exposes start, hold and end with clear feedback on timing conflicts.

## Code-complete checklist

- [ ] Initialize visibility from the selection and move phases with the clip body.
- [ ] Attach Enter to the start and Exit to the end with independent drag handles.
- [ ] Fit unlocked phases proportionally on a short clip and display adjusted values.
- [ ] Preserve locked durations and explain impossible fits without modifying them.
- [ ] Link optional sounds to the entrance separately and expose custom timing without arbitrary ceilings.

## Acceptance and failure test

On 18–25 s use a 0.4 s entrance and 0.3 s exit. Verify boundaries at 18.4 and 24.7. Trim below 0.7 s with both locked and confirm an actionable conflict.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-82, CC-97

## Source references

- Requirements · CCP-020, CCP-053
- Production · PROD-26, PROD-28
- Comparison · FCP-09
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L410, 445
- DESIGN_SPEC.md · L147, 149, 151–155, 157, 159, 161, 163
- FEATURE_GAP_AUDIT.md · L120, 122–127, 207, 320, 353
- content-creator-pro-production-gaps.md · L308, 310, 312, 314, 316, 318, 330, 332, 334, 336, 338, 340
- Full source crosswalk · trace/tickets.json → CC-98


---

# CC-99 · Ship editable broadcast groups and callout templates

CC-99  /  Engineering  /  Motion graphics  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

The reference graphics should be usable offline with the user's own wording and media.

## Intended outcome

A single click adds an editable group that can be dragged, restyled and saved for reuse.

## Code-complete checklist

- [ ] Use Templates, Create and My graphics in the existing asset panel with a route to custom animation.
- [ ] Provide original lower third, headline, topic ribbon, Up next card, corner mark and split comparison.
- [ ] Expose headline accent strip, logo slot, padding, thumbnail, divider, crop, border, title and reveal properties as applicable.
- [ ] Support editable arrows, rings, steps, connectors, labels, shapes, highlighters, underlines and metric/result cards.
- [ ] Group native text, shapes and media under one timeline object with editable children.
- [ ] Wrap long text and warn about unresolved overflow without silent truncation.

## Acceptance and failure test

Add a headline with a long name and emoji, reposition and animate it, then switch to portrait. Verify editable children, reversible reflow and no cropped text or missing media disguised as ready.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-027 · Shared capability test

Edit long headline text without silent truncation. Move and retime the group. Resize the project. Children, animation and final export remain editable and correct.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-96, CC-97

## Source references

- Requirements · CCP-027, CCP-043, CCP-B05
- Production · PROD-25, PROD-26, PROD-41
- Comparison · FCP-10
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L410–412, 578
- PRODUCT_SPEC.md · L29, 33, 190, 263, 265, 267, 445, 597, 599–600
- DESIGN_SPEC.md · L86, 93, 130, 167, 169, 171–178, 180
- FEATURE_GAP_AUDIT.md · L35, 120, 122–127, 208, 309, 327, 343
- content-creator-pro-production-gaps.md · L297, 299, 301, 303, 305, 307–308, 310, 312, 314, 316, 318, 479, 481, 483, 485, 487, 489
- Full source crosswalk · trace/tickets.json → CC-99


---

# CC-100 · Create title cards, endings and exportable chapters

CC-100  /  Engineering  /  Motion graphics  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Creators need reusable openings, results and endings with chapter navigation tied to the actual edit.

## Intended outcome

Reordered or retimed presentations produce the intended cards and chapter timestamps.

## Code-complete checklist

- [ ] Create editable intro, end, chapter and before/after result groups.
- [ ] Distinguish duration-changing cards from graphics placed above existing picture.
- [ ] Store chapter names and source-linked or fixed positions.
- [ ] Recompute and order chapter markers after cuts, insertion and layout changes.
- [ ] Export a readable chapter list and supported metadata without forced branding.

## Acceptance and failure test

Insert a title before chapter two, remove its neighboring clip and reopen. Verify expected chapter time updates and flag any missing anchor rather than writing a false timestamp.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-86, CC-99

## Source references

- Requirements · CCP-027, CCP-028, CCP-B07
- Production · PROD-25, PROD-42
- Comparison · FCP-06, FCP-10
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L410–412
- PRODUCT_SPEC.md · L31, 190, 244, 246–252, 254, 578
- DESIGN_SPEC.md · L167, 169, 171–178, 180
- FEATURE_GAP_AUDIT.md · L37, 120, 122–127, 204, 208, 311, 327–328
- content-creator-pro-production-gaps.md · L297, 299, 301, 303, 305, 307, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-100


---

# CC-101 · Support every background and frame control

CC-101  /  Engineering  /  Compositor  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Every available treatment should render consistently in previews and exported files without paid presets.

## Intended outcome

A user can frame any recording with an imported or included background and change it later.

## Code-complete checklist

- [ ] Offer flat color, gradient, supplied wallpaper and custom still or animated backgrounds.
- [ ] Maintain source references, animation time and missing-media recovery.
- [ ] Provide independent blur, opacity, border color and width, padding, radius and shadow.
- [ ] Implement crop, Fit and Fill with correct aspect handling and no distortion.
- [ ] Share geometry and color evaluation between CPU preview and export.

## Acceptance and failure test

Use an animated background under a cropped window, save and reopen and compare outputs. Remove the background file and require relink rather than silent blank substitution.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-B04 · Shared capability test

Every bundled background and custom image exports at every supported quality without premium restrictions.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-84, CC-96

## Source references

- Requirements · CCP-026, CCP-B04
- Production · PROD-27
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L286, 412
- PRODUCT_SPEC.md · L28, 607, 609–610
- DESIGN_SPEC.md · L96
- FEATURE_GAP_AUDIT.md · L34, 120, 122–127, 308, 326
- content-creator-pro-production-gaps.md · L319, 321, 323, 325, 327, 329
- Full source crosswalk · trace/tickets.json → CC-101


---

# CC-102 · Preserve independent aspect-ratio variants

CC-102  /  Engineering  /  Compositor  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

One landscape recording needs multiple destination-specific layouts without overwriting earlier choices.

## Intended outcome

The user switches between source, landscape, portrait and square layouts with editable framing per version.

## Code-complete checklist

- [ ] Support source, 16:9, 9:16, 1:1, 4:5, 4:3 and supported custom shapes.
- [ ] Duplicate a layout without duplicating source footage.
- [ ] Retain each variant's crop, framing, camera, graphics and caption positions.
- [ ] Recompute safe areas and offer reversible reflow while preserving manual pins.
- [ ] Keep proxy quality and viewport size independent of final dimensions.

## Acceptance and failure test

Create portrait and square copies, change a crop in one and reopen all versions. Confirm the original is intact and ambiguous cropping prompts review.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-026 · Shared capability test

Reframe the same project into three layouts. Captions and camera do not cover the selected target.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-101

## Source references

- Requirements · CCP-026, CCP-028, CCP-B04
- Production · PROD-27, PROD-42
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L401–404, 412, 469
- PRODUCT_SPEC.md · L28, 184, 611
- DESIGN_SPEC.md · L95
- FEATURE_GAP_AUDIT.md · L34, 120, 122–127, 308, 326, 328
- content-creator-pro-production-gaps.md · L319, 321, 323, 325, 327, 329, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-102


---

# CC-103 · Edit the independent live webcam layout after recording

CC-103  /  Engineering  /  Camera composition  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

The clean camera track must reopen in its recorded position without requiring manual assembly or showing a second face.

## Intended outcome

A presenter can move, hide, reshape or swap the live inset while retaining the synchronized sources.

## Code-complete checklist

- [ ] Load clean screen and camera with recorded layout events and exclude the flattened take from the editable layer stack.
- [ ] Apply timestamped live repositioning to the composed take independently of recording audio.
- [ ] Support circle, square, rounded rectangle and wide shapes with size, crop, mirror, corner snap and free placement.
- [ ] Switch screen-only, presenter-only, both, swap and side-by-side.
- [ ] Keep audio timing independent of camera placement and activation.
- [ ] Preserve gaps and distinguish absent, disabled and baked-in camera imagery.

## Acceptance and failure test

Reposition the inset while recording, stop and remove it in the editor. Confirm the old face disappears, the standalone take retains the live pose and an off camera never opens.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-78, CC-95, CC-102

## Source references

- Requirements · CCP-013, CCP-026, CCP-048
- Production · PROD-12, PROD-27
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L59, 369, 401, 412
- PRODUCT_SPEC.md · L146, 148, 150, 152, 154, 156, 434, 481, 612–613
- DESIGN_SPEC.md · L90, 127, 165, 202, 204, 206, 208, 210
- FEATURE_GAP_AUDIT.md · L81, 83–86, 88, 313, 326, 348
- content-creator-pro-production-gaps.md · L145, 147, 149, 151, 153, 155, 319, 321, 323, 325, 327, 329
- Full source crosswalk · trace/tickets.json → CC-103


---

# CC-104 · Layer multiple imported video insets with explicit sound

CC-104  /  Engineering  /  Camera composition  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

An inserted demonstration video rarely shares the original recording clock.

## Intended outcome

Users can place and time additional comparisons without affecting main narration.

## Code-complete checklist

- [ ] Choose actual imported video sources from the PiP action.
- [ ] Specify independent offset, source trim, visible duration and shape.
- [ ] Retain primary narration by default with opt-in inset sound.
- [ ] Support multiple insets and side-by-side demonstrations with explicit layer order.
- [ ] Explain real resource limitations and use proxies without an application count quota.

## Acceptance and failure test

Add two clips of different lengths with speech. Verify only selected audio plays, and a missing inset offers relink without shifting the other clip or the voice.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-85, CC-103

## Source references

- Requirements · CCP-022, CCP-026, CCP-051
- Production · PROD-12, PROD-22, PROD-27
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L395, 410–412
- PRODUCT_SPEC.md · L33, 146, 148, 150, 152, 154, 156
- DESIGN_SPEC.md · L127, 165, 268
- FEATURE_GAP_AUDIT.md · L81, 83–86, 88, 322, 326, 351
- content-creator-pro-production-gaps.md · L145, 147, 149, 151, 153, 155, 264, 266, 268, 270, 272, 274, 319, 321, 323, 325, 327, 329
- Full source crosswalk · trace/tickets.json → CC-104


---

# CC-105 · Resolve conflicts among focus, captions, graphics and PiP

CC-105  /  Engineering  /  Layout automation  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

An automatic zoom can hide the very control a presenter is demonstrating.

## Intended outcome

A reversible layout action keeps critical targets visible while respecting deliberate placement.

## Code-complete checklist

- [ ] Evaluate safe areas against target bounds, captions, graphics and camera for each active interval.
- [ ] Offer Shrink while zooming, Avoid captions and Fit around captions and camera.
- [ ] Reposition or shrink the inset and reflow captions when enabled.
- [ ] Prefer a side-by-side alternative when an inset cannot fit.
- [ ] Respect manual pins, allow disabling avoidance and expose unresolved conflicts.
- [ ] Store changes per layout and make them undoable.

## Acceptance and failure test

Focus a sidebar beneath a camera and two-line caption, then repeat in portrait. Verify readable controls, restore the original layout and surface conflicting pinned items for review.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-92, CC-99, CC-102, CC-103

## Source references

- Requirements · CCP-025, CCP-026, CCP-048, CCP-B02
- Production · PROD-12, PROD-14, PROD-17, PROD-27
- content-creator-pro-engineering-guide.html#l06
- content-creator-pro-engineering-plan.md · L401–404, 412, 430, 469
- PRODUCT_SPEC.md · L26, 528, 551, 613
- FEATURE_GAP_AUDIT.md · L32, 306, 325–326, 348
- content-creator-pro-production-gaps.md · L145, 147, 149, 151, 153, 155, 170, 172, 174, 176, 178, 180, 206, 208, 210, 212, 214, 216, 319, 321, 323, 325, 327, 329
- Full source crosswalk · trace/tickets.json → CC-105


---

# CC-106 · Manage verified local speech model packs

CC-106  /  Engineering  /  Speech runtime  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

A first-time user needs a working speech model without dependency setup or mandatory online accounts.

## Intended outcome

Model installation, replacement, offline import and removal are explicit and recoverable.

## Code-complete checklist

- [ ] Present Fast, Balanced and Accurate with a recommended choice and language coverage.
- [ ] Publish signed manifests with model ID, license, runtime compatibility, digest, disk and memory needs.
- [ ] Request consent before network access and support local file import.
- [ ] Stage resumable downloads, verify signatures and bytes and test a known phrase offline before activation.
- [ ] Retain the prior working model after interruption or failure.
- [ ] Provide local cache status and deletion with dependency warnings.

## Acceptance and failure test

Interrupt a download, import a corrupted pack and then use a valid offline copy. Verify rollback, no unsolicited network calls and ordinary editing without a model.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-017 · Shared capability test

With networking disabled after setup, record, caption, clean, edit and export successfully without sign-in.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-34, CC-54

## Source references

- Requirements · CCP-017, CCP-B02
- Production · PROD-16
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L414, 416–422, 651
- PRODUCT_SPEC.md · L26, 415, 417, 419, 421, 423, 425, 545
- FEATURE_GAP_AUDIT.md · L32, 306, 317
- content-creator-pro-production-gaps.md · L195, 197, 199, 201, 203, 205
- Full source crosswalk · trace/tickets.json → CC-106


---

# CC-107 · Transcribe selected narration with whisper.cpp on CPU

CC-107  /  Engineering  /  Speech runtime  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Local recognition must operate on the intended voice and never silently upload audio.

## Intended outcome

The user can run, cancel and retry local transcription on CPU with a selected or detected language.

## Code-complete checklist

- [ ] Package the CPU worker independently of CUDA, Metal and MLX.
- [ ] Expose a narration source selector and identify mixed-only imports.
- [ ] Convert a copy to mono 16 kHz and retain sample offsets to original media.
- [ ] Support chosen language and automatic detection independently of UI locale.
- [ ] Use cancellable revisioned jobs and preserve prior transcript until verified completion.
- [ ] Return silence and model-load failures as explicit states.

## Acceptance and failure test

With networking disabled, select mic over system dialogue and transcribe it. Cancel mid-run and confirm no mixed or partial replacement of existing text.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-106

## Source references

- Requirements · CCP-016, CCP-017, CCP-B02
- Production · PROD-16, PROD-34
- Comparison · FCP-18
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L422–423
- PRODUCT_SPEC.md · L26, 183, 220, 222, 224, 226, 228, 371, 375, 543, 546–547, 654
- DESIGN_SPEC.md · L128
- FEATURE_GAP_AUDIT.md · L32, 100, 102–109, 216, 287, 306, 316–317
- content-creator-pro-production-gaps.md · L195, 197, 199, 201, 203, 205, 399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-107


---

# CC-108 · Align words across chunk boundaries and retain uncertainty

CC-108  /  Engineering  /  Speech alignment  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Analysis chunks can duplicate words or lose the timing needed for edits.

## Intended outcome

Each source word carries an immutable identity and a traceable location in original audio.

## Code-complete checklist

- [ ] Chunk long speech with overlapping context.
- [ ] Resolve duplicate overlaps by word and time alignment while preserving deliberate repetitions.
- [ ] Store source and word IDs, estimated bounds, language and confidence with speakers only where known.
- [ ] Express alignment in original sample time and map it to clip instances.
- [ ] Surface low confidence and offer manual repair.
- [ ] Qualify proper names, accents, acronyms and technical terms.

## Acceptance and failure test

Place a repeated name at a chunk boundary and a code term after silence. Verify real repetitions persist, spurious overlaps disappear and uncertain times stay reviewable.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-107

## Source references

- Requirements · CCP-023, CCP-B02
- Production · PROD-16, PROD-17, PROD-18
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L423–424
- PRODUCT_SPEC.md · L26
- FEATURE_GAP_AUDIT.md · L32, 306, 323
- content-creator-pro-production-gaps.md · L195, 197, 199, 201, 203, 205–206, 208, 210, 212, 214, 216–217, 219, 221, 223, 225, 227
- Full source crosswalk · trace/tickets.json → CC-108


---

# CC-109 · Edit caption wording and repair untimed legacy cues

CC-109  /  Engineering  /  Transcript editor  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Text correction must remain distinct from media deletion, particularly for old manual captions lacking word timings.

## Intended outcome

Users can find and correct speech and resolve partially clipped cues without invented word boundaries.

## Code-complete checklist

- [ ] Store correction layers for word, phrase and timing changes without mutating source words.
- [ ] Allow cue creation, search, split, replacement, removal and restoration.
- [ ] Distinguish caption-text deletion from a cut to the underlying video.
- [ ] Mark legacy cues with empty word arrays for alignment or correction when partially cut.
- [ ] Surface unresolved fragments before finished subtitle and transcript delivery.
- [ ] Persist original, edited and unresolved states across restart.

## Acceptance and failure test

Cut through a manual cue with words set to an empty array. Confirm the full stale sentence cannot silently appear in finished text and an explicit repair survives reopen.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-108

## Source references

- Requirements · CCP-023, CCP-049, CCP-B02
- Production · PROD-17, PROD-18
- Comparison · FCP-18
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L424–430, 675
- PRODUCT_SPEC.md · L26, 543, 548
- FEATURE_GAP_AUDIT.md · L32, 53, 55, 100, 102–109, 216, 306, 323, 349
- content-creator-pro-production-gaps.md · L206, 208, 210, 212, 214, 216–217, 219, 221, 223, 225, 227
- Full source crosswalk · trace/tickets.json → CC-109


---

# CC-110 · Cut and restore video through transcript selections

CC-110  /  Engineering  /  Transcript editor  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Text editing must produce a synchronized nondestructive timeline edit.

## Intended outcome

Deleting a sentence removes the corresponding action, and restoring it recovers every attached item.

## Code-complete checklist

- [ ] Map text selections to clip-instance source intervals and highlight edited sequence scope.
- [ ] Disambiguate repeated words and overlapping speakers or takes.
- [ ] Generate one transaction for screen, voice, camera, system audio, cursor, captions and connected cues.
- [ ] Show removed text with Restore this sentence and group undo.
- [ ] Rebuild visible text after split, reorder, insert, speed or hold changes.
- [ ] Require review for uncertain or reversed passages.

## Acceptance and failure test

Cut one of two occurrences of the same sentence after a speed change. Confirm only that occurrence disappears from output, then restore it and verify every linked event.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-023 · Shared capability test

Delete and restore a sentence. Picture, camera, voice, cursor and captions remain synchronized.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-82, CC-108, CC-109

## Source references

- Requirements · CCP-003, CCP-023
- Production · PROD-18, PROD-23
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L387, 424–428
- PRODUCT_SPEC.md · L543, 549
- FEATURE_GAP_AUDIT.md · L100, 102–109, 303, 323
- content-creator-pro-production-gaps.md · L217, 219, 221, 223, 225, 227, 275, 277, 279, 281, 283, 285
- Full source crosswalk · trace/tickets.json → CC-110


---

# CC-111 · Export original and finished transcripts without rendering video

CC-111  /  Engineering  /  Transcript delivery  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Users need readable words from a finished presentation as well as an untouched source transcript.

## Intended outcome

One Export transcript action produces the chosen text scope offline.

## Code-complete checklist

- [ ] Place TXT beside subtitle export and default to UTF-8 Finished edit with optional timestamps.
- [ ] Offer explicit Original recording scope preserving source order and language.
- [ ] Rebuild finished text from retained occurrences including spoken inserts, repeats and retimes.
- [ ] Exclude deleted speech, silent graphics, music and invented connective words.
- [ ] Label sources, take filenames and available speakers where ambiguous and mark low confidence.
- [ ] Support Markdown chapters and word-timed JSON without a video render.
- [ ] Offer local generation when speech data is absent.

## Acceptance and failure test

Reorder and join two takes and disable the video encoder. Export both scopes and compare Unicode, IDs and times. A missing transcript must prompt generation instead of producing an empty success.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-049 · Shared capability test

Cut, retime, reorder and join recordings: TXT includes only retained words in edited order with correct optional timestamps. Original scope preserves original text. Export succeeds without video rendering.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-28, CC-109, CC-110

## Source references

- Requirements · CCP-023, CCP-049
- Production · PROD-18
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L424–428, 637, 675
- PRODUCT_SPEC.md · L461, 463, 465, 467, 543
- DESIGN_SPEC.md · L230, 232, 234, 236
- FEATURE_GAP_AUDIT.md · L100, 102–109, 323, 349
- content-creator-pro-production-gaps.md · L217, 219, 221, 223, 225, 227
- Full source crosswalk · trace/tickets.json → CC-111


---

# CC-112 · Provide eight editable offline caption styles

CC-112  /  Engineering  /  Caption rendering  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

The same source words must support plain subtitles and word-aware visual treatment.

## Intended outcome

Users can change the visual style and placement for one caption or the full track without changing the words.

## Code-complete checklist

- [ ] Ship Plain, Dark plate, High contrast, Minimal, Large social, Phrase emphasis, Word highlight and Karaoke.
- [ ] Expose editable fonts, size, contrast, placement and emphasis timing.
- [ ] Resolve karaoke from aligned words and flag cues that require alignment.
- [ ] Wrap and reflow by aspect while respecting safe areas, focus and camera.
- [ ] Offer This caption and All captions with reversible positioning.
- [ ] Use the shared shaped-text renderer in preview and burned-in video.

## Acceptance and failure test

Render every preset offline on portrait and landscape copies. Verify accent marks and word changes survive retiming, and an unaligned cue never receives fictitious karaoke timing.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-B02 · Shared capability test

After cuts and speed changes, captions and SRT match the final video. All included styles work offline without payment.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-105, CC-109

## Source references

- Requirements · CCP-053, CCP-B02
- Production · PROD-17, PROD-26
- Comparison · FCP-18
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L286, 410, 430
- PRODUCT_SPEC.md · L26, 183, 550–551
- DESIGN_SPEC.md · L128
- FEATURE_GAP_AUDIT.md · L32, 53, 55, 100, 102–109, 216, 306, 353
- content-creator-pro-production-gaps.md · L206, 208, 210, 212, 214, 216, 308, 310, 312, 314, 316, 318
- Full source crosswalk · trace/tickets.json → CC-112


---

# CC-113 · Import and deliver timed SRT and WebVTT tracks

CC-113  /  Engineering  /  Subtitle interchange  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Plain sidecars require validated timing and selectable language tracks independently of visual styling.

## Intended outcome

A user can import, correct and export synchronized subtitle files with or without burn-in.

## Code-complete checklist

- [ ] Parse supported SRT and WebVTT inputs with encoding and cue diagnostics.
- [ ] Retain independently selectable language tracks separate from UI and spoken language.
- [ ] Expose Finished edit and Original recording scope with labeled time bases.
- [ ] Rebuild cue positions after cuts, reorders, speed changes and spoken inserts.
- [ ] Validate monotonic positive cue ranges and Unicode and explain unsupported style loss.
- [ ] Offer sidecars alone or alongside rendered captions without requiring translation.

## Acceptance and failure test

Round-trip bilingual captions after a sentence cut. Parse both outputs independently and verify deleted words stay absent in the edited version. Report malformed cue times before writing.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-109, CC-110, CC-112

## Source references

- Requirements · CCP-028, CCP-B02
- Production · PROD-17, PROD-42
- Comparison · FCP-18
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L428–430, 637, 675
- PRODUCT_SPEC.md · L26, 461, 463, 465, 467, 552–554, 624
- DESIGN_SPEC.md · L230, 232, 234, 236
- FEATURE_GAP_AUDIT.md · L32, 53, 55, 100, 102–109, 216, 306, 328
- content-creator-pro-production-gaps.md · L206, 208, 210, 212, 214, 216, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-113


---

# CC-114 · Qualify iTT and CEA-608 separately by output profile

CC-114  /  Engineering  /  Subtitle interchange  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Professional caption formats have container, timing and representation constraints that ordinary text exports cannot prove.

## Intended outcome

Users see precisely which caption combinations are supported and what will be lost.

## Code-complete checklist

- [ ] Document qualified import and output containers for each family.
- [ ] Validate actual encoding, character repertoire, line structure and presentation rules.
- [ ] Surface unsupported features and conversion losses before export.
- [ ] Provide explicit conversion or cancellation where possible.
- [ ] Test generated outputs with independent validators and players.

## Acceptance and failure test

Run valid and unrepresentable caption examples against each declared profile. Reject unsupported combinations without overwriting the previous file.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-113

## Source references

- Requirements · CCP-028, CCP-B02
- Production · PROD-17, PROD-42
- Comparison · FCP-18
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L430, 637
- PRODUCT_SPEC.md · L26
- FEATURE_GAP_AUDIT.md · L32, 216, 306, 328
- content-creator-pro-production-gaps.md · L206, 208, 210, 212, 214, 216, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-114


---

# CC-115 · Detect pauses and acoustic hesitations independently of text

CC-115  /  Engineering  /  Speech analysis  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

A normal transcript may omit hesitation sounds entirely.

## Intended outcome

Untranscribed fillers and long quiet intervals can be proposed for review on CPU.

## Code-complete checklist

- [ ] Separate speech activity and pause segmentation from a dedicated acoustic hesitation pass.
- [ ] Fuse candidate times with aligned words and visible screen activity.
- [ ] Include uh, um, er, hmm, hmmm, mm, mmm, humm and context-dependent oh.
- [ ] Avoid duplicate detections of the same sound and retain why each interval was suggested.
- [ ] Keep enough surrounding audio to review potential boundary errors.
- [ ] Persist source anchors and analysis version independently of any accepted cut.

## Acceptance and failure test

Analyze examples where ASR omits a prolonged hum and where a silent interface is loading. Confirm both are considered without automatically cutting either.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-41, CC-108

## Source references

- Requirements · CCP-017, CCP-B06
- Production · PROD-19
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L432–436
- PRODUCT_SPEC.md · L30, 220, 222, 224, 226, 228, 557, 559–561
- FEATURE_GAP_AUDIT.md · L36, 100, 102–109, 310, 317
- content-creator-pro-production-gaps.md · L228, 230, 232, 234, 236, 238
- Full source crosswalk · trace/tickets.json → CC-115


---

# CC-116 · Calibrate conservative cleanup for meaning and screen action

CC-116  /  Engineering  /  Speech quality  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

A misplaced deletion can change the presenter's message or remove a necessary explanation.

## Intended outcome

Natural cleanup protects deliberate interjections while offering a more aggressive review option.

## Code-complete checklist

- [ ] Build consented annotated positive and protected examples by supported language.
- [ ] Combine speech context, clicks, markers, screen changes and reading or loading time.
- [ ] Preserve meaningful oh, thoughtful hmm, acronyms and quoted fillers.
- [ ] Offer Natural by default and Tighter with explicit confidence bands.
- [ ] Route unqualified languages and uncertain events to review only.
- [ ] Report false removals separately from misses and word error rate.
- [ ] Require zero deletions in the protected regression set before enabling automatic acceptance.

## Acceptance and failure test

Run protected examples including “Oh, that fixed it” and “type the word um” alongside genuine fillers. Disable automatic acceptance for any failing language or threshold.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-115

## Source references

- Requirements · CCP-B06
- Production · PROD-19
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L434–437
- PRODUCT_SPEC.md · L30, 220, 222, 224, 226, 228, 437, 485, 557, 561–564
- DESIGN_SPEC.md · L269
- FEATURE_GAP_AUDIT.md · L36, 100, 102–109, 310
- content-creator-pro-production-gaps.md · L228, 230, 232, 234, 236, 238
- Full source crosswalk · trace/tickets.json → CC-116


---

# CC-117 · Preview and commit synchronized cleanup cuts

CC-117  /  Engineering  /  Speech editing  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Even correct detections can clip consonants or cause clicks when converted to media edits.

## Intended outcome

Users audition before and after, restore a single cut or undo the complete cleanup.

## Code-complete checklist

- [ ] Show counts, source intervals, reasons and confidence with short before/after loops.
- [ ] Pad phoneme boundaries and choose low-energy edit points.
- [ ] Add brief crossfades and preserve final duration and phase alignment.
- [ ] Apply approved cuts once to screen, camera, voice, system sound, words, pointer, music and connected graphics.
- [ ] Offer Restore here, reject and Undo all with manual protections.
- [ ] Discard stale suggestions when the project revision changes and offer a fresh analysis of the selected range.

## Acceptance and failure test

Clean a real narrated demo, reject one suggestion and restore another. Listen for clipped consonants and inspect camera sync. A delayed result from an old revision must not mutate the new edit.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-B06 · Shared capability test

Removes clear disfluencies without deleting meaningful oh or demonstrated waits. Restore any cut. No paywall.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-110, CC-116

## Source references

- Requirements · CCP-003, CCP-B06
- Production · PROD-19, PROD-23
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L436–437, 465, 471
- PRODUCT_SPEC.md · L30, 220, 222, 224, 226, 228, 485, 557, 565–568
- DESIGN_SPEC.md · L129, 269
- FEATURE_GAP_AUDIT.md · L36, 100, 102–109, 287, 303, 310
- content-creator-pro-production-gaps.md · L228, 230, 232, 234, 236, 238, 275, 277, 279, 281, 283, 285
- Full source crosswalk · trace/tickets.json → CC-117


---

# CC-118 · Clean and level narration with reversible processing

CC-118  /  Engineering  /  Audio DSP  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Peak limiting alone cannot repair hum, uneven recording levels or noise.

## Intended outcome

The user can improve intelligibility while preserving a natural synchronized voice.

## Code-complete checklist

- [ ] Build per-source hum filtering, mild denoise, EQ, voice isolation, leveling and peak protection.
- [ ] Expose Voice clarity with advanced parameters and complete bypass.
- [ ] Compare a CPU RNNoise candidate to bypass on quiet and noisy speech.
- [ ] Measure and compensate algorithm delay.
- [ ] Compare level-matched preview and master for pumping, clipped phonemes and excess silence.
- [ ] Preserve source samples and editable settings.

## Acceptance and failure test

Mix an uneven noisy mic with unprocessed system audio. Verify consonants and cue alignment, no clipping and exact return to the unprocessed voice on bypass.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-021 · Shared capability test

Noisy and uneven narration improves intelligibility without clipped phonemes or unintended silence. Bypass restores source.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-52

## Source references

- Requirements · CCP-021
- Production · PROD-20
- Comparison · FCP-17
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L288, 439–441, 676
- PRODUCT_SPEC.md · L182, 586, 588, 649
- FEATURE_GAP_AUDIT.md · L100, 102–109, 215, 321
- content-creator-pro-production-gaps.md · L239, 241, 243, 245, 247, 249
- Full source crosswalk · trace/tickets.json → CC-118


---

# CC-119 · Arrange music and effects using editable waveform lanes

CC-119  /  Engineering  /  Audio timeline  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Narration, computer sound, music and effects need independent timing and level controls.

## Intended outcome

Users can drag audio, adjust trims and see or hear fades on the selected slice.

## Code-complete checklist

- [ ] Display independent role-labeled waveform lanes and source offsets.
- [ ] Support drag, insert, trim, move, delete, split and numeric sample position.
- [ ] Provide gain including above unity, mute, solo and pan per role or clip.
- [ ] Expose Fade in and Fade out handles with exact durations and clear overlap behavior.
- [ ] Keep editable envelopes aligned through linked cuts and retimes.
- [ ] Route preview and export through the same sample evaluation.

## Acceptance and failure test

Trim a music clip under narration at greater than 100% gain, move its fades and reopen. Compare preview and export and reject negative fade durations without clamping silently.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-41, CC-82

## Source references

- Requirements · CCP-002, CCP-020, CCP-040
- Production · PROD-02, PROD-28
- Comparison · FCP-17
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L288, 443
- PRODUCT_SPEC.md · L33, 230, 232, 234, 236, 583, 585–586, 590–592
- DESIGN_SPEC.md · L86
- FEATURE_GAP_AUDIT.md · L129, 131–136, 215, 302, 320, 340
- content-creator-pro-production-gaps.md · L32, 34, 36, 38, 40, 42, 330, 332, 334, 336, 338, 340
- Full source crosswalk · trace/tickets.json → CC-119


---

# CC-120 · Build beat and shot suggestions with dialogue protection

CC-120  /  Engineering  /  Audio analysis  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Music and picture cues should align without slicing a spoken word.

## Intended outcome

A creator can review rhythmic placement and scene markers individually.

## Code-complete checklist

- [ ] Extract onset candidates and a local beat grid with confidence.
- [ ] Align available shot-boundary analyses and existing edits to source positions.
- [ ] Suppress timing suggestions inside protected speech or critical UI activity.
- [ ] Present editable advisory markers with preview and rejection.
- [ ] Rebuild mapped proposals after edits without duplicating accepted cues.
- [ ] Expose Split into shots and Cut to the beat on approved markers with optional beat-grid snapping.
- [ ] Protect spoken phrases and user locks. Apply and undo each proposed edit set as a single transaction.

## Acceptance and failure test

Use known beat positions, a hard cut and a one-frame flash under speech. Confirm the real boundary is proposed and no automatic edit interrupts the word. Approve one beat on a word boundary and reject a second beat inside speech. Verify the applied cut and a full undo.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-033 · Shared capability test

Detect known shot changes. Beat edits avoid cutting spoken words and remain individually editable.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-82, CC-108, CC-119

## Source references

- Requirements · CCP-033
- Production · PROD-29
- Comparison · FCP-08
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L443–445
- PRODUCT_SPEC.md · L178
- FEATURE_GAP_AUDIT.md · L129, 131–136, 206, 333
- content-creator-pro-production-gaps.md · L341, 343, 345, 347, 349, 351
- Full source crosswalk · trace/tickets.json → CC-120


---

# CC-121 · Fit music to scope and duck only beneath chosen speech

CC-121  /  Engineering  /  Audio DSP  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Long or short beds require seamless fitting, and only the selected voice should drive default ducking.

## Intended outcome

Music fits the highlighted time, fades smoothly and stays below speech without pumping on effects.

## Code-complete checklist

- [ ] Trim or loop beds with beat-aware crossfades and adjustable fades.
- [ ] Show Music level and Keep music below my voice with a selectable narration key.
- [ ] Generate an editable gain envelope from selected speech with latency compensation.
- [ ] Exclude system and sound-effect roles from default triggering.
- [ ] Recompute managed envelopes after a time or narration edit while preserving manual changes.
- [ ] Prevent accidental loud transients in the final mix.

## Acceptance and failure test

Place a short bed beneath a long sentence and play a snap during silence. Verify the music ducks only under narration, loop boundaries remain smooth and the level returns after speech.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-020 · Shared capability test

Music fades and ducks after timeline edits. Cue remains attached. Export has no clipping or abrupt loop boundary.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-118, CC-119, CC-120

## Source references

- Requirements · CCP-002, CCP-020
- Production · PROD-02, PROD-28
- Comparison · FCP-17
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L288, 443, 467
- PRODUCT_SPEC.md · L230, 232, 234, 236, 372, 484, 587, 589, 669
- FEATURE_GAP_AUDIT.md · L129, 131–136, 215, 302, 320
- content-creator-pro-production-gaps.md · L32, 34, 36, 38, 40, 42, 330, 332, 334, 336, 338, 340
- Full source crosswalk · trace/tickets.json → CC-121


---

# CC-122 · Route subroles and export recoverable channel stems

CC-122  /  Engineering  /  Audio routing  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Independent stems must retain all intended sound exactly once under a documented mastering policy.

## Intended outcome

A user can export selected buses and rebuild the intended mix.

## Code-complete checklist

- [ ] Represent role, subrole, bus, channel layout, gain and routing explicitly.
- [ ] Validate channel compatibility and prevent circular or duplicate sends.
- [ ] Export aligned pre-master stems with common start, sample rate and length.
- [ ] Define how ducking, latency and nonlinear limiting are handled in recombination.
- [ ] Record routing and level metadata for the receiver.
- [ ] Compare recombined stems using the published master process.
- [ ] Suggest role and subrole assignments from track metadata. Support custom categories, manual correction and saved lane order.

## Acceptance and failure test

Export multichannel narration, system, music and effects stems, recombine and compare against the reference mix. Refuse unsupported layouts or feedback loops before rendering.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## CCP-040 · Shared capability test

Recombine exported stems under the documented policy and reproduce the intended mix without missing or doubled audio.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-119, CC-121

## Source references

- Requirements · CCP-020, CCP-040
- Production · PROD-28, PROD-44
- Comparison · FCP-05, FCP-17
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L288, 443, 637
- PRODUCT_SPEC.md · L181, 583, 585, 648
- DESIGN_SPEC.md · L246
- FEATURE_GAP_AUDIT.md · L129, 131–136, 203, 215, 320, 340
- content-creator-pro-production-gaps.md · L330, 332, 334, 336, 338, 340, 512, 514, 516, 518, 520, 522
- Full source crosswalk · trace/tickets.json → CC-122


---

# CC-123 · Curate licensed sound cues and music moods with credits

CC-123  /  Engineering  /  Audio content  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Reusable source sounds require redistribution rights and traceable provenance.

## Intended outcome

A user can audition and attach a restrained snap or music bed and retain the required credits.

## Code-complete checklist

- [ ] Supply original or reviewed redistributable finger snap, pop, whoosh, soft impact, confirmation and riser.
- [ ] Offer Calm focus, Serious tension and Confident progress and evaluate the proposed Punchy launch variation.
- [ ] Store title, author, URL, license, version, digest, duration, loudness and required attribution.
- [ ] Reject unverified assets and licenses restricted to finished-video use when bundling raw media.
- [ ] Normalize peaks, preserve speech headroom and allow pre-placement audition.
- [ ] Attach optional cues to source clicks, words or entrances with editable offsets.
- [ ] Export copyable credits and a companion file without a watermark.

## Acceptance and failure test

Move and trim a click-linked snap and verify its transient and credit. Exclude an asset with an invalid digest or unconfirmed redistribution rights without blocking user recordings.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-119

## Source references

- Requirements · CCP-020, CCP-027, CCP-B07
- Production · PROD-28, PROD-29
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L443–445, 466–467, 637
- PRODUCT_SPEC.md · L31, 230, 232, 234, 236, 244, 246–252, 254, 256, 258, 260, 591, 593–595, 658–662
- FEATURE_GAP_AUDIT.md · L37, 129, 131–136, 311, 320, 327
- content-creator-pro-production-gaps.md · L330, 332, 334, 336, 338, 340–341, 343, 345, 347, 349, 351
- Full source crosswalk · trace/tickets.json → CC-123


---

# CC-124 · Build stable recipe identities and immutable analysis inputs

CC-124  /  Engineering  /  Automation core  /  Lesson 08 · Make one click safe to repeat

## What this covers

A change to parameters or project revision must not create another copy of an existing automation.

## Intended outcome

Each user action targets a known range and can update its own managed objects safely.

## Code-complete checklist

- [ ] Resolve the selected moment, clip, playhead duration or explicitly authorized whole video.
- [ ] Capture immutable media, source anchors, target occurrence, layout variant and revision.
- [ ] Derive stable identity from recipe kind, target instance, anchors and variant independent of mutable revisions.
- [ ] Store input revision, model version and parameter digest separately.
- [ ] Return candidates with reason, evidence, affected tracks and source bounds.
- [ ] Ask only for missing required targets in the viewer.

## Acceptance and failure test

Vary strength on the same selection and verify stable identity. Duplicate a source occurrence and ensure the two instances do not overwrite each other. Reject empty scope.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-34, CC-81, CC-86

## Source references

- Requirements · CCP-003, CCP-019, CCP-050
- Production · PROD-23, PROD-30
- content-creator-pro-engineering-guide.html#l08
- content-creator-pro-engineering-plan.md · L447, 449–457
- PRODUCT_SPEC.md · L123, 125, 127, 129–142, 144, 208, 579
- DESIGN_SPEC.md · L133
- FEATURE_GAP_AUDIT.md · L138, 140–141, 151, 303, 319, 350
- content-creator-pro-production-gaps.md · L275, 277, 279, 281, 283, 285, 352, 354, 356, 358, 360, 362
- Full source crosswalk · trace/tickets.json → CC-124


---

# CC-125 · Commit reviewed automation as one reversible transaction

CC-125  /  Engineering  /  Automation core  /  Lesson 08 · Make one click safe to repeat

## What this covers

Automatic suggestions must preserve deliberate work and avoid outdated worker results.

## Intended outcome

Rerunning an action is safe, and Undo removes only changes made by that pass.

## Code-complete checklist

- [ ] Compare managed objects by stable ID and present additions, changes and removals.
- [ ] Preserve pinned edits, manual rejections, muted cues and manual focus unless explicitly replaced.
- [ ] Validate scope, source timing, masks, audio continuity and attachments before writing.
- [ ] Reject stale project or revision results and offer a refreshed preview.
- [ ] Commit ordinary editable, reusable timeline objects as a single undo group.
- [ ] Skip history entries entirely for a no-op.
- [ ] Preserve review state across save and reopen.

## Acceptance and failure test

Run an action twice and compare object IDs and undo depth. Supersede a worker by opening another project, confirm no mutation, then undo a real change exactly once.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-54, CC-124

## Source references

- Requirements · CCP-003, CCP-019, CCP-050
- Production · PROD-23, PROD-30
- content-creator-pro-engineering-guide.html#l08
- content-creator-pro-engineering-plan.md · L453–463, 471
- PRODUCT_SPEC.md · L123, 125, 127, 129–142, 144, 208, 488, 529, 568, 579
- DESIGN_SPEC.md · L133, 265
- FEATURE_GAP_AUDIT.md · L138, 140–141, 151, 303, 319, 350
- content-creator-pro-production-gaps.md · L275, 277, 279, 281, 283, 285, 352, 354, 356, 358, 360, 362
- Full source crosswalk · trace/tickets.json → CC-125


---

# CC-126 · Orchestrate Polish my recording from narration to focus

CC-126  /  Engineering  /  Automation  /  Lesson 08 · Make one click safe to repeat

## What this covers

The beginner workflow needs coordinated analysis whose outputs all refer to the same approved video intervals.

## Intended outcome

One action prepares an editable draft with a concise summary and a review queue.

## Code-complete checklist

- [ ] Choose the narration stream, transcribe and identify protected actions and ambiguous speech.
- [ ] Apply only validated low-risk cleanup and propose remaining cuts for review.
- [ ] Resolve the final map before caption reflow, voice processing and focus placement.
- [ ] Apply chosen framing and optional music under voice.
- [ ] Show accurate counts of changes and uncertain items with Compare original.
- [ ] Allow individual adjustment and one Undo polish.
- [ ] Preserve pins and existing edits on repeat or cancellation.

## Acceptance and failure test

Polish twice, manually move a zoom, reject a filler, delete a sentence and rerun. Compare counts, cue IDs, caption text, synchronization and pinned values. Failed analysis leaves the prior draft intact.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-94, CC-105, CC-112, CC-117, CC-118, CC-121, CC-125

## Source references

- Requirements · CCP-019, CCP-021, CCP-B01, CCP-B02, CCP-B06
- Production · PROD-15, PROD-17, PROD-19, PROD-20, PROD-30
- content-creator-pro-engineering-guide.html#l08
- content-creator-pro-engineering-plan.md · L453–465, 471
- PRODUCT_SPEC.md · L25–26, 30, 113, 115, 117, 119, 121, 212
- DESIGN_SPEC.md · L129
- FEATURE_GAP_AUDIT.md · L31–32, 36, 142, 305–306, 310, 319, 321
- content-creator-pro-production-gaps.md · L181, 183, 185, 187, 189, 191, 206, 208, 210, 212, 214, 216, 228, 230, 232, 234, 236, 238–239, 241, 243, 245, 247, 249, 352, 354, 356, 358, 360, 362
- Full source crosswalk · trace/tickets.json → CC-126


---

# CC-127 · Add impact to a single event with coordinated sound and motion

CC-127  /  Engineering  /  Automation  /  Lesson 08 · Make one click safe to repeat

## What this covers

A reveal should draw attention without forcing a sound or zoom on every click.

## Intended outcome

One action couples a restrained camera move, editable label and optional snap at the intended event.

## Code-complete checklist

- [ ] Anchor each generated child to the selected click, word, entrance or manual instant.
- [ ] Expose Strength and Sound with independent pulse, focus, label and sound adjustments.
- [ ] Resolve emphasis into the single camera path and preserve legible text.
- [ ] Level the chosen sound and audition nearby seconds.
- [ ] Persist muted or deleted components during regeneration.
- [ ] Group the whole operation for one undo.

## Acceptance and failure test

Place impact on a reveal, mute its snap, retime the source and rerun. Verify one readable move and label with no revived sound or duplicate effect.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-91, CC-94, CC-98, CC-123, CC-125

## Source references

- Requirements · CCP-019, CCP-020, CCP-027, CCP-052
- Production · PROD-13, PROD-25, PROD-29, PROD-30
- content-creator-pro-engineering-guide.html#l08
- content-creator-pro-engineering-plan.md · L408, 445, 466, 471
- PRODUCT_SPEC.md · L214, 238, 240, 242, 244, 246–252, 254, 484, 590, 657
- DESIGN_SPEC.md · L125
- FEATURE_GAP_AUDIT.md · L144, 288, 319–320, 327, 352
- content-creator-pro-production-gaps.md · L159, 161, 163, 165, 167, 169, 297, 299, 301, 303, 305, 307, 341, 343, 345, 347, 349, 351–352, 354, 356, 358, 360, 362
- Full source crosswalk · trace/tickets.json → CC-127


---

# CC-128 · Apply Add music to an explicit selection

CC-128  /  Engineering  /  Automation  /  Lesson 08 · Make one click safe to repeat

## What this covers

Users need a fast route from a selected time slice to properly mixed music.

## Intended outcome

Choosing a track or mood creates an editable bed with timing and voice protection already applied.

## Code-complete checklist

- [ ] Resolve the selected interval or explicit Whole video scope and display it.
- [ ] Audition a licensed track, mood or imported user sound.
- [ ] Generate fit, loop, fade and ducking objects on a visible lane.
- [ ] Retain source and credit metadata plus manual level decisions.
- [ ] Refresh only managed objects when the user switches music.
- [ ] Roll back every generated element together.

## Acceptance and failure test

Add a short track to 18–25 s and confirm no audio outside that interval. Clear the selection and verify no implicit full-project edit. Undo and confirm the original voice remains.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-121, CC-123, CC-125

## Source references

- Requirements · CCP-019, CCP-020
- Production · PROD-28, PROD-29, PROD-30
- content-creator-pro-engineering-guide.html#l08
- content-creator-pro-engineering-plan.md · L443–445, 467
- PRODUCT_SPEC.md · L589
- DESIGN_SPEC.md · L126
- FEATURE_GAP_AUDIT.md · L145, 319–320
- content-creator-pro-production-gaps.md · L330, 332, 334, 336, 338, 340–341, 343, 345, 347, 349, 351–352, 354, 356, 358, 360, 362
- Full source crosswalk · trace/tickets.json → CC-128


---

# CC-129 · Create a reviewable short without altering the original

CC-129  /  Engineering  /  Automation  /  Lesson 08 · Make one click safe to repeat

## What this covers

Extracting a social clip must preserve the speaker's point and avoid unapproved publishing.

## Intended outcome

A user receives a portrait or square draft with visible source selections and readable subjects.

## Code-complete checklist

- [ ] Propose intervals from an explicit purpose, key result and supporting explanation.
- [ ] Show editable source ranges in context before acceptance.
- [ ] Retain original media and layout and create an independent draft.
- [ ] Reposition captions, graphics and camera around the demonstrated control.
- [ ] Flag ambiguous crops or meaning and forbid fabricated claims.
- [ ] Regenerate without duplicating an approved draft or automatically posting.

## Acceptance and failure test

Create a portrait short from a landscape explanation containing a qualification. Preserve the qualification or request review, then reject the draft and verify the original project is unchanged.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-29, CC-102, CC-105, CC-110, CC-125

## Source references

- Requirements · CCP-019, CCP-026, CCP-028
- Production · PROD-27, PROD-30, PROD-42
- content-creator-pro-engineering-guide.html#l08
- content-creator-pro-engineering-plan.md · L469, 635
- PRODUCT_SPEC.md · L216, 238, 240, 242, 244, 246–252, 254
- FEATURE_GAP_AUDIT.md · L147, 319, 326, 328
- content-creator-pro-production-gaps.md · L319, 321, 323, 325, 327, 329, 352, 354, 356, 358, 360, 362, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-129


---

# CC-130 · Finish approved layouts for LinkedIn and YouTube

CC-130  /  Engineering  /  Automation and delivery  /  Lesson 08 · Make one click safe to repeat

## What this covers

A novice needs complete output settings without understanding codecs or modifying the master edit.

## Intended outcome

The chosen variants produce verified local files and optional subtitles and transcript.

## Code-complete checklist

- [ ] Offer LinkedIn, YouTube landscape, vertical Shorts/Reels, square, chat and custom choices in Export.
- [ ] Show destination, dimensions, quality, rational rate, duration, audio roles, caption mode and current processing estimates.
- [ ] Validate crop, graphics, camera, caption legibility and missing sources for each independent layout.
- [ ] Explain upscale or rate changes and preserve requested quality independent of proxies.
- [ ] Stage variant jobs against the approved revision and expose retry and reveal-on-success.
- [ ] Never upload automatically or report success before verified finalization.

## Acceptance and failure test

Finish two layouts with different caption choices. Make one destination unwritable and ensure the other succeeds, previous files remain intact and no network publication occurs.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-102, CC-105, CC-111, CC-113, CC-125

## Source references

- Requirements · CCP-019, CCP-028, CCP-049, CCP-B03
- Production · PROD-18, PROD-30, PROD-42, PROD-44
- content-creator-pro-engineering-guide.html#l08
- content-creator-pro-engineering-plan.md · L469, 635–639
- PRODUCT_SPEC.md · L27, 113, 115, 117, 119, 121, 218, 238, 240, 242, 625, 655–656
- FEATURE_GAP_AUDIT.md · L33, 148, 307, 319, 328, 349
- content-creator-pro-production-gaps.md · L217, 219, 221, 223, 225, 227, 352, 354, 356, 358, 360, 362, 490, 492, 494, 496, 498, 500, 512, 514, 516, 518, 520, 522
- Full source crosswalk · trace/tickets.json → CC-130


---

# CC-131 · Guarantee a complete forced CPU path

CC-131  /  Engineering  /  Rust media systems  /  Lesson 09 · Qualify CPU, NVIDIA and Apple acceleration

## What this covers

Separate optional acceleration from the media and application baseline so no supported operation requires a vendor compute runtime.

## Intended outcome

A CPU-only machine can complete each released workflow at the requested output settings.

## Code-complete checklist

- [ ] Implement CPU drawing, capture readback, software decode, full effect composition, audio mixing and software encoding.
- [ ] Retain CPU speech, frame analysis and software-capable motion graphics paths with installed optional packs.
- [ ] Ensure CPU-only selection avoids vendor codec and compute libraries while allowing ordinary OS display and capture services.
- [ ] Preserve all effects, frame rates and output sizes even when processing takes longer.
- [ ] Surface genuine unsupported profiles without lowering settings.

## Acceptance and failure test

Run the agreed workflows without a discrete GPU and with optional runtimes removed. Verify a 4K60 CPU export retains all effects and unsupported parameters return an actionable error.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## Prerequisites

CC-08, CC-37, CC-41

## Source references

- Requirements · CCP-016, CCP-017, CCP-B03
- Production · PROD-34, PROD-42
- content-creator-pro-engineering-guide.html#l09
- content-creator-pro-engineering-plan.md · L7, 60, 473–489, 528, 568, 636
- PRODUCT_SPEC.md · L27, 361, 363, 365–366, 368–370, 373, 438, 493
- DESIGN_SPEC.md · L271
- MANIM_INTEGRATION.md · L141, 143, 145, 147
- FEATURE_GAP_AUDIT.md · L33, 251, 253, 255, 257, 307, 316–317
- README.md · L22
- content-creator-pro-production-gaps.md · L399, 401, 403, 405, 407, 409, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-131


---

# CC-132 · Replace one-frame checks with per-profile probes

CC-132  /  Engineering  /  Hardware discovery  /  Lesson 09 · Qualify CPU, NVIDIA and Apple acceleration

## What this covers

Probe actual hardware behavior asynchronously so unavailable devices never appear ready based on a build flag.

## Intended outcome

The diagnostic panel distinguishes supported, unavailable, busy, failed and untested stages for the exact requested profile.

## Code-complete checklist

- [ ] Start CPU processing before optional probes.
- [ ] Key results by stage, OS, driver, device ID, worker digest, codec, profile, pixel format, dimensions and rational frame rate.
- [ ] Exercise real decode, transfer, filter, encode and mux operations and confirm device use and playable output.
- [ ] Invalidate results on driver or binary changes, memory failure or device loss.
- [ ] Include copy and initialization cost in measured throughput.

## Acceptance and failure test

Supply a device that accepts 64×64 but fails at 4K. Confirm only the tested profile is enabled, and changing the driver invalidates its old result.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## Prerequisites

CC-131

## Source references

- Requirements · CCP-016
- Production · PROD-34
- content-creator-pro-engineering-guide.html#l09
- content-creator-pro-engineering-plan.md · L47, 491–495, 501, 528, 677
- PRODUCT_SPEC.md · L361, 363, 365–366, 379
- FEATURE_GAP_AUDIT.md · L61, 63, 251, 253, 255, 257, 316
- content-creator-pro-production-gaps.md · L399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-132


---

# CC-133 · Route each processing stage independently

CC-133  /  Engineering  /  Rust media systems  /  Lesson 09 · Qualify CPU, NVIDIA and Apple acceleration

## What this covers

Implement a platform-neutral Rust selection policy plus simple Auto, CPU only and Advanced controls.

## Intended outcome

Users can inspect the preferred and actual backend per stage and understand each fallback.

## Code-complete checklist

- [ ] Represent typed stages, backend capabilities, memory budget, measured cost and fallback reasons separately from worker libraries.
- [ ] Validate CPU profile compatibility before considering optional devices.
- [ ] Allowlist stage and host pairs and forbid MLX as a codec.
- [ ] In Auto rank only matching successful probes with memory headroom and real speed advantage.
- [ ] Honor CPU only and expose stage preferences and actual selections under Advanced.

## Acceptance and failure test

Unit-test an empty list, forced CPU, slower GPU, low-memory result and failed NVDEC with working NVENC. Verify the encoder can remain accelerated while decoding uses CPU.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## CCP-016 · Shared capability test

Core workflow completes on CPU-only hardware. NVIDIA and Apple Silicon M1-family paths pass capability and fallback checks.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-132

## Source references

- Requirements · CCP-016
- Production · PROD-34
- content-creator-pro-engineering-guide.html#l09
- content-creator-pro-engineering-plan.md · L479–489, 499–528
- PRODUCT_SPEC.md · L361, 363, 365–366
- FEATURE_GAP_AUDIT.md · L251, 253, 255, 257, 316
- README.md · L22
- content-creator-pro-production-gaps.md · L399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-133


---

# CC-134 · Protect live capture and playback from accelerator contention

CC-134  /  Engineering  /  Scheduling  /  Lesson 09 · Qualify CPU, NVIDIA and Apple acceleration

## What this covers

Reserve compute and memory for time-sensitive work before launching inference, proxy or export tasks.

## Intended outcome

The editor stays responsive while optional background workers wait or switch to safer execution paths.

## Code-complete checklist

- [ ] Preflight sustainable capture throughput at the selected size and rate.
- [ ] Track RAM, VRAM, decoded surfaces and queue occupancy by worker.
- [ ] Reserve headroom for capture and playback, retaining deferred tasks.
- [ ] Throttle analysis and export concurrency under pressure without changing output intent.
- [ ] Measure peak allocation, queue delay and dropped capture events.

## Acceptance and failure test

Exercise competing applications and a low-VRAM device such as a 6 GB laptop GPU. Queue speech during recording and confirm the job is deferred or rerouted rather than losing frames silently.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## Prerequisites

CC-133

## Source references

- Requirements · CCP-016, CCP-051
- Production · PROD-03, PROD-34
- content-creator-pro-engineering-guide.html#l09
- content-creator-pro-engineering-plan.md · L497, 501–528, 542, 568
- FEATURE_GAP_AUDIT.md · L316, 351
- content-creator-pro-production-gaps.md · L43, 45, 47, 49, 51, 53, 399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-134


---

# CC-135 · Recover a failed accelerator without damaging output

CC-135  /  Engineering  /  Media resilience  /  Lesson 09 · Qualify CPU, NVIDIA and Apple acceleration

## What this covers

Distinguish retryable device failures from content, storage and user cancellation errors.

## Intended outcome

A failed optional stage recovers on CPU where possible and any unavoidable interruption remains visible.

## Code-complete checklist

- [ ] Invalidate the failing device and release outstanding buffers and worker leases.
- [ ] Retry eligible work once on CPU using the same immutable input and settings.
- [ ] Restart indivisible encodes in a fresh staging file and never append incompatible output.
- [ ] During recording finalize the last intact fragment and mark the actual switch boundary or lost interval.
- [ ] Do not retry cancellation, disk exhaustion or corrupt input as a hardware issue.
- [ ] Preserve earlier outputs and record the typed cause and actual backend.

## Acceptance and failure test

Kill an encoding worker and inspect the CPU replacement and existing destination. Simulate loss during capture and verify any gap is reported. A failed CPU retry must stop without looping.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## Prerequisites

CC-133, CC-134

## Source references

- Requirements · CCP-016, CCP-029, CCP-045
- Production · PROD-04, PROD-11, PROD-34, PROD-44
- content-creator-pro-engineering-guide.html#l09
- content-creator-pro-engineering-plan.md · L60, 493–497, 528, 542, 565, 568, 638, 677
- PRODUCT_SPEC.md · L379
- FEATURE_GAP_AUDIT.md · L251, 253, 255, 257, 316, 329, 345
- content-creator-pro-production-gaps.md · L54, 56, 58, 60, 62, 64, 134, 136, 138, 140, 142, 144, 399, 401, 403, 405, 407, 409, 512, 514, 516, 518, 520, 522
- Full source crosswalk · trace/tickets.json → CC-135


---

# CC-136 · Qualify NVDEC and hardware frame transfers

CC-136  /  Engineering  /  NVIDIA media  /  Lesson 09 · Qualify CPU, NVIDIA and Apple acceleration

## What this covers

Add optional decoding on real Windows and Linux devices using the installed FFmpeg stack.

## Intended outcome

Supported streams use verified device surfaces while incompatible clips continue on software.

## Code-complete checklist

- [ ] Consult device capabilities before probing the actual bundled binary.
- [ ] Decode the 120-frame HD fixture with hardware output and inspect surfaces and counts.
- [ ] Download 8-bit 4:2:0 surfaces through NV12 and negotiate appropriate formats for other profiles.
- [ ] Preserve PTS, color range, dimensions and buffer lifetime during transfers.
- [ ] Compare sustained throughput including copies with CPU.

## Acceptance and failure test

Run separately on Windows and Linux with a supported driver, a missing driver and an unsupported profile. Decode must continue on CPU without incorrectly disabling independent NVENC.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## Prerequisites

CC-38, CC-132, CC-133, CC-135

## Source references

- Requirements · CCP-016
- Production · PROD-34
- content-creator-pro-engineering-guide.html#l09
- content-creator-pro-engineering-plan.md · L481–486, 531–542, 568
- PRODUCT_SPEC.md · L368, 671
- FEATURE_GAP_AUDIT.md · L251, 253, 255, 257, 316
- content-creator-pro-production-gaps.md · L399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-136


---

# CC-137 · Qualify NVENC independently at 1080p60 and 4K60

CC-137  /  Engineering  /  NVIDIA media  /  Lesson 09 · Qualify CPU, NVIDIA and Apple acceleration

## What this covers

Implement real hardware H.264 session validation and output checks on Linux and Windows.

## Intended outcome

A user can select a verified NVIDIA encoder for the requested profile and fall back to software safely.

## Code-complete checklist

- [ ] Exercise h264_nvenc with the 120-frame 1080p60 generator.
- [ ] Transcode the UHD reference with audio copied and validate the muxed output.
- [ ] Confirm actual encoder session, frame count and driver telemetry.
- [ ] Test encode-only capability with software decoding.
- [ ] Measure throughput and memory against CPU and preserve the requested profile when rerouting.

## Acceptance and failure test

Run the timing checker with --uhd on each OS. Force an encoder-busy error and a mid-export device loss, then verify the CPU retry preserves frame and audio timing.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## Prerequisites

CC-132, CC-133, CC-135

## Source references

- Requirements · CCP-016, CCP-B03
- Production · PROD-34, PROD-42
- content-creator-pro-engineering-guide.html#l09
- content-creator-pro-engineering-plan.md · L481–486, 531–542, 568, 636, 677
- PRODUCT_SPEC.md · L27, 370, 381, 671
- FEATURE_GAP_AUDIT.md · L33, 251, 253, 255, 257, 307, 316
- content-creator-pro-production-gaps.md · L399, 401, 403, 405, 407, 409, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-137


---

# CC-138 · Qualify accelerated drawing and composition separately

CC-138  /  Engineering  /  GPU graphics  /  Lesson 09 · Qualify CPU, NVIDIA and Apple acceleration

## What this covers

Share media semantics between software and wgpu or Metal while measuring independent GPU kernels and surface copies.

## Intended outcome

Only supported, equivalent drawing and effect paths are automatically selected.

## Code-complete checklist

- [ ] Test native software and wgpu drawing separately from the video compositor.
- [ ] Qualify compatible NVIDIA filters and Metal effects with CPU implementations.
- [ ] Preserve alpha, glyph layout, mask coverage, focus geometry, pointer timing and color across transfers.
- [ ] Keep audio on the shared CPU mix and benchmark complete transfer and rendering cost.
- [ ] Skip unsupported kernels and preserve the CPU equivalent.

## Acceptance and failure test

Compare matched CPU and GPU frames on the same project including a protected field, text and animated pointer. Disable one GPU effect and verify it renders on CPU instead of disappearing.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## Prerequisites

CC-47, CC-131, CC-133, CC-135

## Source references

- Requirements · CCP-002, CCP-016, CCP-046
- Production · PROD-01, PROD-02, PROD-34
- content-creator-pro-engineering-guide.html#l09
- content-creator-pro-engineering-plan.md · L479–489, 495, 528, 542, 568, 676
- PRODUCT_SPEC.md · L367, 369
- MANIM_INTEGRATION.md · L141, 143, 145, 147
- FEATURE_GAP_AUDIT.md · L251, 253, 255, 257, 302, 316, 346
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31–32, 34, 36, 38, 40, 42, 399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-138


---

# CC-139 · Probe CUDA speech and analysis on Linux and Windows

CC-139  /  Engineering  /  Inference engineering  /  Lesson 09 · Qualify CPU, NVIDIA and Apple acceleration

## What this covers

Allow local NVIDIA compute independent of the encoding and decoding engines.

## Intended outcome

A compatible device runs qualified inference while machines without CUDA retain local speech and analysis.

## Code-complete checklist

- [ ] Load vendor dependencies only inside the optional worker.
- [ ] Run whisper.cpp CUDA against installed verified model data and the same narration as the CPU baseline.
- [ ] Compare word timing and transcription quality on labeled audio.
- [ ] Probe optional frame-analysis compute separately and require CPU agreement.
- [ ] Apply memory reservations and local-only fallback without cloud calls.

## Acceptance and failure test

Run on both OS families with CUDA unavailable but NVENC working, then force CUDA out-of-memory during inference. Preserve completed segments and resume or retry locally without duplicated words.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## Prerequisites

CC-107, CC-133, CC-134, CC-135

## Source references

- Requirements · CCP-016, CCP-017, CCP-B02
- Production · PROD-16, PROD-34
- content-creator-pro-engineering-guide.html#l09
- content-creator-pro-engineering-plan.md · L422–424, 488–489, 531–542, 568
- PRODUCT_SPEC.md · L26, 371, 373, 375
- FEATURE_GAP_AUDIT.md · L32, 251, 253, 255, 257, 306, 316–317
- content-creator-pro-production-gaps.md · L195, 197, 199, 201, 203, 205, 399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-139


---

# CC-140 · Verify VideoToolbox hardware decode and encode

CC-140  /  Engineering  /  Apple media  /  Lesson 09 · Qualify CPU, NVIDIA and Apple acceleration

## What this covers

Distinguish genuine hardware sessions from a VideoToolbox API call that may internally use software.

## Intended outcome

Intel and Apple silicon report the actual working codec backend independently of MLX.

## Code-complete checklist

- [ ] Probe supported H.264 decoding and encoding at the requested profile.
- [ ] Require a hardware session for the hardware probe and query UsingHardwareAcceleratedVideoEncoder.
- [ ] Keep separate evidence for decoding, encoding and composition.
- [ ] Report software fallback in Auto and respect CPU only.
- [ ] Exercise the path without MLX installed.

## Acceptance and failure test

Run on M1 and Intel, then force a software-only session. A successful software-assisted export must not be recorded as a hardware pass.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## Prerequisites

CC-132, CC-133, CC-135

## Source references

- Requirements · CCP-016, CCP-B03
- Production · PROD-34, PROD-42
- content-creator-pro-engineering-guide.html#l09
- content-creator-pro-engineering-plan.md · L484–486, 493, 544–546, 568, 647–648
- PRODUCT_SPEC.md · L27, 368, 370, 673
- FEATURE_GAP_AUDIT.md · L33, 243, 251, 253, 255, 257, 307, 316
- content-creator-pro-production-gaps.md · L399, 401, 403, 405, 407, 409, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-140


---

# CC-141 · Integrate local Metal transcription independently of MLX

CC-141  /  Engineering  /  Apple inference  /  Lesson 09 · Qualify CPU, NVIDIA and Apple acceleration

## What this covers

Add a qualified whisper.cpp Metal worker while retaining standalone CPU speech recognition.

## Intended outcome

Speech recognition works on supported Apple hardware even if the optional MLX runtime is absent.

## Code-complete checklist

- [ ] Probe the actual Metal inference worker with locally verified model files.
- [ ] Align returned words to original timestamps and preserve source language.
- [ ] Measure warm-up, memory and end-to-end throughput.
- [ ] Release compute resources on cancel and report fallback accurately.
- [ ] Keep the Intel and unsupported-device path free of mandatory GPU dependencies.

## Acceptance and failure test

Transcribe an offline labeled narration on Apple silicon with MLX removed. Force an unavailable Metal device and verify one CPU fallback with no online request.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## Prerequisites

CC-107, CC-133, CC-134, CC-135

## Source references

- Requirements · CCP-016, CCP-017, CCP-B02
- Production · PROD-16, PROD-34
- content-creator-pro-engineering-guide.html#l09
- content-creator-pro-engineering-plan.md · L422–424, 488, 528, 566, 568
- PRODUCT_SPEC.md · L26, 371, 375
- FEATURE_GAP_AUDIT.md · L32, 243, 251, 253, 255, 257, 306, 316–317
- content-creator-pro-production-gaps.md · L195, 197, 199, 201, 203, 205, 399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-141


---

# CC-142 · Create the Rust reference detector for shot suggestions

CC-142  /  Engineering  /  Video analysis  /  Lesson 09 · Qualify CPU, NVIDIA and Apple acceleration

## What this covers

Implement a model-free, timestamp-preserving baseline that validates GPU implementations and produces reviewable markers.

## Intended outcome

A user can inspect and accept meaningful scene transitions without automatic cuts to speech.

## Code-complete checklist

- [ ] Convert decoded frames using consistent color and range into 160×90 full-range luma thumbnails.
- [ ] Batch 32 new frames with the last predecessor except at stream start and discontinuities.
- [ ] Convert samples to float before subtraction and emit the mean absolute normalized difference at the newer PTS.
- [ ] Calibrate local peaks against a rolling baseline and suppress flashes, scrolls and cursor-only changes.
- [ ] Evaluate a color-histogram fallback on equal-luma misses and expose sensitivity and individual approval.

## Acceptance and failure test

Black to white to white must score 1 then 0. Put a cut at a batch boundary and test duplicate and variable-rate frames, a flash and a scroll. Verify no automatic destructive edit occurs.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## Prerequisites

CC-120, CC-131

## Source references

- Requirements · CCP-016, CCP-033
- Production · PROD-29, PROD-34
- Comparison · FCP-08
- content-creator-pro-engineering-guide.html#l09
- content-creator-pro-engineering-plan.md · L489, 548–565
- PRODUCT_SPEC.md · L178
- FEATURE_GAP_AUDIT.md · L206, 316, 333
- content-creator-pro-production-gaps.md · L341, 343, 345, 347, 349, 351, 399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-142


---

# CC-143 · Isolate an optional signed arm64 MLX worker

CC-143  /  Engineering  /  Apple inference  /  Lesson 09 · Qualify CPU, NVIDIA and Apple acceleration

## What this covers

Bind MLX through a narrow Rust ownership layer so optional acceleration cannot prevent the editor from launching.

## Intended outcome

Apple silicon can activate a verified local helper while Intel and the base app load without MLX.

## Code-complete checklist

- [ ] Pin the MLX C binding, libraries and compatible Mac deployment target.
- [ ] Implement checked FFI handles with a single owner and one release per resource.
- [ ] Verify architecture, helper signature, runtime library paths and model-independent startup.
- [ ] Keep the editor free of strong MLX linkage and omit the helper from Intel builds.
- [ ] Surface missing or incompatible helper status without blocking ordinary editing.

## Acceptance and failure test

Inspect the base binary load graph. On M1 remove or corrupt the helper and verify CPU startup, import and recording still work. Intel must never attempt to load it.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## Prerequisites

CC-19, CC-131, CC-132

## Source references

- Requirements · CCP-016, CCP-017, CCP-018
- Production · PROD-06, PROD-34
- content-creator-pro-engineering-guide.html#l09
- content-creator-pro-engineering-plan.md · L129–130, 206, 501, 528, 550–554, 568
- PRODUCT_SPEC.md · L377, 672
- FEATURE_GAP_AUDIT.md · L243, 251, 253, 255, 257, 316–318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86, 399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-143


---

# CC-144 · Compute MLX scene scores and compare them to Rust

CC-144  /  Engineering  /  Apple video analysis  /  Lesson 09 · Qualify CPU, NVIDIA and Apple acceleration

## What this covers

Run the same luma experiment using MLX array operations with full transfer and synchronization costs included.

## Intended outcome

Users receive equivalent scene suggestions on M1 whether the CPU or MLX worker is selected.

## Code-complete checklist

- [ ] Feed the reference thumbnails and PTS into the optional worker with the same batch overlap.
- [ ] Cast, normalize, subtract, take absolute values and reduce the spatial axes.
- [ ] Force lazy evaluation before reading, timing and releasing arrays.
- [ ] Use the initial 0.00001 score tolerance and recheck borderline decisions on CPU.
- [ ] Compare final accepted marker timestamps and measure warm-up, wall time, peak memory and battery impact.
- [ ] Keep Auto on CPU when the accelerated route loses after transfer costs.

## Acceptance and failure test

Compare the full reference corpus on M1 and repeat with a cut exactly between batches. Kill the worker mid-batch and verify one CPU retry with no duplicate or shifted marker.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## Prerequisites

CC-135, CC-142, CC-143

## Source references

- Requirements · CCP-016, CCP-033
- Production · PROD-29, PROD-34
- content-creator-pro-engineering-guide.html#l09
- content-creator-pro-engineering-plan.md · L548–568
- PRODUCT_SPEC.md · L373, 377
- FEATURE_GAP_AUDIT.md · L251, 253, 255, 257, 316, 333
- content-creator-pro-production-gaps.md · L341, 343, 345, 347, 349, 351, 399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-144


---

# CC-145 · Offer offline MLX Whisper using verified local models

CC-145  /  Engineering  /  Apple inference  /  Lesson 09 · Qualify CPU, NVIDIA and Apple acceleration

## What this covers

Add an Apple silicon transcription path with consented installation and explicit runtime selection.

## Intended outcome

A user can choose MLX speech recognition without uploading narration or downloading data silently.

## Code-complete checklist

- [ ] Resolve an installed model by local path and validated model manifest.
- [ ] Refuse implicit remote model resolution and prompt when the chosen pack is unavailable.
- [ ] Return words, timing and language through the existing speech boundary.
- [ ] Compare aligned output on labeled speech without requiring byte-identical wording.
- [ ] Handle cancellation, helper failure and CPU recovery using a compatible local model with clear user feedback.

## Acceptance and failure test

On M1 run with networking blocked, then remove the model and crash the helper in separate tests. Verify no network traffic and a local fallback or explicit model-selection prompt.

## Evidence required to close

Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.

## Prerequisites

CC-107, CC-135, CC-143

## Source references

- Requirements · CCP-016, CCP-017, CCP-B02
- Production · PROD-16, PROD-34
- content-creator-pro-engineering-guide.html#l09
- content-creator-pro-engineering-plan.md · L422–424, 488, 552, 566–568
- PRODUCT_SPEC.md · L26, 371, 375, 377, 672
- FEATURE_GAP_AUDIT.md · L32, 251, 253, 255, 257, 306, 316–317
- content-creator-pro-production-gaps.md · L195, 197, 199, 201, 203, 205, 399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-145


---

# CC-146 · Persist versioned animation source and complete replay metadata

CC-146  /  Engineering  /  Rust animation  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Generated motion is an editable source project with a verified media derivative.

## Intended outcome

Reopening a clip recovers the exact scene, assets, controls and working environment.

## Code-complete checklist

- [ ] Store engine and adapter pins, source tree, entry ID, seed and parameter values.
- [ ] Hash fonts, assets and dependency locks.
- [ ] Create immutable revisions under optimistic concurrency.
- [ ] Keep only derived artifacts evictable.
- [ ] Archive portable resources without secrets.

## Acceptance and failure test

Move a multi-file scene with custom fonts to another OS and reopen. Remove a font, confirm the missing-resource message and preserve the good render.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-04, CC-30

## Source references

- Requirements · CCP-054
- Production · PROD-31
- content-creator-pro-engineering-guide.html#l10
- content-creator-pro-engineering-plan.md · L570–576, 578, 600
- PRODUCT_SPEC.md · L269, 271, 273, 275, 277
- MANIM_INTEGRATION.md · L1, 3, 5, 7, 9, 11, 13, 15, 37, 39, 41, 129, 131, 133, 135, 137, 139, 158, 168, 170
- FEATURE_GAP_AUDIT.md · L153, 155, 157, 354
- content-creator-pro-production-gaps.md · L366, 368, 370, 372, 374, 376
- Full source crosswalk · trace/tickets.json → CC-146


---

# CC-147 · Build animation authoring in the existing Graphics panel

CC-147  /  Engineering  /  Rust desktop  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

A creator must be able to draw custom scenes through source or an optional assistant without leaving the reference layout.

## Intended outcome

A user can select a range, type a prompt or edit files manually and see an editable result in the viewer.

## Code-complete checklist

- [ ] Provide Templates, Create and My graphics.
- [ ] Expose Describe, Preview, Add to timeline and expandable Code.
- [ ] Implement file tree, import, scene selection, diagnostics and history.
- [ ] Keep the last good preview and Stop visible while writing, rendering or checking.
- [ ] Never import Python during source inspection.
- [ ] Allow native whole-clip positioning separately from internal edits.

## Acceptance and failure test

Start with no provider or keys. Import a custom tree, change a file and cancel. Confirm history remains and import caused no execution.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-53, CC-146

## Source references

- Requirements · CCP-050, CCP-054
- Production · PROD-31
- content-creator-pro-engineering-guide.html#l10
- content-creator-pro-engineering-plan.md · L578, 600
- PRODUCT_SPEC.md · L269, 271, 273, 275, 277
- DESIGN_SPEC.md · L182, 184, 186, 188, 190
- MANIM_INTEGRATION.md · L1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31, 33, 35, 37, 39, 41, 50, 158
- FEATURE_GAP_AUDIT.md · L149, 153, 155, 157, 350, 354
- README.md · L23
- content-creator-pro-production-gaps.md · L366, 368, 370, 372, 374, 376
- Full source crosswalk · trace/tickets.json → CC-147


---

# CC-148 · Install and roll back pinned scene runtime packs

CC-148  /  Engineering  /  Runtime packaging  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Separate authoring dependencies from the core desktop install and from provider credentials.

## Intended outcome

Each qualified OS and architecture can use a managed pack, verified offline pack or tested existing runtime.

## Code-complete checklist

- [ ] Resolve exact engine versions, fonts, TeX needs, plugins and lock hashes.
- [ ] Present size and installation progress before download.
- [ ] Verify provenance, integrity and platform compatibility.
- [ ] Create a new pin on upgrade and keep referenced old pins.
- [ ] Allow simple diagrams without full TeX.
- [ ] Reclaim failed staging without changing active projects.

## Acceptance and failure test

Break an offline pack checksum, interrupt an upgrade and reopen the original scene with its existing pin. Test each architecture.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-34, CC-146

## Source references

- Requirements · CCP-017, CCP-054
- Production · PROD-31
- content-creator-pro-engineering-guide.html#l10
- content-creator-pro-engineering-plan.md · L579
- DESIGN_SPEC.md · L248
- MANIM_INTEGRATION.md · L102, 104, 106, 108, 110, 112, 114
- FEATURE_GAP_AUDIT.md · L161, 317, 354
- content-creator-pro-production-gaps.md · L366, 368, 370, 372, 374, 376
- Full source crosswalk · trace/tickets.json → CC-148


---

# CC-149 · Confine arbitrary Python execution on Linux

CC-149  /  Engineering  /  Security engineering  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Runtime discovery and render must use an enforced Linux isolation boundary.

## Intended outcome

An imported script cannot access an unrelated recording, provider secrets or a network by default.

## Code-complete checklist

- [ ] Qualify restricted namespaces and filesystem mounts.
- [ ] Mount allowed inputs read-only and output in a private scratch directory.
- [ ] Deny default network and child escapes.
- [ ] Scrub environment and pass argument arrays.
- [ ] Apply resource budgets and reap descendants on Stop.
- [ ] Return ISOLATION_UNAVAILABLE before executing if isolation fails.

## Acceptance and failure test

Use controlled probes for unauthorized file read, network and child survival. Disable the sandbox and verify syntax-only inspection still works.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-148

## Source references

- Requirements · CCP-054, CCP-056
- Production · PROD-31, PROD-33
- content-creator-pro-engineering-guide.html#l10
- content-creator-pro-engineering-plan.md · L581, 602
- MANIM_INTEGRATION.md · L102, 104, 106, 108, 110, 112, 114
- FEATURE_GAP_AUDIT.md · L161, 354, 356
- content-creator-pro-production-gaps.md · L366, 368, 370, 372, 374, 376, 388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-149


---

# CC-150 · Confine authored scenes in a Windows worker

CC-150  /  Engineering  /  Windows security  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

An ordinary child process inherits more host privileges than a render job requires.

## Intended outcome

Windows executes imported or generated modules only in a tested least-privilege environment.

## Code-complete checklist

- [ ] Qualify restricted AppContainer access to the pinned runtime and named assets.
- [ ] Use a job object for process-tree control and resource accounting.
- [ ] Reject reparse point escapes.
- [ ] Remove credentials and implicit network capabilities.
- [ ] Clean temporary outputs on cancellation.
- [ ] Fail closed on unavailable isolation.

## Acceptance and failure test

Probe sibling project access and a surviving descendant. Confirm denial and verify the last good render after worker failure.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-148

## Source references

- Requirements · CCP-054, CCP-056
- Production · PROD-31, PROD-33
- content-creator-pro-engineering-guide.html#l10
- content-creator-pro-engineering-plan.md · L581, 602
- MANIM_INTEGRATION.md · L102, 104, 106, 108, 110, 112, 114
- FEATURE_GAP_AUDIT.md · L161, 354, 356
- content-creator-pro-production-gaps.md · L366, 368, 370, 372, 374, 376, 388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-150


---

# CC-151 · Confine authored scenes in a signed macOS helper

CC-151  /  Engineering  /  macOS security  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Both Intel and Apple silicon need independent isolation from the editor and its user grants.

## Intended outcome

A signed helper can render the selected project while unselected personal media stays inaccessible.

## Code-complete checklist

- [ ] Use a dedicated sandboxed helper and minimal entitlements.
- [ ] Pass only scoped authorized inputs.
- [ ] Disallow undeclared network and inherited secrets.
- [ ] Control child lifetime and budgets.
- [ ] Verify nested signatures and native architecture.
- [ ] Prevent execution if controls are unavailable.

## Acceptance and failure test

Try a denied path and network from the packaged helper on Intel and M1. Cancel an active render and verify all descendants stop.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-148

## Source references

- Requirements · CCP-054, CCP-056
- Production · PROD-31, PROD-33
- content-creator-pro-engineering-guide.html#l10
- content-creator-pro-engineering-plan.md · L581, 602
- MANIM_INTEGRATION.md · L102, 104, 106, 108, 110, 112, 114
- FEATURE_GAP_AUDIT.md · L161, 354, 356
- content-creator-pro-production-gaps.md · L366, 368, 370, 372, 374, 376, 388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-151


---

# CC-152 · Implement the pinned 3b1b ManimGL adapter

CC-152  /  Engineering  /  Animation engine  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

The selected engine has its own manimlib API, windowless output and CLI semantics.

## Intended outcome

A custom ManimGL scene renders against the chosen commit with accurate capability reporting.

## Code-complete checklist

- [ ] Probe CLI flags and renderer before advertising support.
- [ ] Select a named scene without interactive input.
- [ ] Qualify file and transparent output separately.
- [ ] Distinguish final still, animation index, frame sequence and time selection.
- [ ] Report actual native integer FPS and require explicit fractional conform.
- [ ] Never silently switch engines.

## Acceptance and failure test

Render a known GL scene and request unsupported fractional native matching. Reject it clearly, then test approved conform and a missing graphics backend.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-054 · Shared capability test

Import custom multi-file scene. Change source. Render transparent output. Reopen from timeline with source/environment retained. No preset-only restriction.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-148, CC-149, CC-150, CC-151

## Source references

- Requirements · CCP-054
- Production · PROD-31
- content-creator-pro-engineering-guide.html#l10
- content-creator-pro-engineering-plan.md · L579–581
- PRODUCT_SPEC.md · L269, 271, 273, 275, 277, 678–679, 681
- DESIGN_SPEC.md · L182, 184, 186, 188, 190
- MANIM_INTEGRATION.md · L1, 3, 5, 7, 9, 11, 13, 15, 116, 118, 120–125, 127, 141, 143, 145, 147, 149, 151, 153, 159, 168, 170, 172–173, 175
- FEATURE_GAP_AUDIT.md · L153, 155, 157, 354
- content-creator-pro-production-gaps.md · L366, 368, 370, 372, 374, 376
- Full source crosswalk · trace/tickets.json → CC-152


---

# CC-153 · Qualify the independent Manim Community adapter

CC-153  /  Engineering  /  Animation engine  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Community Edition uses its own manim namespace, output profiles and software renderer.

## Intended outcome

A supported CPU scene renders offline with no model or discrete GPU and incompatible code gets an actionable diagnostic.

## Code-complete checklist

- [ ] Use independent environment pins and CLI discovery.
- [ ] Qualify the CPU-capable renderer.
- [ ] Verify transparent and image sequence output where supported.
- [ ] Route optional TeX dependencies through the manager.
- [ ] Require explicit engine choice and report incompatibilities.

## Acceptance and failure test

Render a transparent diagram in software, then feed a GL-only scene. Confirm clear failure without changing the selected engine or source.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-148, CC-149, CC-150, CC-151

## Source references

- Requirements · CCP-016, CCP-054
- Production · PROD-31, PROD-34
- content-creator-pro-engineering-guide.html#l10
- content-creator-pro-engineering-plan.md · L579–581
- PRODUCT_SPEC.md · L269, 271, 273, 275, 277, 680, 682
- DESIGN_SPEC.md · L182, 184, 186, 188, 190
- MANIM_INTEGRATION.md · L1, 3, 5, 7, 9, 11, 13, 15, 141, 143, 145, 147, 159, 174, 176
- FEATURE_GAP_AUDIT.md · L153, 155, 157, 316, 354
- content-creator-pro-production-gaps.md · L366, 368, 370, 372, 374, 376, 399, 401, 403, 405, 407, 409
- Full source crosswalk · trace/tickets.json → CC-153


---

# CC-154 · Implement the provider-neutral Manim dispatch boundary

CC-154  /  Engineering  /  Rust broker  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

All callers need the same host authorization and complete schema validation regardless of the model’s tool dialect.

## Intended outcome

Every tool call has a scoped identity, a validated result and traceable runtime behavior.

## Code-complete checklist

- [ ] Load all 19 Draft 2020-12 input and output contracts with local references.
- [ ] Return exactly one typed success or error with metadata.
- [ ] Validate permissions, semantic ranges, hashes and expected revisions beyond schema checks.
- [ ] Resolve file IDs and creation paths under the authorized root.
- [ ] Deduplicate retries by operation and key and reject conflicting payloads.
- [ ] Keep read-only calls nonexecuting and separate asynchronous job states.
- [ ] Expose only relevant normalized tools to each adapter.

## Acceptance and failure test

Exercise every schema with valid, missing, malformed and unauthorized arguments. Try a project symlink escape and duplicate mutation. Assert no unauthorized I/O or second revision.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-056 · Shared capability test

A failed render can be repaired from diagnostics. Cancellation/stale jobs preserve last good result. Final insertion checks dimensions/timing/alpha and current revision.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-146

## Source references

- Requirements · CCP-056
- Production · PROD-33
- content-creator-pro-engineering-guide.html#l10
- content-creator-pro-engineering-plan.md · L583–585, 587–588, 602
- PRODUCT_SPEC.md · L683
- DESIGN_SPEC.md · L248
- MANIM_INTEGRATION.md · L52, 62, 64, 66, 68–69, 84, 86, 177
- FEATURE_GAP_AUDIT.md · L165, 167, 169–170, 191, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-154


---

# CC-155 · Verify rendered scene artifacts before timeline use

CC-155  /  Engineering  /  Media verification  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

A clean exit can hide wrong duration, missing frames, wrong alpha or a mismatched project.

## Intended outcome

Only an independently decoded matching artifact receives a verification receipt bound to its source.

## Code-complete checklist

- [ ] Key caches by revision, assets, parameters, pins, renderer, profile, dimensions, color and rate.
- [ ] Decode and inspect presentation stamps and exact delivered frame count.
- [ ] Verify duration equals count divided by rational rate.
- [ ] Test straight and premultiplied edges over black and white.
- [ ] Keep draft and final receipts distinct.
- [ ] Quarantine failed output and retain previous verified media.

## Acceptance and failure test

At 60 fps decode a three-second arrow and label, require 180 frames, inspect frames 0, 90 and 179, then reject truncation, mismatched alpha and stale digests.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-39, CC-146, CC-152, CC-153

## Source references

- Requirements · CCP-054, CCP-056
- Production · PROD-31, PROD-33
- content-creator-pro-engineering-guide.html#l10
- content-creator-pro-engineering-plan.md · L580, 600
- MANIM_INTEGRATION.md · L129, 131, 133, 135, 137, 139, 149, 151, 153, 161
- FEATURE_GAP_AUDIT.md · L163, 354, 356
- content-creator-pro-production-gaps.md · L366, 368, 370, 372, 374, 376, 388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-155


---

# CC-156 · Fit generated clips to the requested edit scope

CC-156  /  Engineering  /  Timeline integration  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Generated media may last longer or shorter than the selected sequence range.

## Intended outcome

A user can intentionally overlay, insert or replace while keeping source, editable placement and synchronized audio.

## Code-complete checklist

- [ ] Offer authored timing change with rerender, explicit retime, hold or trim.
- [ ] Keep frame and recording attachments distinct.
- [ ] Persist source links, pins and verification IDs.
- [ ] Keep scene audio opt-in and separate.
- [ ] Respect locks, retain prior outputs and reject stale updates.
- [ ] Require final approval-quality media at delivery even if a draft is allowed for preview.

## Acceptance and failure test

Fit an overlong scene without losing the ending silently. Cut and retime linked cues, change the project while rendering and prove a stale result cannot replace the edit.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-85, CC-95, CC-154, CC-155

## Source references

- Requirements · CCP-022, CCP-054, CCP-056
- Production · PROD-22, PROD-31, PROD-33
- content-creator-pro-engineering-guide.html#l10
- content-creator-pro-engineering-plan.md · L594, 600
- MANIM_INTEGRATION.md · L31, 33, 35, 129, 131, 133, 135, 137, 139, 149, 151, 153, 165
- FEATURE_GAP_AUDIT.md · L163, 322, 354, 356
- content-creator-pro-production-gaps.md · L264, 266, 268, 270, 272, 274, 366, 368, 370, 372, 374, 376, 388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-156


---

# CC-157 · Implement connection profiles and explicit context sharing

CC-157  /  Engineering  /  Security and UX  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Endpoints, execution location and a model's actual tool capabilities can differ.

## Intended outcome

A presenter can see what will be sent, where it executes and which features are available before using the assistant.

## Code-complete checklist

- [ ] Use OS credential stores and opaque references.
- [ ] Provide Test connection and model, URL, location and capability discovery.
- [ ] Negotiate context, usage, streaming, tools and vision.
- [ ] Keep project history local and redact keys from all outputs.
- [ ] Show selected source, transcript cues and frames before external transfer.
- [ ] Block unauthorized cloud paths including localhost proxies and respect approved self-hosted scope.
- [ ] Keep manual authoring functional.

## Acceptance and failure test

Run canary credentials through connection failure, project export, worker launch and log collection. Verify no disclosure and zero unauthorized remote requests in local-only mode.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-055 · Shared capability test

Qualified providers complete the same scene task. Text-only model never claims image inspection. Local-only never routes cloud. No keys in projects/workers/logs.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-154, CC-155

## Source references

- Requirements · CCP-017, CCP-055
- Production · PROD-32
- content-creator-pro-engineering-guide.html#l10
- content-creator-pro-engineering-plan.md · L596–602
- PRODUCT_SPEC.md · L269, 271, 273, 275, 277, 415, 417, 419, 421, 423, 425
- DESIGN_SPEC.md · L182, 184, 186, 188, 190
- MANIM_INTEGRATION.md · L17, 19, 21, 23, 25, 27, 29, 43, 45–46, 52, 54, 56, 60, 163–164
- FEATURE_GAP_AUDIT.md · L159, 317, 355
- README.md · L23
- content-creator-pro-production-gaps.md · L377, 379, 381, 383, 385, 387
- Full source crosswalk · trace/tickets.json → CC-157


---

# CC-158 · Connect the OpenAI API to the local animation broker

CC-158  /  Engineering  /  Provider integration  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Users can optionally supply their own API key for scene generation and refinement.

## Intended outcome

A compatible Responses API model can receive authorized inputs and return typed tool calls without key exposure.

## Code-complete checklist

- [ ] Explain external API billing.
- [ ] Send only approved context.
- [ ] Map supported schemas, streamed call IDs and tool results.
- [ ] Validate all arguments through the Rust broker.
- [ ] Retain edit history after timeout, rate limit and cancellation.
- [ ] Disable image review without negotiated vision.

## Acceptance and failure test

Generate a draft, force a malformed tool call and simulate an expired key. Verify zero partial file writes and successful manual continuation.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-157

## Source references

- Requirements · CCP-055
- Production · PROD-32
- content-creator-pro-engineering-guide.html#l10
- content-creator-pro-engineering-plan.md · L598–602
- PRODUCT_SPEC.md · L683–684, 688
- MANIM_INTEGRATION.md · L47, 58, 177–178, 182
- FEATURE_GAP_AUDIT.md · L159, 355
- content-creator-pro-production-gaps.md · L377, 379, 381, 383, 385, 387
- Full source crosswalk · trace/tickets.json → CC-158


---

# CC-159 · Connect Ollama and an installed Qwen model

CC-159  /  Engineering  /  Provider integration  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

A local endpoint can offer multiple inference locations and models with different tool support.

## Intended outcome

A user can select a compatible installed model and refine scenes offline with preserved history.

## Code-complete checklist

- [ ] Discover models at the selected endpoint.
- [ ] Qualify native chat or supported compatible requests.
- [ ] Retain multi-turn context locally.
- [ ] Detect cloud execution even through a local service.
- [ ] Validate tool arguments and fall back to manual preview for unsupported actions.
- [ ] Report actual memory and loading failures.

## Acceptance and failure test

Run a supported local model with network disconnected. Attempt a cloud-backed alias under local-only policy and confirm rejection without source loss.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-157

## Source references

- Requirements · CCP-017, CCP-055
- Production · PROD-32
- content-creator-pro-engineering-guide.html#l10
- content-creator-pro-engineering-plan.md · L598–602
- PRODUCT_SPEC.md · L685, 687
- MANIM_INTEGRATION.md · L48, 163, 179, 181
- FEATURE_GAP_AUDIT.md · L159, 317, 355
- content-creator-pro-production-gaps.md · L377, 379, 381, 383, 385, 387
- Full source crosswalk · trace/tickets.json → CC-159


---

# CC-160 · Connect a self-hosted vLLM endpoint

CC-160  /  Engineering  /  Provider integration  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

A compatible API alone cannot prove the selected chat template, model and parser produce supported calls.

## Intended outcome

Model discovery, generation and typed tool calls work against a qualified server configuration.

## Code-complete checklist

- [ ] Configure endpoint, credential and model.
- [ ] Probe template and tool parser behavior.
- [ ] Normalize streaming and validated structured arguments.
- [ ] Qualify a structured-action fallback or expose code-only support.
- [ ] Enforce server scope and context policy.
- [ ] Cancel stale requests and preserve revisions.

## Acceptance and failure test

Exercise valid and invalid parser configurations and a server disconnect during tool generation. Only valid calls may reach the broker.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-157

## Source references

- Requirements · CCP-055
- Production · PROD-32
- content-creator-pro-engineering-guide.html#l10
- content-creator-pro-engineering-plan.md · L598–602
- PRODUCT_SPEC.md · L686
- MANIM_INTEGRATION.md · L49, 180
- FEATURE_GAP_AUDIT.md · L159, 355
- content-creator-pro-production-gaps.md · L377, 379, 381, 383, 385, 387
- Full source crosswalk · trace/tickets.json → CC-160


---

# CC-161 · Define the optional local MCP adapter boundary

CC-161  /  Engineering  /  Integration architecture  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

The retained specification permits other clients to use the same local dispatcher.

## Intended outcome

A documented optional wrapper can reuse the exact authorized broker without a second privileged execution path.

## Code-complete checklist

- [ ] Record whether to ship the optional adapter.
- [ ] If enabled expose only negotiated tool schemas and authenticated local transport.
- [ ] Validate tool results and scopes through the same registry.
- [ ] Keep it off by default and independent of model connections.
- [ ] Test absence without impact on ordinary editing.

## Acceptance and failure test

With the adapter disabled confirm all desktop flows still work. If enabled, reject an out-of-scope request and compare the error with a direct broker call.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-154

## Source references

- Requirements · CCP-056
- Production · PROD-33
- content-creator-pro-engineering-guide.html#l10
- content-creator-pro-engineering-plan.md · L585
- MANIM_INTEGRATION.md · L82
- FEATURE_GAP_AUDIT.md · L356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-161


---

# CC-162 · manim_get_runtime — Inspect Manim runtimes

CC-162  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Report the selected engine and exact available runtime pins/capabilities. ManimGL is the first-class target. Do not install, upgrade, run project code or silently select Manim Community.

## Intended outcome

Expose the exact installed engine pin, capabilities and availability without changing the installation.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/0. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include engine.
- [ ] Resolve only the requested engine and optional pin.
- [ ] Report dependency and renderer availability from the runtime registry.
- [ ] Do not install or execute project code.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Request an unknown pin and verify an actionable availability result and zero filesystem mutations.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-148, CC-154

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/0 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 589
- MANIM_INTEGRATION.md · L70
- FEATURE_GAP_AUDIT.md · L171, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-162


---

# CC-163 · manim_search_reference — Search or read pinned reference material

CC-163  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Search or expand the local documentation/source index for the exact engine pin. Return provenance and source ranges. No live web lookup, external URL fetching or code execution.

## Intended outcome

Return traceable version-specific API examples for the chosen renderer.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/1. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include runtime_pin_id, request.
- [ ] Resolve the reference index by exact runtime pin.
- [ ] Support search and expansion with provenance and source ranges.
- [ ] Keep lookups local and read-only.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Query two different engine pins and reject a missing index without substituting current web documentation.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-154, CC-162

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/1 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 589
- MANIM_INTEGRATION.md · L70
- FEATURE_GAP_AUDIT.md · L172, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-163


---

# CC-164 · manim_read_selection — Read authorized editor context

CC-164  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Read the current authorized timeline selection, selected clips, project settings and available asset metadata. No whole-library scan or source-media upload is implied.

## Intended outcome

Return the precise allowed selection and available asset metadata without attaching the entire recording.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/2. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include timeline_id.
- [ ] Resolve timeline and optional selection against live authorization.
- [ ] Return range, rate, shape and target settings.
- [ ] Limit asset details to the requested, permitted context.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Select 18–25 seconds, change timelines and reject the stale selection without leaking another project.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-146, CC-154

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/2 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 589
- MANIM_INTEGRATION.md · L71
- FEATURE_GAP_AUDIT.md · L173, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-164


---

# CC-165 · manim_inspect_project — Inspect an animation project

CC-165  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Read the animation project manifest and file inventory at an immutable revision, including engine pin, asset bindings and hashes. Imported Python is not executed.

## Intended outcome

Make an immutable project inventory available to the selected assistant.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/3. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include project_id.
- [ ] Return source revision, runtime and asset bindings.
- [ ] Expose file identities and hashes with the correct page behavior.
- [ ] Separate reading a manifest from importing a Python scene.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Inspect a project with import side effects and verify none run. Deny foreign project IDs.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-146, CC-154

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/3 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 590
- MANIM_INTEGRATION.md · L72
- FEATURE_GAP_AUDIT.md · L174, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-165


---

# CC-166 · manim_read_files — Read authorized project files

CC-166  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Read source/configuration text or return host-managed binary references from an immutable project revision. Address existing files by host-issued file IDs.

## Intended outcome

Read chosen text or binary references from a known revision without exposing unrelated paths.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/4. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include project_id, revision, files.
- [ ] Bind file IDs to the requested revision.
- [ ] Honor text selection and binary reference semantics.
- [ ] Preserve Unicode and reject mismatched hashes or unauthorized resources.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Try one allowed module and one sibling-project file. The forbidden file must never appear in the response.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-154, CC-165

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/4 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 590
- MANIM_INTEGRATION.md · L72
- FEATURE_GAP_AUDIT.md · L175, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-166


---

# CC-167 · manim_create_project — Create an authored Manim project

CC-167  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Create a versioned project for an explicitly pinned runtime. Accept arbitrary user/model-authored Python within the project. Templates and exposed parameter forms are optional. Saving code never runs it.

## Intended outcome

Create one editable, versioned scene project per authorized creation request.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/5. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include name, runtime_pin_id, idempotency_key.
- [ ] Resolve the requested runtime and validate supplied bindings.
- [ ] Allow blank and custom multi-file source.
- [ ] Initialize a recoverable immutable revision.
- [ ] Handle retries without cloning the project.
- [ ] No prescribed scene-template count or feature whitelist. Execution remains subject to declared runtime capabilities and genuine isolation.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Replay an identical creation, then change the payload under its key. Only the first creation may persist.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-146, CC-154, CC-162

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/5 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 590
- MANIM_INTEGRATION.md · L72
- FEATURE_GAP_AUDIT.md · L176, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-167


---

# CC-168 · manim_apply_files — Atomically edit project files

CC-168  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Apply an all-or-nothing file transaction against expected_revision and per-file hashes. Create a new recoverable revision. Never write outside the project or execute changed code.

## Intended outcome

Apply a multi-file patch atomically with a recoverable revision.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/6. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include project_id, expected_revision, operations, summary, idempotency_key.
- [ ] Validate paths, operations, expected revision and file hashes.
- [ ] Stage all operations before publishing one revision.
- [ ] Reject escape attempts, symlinks and stale writes.
- [ ] Leave current working content intact on failure.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Fail the last operation of a multi-file change and verify byte-for-byte preservation of earlier files. Retry valid work exactly once.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-154, CC-166, CC-167

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/6 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 590
- MANIM_INTEGRATION.md · L73
- FEATURE_GAP_AUDIT.md · L177, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-168


---

# CC-169 · manim_list_scenes — Discover scene candidates without execution

CC-169  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Scan project syntax and registered scene metadata without importing Python modules. Static discovery may be incomplete. Unresolved inheritance or dynamic factories require isolated runtime validation.

## Intended outcome

List static scene candidates without executing imports or factories.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/7. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include project_id, revision.
- [ ] Parse the requested revision statically.
- [ ] Read registered metadata and flag incomplete discovery.
- [ ] Return structured syntax locations without loading modules.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Scan a scene containing import side effects and a factory. The static candidate list must never claim to be exhaustive or run the factory.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-154, CC-165

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/7 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 591
- MANIM_INTEGRATION.md · L74, 80
- FEATURE_GAP_AUDIT.md · L178, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-169


---

# CC-170 · manim_discover_scenes — Discover dynamic scenes in an isolated worker

CC-170  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Run explicitly requested project-module imports or scene factories in an isolated worker and register renderable scene IDs. This supports imported/generated scene classes that static discovery cannot resolve. It executes Python and is never a read-only inspection.

## Intended outcome

Register executable or factory-generated scenes within a pinned isolated worker.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/8. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include project_id, revision, entrypoints, resource_budget_profile_id, idempotency_key.
- [ ] Use explicit entrypoints and a resource profile.
- [ ] Track asynchronous discovery by job ID.
- [ ] Persist a replay locator containing file, factory, parameters and scene key.
- [ ] Re-resolve at the same pin without passing Python objects to the host.
- [ ] Module-export discovery may return imported or dynamically created scene classes. Factory discovery calls the named project function with JSON data and accepts its mapping of stable scene keys to supported scene classes/factories. Validate engine compatibility in the worker.
- [ ] Persist a host-owned replay locator containing the entrypoint file ID, source revision, export/factory name, factory parameters/hash and stable returned scene key. The render worker resolves that locator again under the same pin. Never serialize executable Python objects into the host process.
- [ ] If the source/runtime changes or replay no longer resolves the registered scene key, reject the render and require rediscovery instead of silently selecting another scene.
- [ ] Poll manim_job_status for the completed discovery receipt and registered scene IDs. Genuine OS isolation and declared resource budgets are mandatory. Static scanning is not an execution sandbox.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Change a factory output or its pin and require rediscovery. Ensure no fallback to a different class.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-149, CC-150, CC-151, CC-154, CC-169

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/8 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 591
- MANIM_INTEGRATION.md · L74, 80
- FEATURE_GAP_AUDIT.md · L179, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-170


---

# CC-171 · manim_validate_scene — Validate syntax or run isolated validation

CC-171  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Syntax mode parses/compiles without importing or executing source. Omit scene_id to validate all Python files in the project snapshot before any scene has been registered. Runtime mode requires a scene_id and may import modules/construct scenes, so it runs in a genuinely isolated worker and may return an asynchronous job. Neither mode proves final visual correctness.

## Intended outcome

Return project-wide syntax diagnostics or verified isolated runtime validation as requested.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/9. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include project_id, revision, mode, idempotency_key.
- [ ] Parse syntax without a scene ID or imports.
- [ ] Require a resource profile for execution.
- [ ] Validate runtime bindings and parameter values.
- [ ] Refuse executable validation if the isolation boundary is unavailable.
- [ ] For runtime mode, resolve/record the resource profile before execution. If genuine isolation is unavailable, return ISOLATION_UNAVAILABLE. Syntax checking is not a substitute sandbox.
- [ ] Validation snapshots are immutable. Later file edits never alter an already-running validation.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Remove isolation and try both modes. Syntax reporting remains available while runtime returns ISOLATION_UNAVAILABLE.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-149, CC-150, CC-151, CC-154, CC-169

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/9 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 591
- MANIM_INTEGRATION.md · L74
- FEATURE_GAP_AUDIT.md · L180, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-171


---

# CC-172 · manim_render — Render a scene with an explicit delivery contract

CC-172  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Queue an isolated draft/final render from an immutable snapshot. Report requested output FPS and actual native render FPS separately. Do not silently retime, truncate, pad or substitute engines. Require qualified format, alpha and frame-sequence capabilities.

## Intended outcome

Produce an isolated render job that preserves the authored timing contract.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/10. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include project_id, revision, scene_id, quality, target, timing_policy, resource_budget_profile_id, idempotency_key.
- [ ] Freeze the scene, bindings, profile, budget and source fingerprint.
- [ ] Distinguish native and requested rates with approved conform only.
- [ ] Handle sequence output using a qualified adapter.
- [ ] Issue verified output references only after decoding succeeds.
- [ ] Pinned ManimGL adapters may accept only integer native FPS. Rational delivery requires an explicitly authorized conform policy or an UNSUPPORTED_CAPABILITY error.
- [ ] Do not interpret ManimGL -s as a frame sequence. It can mean a last-frame still. Do not reinterpret animation-index CLI flags as time/frame ranges. Consult the pinned engine and adapter reference.
- [ ] Arbitrary authored Python is allowed inside the isolated project runtime. Absence of a template is not an error.
- [ ] Final output must be decoded/probed for dimensions, frame count, duration, alpha mode, color and content integrity before receiving a passed verification receipt.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Request unsupported exact fractional FPS, then explicitly conform. Validate all output timestamps, alpha, color and count. A last-frame still cannot satisfy a sequence request.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-154, CC-155, CC-171

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/10 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 592
- MANIM_INTEGRATION.md · L75
- FEATURE_GAP_AUDIT.md · L181, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-172


---

# CC-173 · manim_job_status — Read validation/render job status

CC-173  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Read job progress, diagnostics and immutable result references. A successful process exit alone does not qualify a rendered output for insertion.

## Intended outcome

Provide accurate status and diagnostics for discovery, validation and rendering.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/11. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include job_id.
- [ ] Resolve the job inside current authorization.
- [ ] Distinguish queued, running, cancelled, failed and verified results.
- [ ] Expose immutable receipts only for validated artifacts.
- [ ] Redact paths, secrets and unrelated diagnostics.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Simulate exit code zero with corrupt frames. Polling must never label it verified or return a valid output receipt.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-154, CC-172

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/11 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 592
- MANIM_INTEGRATION.md · L75
- FEATURE_GAP_AUDIT.md · L182, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-173


---

# CC-174 · manim_cancel_job — Cancel an isolated job

CC-174  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Request cancellation of the named job and reap its worker/process tree. Preserve source revisions and previously verified outputs. Partial artifacts never become verified timeline media.

## Intended outcome

Stop a named job and its descendants without losing the prior revision.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/12. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include job_id, idempotency_key.
- [ ] Verify job ownership, reason and idempotency.
- [ ] Coordinate cancellation with a concurrently finishing worker.
- [ ] Reap descendants and quarantine partial results.
- [ ] Retain the previous successful render.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Cancel twice while the child is writing. Confirm no surviving process or partial replacement and stable final status.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-154, CC-173

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/12 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 592
- MANIM_INTEGRATION.md · L75, 160
- FEATURE_GAP_AUDIT.md · L183, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-174


---

# CC-175 · manim_preview_frames — Return actual rendered preview frames

CC-175  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Extract requested frames from a verified output and return host image references. Only a vision-capable model receiving image content can visually inspect them. A text-only model receives metadata and must not claim it saw the frames.

## Intended outcome

Offer actual frame samples from verified media for deliberate review.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/13. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include output_id, verification_id, frame_indices, background.
- [ ] Check the receipt and zero-based frame indices.
- [ ] Honor background preview and optional image delivery.
- [ ] Provide scoped host references.
- [ ] Use negotiated vision capabilities and explicit context permissions.
- [ ] The host determines model capabilities. Caller assertions never grant vision support. Delivering frames does not itself establish that a model/user reviewed them.
- [ ] Reject out-of-range frame indices. Cache previews by immutable output hash, frame index and display background. Never rerun arbitrary Python to extract a frame.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Accept indices 0 and 179 for 180 frames, reject 180 and verify a text-only model never receives unauthorized images or claims visual approval.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-154, CC-157, CC-173

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/13 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 592
- MANIM_INTEGRATION.md · L76, 162
- FEATURE_GAP_AUDIT.md · L184, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-175


---

# CC-176 · manim_propose_dependencies — Propose app-managed dependency changes

CC-176  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Record a dependency request and proposed pinned lockfile change. Never install packages, run a shell, fetch a user-supplied URL, or modify a runtime implicitly. Existing authorization may cover the proposal. The host decides the next app-managed step.

## Intended outcome

Produce a reviewable dependency proposal separate from installation.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/14. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include project_id, revision, requests, idempotency_key.
- [ ] Resolve the immutable project and request set.
- [ ] Describe pinned lock changes with source and hashes.
- [ ] Preserve the current runtime while the host manager evaluates the request.
- [ ] Reject implicit fetching or shell execution.
- [ ] The separate host dependency manager must enforce exact pins, hashes, provenance and applicable authorization before installing. It creates a new runtime pin. It never changes the pin used by a running job.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Propose an untrusted dependency and verify no network call, package installation or active pin mutation occurs.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-148, CC-154, CC-165

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/14 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 593
- MANIM_INTEGRATION.md · L77
- FEATURE_GAP_AUDIT.md · L185, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-176


---

# CC-177 · manim_expose_controls — Expose optional editable scene parameters

CC-177  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Attach an optional JSON-Schema parameter form and typed bindings to authored scene code. This is an editable convenience, not a template whitelist or a restriction on Python features. Saving bindings does not execute the scene.

## Intended outcome

Bind optional typed visual controls to an exact source revision.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/15. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include project_id, expected_revision, scene_id, parameter_schema, default_values, bindings, idempotency_key.
- [ ] Validate parameter schema, defaults, bindings and UI hints.
- [ ] Treat input as data with no Python string interpolation.
- [ ] Fallback to an editable structured value for unknown controls.
- [ ] Protect newer manual source changes.
- [ ] Validate default/current values against the parameter schema. Treat values as data, never Python string interpolation. Unsupported widgets fall back to an editable JSON form without deleting source capabilities.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Submit an invalid default then a corrected schema. Re-edit the source before applying a stale form and verify rejection.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-154, CC-168, CC-171

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/15 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 593
- MANIM_INTEGRATION.md · L77
- FEATURE_GAP_AUDIT.md · L186, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-177


---

# CC-178 · manim_insert_timeline — Insert a verified animation into the timeline

CC-178  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Insert the explicitly named verified output as overlay, insert or replacement within a host-authorized scope. Compare timeline revision atomically and commit one undo transaction. Draft use must be explicit. No unrelated timeline changes.

## Intended outcome

Insert verified animation media once at the authorized selection.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/16. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include timeline_id, expected_timeline_revision, output_id, verification_id, expected_source_digest, placement, idempotency_key.
- [ ] Check current timeline revision, receipt, source digest, alpha and scope.
- [ ] Honor overlay, insert and replace rules.
- [ ] Keep draft use explicit and separate from approved final delivery.
- [ ] Commit one reversible edit.
- [ ] Host verifies passed artifact receipt, matching immutable source/runtime hashes, availability, alpha compatibility, active authorization and any applicable visual-review policy.
- [ ] Importing or rendering code does not imply permission to insert it into any arbitrary timeline. Honor the existing task scope without redundant approval prompts.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Insert an approved transparent overlay twice with the same request key. Confirm one clip, unchanged narration and one undo. Deny a forged receipt.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-154, CC-156, CC-173

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/16 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 594
- MANIM_INTEGRATION.md · L78
- FEATURE_GAP_AUDIT.md · L187, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-178


---

# CC-179 · manim_update_timeline — Update an existing animation clip

CC-179  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Replace only the specified clip output/bindings with a newly verified render. Check both timeline and clip revisions, preserve placement by default, and produce one undo transaction. Never overwrite newer manual edits on a stale job completion.

## Intended outcome

Replace exactly one chosen clip while preserving its authored placement and rollback data.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/17. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include timeline_id, expected_timeline_revision, clip_id, expected_clip_revision, scope_id, output_id, verification_id, expected_source_digest, timing, idempotency_key.
- [ ] Check both clip and timeline versions, receipt, source digest and scope.
- [ ] Preserve layout and bindings by default.
- [ ] Apply authorized timing changes only inside the named interval.
- [ ] Keep the old verified output available for undo.
- [ ] A timing change is limited to the authorized interval and named clip. This tool cannot silently ripple unrelated clips or alter project frame rate, color, audio or export settings.
- [ ] Keep the previous verified output available for undo. Editing project source never destroys previously rendered media.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Move the clip while a replacement renders. Reject stale completion, then update the new revision and undo without moving unrelated clips.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-154, CC-178

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/17 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 594
- MANIM_INTEGRATION.md · L78
- FEATURE_GAP_AUDIT.md · L188, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-179


---

# CC-180 · manim_restore_revision — Restore project source as a new revision

CC-180  /  Manim tool  /  Rust animation tools  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Copy a prior project snapshot into a new revision using optimistic concurrency. Retain history, immutable outputs and runtime pins. This changes source/configuration only. It does not execute code or automatically alter timeline clips.

## Intended outcome

Recover old source as a new revision without mutating the timeline.

## Code-complete checklist

- [ ] Enforce both JSON schemas at MANIM_TOOLS.json#/tools/18. Reject invalid types, fields and alternatives before any side effect.
- [ ] Check host authorization and resource scope on each invocation. Required input fields include project_id, expected_revision, restore_from_revision, idempotency_key.
- [ ] Authorize and locate both immutable source revisions.
- [ ] Use expected revision and idempotency checks.
- [ ] Copy the recovered tree and pin references forward.
- [ ] Retain history without executing code or auto-replacing active clips.
- [ ] Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.

## Acceptance and failure test

Restore the same snapshot twice and verify one new revision. A stale request must leave timeline bindings and render bytes unchanged.

## Evidence required to close

Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.

## Prerequisites

CC-154, CC-168

## Source references

- Requirements · CCP-056
- Production · PROD-33
- MANIM_TOOLS.json#/tools/18 · full input and output contract
- content-creator-pro-engineering-guide.html#implement-the-19-broker-contracts
- content-creator-pro-engineering-plan.md · L583, 585, 590
- MANIM_INTEGRATION.md · L73
- FEATURE_GAP_AUDIT.md · L189, 356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-180


---

# CC-181 · Close the draft, repair and verified insertion loop

CC-181  /  Engineering  /  Automation QA  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Manual creation and three optional assistants must operate on one versioned project.

## Intended outcome

A novice can generate custom motion, review real frames, repair an error, insert once and reopen the complete project.

## Code-complete checklist

- [ ] Begin with a manual blank GL scene then repeat through each provider.
- [ ] Use the manifest workflow, version-pinned references and authorized cues.
- [ ] Expose writing, rendering, checking, ready and Stop.
- [ ] Preserve input data without inventing claims.
- [ ] Feed diagnostics to the next revision and stop repeated failures with user continuation.
- [ ] Keep text-only review distinct from delivered images.
- [ ] Insert as one undoable transaction only within scope.

## Acceptance and failure test

Create Upload, Analyze and Report with timed arrows. Break an import, repair it, adjust via Code and chat, cancel a replacement and reopen. Verify last good output, correct scope and unaffected narration.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-147, CC-156, CC-158, CC-159, CC-160, CC-162, CC-163, CC-164, CC-165, CC-166, CC-167, CC-168, CC-169, CC-170, CC-171, CC-172, CC-173, CC-174, CC-175, CC-176, CC-177, CC-178, CC-179, CC-180

## Source references

- Requirements · CCP-054, CCP-055, CCP-056
- Production · PROD-31, PROD-32, PROD-33
- content-creator-pro-engineering-guide.html#l10
- content-creator-pro-engineering-plan.md · L61, 598–602
- PRODUCT_SPEC.md · L269, 271, 273, 275, 277, 444
- DESIGN_SPEC.md · L182, 184, 186, 188, 190, 276
- MANIM_INTEGRATION.md · L88, 90–96, 98, 100, 155, 157, 160, 162, 166
- FEATURE_GAP_AUDIT.md · L149, 191, 289, 354–356
- README.md · L23
- content-creator-pro-production-gaps.md · L366, 368, 370, 372, 374, 376–377, 379, 381, 383, 385, 387–388, 390, 392, 394, 396, 398
- Full source crosswalk · trace/tickets.json → CC-181


---

# CC-182 · Organize libraries and audition alternate takes

CC-182  /  Engineering  /  Media library  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Implement persistent project and reusable-library views with event organization and nondestructive takes.

## Intended outcome

A creator can find unused clips, try a replacement and return to the prior take without losing edits.

## Code-complete checklist

- [ ] Store libraries, events, keywords, ratings, favorites and saved smart collection queries.
- [ ] Derive used and unused state from all active sequence occurrences.
- [ ] Show distinct project and library collections with missing-media states.
- [ ] Create named versions and A/B take groups tied to source IDs.
- [ ] Preview without mutation and confirm a swap as one undoable transaction.
- [ ] Preserve organization and alternatives after migration.
- [ ] Suggest groups for chapters, takes and assets and allow renaming, regrouping and undo without moving source media.

## Acceptance and failure test

Audition a longer take, cancel, approve a replacement and undo it. Move source media and relink. Verify favorites, usage, prior versions and active edits survive reopening.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-032 · Shared capability test

Swap takes without losing the prior edit. Find favorites and unused footage accurately.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-33, CC-35

## Source references

- Requirements · CCP-032, CCP-034
- Production · PROD-35
- Comparison · FCP-03, FCP-06
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L606–614
- PRODUCT_SPEC.md · L174, 176, 454
- FEATURE_GAP_AUDIT.md · L111, 113–118, 201, 204, 332, 334
- content-creator-pro-production-gaps.md · L413, 415, 417, 419, 421, 423
- Full source crosswalk · trace/tickets.json → CC-182


---

# CC-183 · Find spoken phrases and visible controls offline

CC-183  /  Engineering  /  Search  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Attach searchable speech, OCR and optional visual features to source presentation times and resolve matches through the edit map.

## Intended outcome

A search result lands at the correct source or sequence occurrence after trims, retiming or relocation.

## Code-complete checklist

- [ ] Build local source-ID and PTS indexes for transcript words and visible text.
- [ ] Provide optional local scene embedding search with versioned model identity.
- [ ] Map each hit to all surviving sequence occurrences.
- [ ] Show original-source matches separately when their sequence range was removed.
- [ ] Reindex changed inputs incrementally without changing edits.
- [ ] Keep text search usable without optional models or network.

## Acceptance and failure test

Search a known phrase and dashboard label in a reused, retimed clip. Relink it, delete the derived index and regenerate offline. Verify the same target frames and no phantom removed occurrence.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-034 · Shared capability test

Search a known phrase and dashboard view. Results seek to matching source ranges without network access.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-28, CC-34, CC-108, CC-182

## Source references

- Requirements · CCP-017, CCP-032, CCP-034
- Production · PROD-35
- Comparison · FCP-08
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L614
- PRODUCT_SPEC.md · L177
- FEATURE_GAP_AUDIT.md · L206, 241, 317, 332, 334
- content-creator-pro-production-gaps.md · L413, 415, 417, 419, 421, 423
- Full source crosswalk · trace/tickets.json → CC-183


---

# CC-184 · Qualify spoken languages independently of the interface

CC-184  /  Qualification  /  Speech QA  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

The audit identifies a version-specific 23-language expansion in the reference product. Test recognition, transcript search and caption generation with the actual local engines.

## Intended outcome

Each supported capability has a published language matrix with no assumed equivalence to UI localization.

## Code-complete checklist

- [ ] Reconcile reference languages with available licensed packs and log unmatched locales.
- [ ] Use native-reviewed audio, names and punctuation.
- [ ] Score transcription, search, timing and protected disfluencies per language.
- [ ] Qualify optional local translation separately.
- [ ] Expose manual correction and downgrade unsupported cleanup to review.
- [ ] Do not copy another product’s hardware restriction.

## Acceptance and failure test

Switch UI locale while replaying two distinct spoken languages. Verify output selection, Unicode and search survive. An untested language cannot receive a production label.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-02, CC-107, CC-112, CC-183

## Source references

- Requirements · CCP-030, CCP-034, CCP-B02
- Production · PROD-16, PROD-17, PROD-35
- content-creator-pro-engineering-guide.html#l07
- content-creator-pro-engineering-plan.md · L420–430, 614
- PRODUCT_SPEC.md · L26, 546, 555
- FEATURE_GAP_AUDIT.md · L32, 221, 223, 225, 241, 306, 330, 334
- content-creator-pro-production-gaps.md · L195, 197, 199, 201, 203, 205–206, 208, 210, 212, 214, 216, 413, 415, 417, 419, 421, 423
- Full source crosswalk · trace/tickets.json → CC-184


---

# CC-185 · Synchronize camera angles using timecode and waveform alignment

CC-185  /  Engineering  /  Multicam  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Resolve time offsets and gradual clock drift before grouping different recording devices into one multicamera scene.

## Intended outcome

Aligned camera views and a chosen reference microphone share a common timeline, with uncertain regions visible for correction.

## Code-complete checklist

- [ ] Prefer compatible source timecode and validate units.
- [ ] Correlate waveform windows when timecode is absent or unreliable.
- [ ] Estimate offset and drift at several positions and expose confidence.
- [ ] Represent dropped spans and allow manual corrections.
- [ ] Retain angle metadata and corrected mappings after save and retime.

## Acceptance and failure test

Use four angles with mixed frame rates, one drifting recorder, a dropped section and ambiguous repeated sound. Check the alignment across the take and require correction where confidence is low.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-28, CC-29, CC-66

## Source references

- Requirements · CCP-035
- Production · PROD-36
- Comparison · FCP-04
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L615
- PRODUCT_SPEC.md · L179, 440, 454, 653
- FEATURE_GAP_AUDIT.md · L202, 335
- content-creator-pro-production-gaps.md · L424, 426, 428, 430, 432, 434
- Full source crosswalk · trace/tickets.json → CC-185


---

# CC-186 · Switch camera angles without changing the master voice

CC-186  /  Engineering  /  Multicam  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Build the angle browser, manual switches and reviewable automatic directing suggestions using the aligned camera group.

## Intended outcome

Choosing a different view keeps one continuous approved microphone and makes each angle decision editable.

## Code-complete checklist

- [ ] Display synchronized angle previews and missing spans.
- [ ] Keep video selection separate from the master audio role.
- [ ] Create reversible frame-accurate manual switches.
- [ ] Suggest cuts using an approved directing style and expose ambiguous choices.
- [ ] Protect manual overrides when recalculating.
- [ ] Persist angle edits through trims, reopening and delivery.

## Acceptance and failure test

Switch across four angles, override a proposed cut, then retime and reopen. Verify the chosen mic is heard once with no gap and unavailable angles cannot create silent picture holes.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-035 · Shared capability test

Four-angle reference stays synchronized. Angle changes preserve chosen narration and create no duplicate audio.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-41, CC-185

## Source references

- Requirements · CCP-035
- Production · PROD-36
- Comparison · FCP-04
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L615
- PRODUCT_SPEC.md · L180, 440
- FEATURE_GAP_AUDIT.md · L202, 335
- content-creator-pro-production-gaps.md · L424, 426, 428, 430, 432, 434
- Full source crosswalk · trace/tickets.json → CC-186


---

# CC-187 · Add a desktop live multicamera workflow

CC-187  /  Engineering  /  Capture platform  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Extend the independent take recorder to a qualified set of simultaneously available camera sources and editable live choices.

## Intended outcome

A presenter can direct the view during a recording while retaining the synchronized individual angles for revision.

## Code-complete checklist

- [ ] Enumerate supported simultaneous sources and request each explicitly.
- [ ] Preflight aggregate capture capacity and selected master audio.
- [ ] Preview available angles and store timed live switch decisions.
- [ ] Preserve isolated source fragments and a playable chosen view.
- [ ] Flag interrupted angles and offer a remaining source.
- [ ] Document tested platform combinations and differences from mobile reference workflows.

## Acceptance and failure test

Capture a live switch, disconnect the active camera, choose a surviving angle and reopen the source group. Verify the original camera feeds and one master narration remain recoverable.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-78, CC-185, CC-186

## Source references

- Requirements · CCP-035, CCP-043, CCP-048
- Production · PROD-36, PROD-41
- Comparison · FCP-04
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L610, 615, 620
- FEATURE_GAP_AUDIT.md · L202, 234, 335, 343, 348
- content-creator-pro-production-gaps.md · L424, 426, 428, 430, 432, 434, 479, 481, 483, 485, 487, 489
- Full source crosswalk · trace/tickets.json → CC-187


---

# CC-188 · Correct webcam lighting and match selected camera shots

CC-188  /  Engineering  /  Color science  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Provide reversible presenter correction plus detailed grading tools, with independent treatment of the captured software interface.

## Intended outcome

The presenter can match cameras or improve lighting without tinting product colors.

## Code-complete checklist

- [ ] Analyze selected camera exposure and white balance.
- [ ] Offer reference-shot matching with intensity, before/after and bypass.
- [ ] Expose wheels, curves, color looks, scopes and LUT controls under advanced settings.
- [ ] Version parameters and preserve effect order.
- [ ] Exclude protected screen layers from camera corrections.
- [ ] Explain unavailable or incompatible LUTs.

## Acceptance and failure test

Use a mixed-lighting scene with a known UI color chart. Match the cameras, replace a LUT and toggle bypass. Confirm protected pixels remain unchanged and a missing LUT raises a visible issue.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-036 · Shared capability test

Mixed-camera scene matches acceptably. Known screen UI colors remain unchanged when protection is enabled.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-39, CC-103

## Source references

- Requirements · CCP-036, CCP-038
- Production · PROD-37
- Comparison · FCP-15
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L616
- PRODUCT_SPEC.md · L185–186, 454
- FEATURE_GAP_AUDIT.md · L213, 336, 338
- content-creator-pro-production-gaps.md · L435, 437, 439, 441, 443, 445
- Full source crosswalk · trace/tickets.json → CC-188


---

# CC-189 · Preserve color intent through high-precision HDR and SDR delivery

CC-189  /  Engineering  /  Color science  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Build a declared input, working, display and output transform chain with verified precision.

## Intended outcome

Users can preview and export correctly tagged color across supported displays with clear SDR fallback behavior.

## Code-complete checklist

- [ ] Interpret primaries, transfer, matrix, range and source bit depth.
- [ ] Pin the color configuration and define a high-precision working space.
- [ ] Check precision of every active effect and LUT.
- [ ] Apply explicit display and output conversions, including reviewed tone mapping.
- [ ] Retain required 10-bit depth and HDR metadata through encoding.
- [ ] Identify unsupported displays or missing tags and request correction where needed.

## Acceptance and failure test

Pass grayscale ramps and known patches through a qualified HDR monitor and an SDR display. Inspect decoded precision and tags, then inject an 8-bit-only filter and ensure the incompatible path is disclosed.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-038 · Shared capability test

Known ramps and patches survive the declared pipeline. SDR/HDR output tags and tone maps match reference expectations.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-39, CC-42, CC-188

## Source references

- Requirements · CCP-036, CCP-038
- Production · PROD-37
- Comparison · FCP-15, FCP-16
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L286, 293, 616
- PRODUCT_SPEC.md · L186–187, 441, 455, 652
- FEATURE_GAP_AUDIT.md · L213–214, 336, 338
- content-creator-pro-production-gaps.md · L435, 437, 439, 441, 443, 445
- Full source crosswalk · trace/tickets.json → CC-189


---

# CC-190 · Enforce complete privacy-mask coverage across frames

CC-190  /  Engineering  /  Privacy engineering  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Provide editable protected regions with a verification path that detects exposure during motion and compositing.

## Intended outcome

A selected secret remains hidden for its entire intended range, including across cuts and transitions.

## Code-complete checklist

- [ ] Create interval-scoped rectangles, ovals and adjustable regions with opaque, mosaic and blur modes.
- [ ] Attach masks to source or frame space as chosen.
- [ ] Apply masking to every contributing layer before unprotected samples can blend.
- [ ] Maintain exact coverage through crop, focus, retiming and aspect changes.
- [ ] Use conservative opaque coverage or block affected delivery if protection becomes uncertain.
- [ ] Keep suggestions and verified regions visually distinct.

## Acceptance and failure test

Use a moving synthetic secret, split and zoom the clip, and examine every decoded frame including transition handles. Force one exposed frame and confirm the delivery fails the protection check.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-29, CC-39, CC-42, CC-96

## Source references

- Requirements · CCP-037, CCP-B05
- Production · PROD-38
- Comparison · FCP-13
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L286, 293, 617
- PRODUCT_SPEC.md · L29, 188, 442, 603
- FEATURE_GAP_AUDIT.md · L35, 211, 309, 337
- content-creator-pro-production-gaps.md · L446, 448, 450, 452, 454, 456
- Full source crosswalk · trace/tickets.json → CC-190


---

# CC-191 · Protect a selected region with Hide this

CC-191  /  Engineering  /  Automation and privacy  /  Lesson 08 · Make one click safe to repeat

## What this covers

A mask must cover sensitive pixels through edits, motion and uncertain tracking.

## Intended outcome

The user can hide a name for an interval, inspect coverage and prevent accidental exposure.

## Code-complete checklist

- [ ] Create a source-attached opaque region before motion with optional blur or mosaic treatment.
- [ ] Accept manual positioning and tracking corrections with explicit interval bounds.
- [ ] Maintain protection through crop, zoom, blends, reverse and retiming.
- [ ] Identify uncertain frames and apply conservative cover or block affected delivery.
- [ ] Preserve correction keys on rerun and offer reversible changes.
- [ ] Present suggestions as review aids without claiming automatic detection of every secret.

## Acceptance and failure test

Track a moving test name through occlusion and a transition, then inspect every frame. Force loss of tracking and verify no unprotected export is possible.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-89, CC-96, CC-125, CC-190

## Source references

- Requirements · CCP-019, CCP-037, CCP-B05
- Production · PROD-30, PROD-38
- Comparison · FCP-13
- content-creator-pro-engineering-guide.html#l08
- content-creator-pro-engineering-plan.md · L286, 293, 468, 617
- PRODUCT_SPEC.md · L29, 603–604
- FEATURE_GAP_AUDIT.md · L35, 120, 122–127, 146, 211, 309, 319, 337
- content-creator-pro-production-gaps.md · L352, 354, 356, 358, 360, 362, 446, 448, 450, 452, 454, 456
- Full source crosswalk · trace/tickets.json → CC-191


---

# CC-192 · Validate the editable narrated-demo recipe with first-time creators

CC-192  /  Qualification  /  Product design and QA  /  Lesson 08 · Make one click safe to repeat

## What this covers

The suggested 45-second example provides a reproducible learning scenario without imposing a duration or effect quota.

## Intended outcome

A presenter can adapt a result-first demo, control emphasis and deliver a clear local file without coaching.

## Code-complete checklist

- [ ] Offer an explicitly selected original editable template with opening result, task, sidebar action, comparison and closing card.
- [ ] Use example boundaries 0/4/10/25/36/45 seconds and let users change every duration.
- [ ] Coordinate restrained reveal sounds, quiet tension, ducked narration, captions, callouts and a fading end.
- [ ] Keep the template optional and the default viewer empty.
- [ ] Test comprehension without sound and usability with keyboard and reduced motion.
- [ ] Measure actual task errors, recovery and time to a correct export and avoid unverified engagement claims.

## Acceptance and failure test

Ask first-time users to adapt the example to a longer take, add a privacy cover, move PiP and export a vertical file plus TXT. Document observed failures and verify no template-duration cap or forced sounds.

## Evidence required to close

Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.

## Prerequisites

CC-61, CC-100, CC-103, CC-126, CC-127, CC-128, CC-129, CC-130, CC-191

## Source references

- Requirements · CCP-019, CCP-020, CCP-027, CCP-050, CCP-051
- Production · PROD-05, PROD-25, PROD-28, PROD-29, PROD-30
- content-creator-pro-engineering-guide.html#l08
- content-creator-pro-engineering-plan.md · L60, 465–471, 623–625
- PRODUCT_SPEC.md · L244, 246–252, 254, 452, 488, 497
- DESIGN_SPEC.md · L250, 252, 254, 256, 264
- FEATURE_GAP_AUDIT.md · L288, 319–320, 327, 350–351
- content-creator-pro-production-gaps.md · L65, 67, 69, 71, 73, 75, 297, 299, 301, 303, 305, 307, 330, 332, 334, 336, 338, 340–341, 343, 345, 347, 349, 351–352, 354, 356, 358, 360, 362
- Full source crosswalk · trace/tickets.json → CC-192


---

# CC-193 · Isolate presenters and key backgrounds with editable edges

CC-193  /  Engineering  /  Imaging  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Build foreground extraction and replacement with color keys, luminance keys and local subject segmentation.

## Intended outcome

Users can place graphics behind a person or replace a webcam background without losing the editable foreground.

## Code-complete checklist

- [ ] Accept chroma and luma samples with tolerance controls.
- [ ] Provide local person and object selection.
- [ ] Expose edge refinement, matte preview, opacity and blend controls.
- [ ] Composite blur, custom background or intervening graphics using declared alpha.
- [ ] Persist matte corrections with source time.
- [ ] Provide a simpler fallback when realtime processing cannot keep up.

## Acceptance and failure test

Test hair, motion and low contrast over contrasting backgrounds. Disable segmentation or remove an optional model and verify the user retains source video and manual key or shape controls.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-39, CC-190

## Source references

- Requirements · CCP-026, CCP-037
- Production · PROD-12, PROD-38
- Comparison · FCP-12, FCP-13
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L617
- PRODUCT_SPEC.md · L188, 615, 651
- FEATURE_GAP_AUDIT.md · L210–211, 326, 337
- content-creator-pro-production-gaps.md · L145, 147, 149, 151, 153, 155, 446, 448, 450, 452, 454, 456
- Full source crosswalk · trace/tickets.json → CC-193


---

# CC-194 · Track subjects, masks and attached graphics through occlusion

CC-194  /  Engineering  /  Computer vision  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Estimate motion within a selected interval and retain manual corrections as authoritative tracking anchors.

## Intended outcome

A label follows its target, and a privacy region remains protected when a target disappears or reappears.

## Code-complete checklist

- [ ] Initialize a region or subject at an explicit time.
- [ ] Compute and cache local motion and confidence using source PTS.
- [ ] Attach masks, labels and effects to tracked motion.
- [ ] Detect occlusion, offscreen targets and tracking loss.
- [ ] Offer manual key correction and local reanalysis while preserving existing corrections.
- [ ] Invalidate affected spans after source or edit changes.
- [ ] Apply privacy protection on every uncertain frame.

## Acceptance and failure test

Occlude a moving target, correct a bad track, rerun and reframe. Verify the correction survives and loss cannot silently expose the protected region or jump the label to another object.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-037 · Shared capability test

Tracked blur and segmentation survive zoom and occlusion. Tracking loss is flagged. Correction and final export preserve the full selected interval.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-34, CC-190, CC-193

## Source references

- Requirements · CCP-037, CCP-B05
- Production · PROD-38
- Comparison · FCP-13
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L617
- PRODUCT_SPEC.md · L29, 189, 442, 651
- FEATURE_GAP_AUDIT.md · L35, 211, 309, 337
- content-creator-pro-production-gaps.md · L446, 448, 450, 452, 454, 456
- Full source crosswalk · trace/tickets.json → CC-194


---

# CC-195 · Stabilize shaky recordings and correct rolling shutter

CC-195  /  Engineering  /  Imaging  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Estimate shot motion and sensor distortion while showing the crop and potential artifacts before committing.

## Intended outcome

A creator can steady footage at a chosen strength and restore the original framing.

## Code-complete checklist

- [ ] Analyze each shot independently using source timestamps.
- [ ] Smooth camera paths and expose a crop preview.
- [ ] Offer separately adjustable rolling-shutter correction.
- [ ] Preserve user framing and downstream masks through the transform.
- [ ] Make strength and bypass editable.
- [ ] Report excessive crop or failed motion estimation.

## Acceptance and failure test

Compare shaky footage, a fast pan and a stationary desktop. Reject excessive crop or distorted straight lines, verify bypass and compare approved framing after reopen and export.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-39, CC-194

## Source references

- Requirements · CCP-039
- Production · PROD-39
- Comparison · FCP-14
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L618
- FEATURE_GAP_AUDIT.md · L212, 339
- content-creator-pro-production-gaps.md · L457, 459, 461, 463, 465, 467
- Full source crosswalk · trace/tickets.json → CC-195


---

# CC-196 · Qualify optical-flow retiming and motion-aware blur

CC-196  /  Engineering  /  Imaging  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Build optional motion interpolation and independent blur controls with reviewable fallbacks for text-heavy demos.

## Intended outcome

Slow motion stays smooth where possible while demonstrated labels remain readable and timing remains correct.

## Code-complete checklist

- [ ] Implement nearest, blended and optical-flow sampling over the shared time map.
- [ ] Cache motion fields by source interval, algorithm and parameters.
- [ ] Handle occlusion and shot boundaries without crossing unrelated frames.
- [ ] Apply adjustable bounded motion blur independently from interpolation.
- [ ] Provide artifact comparison and simpler CPU fallback.
- [ ] Check accelerated output against the CPU timeline.

## Acceptance and failure test

Use retimed cursor motion, occluded text and a hard cut. Confirm artifact-prone settings can be bypassed, labels remain readable and fallback leaves all event and output durations unchanged.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-039 · Shared capability test

Reference clips meet agreed artifact thresholds. Unsupported hardware falls back transparently without timing changes.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-28, CC-39, CC-42

## Source references

- Requirements · CCP-024, CCP-039
- Production · PROD-24, PROD-39
- Comparison · FCP-11, FCP-14
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L618
- PRODUCT_SPEC.md · L194, 442, 530
- FEATURE_GAP_AUDIT.md · L209, 212, 221, 223, 225, 324, 339
- content-creator-pro-production-gaps.md · L286, 288, 290, 292, 294, 296, 457, 459, 461, 463, 465, 467
- Full source crosswalk · trace/tickets.json → CC-196


---

# CC-197 · Qualify professional camera profiles and RAW decoding

CC-197  /  Engineering  /  Media formats  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Catalog supported media by container, codec, profile and available controls before enabling each camera path.

## Intended outcome

Imported footage preserves timecode, orientation, sound and color and users can see what processing is supported.

## Code-complete checklist

- [ ] Inventory decoder availability and redistribution rights per host.
- [ ] Read camera metadata, stream configuration, audio channels, timecode and orientation.
- [ ] Expose available nondestructive RAW decode settings.
- [ ] Generate optimized media and proxies tied to the full decode settings.
- [ ] Record import, edit, preview and export results per supported profile.
- [ ] Disclose inaccessible formats and offer lawful reviewed conversion where feasible.

## Acceptance and failure test

Round-trip representative camera files through proxies and original-source export. Verify tags and audio, then present an unavailable proprietary decoder and confirm the workflow remains visibly unsupported.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-042 · Shared capability test

Declared camera formats decode and export with correct timecode, audio, orientation and color metadata.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-43, CC-189

## Source references

- Requirements · CCP-042
- Production · PROD-40
- Comparison · FCP-19
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L619
- PRODUCT_SPEC.md · L198, 455
- FEATURE_GAP_AUDIT.md · L217, 342
- content-creator-pro-production-gaps.md · L468, 470, 472, 474, 476, 478
- Full source crosswalk · trace/tickets.json → CC-197


---

# CC-198 · Qualify depth-aware and Cinematic focus controls

CC-198  /  Engineering  /  Media formats  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Separate supported depth and focus metadata from normal flattened footage, with platform-specific capability checks.

## Intended outcome

Users can change focus when verified source data permits it and can see what will survive export.

## Code-complete checklist

- [ ] Detect and synchronize depth streams and focus metadata.
- [ ] Check available decode and edit capabilities per OS.
- [ ] Support timed focus adjustments on verified inputs.
- [ ] Preserve original depth references through edits and reopen.
- [ ] Report unsupported metadata and offer explicit flattening where permitted.
- [ ] Retain source files unchanged on conversion.

## Acceptance and failure test

Test a supported depth sample and a visually similar flattened clip. Verify editable focus only on the qualified source, then inspect retained or intentionally flattened output metadata.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-197

## Source references

- Requirements · CCP-042
- Production · PROD-40
- Comparison · FCP-19
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L619
- PRODUCT_SPEC.md · L199
- FEATURE_GAP_AUDIT.md · L217, 342
- content-creator-pro-production-gaps.md · L468, 470, 472, 474, 476, 478
- Full source crosswalk · trace/tickets.json → CC-198


---

# CC-199 · Implement spherical preview, orientation and 360-degree export

CC-199  /  Engineering  /  Media formats  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Treat spherical projections and seam handling as a separate camera workflow.

## Intended outcome

A 360-degree clip retains its intended viewpoint and projection after editing and delivery.

## Code-complete checklist

- [ ] Identify supported projection metadata.
- [ ] Provide viewer navigation and a saved initial orientation.
- [ ] Support seam-aware placement, patching and reframing.
- [ ] Distinguish a flat view extract from spherical output.
- [ ] Preserve projection and orientation metadata on compatible exports.
- [ ] Warn on unsupported projection changes.

## Acceptance and failure test

Place a graphic over the seam, rotate the viewpoint and verify orientation and continuity in an independent 360 viewer. Reject an unsupported projection without silently flattening it.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-197

## Source references

- Requirements · CCP-044
- Production · PROD-40
- Comparison · FCP-19
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L619
- PRODUCT_SPEC.md · L200
- FEATURE_GAP_AUDIT.md · L217, 344
- content-creator-pro-production-gaps.md · L468, 470, 472, 474, 476, 478
- Full source crosswalk · trace/tickets.json → CC-199


---

# CC-200 · Preserve paired-eye spatial video through edits

CC-200  /  Engineering  /  Media formats  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Represent stereo views and related metadata independently from spherical projection.

## Intended outcome

Left and right eye content stays synchronized and correctly ordered in qualified spatial delivery.

## Code-complete checklist

- [ ] Read eye identity, pairing and supported spatial tags.
- [ ] Validate temporal and dimensional compatibility.
- [ ] Apply cuts, timing and transforms consistently across views.
- [ ] Expose eye-specific inspection and paired preview.
- [ ] Write and verify eye order and spatial metadata.
- [ ] Report a missing view before export and offer deliberate conversion.

## Acceptance and failure test

Use different left and right markers, trim and retime both, and inspect a compatible viewer. Swap eye tags or remove one stream and verify validation detects the fault.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-044 · Shared capability test

Spherical output preserves orientation. Stereo output preserves eye order and spatial metadata in a compatible viewer.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-197

## Source references

- Requirements · CCP-044
- Production · PROD-40
- Comparison · FCP-19
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L619
- PRODUCT_SPEC.md · L200
- FEATURE_GAP_AUDIT.md · L217, 242, 344
- content-creator-pro-production-gaps.md · L468, 470, 472, 474, 476, 478
- Full source crosswalk · trace/tickets.json → CC-200


---

# CC-201 · Implement a documented FCPXML 1.15 exchange adapter

CC-201  /  Engineering  /  Interchange  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Translate a tested subset of source metadata and timeline operations with explicit handling of lossy conversions.

## Intended outcome

Editors can continue supported projects in a compatible external editor and review any differences beforehand.

## Code-complete checklist

- [ ] Version the accepted FCPXML schema and supported-feature table.
- [ ] Map source IDs, handles, time bases, cuts, gaps, markers, transforms, channels and layouts.
- [ ] Validate imported references before creating a new project copy.
- [ ] Report unsupported effects, fonts, media, timing and metadata per element.
- [ ] Offer Bake, Omit or Cancel while retaining the original.
- [ ] Record independent round-trip results.

## Acceptance and failure test

Open the reference in an independent FCPXML consumer and reimport it. Compare cut frames, handles and channels. Include an unsupported effect and malformed input and verify explicit review or rejection.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-041 · Shared capability test

Round-trip reference cuts and media ranges. Unsupported effects are explicitly reported, never silently discarded.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-28, CC-30, CC-36, CC-39

## Source references

- Requirements · CCP-041
- Production · PROD-43
- Comparison · FCP-20
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L61, 621
- PRODUCT_SPEC.md · L197, 443, 455
- FEATURE_GAP_AUDIT.md · L218, 221, 223, 225, 244, 341
- content-creator-pro-production-gaps.md · L501, 503, 505, 507, 509, 511
- Full source crosswalk · trace/tickets.json → CC-201


---

# CC-202 · Implement and validate OpenTimelineIO exchange

CC-202  /  Engineering  /  Interchange  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Build a versioned OTIO adapter using the same timing and loss semantics as the documented interchange scope.

## Intended outcome

A supported edit can move between tools without silently dropping timing, tracks or effects.

## Code-complete checklist

- [ ] Map OTIO media references, source ranges, rational rates, tracks, gaps, markers and supported transforms.
- [ ] Preserve handles, audio roles and layout facts where representable.
- [ ] Report element-level exceptions and offer Bake, Omit or Cancel.
- [ ] Import into a separate validated project while retaining originals.
- [ ] Publish the supported adapter versions and round-trip matrix.

## Acceptance and failure test

Round-trip through an independent OTIO consumer with mixed-rate clips, missing footage and an unsupported retime. Verify frame positions and a visible loss report, then cancel without modifying the source.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-28, CC-30, CC-36, CC-39

## Source references

- Requirements · CCP-041
- Production · PROD-43
- Comparison · FCP-20
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L61, 621
- PRODUCT_SPEC.md · L197, 443, 677
- FEATURE_GAP_AUDIT.md · L218, 244, 341
- content-creator-pro-production-gaps.md · L501, 503, 505, 507, 509, 511
- Full source crosswalk · trace/tickets.json → CC-202


---

# CC-203 · Maintain a versioned professional feature comparison

CC-203  /  Qualification  /  Product QA  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

The retained audit defines 21 Final Cut comparison categories plus release-specific and companion application additions.

## Intended outcome

A reviewer can distinguish a tested equivalent from a documented gap, platform limit or separate ecosystem proposal.

## Code-complete checklist

- [ ] Bind FCP-01 through FCP-21 to tests and shipped versions.
- [ ] Track finer easing, natural motion blur, independent placement and XML 1.15.
- [ ] Record capability differences by OS and hardware.
- [ ] Keep assumptions about language expansion explicit.
- [ ] Maintain separate Motion, Compressor, iPad and Creator Studio rows.
- [ ] Reference current legal formats and original licensed assets only.

## Acceptance and failure test

Sample all 21 IDs and every delta against build evidence. Refuse an exhaustive parity claim for any untested or unsupported item.

## Evidence required to close

Archive the source revision, repeatable review procedure, report, failed example and reviewer. Keep unresolved findings visible.

## Prerequisites

CC-02

## Source references

- Requirements · CCP-041, CCP-043
- Production · PROD-41, PROD-43
- Comparison · FCP-01, FCP-02, FCP-03, FCP-04, FCP-05, FCP-06, FCP-07, FCP-08, FCP-09, FCP-10, FCP-11, FCP-12, FCP-13, FCP-14, FCP-15, FCP-16, FCP-17, FCP-18, FCP-19, FCP-20, FCP-21
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L61, 604, 606–612, 619–625
- PRODUCT_SPEC.md · L159, 161, 163, 165, 167, 169–170, 204, 206, 455, 495, 645–646, 653
- DESIGN_SPEC.md · L246
- FEATURE_GAP_AUDIT.md · L193, 195, 197–219, 221, 223, 225, 227, 229–231, 237, 239, 290, 341, 343
- README.md · L24
- content-creator-pro-production-gaps.md · L479, 481, 483, 485, 487, 489, 501, 503, 505, 507, 509, 511
- Full source crosswalk · trace/tickets.json → CC-203


---

# CC-204 · Add advanced rotoscoping and surface or camera tracking

CC-204  /  Engineering  /  Computer vision  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Implement separately qualified desktop workflows for traced shapes, planar attachments and camera-relative graphics.

## Intended outcome

An editor can refine a subject boundary or attach an effect to a moving plane or solved camera where data supports it.

## Code-complete checklist

- [ ] Version editable contour points and correction keys.
- [ ] Estimate planar motion and expose a corner alignment preview.
- [ ] Keep 3D camera solutions distinct from 2D region motion.
- [ ] Store reference coordinates and solve confidence per interval.
- [ ] Allow manual correction, bypass and rollback.
- [ ] Publish capability-specific proof and report unsolved intervals.
- [ ] Define track coordinates and per-frame confidence.
- [ ] Provide rotoscope corrections, surface pins and camera transforms.
- [ ] Expose loss of tracking and conservative behavior through occlusion.
- [ ] Keep user fixes when reanalyzing.
- [ ] Verify final alpha and geometry on the CPU path.

## Acceptance and failure test

Track a labeled plane under perspective changes and a separate camera move with parallax. Introduce a textureless section and confirm low confidence is flagged, never misreported as a successful solve. Project a checkerboard on a moving surface and mask an occluded face. Inject a lost track and confirm unsafe output is stopped for review.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-194, CC-203

## Source references

- Requirements · CCP-037, CCP-043
- Production · PROD-38, PROD-41
- Comparison · FCP-13
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L610, 616–617, 620
- PRODUCT_SPEC.md · L455
- FEATURE_GAP_AUDIT.md · L211, 235, 337, 343
- content-creator-pro-production-gaps.md · L446, 448, 450, 452, 454, 456, 479, 481, 483, 485, 487, 489
- Full source crosswalk · trace/tickets.json → CC-204


---

# CC-205 · Author reusable motion templates and ordered adjustment layers

CC-205  /  Engineering  /  Motion graphics  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Expose deeper editing of generated effects while retaining simple presets and per-range adjustments.

## Intended outcome

Users can save an original animated look, reuse it at another duration and refine its underlying properties.

## Code-complete checklist

- [ ] Make timed property keys, easing curves and behaviors directly editable.
- [ ] Expose named parameters and preserve child-layer bindings.
- [ ] Support original vector, particle, 2D and 3D template authoring.
- [ ] Apply ordered effects and scoped adjustment clips to intended lower layers.
- [ ] Retain template version, dependencies and deterministic seeds.
- [ ] Reflow exposed controls across layout and duration changes.
- [ ] Define behaviors, emitters, particle lifetime and deterministic seeds.
- [ ] Bind timing and exposed properties to editable native groups.
- [ ] Render 2D and 3D scenes with alpha.
- [ ] Version the template and package allowed dependencies.
- [ ] Save a compatible fallback for unavailable extensions.

## Acceptance and failure test

Reuse an animated title and particle effect in portrait and landscape, change the order of two adjustments and undo. Verify deterministic output and a clear warning on a missing dependency. Duplicate a seeded title with a particle effect, change color and duration, reopen and compare the composited result. Remove a required plugin and confirm safe fallback.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-043 · Shared capability test

Custom template remains editable and deterministic. Failed extension cannot corrupt project or block recovery.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-29, CC-39, CC-97, CC-203

## Source references

- Requirements · CCP-027, CCP-043
- Production · PROD-26, PROD-41
- Comparison · FCP-09, FCP-10
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L610, 619–620
- PRODUCT_SPEC.md · L191–192, 201
- DESIGN_SPEC.md · L246
- FEATURE_GAP_AUDIT.md · L207–208, 232, 327, 343
- content-creator-pro-production-gaps.md · L308, 310, 312, 314, 316, 318, 479, 481, 483, 485, 487, 489
- Full source crosswalk · trace/tickets.json → CC-205


---

# CC-206 · Run versioned effect extensions outside the editor

CC-206  /  Engineering  /  Extension runtime  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Protect the native project and playback process from unavailable, stalled or crashing third-party effects.

## Intended outcome

A project opens with a verified prior render when an extension is unavailable and can restore the original pin later.

## Code-complete checklist

- [ ] Record extension identities, compatible versions and required capabilities.
- [ ] Load code in a separate constrained worker with explicit resource access.
- [ ] Validate data at the host boundary and support cancellation.
- [ ] Cache the last verified render keyed to exact inputs.
- [ ] Identify stale fallback media and require review before final use.
- [ ] Keep project source intact through failure and dependency restoration.
- [ ] Expose versioned workflow commands separately from effect processing. Restrict extension access to approved media, revisions and operations.

## Acceptance and failure test

Remove an extension, reopen and inspect the fallback. Restore its pinned version, then force a crash and a stall. Verify editable source, responsive UI and no silent substitution of stale frames.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-34, CC-38, CC-205

## Source references

- Requirements · CCP-043
- Production · PROD-41
- Comparison · FCP-21
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L620
- PRODUCT_SPEC.md · L201
- FEATURE_GAP_AUDIT.md · L219, 232, 235, 343
- content-creator-pro-production-gaps.md · L479, 481, 483, 485, 487, 489
- Full source crosswalk · trace/tickets.json → CC-206


---

# CC-207 · Build licensed asset discovery and optional local image tools

CC-207  /  Engineering  /  Creative assets  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Offer independent desktop equivalents for stock discovery and image generation or editing without relying on another publisher’s library.

## Intended outcome

A creator can find or prepare an image for their demo and retain its provenance in a portable project.

## Code-complete checklist

- [ ] Provide searchable original and openly redistributable assets with source, author, license, hash and credit.
- [ ] Separate project imports from reusable assets.
- [ ] Offer reversible image edits and background creation.
- [ ] Gate optional generation on an installed or consented audited local model.
- [ ] Retain source, generation settings and reusable result.
- [ ] Keep ordinary asset editing available offline without weights.
- [ ] Omit raw distribution of assets lacking permission.
- [ ] Search bundled and user-selected assets by metadata.
- [ ] Include the output digest and model revision in the asset lineage, and detect stale previews after a source change.
- [ ] Expose exactly which images and masks a local generation or repair job may read.
- [ ] Restore the last valid asset on inference failure or a cancelled edit.
- [ ] Create a new revision for edits.
- [ ] During consolidation keep restricted originals as unresolved external links and identify items that need replacement or separate permission.

## Acceptance and failure test

Create and revise a background offline, move it in a portable bundle and verify credits. Remove model files or supply an asset restricted from redistribution and verify clear handling without losing the project. Create a background, adjust it and relink after moving the project. Block the model and verify browsing and importing still work without uploads.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-36, CC-182, CC-203, CC-205

## Source references

- Requirements · CCP-017, CCP-027, CCP-032, CCP-043, CCP-B04
- Production · PROD-27, PROD-35, PROD-41
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L610, 614, 620
- PRODUCT_SPEC.md · L28, 202
- FEATURE_GAP_AUDIT.md · L34, 235, 308, 317, 327, 332, 343
- content-creator-pro-production-gaps.md · L319, 321, 323, 325, 327, 329, 413, 415, 417, 419, 421, 423, 479, 481, 483, 485, 487, 489
- Full source crosswalk · trace/tickets.json → CC-207


---

# CC-208 · Capture and retime editable live drawing

CC-208  /  Engineering  /  Creative automation  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Recorded strokes remain independently adjustable after recording and during a retime.

## Intended outcome

Creators can correct a drawing without changing the underlying take.

## Code-complete checklist

- [ ] Capture timed drawing strokes as independent editable layers with undo.
- [ ] Retain each stroke against its clip and geometry through retiming.
- [ ] Preserve stroke style, coordinate space and individual path timing through pause and resume.
- [ ] Expose edit, hide, remove and undo per stroke.
- [ ] Verify corrected overlays on preview, export and project reopen.

## Acceptance and failure test

Draw on the live preview, pause, resume and retime only the second half. Check the cut boundary and undo each stroke without moving camera or narration.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-29, CC-41, CC-78, CC-96, CC-205

## Source references

- Requirements · CCP-027, CCP-043, CCP-B05
- Production · PROD-25, PROD-26, PROD-41
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L610, 620
- PRODUCT_SPEC.md · L29
- FEATURE_GAP_AUDIT.md · L35, 234, 309, 327, 343
- content-creator-pro-production-gaps.md · L297, 299, 301, 303, 305, 307–308, 310, 312, 314, 316, 318, 479, 481, 483, 485, 487, 489
- Full source crosswalk · trace/tickets.json → CC-208


---

# CC-209 · Verify professional coverage and beginner completion with real users

CC-209  /  Qualification  /  Product QA  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Maintain a versioned capability comparison and observe first-time presenters using the independent desktop workflows.

## Intended outcome

Every claimed capability has visible controls, recorded acceptance evidence and an honest status for incomplete equivalents.

## Code-complete checklist

- [ ] Track Final Cut Mac features separately from Motion, Compressor, Creator Studio and iPad equivalents.
- [ ] Link each claimed workflow to its beginner action, editable controls, supported versions and recorded result.
- [ ] Give novice presenters a raw demo without coaching them in editing terminology.
- [ ] Observe privacy protection, sidebar focus, false-start removal, quiet snap, webcam repositioning, vertical output and transcript delivery.
- [ ] Repeat keyboard-only and reduced-motion sessions.
- [ ] Record time to first correct file, hesitation, errors, scope mistakes and recovery.
- [ ] Retest adjusted defaults while keeping advanced controls available.

## Acceptance and failure test

Have a first-time presenter complete the task and inspect the actual video and transcript. Mark a missing output, exposed name or inaccessible action as unresolved even when the surrounding feature category exists.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-42, CC-80, CC-183, CC-186, CC-189, CC-190, CC-192, CC-201, CC-202, CC-203, CC-205

## Source references

- Requirements · CCP-019, CCP-030, CCP-043, CCP-050
- Production · PROD-05, PROD-21, PROD-30, PROD-41
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L61, 606–612, 623–625
- PRODUCT_SPEC.md · L495, 497
- FEATURE_GAP_AUDIT.md · L290, 319, 330, 343, 350
- content-creator-pro-production-gaps.md · L65, 67, 69, 71, 73, 75, 253, 255, 257, 259, 261, 263, 352, 354, 356, 358, 360, 362, 479, 481, 483, 485, 487, 489
- Full source crosswalk · trace/tickets.json → CC-209


---

# CC-210 · Qualify desktop live-angle capture and timed drawing

CC-210  /  Integration  /  Capture QA  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Exercise live-angle recording and timed drawing together on the installed desktop application.

## Intended outcome

A user can switch live views or draw a timed annotation without losing independent camera footage.

## Code-complete checklist

- [ ] Verify the integrated product can discover explicitly selected cameras.
- [ ] Verify the integrated product can synchronize independent sources and preserve the chosen mic.
- [ ] Verify the integrated product can record angle decisions against shared timestamps.
- [ ] Verify the integrated product can record pen strokes as timed editable paths.
- [ ] Verify the integrated product can allow a post-take angle change and removal of a stroke.
- [ ] Verify the integrated product can recover on an unavailable camera.

## Acceptance and failure test

Record two angles with a timed drawing and disconnect one. Reopen, undo the switch and verify master audio continuity and separate layers.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-187, CC-203, CC-208

## Source references

- Requirements · CCP-035, CCP-043, CCP-048, CCP-B05
- Production · PROD-25, PROD-36, PROD-41
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L615
- PRODUCT_SPEC.md · L29
- FEATURE_GAP_AUDIT.md · L35, 234, 309, 335, 343, 348
- content-creator-pro-production-gaps.md · L297, 299, 301, 303, 305, 307, 424, 426, 428, 430, 432, 434, 479, 481, 483, 485, 487, 489
- Full source crosswalk · trace/tickets.json → CC-210


---

# CC-211 · Create reviewable montages and adaptive music edits

CC-211  /  Engineering  /  Automation  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Translate the montage and adaptive soundtrack references into desktop edits with explicit scope.

## Intended outcome

The user can shorten a sequence and refit its licensed music without changing approved narration.

## Code-complete checklist

- [ ] Choose authorized clips and a target length.
- [ ] Score shot boundaries and beats.
- [ ] Preserve speech, protected screen actions and manual locks.
- [ ] Refit music sections and crossfades without stretching voice.
- [ ] Offer before and after and one transactional undo.

## Acceptance and failure test

Generate a shorter montage twice around a protected sentence. Confirm stable clips and no duplicate music. Remove a permissioned asset and request relink.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-120, CC-121, CC-125, CC-182, CC-203

## Source references

- Requirements · CCP-019, CCP-020, CCP-033, CCP-043
- Production · PROD-29, PROD-30, PROD-41
- content-creator-pro-engineering-guide.html#l11
- content-creator-pro-engineering-plan.md · L466–469, 613–615
- FEATURE_GAP_AUDIT.md · L234–235, 319–320, 333, 343
- content-creator-pro-production-gaps.md · L341, 343, 345, 347, 349, 351–352, 354, 356, 358, 360, 362, 479, 481, 483, 485, 487, 489
- Full source crosswalk · trace/tickets.json → CC-211


---

# CC-212 · Generate, repair and replace an editable animation

CC-212  /  Integration  /  Integration QA  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Run the complete user journey on a release candidate. Describe any Manim scene → selected local/API model writes code → render/repair → inspect → insert/update an editable animation.

## Intended outcome

The same scene request can reach the timeline through each authorized provider and remains editable without a model.

## Code-complete checklist

- [ ] Exercise each qualified provider separately and confirm permitted input scope.
- [ ] Create a draft with a repairable issue and inspect the isolated job.
- [ ] Repair, inspect actual frames and verify duration and alpha.
- [ ] Insert on the requested range and change an exposed control.
- [ ] Update the same instance, reopen source and undo.

## Acceptance and failure test

Cancel an update and deliver a stale reply. Keep the previous image and reject its replacement. Disconnect the model and reopen manual code editing.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-147, CC-156, CC-179, CC-181

## Source references

- Requirements · CCP-054, CCP-055, CCP-056
- Production · PROD-31, PROD-32, PROD-33
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L61, 572–602
- DESIGN_SPEC.md · L275
- MANIM_INTEGRATION.md · L155, 157
- FEATURE_GAP_AUDIT.md · L289, 354–356
- content-creator-pro-production-gaps.md · L366, 368, 370, 372, 374, 376–377, 379, 381, 383, 385, 387–388, 390, 392, 394, 396, 398, 530
- Full source crosswalk · trace/tickets.json → CC-212


---

# CC-213 · Create editable destination variants with honest estimates

CC-213  /  Engineering  /  Delivery UI  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Turn one approved sequence into independent LinkedIn, YouTube, Shorts, Reels, square and chat deliverables without modifying the source composition.

## Intended outcome

Changing one destination retains other layouts and previews the exact conversion before export.

## Code-complete checklist

- [ ] Keep source, 16:9, 9:16, 1:1, 4:5, 4:3 and custom layouts with separate settings.
- [ ] Start with 1920×1080 landscape, 1080×1920 vertical, 1080×1350 feed, 1080×1080 square and lightweight chat choices.
- [ ] Validate safe areas, camera position, readable captions, aspect and supported custom dimensions.
- [ ] Show estimated bytes, duration, processing time, actual acceleration, upscale, crop and frame conversion.
- [ ] Recheck destination guidance at release and generate local files without publishing.

## Acceptance and failure test

Prepare a landscape master and vertical copy, edit the crop on one and reopen both. Force an invalid codec size and verify the user can correct it before a render starts.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-028 · Shared capability test

Each offered preset produces a playable file with expected dimensions, audio and subtitles. Failed jobs preserve project.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-08, CC-102

## Source references

- Requirements · CCP-026, CCP-028, CCP-B03
- Production · PROD-27, PROD-42, PROD-44
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L469, 627–637
- PRODUCT_SPEC.md · L27, 617, 625–626
- DESIGN_SPEC.md · L83, 92, 230, 232, 234, 236
- FEATURE_GAP_AUDIT.md · L33, 269, 271, 307, 326, 328
- content-creator-pro-production-gaps.md · L319, 321, 323, 325, 327, 329, 490, 492, 494, 496, 498, 500, 512, 514, 516, 518, 520, 522
- Full source crosswalk · trace/tickets.json → CC-213


---

# CC-214 · Implement CPU-first H.264 and AAC MP4 profiles

CC-214  /  Engineering  /  Media encoding  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Provide the baseline video path for the nine-second exercise and sustained product demo delivery.

## Intended outcome

Every installed platform can render a full-quality 1080p60 and 4K60 MP4 without accelerated codecs.

## Code-complete checklist

- [ ] Use the shared render plan and original sources for H.264/AAC output.
- [ ] Offer source, 720p, 1080p, 1440p, 3840×2160 and compatible custom dimensions.
- [ ] Support 24, 30, 60 and custom rational rates and map variable-rate PTS explicitly.
- [ ] Expose frame repetition or interpolation and predicted upscaling.
- [ ] Preserve selected audio and caption treatment and separate offline throughput from real-time capture claims.

## Acceptance and failure test

Run both installed timing cases and a sustained real-motion project. Inspect decoded frame count, timestamps, audio sync and target-player playback. An unavailable profile must yield a specific error without reducing quality.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-B03 · Shared capability test

Supported-source exports decode at chosen dimensions and frame rate on each OS. No quality paywall.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-42, CC-131

## Source references

- Requirements · CCP-002, CCP-028, CCP-B03
- Production · PROD-02, PROD-42
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L58, 75–77, 104–115, 485–487, 635–638, 649
- PRODUCT_SPEC.md · L27, 381, 617, 619–620
- FEATURE_GAP_AUDIT.md · L33, 269, 271, 302, 307, 328, 364
- content-creator-pro-production-gaps.md · L32, 34, 36, 38, 40, 42, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-214


---

# CC-215 · Automate the nine-second edit acceptance scenario

CC-215  /  Qualification  /  Integration QA  /  Lesson 00 · Start with one repeatable edit

## What this covers

Create a reusable end-to-end test against a selected installed build to catch time mapping and persistence errors.

## Intended outcome

The same test can qualify each new native build at 1080p60 and 4K60 after saving and reopening.

## Code-complete checklist

- [ ] Import the 12-second full-frame source at 60 fps and 48 kHz with unity unprocessed sound and no decorations.
- [ ] Ripple-delete [2,4) to reach 10 seconds and retime edited [3,5) to 2× with pitch preservation.
- [ ] Save, quit, reopen and export H.264/AAC at source size from both mouse and keyboard runs.
- [ ] Check nine seconds, 540 frames, 432000 logical samples per channel and at most one decoded AAC block of padding.
- [ ] Assert flashes at frames 30, 225 and 450 with tone offsets within the proposed 20 ms tolerance.
- [ ] Log pitch processing delay separately from sustained motion performance. Repackage the editing revision on all targets and use that fresh install instead of the earlier shell.

## Acceptance and failure test

Use a deliberately shifted tone and an incorrect cut to demonstrate failure. Run the independent checker on actual installed-app outputs and record package hashes rather than substituting reference files.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-05, CC-25, CC-42, CC-87, CC-214

## Source references

- Requirements · CCP-001, CCP-002, CCP-024, CCP-B03
- Production · PROD-02, PROD-07, PROD-24, PROD-42
- content-creator-pro-engineering-guide.html#l00
- content-creator-pro-engineering-plan.md · L33, 58, 70–79, 104–115
- PRODUCT_SPEC.md · L27
- FEATURE_GAP_AUDIT.md · L33, 301–302, 307, 324
- content-creator-pro-production-gaps.md · L32, 34, 36, 38, 40, 42, 90, 92, 94, 96, 98, 100, 286, 288, 290, 292, 294, 296, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-215


---

# CC-216 · Qualify MOV and WebM container combinations

CC-216  /  Engineering  /  Media encoding  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Expose container-specific choices based on the capabilities in each installed build.

## Intended outcome

Every offered MOV or WebM combination yields a decodable file with its declared streams.

## Code-complete checklist

- [ ] Define supported video, audio, pixel format and alpha combinations per container.
- [ ] Probe the exact bundled codecs and retain platform results.
- [ ] Bind requested audio layout, rate, duration and metadata to the shared evaluator.
- [ ] Reject incompatible container and stream combinations before queueing.
- [ ] Test independent players and preserve the previous successful destination.

## Acceptance and failure test

Export a layered sample with sound to both formats on each OS. Request an unsupported alpha or audio combination and verify a preflight explanation without writing a broken output.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-131, CC-213

## Source references

- Requirements · CCP-002, CCP-028
- Production · PROD-02, PROD-42
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L48, 637–638, 649
- PRODUCT_SPEC.md · L621
- FEATURE_GAP_AUDIT.md · L269, 271, 302, 328
- content-creator-pro-production-gaps.md · L32, 34, 36, 38, 40, 42, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-216


---

# CC-217 · Deliver animated GIF and standalone MP3 and WAV

CC-217  /  Engineering  /  Media encoding  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Allow lightweight demonstrations and audio-only reuse without rendering unnecessary tracks.

## Intended outcome

Users can export a loopable range or a standalone soundtrack with explicit size and timing controls.

## Code-complete checklist

- [ ] Expose GIF range, duration, loop behavior, rate, estimated size and 360p through 1080p presets plus supported custom dimensions.
- [ ] Use the approved frame composition and omit audio from GIF.
- [ ] Generate MP3 and WAV from the selected shared audio mix without requiring a video render.
- [ ] Validate sample rate, duration and channels.
- [ ] Warn about impractical sizes and reject incompatible combinations with actionable detail.

## Acceptance and failure test

Inspect loop metadata for repeating and non-repeating GIFs. Decode both audio files and compare fades and length. Unsupported dimensions or a missing encoder must fail before destination replacement.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-131, CC-213

## Source references

- Requirements · CCP-028, CCP-040
- Production · PROD-28, PROD-42
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L637–638
- PRODUCT_SPEC.md · L622–623
- FEATURE_GAP_AUDIT.md · L269, 271, 328, 340
- content-creator-pro-production-gaps.md · L330, 332, 334, 336, 338, 340, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-217


---

# CC-218 · Package caption, transcript, chapter and credit sidecars

CC-218  /  Engineering  /  Delivery integration  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Bind companion files to the exact selected project revision so spoken and visual deliverables stay consistent.

## Intended outcome

The creator can export clean and captioned video, timed text and standalone transcripts without conflicting outputs.

## Code-complete checklist

- [ ] Generate SRT and supported VTT from finished cue timing while allowing burned and clean variants.
- [ ] Provide original and finished UTF-8 TXT with optional timestamps, Markdown chapters and word-timed JSON separately.
- [ ] Export chapter lists and required asset credits without inserting application branding.
- [ ] Verify cues after cuts, repeated source spans and speed changes.
- [ ] Flag unresolved manual cue text and avoid partially replacing existing sidecars on failure.

## Acceptance and failure test

Delete part of a caption, reorder a segment and render both layouts. Parse sidecars, confirm removed words are absent from finished text and present in original, and block ambiguous cue delivery pending correction.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-100, CC-111, CC-113, CC-123, CC-213

## Source references

- Requirements · CCP-023, CCP-027, CCP-028, CCP-049, CCP-B02
- Production · PROD-17, PROD-18, PROD-25, PROD-42
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L424–430, 445, 637–638, 675
- PRODUCT_SPEC.md · L26, 461, 463, 465, 467, 595, 624
- DESIGN_SPEC.md · L230, 232, 234, 236
- FEATURE_GAP_AUDIT.md · L32, 306, 323, 327–328, 349
- content-creator-pro-production-gaps.md · L206, 208, 210, 212, 214, 216–217, 219, 221, 223, 225, 227, 297, 299, 301, 303, 305, 307, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-218


---

# CC-219 · Reconcile edited transcripts and subtitles after retiming

CC-219  /  Integration  /  Integration QA  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Run the complete user journey on a release candidate. Correct or remove spoken words → cut/retime the footage → export an accurate finished transcript and subtitles.

## Intended outcome

Edited words, exported text and timed subtitles agree with the actual edited sequence.

## Code-complete checklist

- [ ] Transcribe known narration and correct one word without cutting video.
- [ ] Delete a different phrase mid-cue and retime across the cut.
- [ ] Export original TXT, edited TXT and SRT without rendering.
- [ ] Parse timestamps and compare text against heard words at new times.
- [ ] Compare the original with an immutable source reference.

## Acceptance and failure test

Remove timing for one word. Require correction or a visible uncertainty with no invented alignment. Undo the cut and confirm the word returns.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-111, CC-113, CC-117, CC-218

## Source references

- Requirements · CCP-023, CCP-024, CCP-049, CCP-B02
- Production · PROD-17, PROD-18, PROD-24, PROD-42
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L60, 420–436, 637–638
- PRODUCT_SPEC.md · L26, 461, 463, 465, 467, 489, 554
- DESIGN_SPEC.md · L270
- FEATURE_GAP_AUDIT.md · L32, 306, 323–324, 349
- content-creator-pro-production-gaps.md · L206, 208, 210, 212, 214, 216–217, 219, 221, 223, 225, 227, 286, 288, 290, 292, 294, 296, 490, 492, 494, 496, 498, 500, 529
- Full source crosswalk · trace/tickets.json → CC-219


---

# CC-220 · Render declared masters, frame sequences, stills and audio stems

CC-220  /  Engineering  /  Mastering  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Support professional delivery variants with documented precision, naming, role routing and recombination behavior.

## Intended outcome

A downstream editor receives verified media with reproducible color, timing, channels and audio roles.

## Code-complete checklist

- [ ] Declare actual supported master, still and image-sequence formats with bit depth, color and alpha behavior.
- [ ] Export the selected frame or ordered sequence with deterministic numbering and expected frame count.
- [ ] Route voice, system, music and effects to chosen channels and role stems.
- [ ] Declare whether ducking is baked and where nonlinear master processing is applied.
- [ ] Validate intended timecode, channel order and reassembled output.

## Acceptance and failure test

Recombine stems under the stated policy and compare against the mix. Reimport a sequence with one missing numbered frame and verify the incomplete output is detected instead of accepted.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-122, CC-131, CC-213

## Source references

- Requirements · CCP-028, CCP-040, CCP-045
- Production · PROD-28, PROD-42, PROD-44
- Comparison · FCP-05, FCP-20
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L443, 631–638
- PRODUCT_SPEC.md · L196
- FEATURE_GAP_AUDIT.md · L203, 218, 233, 328, 340, 345
- content-creator-pro-production-gaps.md · L330, 332, 334, 336, 338, 340, 490, 492, 494, 496, 498, 500, 512, 514, 516, 518, 520, 522
- Full source crosswalk · trace/tickets.json → CC-220


---

# CC-221 · Validate and atomically publish each destination

CC-221  /  Engineering  /  Media reliability  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Protect approved work from failed, cancelled or corrupted media writes.

## Intended outcome

Only independently validated output replaces the destination, and an unsuccessful job leaves the last good file intact.

## Code-complete checklist

- [ ] Freeze the revision, source digests, layout, settings and dependencies per export.
- [ ] Allocate unique staging paths on the destination volume and keep workers outside the UI process.
- [ ] Validate decoded duration, frames, PTS, color metadata, audio and caption timing as applicable.
- [ ] Run independent playback checks and use platform-safe atomic replacement only on success.
- [ ] Provide cancellation, retry, finished playback and Open folder actions.
- [ ] Keep failure diagnostics available without exposing private media.

## Acceptance and failure test

Inject disk loss, invalid timestamps and cancellation into separate exports targeting an existing file. Its original checksum must survive each failure. After success the new file must open from both actions.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-42, CC-214

## Source references

- Requirements · CCP-002, CCP-028, CCP-045
- Production · PROD-02, PROD-04, PROD-42, PROD-44
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L47–48, 496, 638–639, 676–677
- PRODUCT_SPEC.md · L491, 628
- FEATURE_GAP_AUDIT.md · L269, 271, 302, 328, 345
- content-creator-pro-production-gaps.md · L32, 34, 36, 38, 40, 42, 54, 56, 58, 60, 62, 64, 490, 492, 494, 496, 498, 500, 512, 514, 516, 518, 520, 522
- Full source crosswalk · trace/tickets.json → CC-221


---

# CC-222 · Polish, review, undo and export a narrated take

CC-222  /  Integration  /  Integration QA  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Run the complete user journey on a release candidate. Record → one-click Polish → review pause/filler removals, captions and automatic focus → adjust → undo → export.

## Intended outcome

One command produces an editable proposal while keeping deliberate reactions and pointer targets intact.

## Code-complete checklist

- [ ] Record clicks, dwell, uh, humm, a meaningful oh and a silent but useful action.
- [ ] Run Polish and inspect suggested cuts, word timing and focus.
- [ ] Reject one cut and pin one zoom.
- [ ] Undo and compare timing with the original.
- [ ] Reapply twice and export one clean set of effects.

## Acceptance and failure test

Remove telemetry for a second take. Confirm the tool never invents a click and manual focus survives a rerun.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-126, CC-192, CC-221

## Source references

- Requirements · CCP-019, CCP-B01, CCP-B02, CCP-B06
- Production · PROD-13, PROD-15, PROD-16, PROD-17, PROD-19, PROD-30
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L60, 449–471, 675
- PRODUCT_SPEC.md · L25–26, 30, 452, 457
- FEATURE_GAP_AUDIT.md · L31–32, 36, 305–306, 310, 319
- content-creator-pro-production-gaps.md · L159, 161, 163, 165, 167, 169, 181, 183, 185, 187, 189, 191, 195, 197, 199, 201, 203, 205–206, 208, 210, 212, 214, 216, 228, 230, 232, 234, 236, 238, 352, 354, 356, 358, 360, 362, 527
- Full source crosswalk · trace/tickets.json → CC-222


---

# CC-223 · Combine a moving headline and snap on a selected slice

CC-223  /  Integration  /  Integration QA  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Run the complete user journey on a release candidate. Select a timeline slice → add an animated graphic and snap → drag/resize it → preview → export → reopen and refine.

## Intended outcome

The graphic lands where it was placed and its accent stays on the selected event in the saved project.

## Code-complete checklist

- [ ] Select seconds 18 to 25 and add an editable headline and snap.
- [ ] Move and resize the group and combine slide and fade.
- [ ] Check waveform alignment with the motion cue at preview and full resolution.
- [ ] Reopen and revise just the headline.
- [ ] Compare the untouched time outside the selection.

## Acceptance and failure test

Shorten the range below the requested entrance duration. Check the warning or fitted motion, absence of overflow and one-step undo.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-42, CC-99, CC-123, CC-127, CC-221

## Source references

- Requirements · CCP-019, CCP-020, CCP-027, CCP-053
- Production · PROD-25, PROD-26, PROD-28, PROD-30
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L60, 381–412, 461–471, 675
- PRODUCT_SPEC.md · L457
- DESIGN_SPEC.md · L273
- FEATURE_GAP_AUDIT.md · L319–320, 327, 353
- content-creator-pro-production-gaps.md · L297, 299, 301, 303, 305, 307–308, 310, 312, 314, 316, 318, 330, 332, 334, 336, 338, 340, 352, 354, 356, 358, 360, 362, 528
- Full source crosswalk · trace/tickets.json → CC-223


---

# CC-224 · Persist and recover multi-output batches

CC-224  /  Engineering  /  Delivery systems  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Manage each export variant as a durable child job so a single failing destination cannot invalidate completed work.

## Intended outcome

A user can queue multiple layouts, restart the editor and recover the unfinished variants safely.

## Code-complete checklist

- [ ] Record immutable input and destination settings, dependency graph, attempt, progress and provenance per child.
- [ ] Schedule within measured CPU, GPU and storage budgets without discarding pending jobs.
- [ ] Keep sibling status and completed hashes independent.
- [ ] Resume only verified safe chunks and restart indivisible files in fresh staging.
- [ ] Reject destination collisions and prevent stale revisions from overwriting newer work.
- [ ] Expose retry and cancellation per child and per batch.

## Acceptance and failure test

Queue vertical, landscape, text and stem outputs, interrupt one worker and restart. Completed siblings must retain their hashes, and a corrupt checkpoint must trigger a safe restart rather than a partial result.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## CCP-045 · Shared capability test

Interrupted batch resumes without corrupt outputs. Distributed result matches local render and measured scheduling limits.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-34, CC-213, CC-221

## Source references

- Requirements · CCP-028, CCP-040, CCP-045, CCP-051
- Production · PROD-04, PROD-44
- Comparison · FCP-20
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L47, 61, 635–639
- PRODUCT_SPEC.md · L196, 628
- FEATURE_GAP_AUDIT.md · L218, 233, 328, 340, 345, 351
- content-creator-pro-production-gaps.md · L54, 56, 58, 60, 62, 64, 512, 514, 516, 518, 520, 522
- Full source crosswalk · trace/tickets.json → CC-224


---

# CC-225 · Recover a long 4K project and finish a multi-output batch

CC-225  /  Integration  /  Integration QA  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Run the complete user journey on a release candidate. Edit a long 4K project → save → restart after interruption → relink moved media → render several delivery versions.

## Intended outcome

Moving originals and interrupting a job cannot silently substitute a proxy, lose history or damage a prior export.

## Code-complete checklist

- [ ] Create a long 4K project beyond the reference benchmark with proxies.
- [ ] Save and stop during a queued render.
- [ ] Move the media and relaunch with missing originals.
- [ ] Relink by identity and resume validated jobs only.
- [ ] Decode every variant and check source resolution, captions, mix and edit history.

## Acceptance and failure test

Offer a wrong same-name source and fill the output disk. Reject the relink, keep valid results intact and retry only affected outputs after recovery.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-36, CC-46, CC-221, CC-224

## Source references

- Requirements · CCP-029, CCP-045, CCP-051, CCP-B03
- Production · PROD-03, PROD-04, PROD-42, PROD-44
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L61, 261–265, 295–300, 635–639
- PRODUCT_SPEC.md · L27
- FEATURE_GAP_AUDIT.md · L33, 307, 329, 345, 351
- content-creator-pro-production-gaps.md · L43, 45, 47, 49, 51, 53–54, 56, 58, 60, 62, 64, 490, 492, 494, 496, 498, 500, 512, 514, 516, 518, 520, 522, 531
- Full source crosswalk · trace/tickets.json → CC-225


---

# CC-226 · Restrict optional rendering to trusted workers

CC-226  /  Engineering  /  Distributed media  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Allow opt-in remote execution only where the selected job and its dependencies can be rendered reproducibly.

## Intended outcome

Remote output agrees with local output and local-only mode never delegates a job.

## Code-complete checklist

- [ ] Require explicit authorization, authenticated transport and per-worker capability checks.
- [ ] Send only granted assets and verify source, engine, effect, font and model digests.
- [ ] Compare measured transfer and compute costs before scheduling distributed work.
- [ ] Keep stateful effects local until overlap, warm-up and boundary tests pass.
- [ ] Verify signed result digests and output equivalence before promotion.
- [ ] Recover from worker loss locally without duplicate delivery.

## Acceptance and failure test

Disconnect a worker and submit an expired, unsigned or altered result. Reject it and preserve good files. In local-only mode verify no remote job or asset transfer occurs.

## Evidence required to close

Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.

## Prerequisites

CC-224

## Source references

- Requirements · CCP-017, CCP-045
- Production · PROD-34, PROD-44
- Comparison · FCP-20
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L639, 651, 665
- PRODUCT_SPEC.md · L196
- FEATURE_GAP_AUDIT.md · L218, 233, 317, 345
- content-creator-pro-production-gaps.md · L399, 401, 403, 405, 407, 409, 512, 514, 516, 518, 520, 522
- Full source crosswalk · trace/tickets.json → CC-226


---

# CC-227 · Authenticate updates and recover interrupted upgrades

CC-227  /  Engineering  /  Release security  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Verify signed release metadata and preserve old project data when an update cannot complete.

## Intended outcome

Users can upgrade trusted builds without accepting tampered updates or losing recoverable projects.

## Code-complete checklist

- [ ] Bind update metadata to the intended version, architecture and final artifact digest.
- [ ] Validate trusted signatures and reject replay, unauthorized rollback and tampering.
- [ ] Stage candidate files and back up the old project before migration.
- [ ] Restore a known-good application and readable project after an interrupted update.
- [ ] Preserve local-only operation when update services are unavailable.

## Acceptance and failure test

Install a valid update, replay old metadata and corrupt a package in separate trials. Interrupt migration and verify recovery uses the known-good version and an intact project copy.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-09, CC-11

## Source references

- Requirements · CCP-018, CCP-029
- Production · PROD-04, PROD-06
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L62, 202, 233, 649, 655, 667
- FEATURE_GAP_AUDIT.md · L318, 329
- content-creator-pro-production-gaps.md · L54, 56, 58, 60, 62, 64, 76, 78, 80, 82, 84, 86
- Full source crosswalk · trace/tickets.json → CC-227


---

# CC-228 · Run the installed offline creator acceptance suite

CC-228  /  Qualification  /  Platform QA  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Define the common test each final package must run before its operating system can be declared supported.

## Intended outcome

Comparable signed evidence follows one complete novice recording from clean installation through removal.

## Code-complete checklist

- [ ] Start with an empty profile, verify package identity and native architecture, keep harness tools outside the installed environment.
- [ ] Launch without a model, record real screen, narration and optional live PiP and test permission denial.
- [ ] Install a verified pack with consent, disconnect networking and exercise polish, a manual correction, sidebar focus, pointer pulse, music and clip insertion.
- [ ] Move the camera, save, reopen and undo, then run the two timing exercises plus real-motion 1080p60 and UHD60 CPU exports.
- [ ] Inspect subtitles, original and edited transcripts, audio, overlays and destinations on independent players.
- [ ] Upgrade from the previous supported version and remove the app while retaining projects.
- [ ] Record hashes, requested versus actual backends and privacy-safe evidence per artifact.

## Acceptance and failure test

Run on a physical test desktop and verify both the model-free and offline model workflows. A mocked UI, installed developer FFmpeg, lost edit, duplicate cursor or exposed protected frame cannot satisfy the gate.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-06, CC-07, CC-25, CC-80, CC-135, CC-192, CC-213, CC-214, CC-215, CC-218, CC-221, CC-227

## Source references

- Requirements · CCP-012, CCP-013, CCP-016, CCP-017, CCP-018, CCP-019, CCP-025, CCP-048, CCP-049, CCP-052, CCP-B02, CCP-B03, CCP-B07
- Production · PROD-06, PROD-08, PROD-09, PROD-12, PROD-13, PROD-14, PROD-16, PROD-17, PROD-18, PROD-30, PROD-34, PROD-42
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L33, 57–62, 76–79, 641–651, 665, 669–680
- PRODUCT_SPEC.md · L26–27, 31, 453, 494
- FEATURE_GAP_AUDIT.md · L32–33, 37, 306–307, 311–313, 316–319, 325, 348–349, 352
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86, 101, 103, 105, 107, 109, 111–112, 114, 116, 118, 120, 122, 145, 147, 149, 151, 153, 155, 159, 161, 163, 165, 167, 169–170, 172, 174, 176, 178, 180, 195, 197, 199, 201, 203, 205–206, 208, 210, 212, 214, 216–217, 219, 221, 223, 225, 227, 352, 354, 356, 358, 360, 362, 399, 401, 403, 405, 407, 409, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-228


---

# CC-229 · Install, record, edit and finish a window demo

CC-229  /  Integration  /  Integration QA  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Run the complete user journey on a release candidate. Install on a clean supported machine → grant permissions → record a window with voice and optional editable webcam → stop → edit → export.

## Intended outcome

A new user can create a narrated take with or without an editable camera on a clean machine.

## Code-complete checklist

- [ ] Install the exact signed candidate with no SDKs.
- [ ] Grant only selected permissions and record a window plus voice.
- [ ] Repeat with camera enabled and keep separate originals.
- [ ] Move the camera after Stop and verify a single image.
- [ ] Save and reopen before exporting and decoding the take.

## Acceptance and failure test

Deny camera access once and repeat screen-only. Verify a valid recording, synchronized speech and no hidden camera use.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-80, CC-103, CC-221, CC-228

## Source references

- Requirements · CCP-012, CCP-013, CCP-018, CCP-028, CCP-048
- Production · PROD-06, PROD-08, PROD-09, PROD-12, PROD-42
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L59, 641–651
- PRODUCT_SPEC.md · L457, 479
- FEATURE_GAP_AUDIT.md · L312–313, 318, 328, 348
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86, 101, 103, 105, 107, 109, 111–112, 114, 116, 118, 120, 122, 145, 147, 149, 151, 153, 155, 490, 492, 494, 496, 498, 500, 526
- Full source crosswalk · trace/tickets.json → CC-229


---

# CC-230 · Certify DEB, RPM and AppImage on real Linux desktops

CC-230  /  Qualification  /  Linux QA  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Collect independent acceptance results for each declared Linux package, display protocol and acceleration configuration.

## Intended outcome

Linux release evidence identifies the exact distribution, desktop, package and observed capture capabilities.

## Code-complete checklist

- [ ] Run the common suite on Ubuntu 24.04 LTS and current declared Ubuntu or Debian hosts with DEB and on the selected supported Fedora with RPM.
- [ ] Repeat AppImage on every declared host including relocation and extraction behavior.
- [ ] Exercise GNOME and KDE Wayland with portal denial and recovery plus a real X11 host.
- [ ] Record cursor mode and avoid duplicate or invented click telemetry.
- [ ] Repeat forced CPU, NVIDIA decode, encode, composition and CUDA tests including driver loss.
- [ ] Verify package trust, desktop integration, upgrade and removal per format.

## Acceptance and failure test

Attach hashes and separate signed test records for all three artifacts. Simulate a missing host portal or GPU and verify honest fallback. A passing DEB must never close an untested AppImage or RPM.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-13, CC-14, CC-15, CC-136, CC-137, CC-138, CC-139, CC-228

## Source references

- Requirements · CCP-012, CCP-016, CCP-018, CCP-B03, CCP-B05
- Production · PROD-06, PROD-08, PROD-13, PROD-34, PROD-42
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L62, 127, 154–172, 531–542, 568, 645, 649–651
- PRODUCT_SPEC.md · L27, 29, 392–393, 403–405
- FEATURE_GAP_AUDIT.md · L33, 35, 273, 307, 309, 312, 316, 318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86, 101, 103, 105, 107, 109, 111, 159, 161, 163, 165, 167, 169, 399, 401, 403, 405, 407, 409, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-230


---

# CC-231 · Certify EXE and MSI on clean Windows x64

CC-231  /  Qualification  /  Windows QA  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Exercise interactive, silent and managed installation together with real Windows capture devices and hardware paths.

## Intended outcome

Each signed Windows package completes the same offline production workflow as a normal user.

## Code-complete checklist

- [ ] Use distinct Windows 11 x64 snapshots for per-user EXE, silent EXE and managed MSI.
- [ ] Verify installed identity, signature, reboot exit codes, registration and Unicode paths.
- [ ] Run the common suite with mixed DPI screen and window capture, WASAPI loopback and camera denial then regrant.
- [ ] Exercise CPU-only and NVIDIA sessions including exhausted memory and device failure.
- [ ] Test repair, upgrade rollback and removal while preserving projects.
- [ ] Bind logs and evidence to the exact EXE and MSI hashes.

## Acceptance and failure test

Verify exports from each channel. Inject a failed upgrade, missing GPU driver and blocked camera in separate runs and confirm a usable app, intact previous files and a clear capability message.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-17, CC-18, CC-136, CC-137, CC-138, CC-139, CC-228

## Source references

- Requirements · CCP-012, CCP-013, CCP-016, CCP-018, CCP-B03
- Production · PROD-06, PROD-08, PROD-09, PROD-34, PROD-42
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L62, 128, 174–202, 531–542, 568, 646, 649–651
- PRODUCT_SPEC.md · L27, 390, 408
- FEATURE_GAP_AUDIT.md · L33, 273, 307, 312–313, 316, 318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86, 101, 103, 105, 107, 109, 111–112, 114, 116, 118, 120, 122, 399, 401, 403, 405, 407, 409, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-231


---

# CC-232 · Certify DMG and PKG on M1 and newer Macs

CC-232  /  Qualification  /  Apple silicon QA  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Verify both native arm64 delivery paths with quarantine, ordinary macOS permissions and optional MLX acceleration.

## Intended outcome

A user can install, edit and export offline on M1 and newer Apple silicon with or without MLX.

## Code-complete checklist

- [ ] Inspect final signatures and stapled tickets from quarantined Finder downloads with networking off.
- [ ] Copy the DMG app, eject and launch, then test PKG installation and receipt on an independent clean host.
- [ ] Confirm native arm64 operation on M1 and newer hardware and exercise permission denial and regrant.
- [ ] Run the full CPU suite plus VideoToolbox, Metal, MLX frame analysis and MLX speech.
- [ ] Record results with the optional helper present, absent and forcibly failed.
- [ ] Test upgrade, removal and retained project data for each channel.

## Acceptance and failure test

Require independent evidence for the two containers and both hardware generations. A quarantined app requiring Gatekeeper bypass, an MLX fault blocking startup or a mistagged software codec must fail acceptance.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-20, CC-21, CC-24, CC-138, CC-140, CC-141, CC-144, CC-145, CC-228

## Source references

- Requirements · CCP-016, CCP-017, CCP-018, CCP-B03
- Production · PROD-06, PROD-34, PROD-42
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L62, 129, 204–233, 544–568, 647, 649–651
- PRODUCT_SPEC.md · L27, 391, 406
- FEATURE_GAP_AUDIT.md · L33, 273, 307, 316–318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86, 399, 401, 403, 405, 407, 409, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-232


---

# CC-233 · Certify Intel DMG and PKG without MLX

CC-233  /  Qualification  /  Intel Mac QA  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Validate the x86-64 packages on actual Intel Mac hardware independently of cross-compilation and Apple silicon results.

## Intended outcome

Both installation paths complete a full CPU-only demonstration on Intel without any MLX dependency.

## Code-complete checklist

- [ ] Verify quarantined offline Gatekeeper launch, signatures and stapled tickets separately for DMG and PKG.
- [ ] Inspect CPU architecture, installed package receipts and dynamic dependencies.
- [ ] Exercise the complete recording, permission, editing and delivery suite without MLX.
- [ ] Measure any claimed VideoToolbox acceleration and distinguish fallback from genuine hardware use.
- [ ] Perform native upgrade and documented removal without deleting user files.

## Acceptance and failure test

Inspect both signed reports for correct Intel hardware. Deliberately include an arm64-only helper in a negative staging run and require detection before release.

## Evidence required to close

Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.

## Prerequisites

CC-22, CC-23, CC-24, CC-140, CC-228

## Source references

- Requirements · CCP-016, CCP-018, CCP-B03
- Production · PROD-06, PROD-34, PROD-42
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L62, 130, 206–233, 546, 568, 648–651
- PRODUCT_SPEC.md · L27, 391, 407
- FEATURE_GAP_AUDIT.md · L33, 273, 307, 316, 318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86, 399, 401, 403, 405, 407, 409, 490, 492, 494, 496, 498, 500
- Full source crosswalk · trace/tickets.json → CC-233


---

# CC-234 · Block promotion unless every artifact and signed proof passes

CC-234  /  Qualification  /  Release engineering  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Replace loose recursive collection with protected aggregation and independent report verification for the plan's complete nine-file candidate.

## Intended outcome

Only the exact tested release can be promoted and unverified feature claims remain open.

## Code-complete checklist

- [ ] Create the version and full revision template with tools/release_inventory.py and collect only final signed and stapled payloads in a fresh directory.
- [ ] Require nine named nonempty regular files, unique lowercase SHA-256 values and matching revision and target records and reject stale extras.
- [ ] Verify embedded architecture, package ID, installed version, publisher or detached signature and Mac notarization independently.
- [ ] Resolve each sha256-prefixed signed report digest for install, offline CPU export, capture-edit-reopen, upgrade and data-preserving removal and authenticate its candidate binding and passing result.
- [ ] Require OS image, CPU, GPU and driver, stage backends, package hash, fixture, test ID, expected and observed outcomes, evidence location and reviewer.
- [ ] Archive source, notices, SBOM, symbols, checksums, signed metadata, attestations and redacted logs outside the payload folder.
- [ ] Block missing platforms, broken CPU operation, lost edits, exposed private content or failed mandatory workflows and keep unsupported scope explicit.

## Acceptance and failure test

Run all nine inventory tests and submit a structurally valid manifest linked to a forged, stale or failing report. The independent verifier must block it. Rebuild and retest changed artifacts before considering a new candidate.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## CCP-018 · Shared capability test

Install and launch on clean supported systems without Node, Python, FFmpeg or development tools installed.
Use the linked workflow gates to assess the complete capability.

## Prerequisites

CC-02, CC-10, CC-24, CC-216, CC-217, CC-220, CC-224, CC-226, CC-227, CC-230, CC-231, CC-232, CC-233

## Source references

- Requirements · CCP-004, CCP-016, CCP-018, CCP-045, CCP-B03
- Production · PROD-06, PROD-34, PROD-42, PROD-44
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L5–9, 39, 49–64, 97, 235, 568, 629–631, 653–680
- PRODUCT_SPEC.md · L27, 399, 401–402, 413, 446, 453
- FEATURE_GAP_AUDIT.md · L33, 273, 291, 304, 307, 316, 318, 345
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86, 399, 401, 403, 405, 407, 409, 490, 492, 494, 496, 498, 500, 512, 514, 516, 518, 520, 522, 539, 541
- Full source crosswalk · trace/tickets.json → CC-234


---

# CC-235 · Verify PROD-01 — Native Rust interface, gel/water motion and measured responsiveness

CC-235  /  Workflow acceptance  /  Desktop UI QA  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

Baseline (Partial. Architecture unmet). Rust host/core and reference-style webview UI exist, with short CSS transitions and reduced-motion behavior.

Gap to close. The explicit Rust-rendered/no-web-shell requirement is unmet. The native interruptible gel motion system, exact native visual acceptance and measured input/frame/startup/scrubbing budgets under media load are absent or unverified.

## Intended outcome

Run the required native UI on all targets. Interrupt animations and scrub/edit during rendering without blocked input, unstable hit targets or timeline movement. Meet the agreed performance budgets on named hardware, including reduced-motion and software-rendering cases.

## Code-complete checklist

- [ ] Measure input-to-present latency during an interrupted panel transition and a busy 4K timeline.
- [ ] Run the required native UI on all targets.
- [ ] Interrupt animations and scrub/edit during rendering without blocked input, unstable hit targets or timeline movement.
- [ ] Meet the agreed performance budgets on named hardware, including reduced-motion and software-rendering cases.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Measure input-to-present latency during an interrupted panel transition and a busy 4K timeline. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-02, CC-04, CC-07, CC-08, CC-11, CC-25, CC-38, CC-46, CC-47, CC-48, CC-49, CC-50, CC-51, CC-52, CC-54, CC-58, CC-59, CC-60, CC-61, CC-138

## Source references

- Requirements · CCP-046, CCP-047, CCP-050
- Production · PROD-01
- content-creator-pro-engineering-guide.html#PROD-01
- content-creator-pro-engineering-plan.md · L689–697
- PRODUCT_SPEC.md · L433, 469, 471, 473–474
- FEATURE_GAP_AUDIT.md · L346–347, 350
- content-creator-pro-production-gaps.md · L21, 23, 25, 27, 29, 31
- Historical evidence · src-tauri/Cargo.toml; src-tauri/tauri.conf.json; frontend/index.html; frontend/app.js; specs/AUTOMATION_MATRIX.csv; frontend/styles.css; specs/PRODUCT_SPEC.md sections 2 and 7; frontend/index.html; frontend/styles.css; frontend/app.js::openPanel; specs/DESIGN_SPEC.md; specs/README.md
- Full source crosswalk · trace/tickets.json → CC-235


---

# CC-236 · Verify PROD-02 — Common preview/export rendering and audio behavior

CC-236  /  Workflow acceptance  /  Media engine QA  /  Lesson 03 · Use one picture and sound pipeline

## What this covers

Baseline (Partial). Browser preview and an FFmpeg exporter exist. Representative CPU export graphs have real integration evidence.

Gap to close. Separate renderers disagree on text/subtitle appearance and audio processing. Preview gain stops at 100%. Ducking/limiting are export-only. Export ducking includes non-music audio rather than an explicit selected-narration-only policy. Some exportable formats cannot play in the system webview. Complete viewer navigation and bounded selection playback are unimplemented.

## Intended outcome

Preview and export the same edited ranges with matching timing, framing, typography, captions, alpha and audible mix behavior across supported formats/backends. Use declared visual/audio tolerances rather than claiming every encoder produces identical pixels.

## Code-complete checklist

- [ ] Capture the same plan at the preview and export boundaries, then compare frames and pre-encode PCM.
- [ ] Preview and export the same edited ranges with matching timing, framing, typography, captions, alpha and audible mix behavior across supported formats/backends.
- [ ] Use declared visual/audio tolerances rather than claiming every encoder produces identical pixels.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Capture the same plan at the preview and export boundaries, then compare frames and pre-encode PCM. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-04, CC-07, CC-37, CC-38, CC-39, CC-40, CC-41, CC-42, CC-43, CC-52, CC-119, CC-121, CC-138, CC-214, CC-215, CC-216, CC-221

## Source references

- Requirements · CCP-002, CCP-028
- Production · PROD-02
- content-creator-pro-engineering-guide.html#PROD-02
- content-creator-pro-engineering-plan.md · L699–707
- PRODUCT_SPEC.md · L439
- FEATURE_GAP_AUDIT.md · L302, 328
- content-creator-pro-production-gaps.md · L32, 34, 36, 38, 40, 42
- Historical evidence · crates/creator-core/src/export.rs::build_export_command; src-tauri/src/jobs.rs::Jobs; frontend/app.js::syncMedia; frontend/app.js::renderOverlays; crates/creator-core/src/export.rs::build_export_command; src-tauri/src/jobs.rs::Jobs; frontend/app.js::panelMarkup
- Full source crosswalk · trace/tickets.json → CC-236


---

# CC-237 · Verify PROD-03 — Proxies, virtualized timelines, bounded caches and incremental media analysis

CC-237  /  Workflow acceptance  /  Media engine QA  /  Lesson 03 · Use one picture and sound pipeline

## What this covers

Baseline (Missing for the required workflow). Direct media playback and in-memory timeline rendering exist.

Gap to close. No complete proxy/original switching, paged timeline, bounded decoded-frame cache or incremental thumbnail/waveform service exists. Timeline rendering rebuilds all nodes. History clones the full project. Created audio players are retained. Representative long-project memory, scrub and interaction performance has not been qualified.

## Intended outcome

Open and edit representative long/high-resolution projects while background analysis runs. Keep memory and interaction within agreed budgets. Regenerate caches safely and render from originals without quality loss or broken source links.

## Code-complete checklist

- [ ] Page a 1,000-object timeline and switch proxies back to originals before export.
- [ ] Open and edit representative long/high-resolution projects while background analysis runs.
- [ ] Keep memory and interaction within agreed budgets.
- [ ] Regenerate caches safely and render from originals without quality loss or broken source links.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Page a 1,000-object timeline and switch proxies back to originals before export. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-06, CC-43, CC-44, CC-45, CC-46, CC-59, CC-134, CC-225

## Source references

- Requirements · CCP-029, CCP-051
- Production · PROD-03
- Comparison · FCP-07
- content-creator-pro-engineering-guide.html#PROD-03
- content-creator-pro-engineering-plan.md · L709–717
- PRODUCT_SPEC.md · L476
- FEATURE_GAP_AUDIT.md · L205, 329, 351
- content-creator-pro-production-gaps.md · L43, 45, 47, 49, 51, 53
- Historical evidence · crates/creator-core/src/model.rs::atomic_write; src-tauri/src/commands.rs::checkpoint_project; src-tauri/src/capture.rs; src-tauri/src/jobs.rs; frontend/app.js::renderProject; frontend/app.js::remember; src-tauri/src/jobs.rs::Jobs; src-tauri/src/capture.rs
- Full source crosswalk · trace/tickets.json → CC-237


---

# CC-238 · Verify PROD-04 — Disk-backed history, durable jobs, relinking and portable projects

CC-238  /  Workflow acceptance  /  Storage QA  /  Lesson 02 · Make every edit survive a restart

## What this covers

Baseline (Partial). Session undo, atomic project saves, one recovery checkpoint and cancellable in-memory export jobs exist.

Gap to close. History is not a durable disk-backed journal. Jobs do not resume after restart. Media identity, relink, consolidation, portable packaging and full crash-recovery workflows are missing.

## Intended outcome

Save/restart/crash-recover a complex project, restore its supported history, relink moved media and transfer it to another machine. Resume or safely restart interrupted jobs while preserving existing destination files.

## Code-complete checklist

- [ ] Restore a killed job and transfer a project with renamed and missing media.
- [ ] Save/restart/crash-recover a complex project, restore its supported history, relink moved media and transfer it to another machine.
- [ ] Resume or safely restart interrupted jobs while preserving existing destination files.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Restore a killed job and transfer a project with renamed and missing media. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-04, CC-06, CC-32, CC-33, CC-34, CC-35, CC-36, CC-45, CC-51, CC-54, CC-77, CC-84, CC-135, CC-221, CC-224, CC-225, CC-227

## Source references

- Requirements · CCP-003, CCP-029, CCP-045, CCP-051
- Production · PROD-04
- content-creator-pro-engineering-guide.html#PROD-04
- content-creator-pro-engineering-plan.md · L719–727
- PRODUCT_SPEC.md · L476
- FEATURE_GAP_AUDIT.md · L303, 329, 345, 351
- content-creator-pro-production-gaps.md · L54, 56, 58, 60, 62, 64
- Historical evidence · crates/creator-core/src/model.rs::split_clip; crates/creator-core/src/model.rs::delete_range; frontend/app.js::remember; frontend/app.js::doAction; crates/creator-core/src/model.rs::atomic_write; src-tauri/src/commands.rs::checkpoint_project; src-tauri/src/capture.rs; src-tauri/src/jobs.rs; src-tauri/src/jobs.rs::Jobs; frontend/app.js::pollJob; frontend/app.js::renderProject; frontend/app.js::remember; src-tauri/src/jobs.rs::Jobs; src-tauri/src/capture.rs
- Full source crosswalk · trace/tickets.json → CC-238


---

# CC-239 · Verify PROD-05 — Complete keyboard editing, accessibility, localization and workspace control

CC-239  /  Workflow acceptance  /  Accessibility QA  /  Lesson 04 · Rebuild the reference workspace in Rust

## What this covers

Baseline (Partial). Some accessible labels, numeric controls, Save/Undo/Escape behavior and reduced-motion CSS exist.

Gap to close. Complete keyboard editing, shortcut rebinding/conflict handling, native screen-reader/high-contrast/200%-scale acceptance, custom workspaces/secondary displays and localization are incomplete. The requested language catalogs are absent.

## Intended outcome

Complete record-to-export tasks with keyboard and supported assistive technologies on every target. Verify translation coverage and layout for English, German, Spanish, French, Italian, Japanese, Dutch, Brazilian Portuguese, Turkish, Swedish, Icelandic, Estonian, Lithuanian and Slovak, plus the agreed Swiss locale variants.

## Code-complete checklist

- [ ] Complete one recording with keyboard alone and repeat with a screen reader in a translated interface.
- [ ] Complete record-to-export tasks with keyboard and supported assistive technologies on every target.
- [ ] Verify translation coverage and layout for English, German, Spanish, French, Italian, Japanese, Dutch, Brazilian Portuguese, Turkish, Swedish, Icelandic, Estonian, Lithuanian and Slovak, plus the agreed Swiss locale variants.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Complete one recording with keyboard alone and repeat with a screen reader in a translated interface. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-47, CC-48, CC-49, CC-53, CC-55, CC-56, CC-57, CC-58, CC-60, CC-61, CC-62, CC-75, CC-192, CC-209

## Source references

- Requirements · CCP-030, CCP-050
- Production · PROD-05
- Comparison · FCP-21
- content-creator-pro-engineering-guide.html#PROD-05
- content-creator-pro-engineering-plan.md · L729–737
- FEATURE_GAP_AUDIT.md · L219, 330, 350
- content-creator-pro-production-gaps.md · L65, 67, 69, 71, 73, 75
- Historical evidence · frontend/index.html; frontend/app.js keyboard handler; frontend/styles.css; frontend/index.html; frontend/styles.css; frontend/app.js::openPanel; specs/DESIGN_SPEC.md; specs/README.md
- Full source crosswalk · trace/tickets.json → CC-239


---

# CC-240 · Verify PROD-06 — Windows/macOS/AppImage releases and clean-machine acceptance

CC-240  /  Workflow acceptance  /  Release engineering QA  /  Lesson 01 · Build installable packages first

## What this covers

Baseline (Partial. Platform acceptance unverified). Actual Linux DEB/RPM packages were built and inspected. Native --version/--self-check work. Windows/macOS/AppImage build recipes exist.

Gap to close. Actual Windows EXE/MSI, Apple-silicon/Intel Mac DMG and Linux AppImage deliveries remain missing. Clean-machine install/launch/record/export/upgrade/uninstall, signing/notarization, signed updates and beginner-friendly runtime provisioning remain unqualified or absent.

## Intended outcome

Install real release artifacts on each supported clean OS/architecture without developer tools. Grant normal OS permissions, record/edit/export, upgrade without project loss and uninstall cleanly. Validate the actual shipped dependencies and signatures.

## Code-complete checklist

- [ ] Build and independently install every package. Repeat final acceptance in lesson 12.
- [ ] Install real release artifacts on each supported clean OS/architecture without developer tools.
- [ ] Grant normal OS permissions, record/edit/export, upgrade without project loss and uninstall cleanly.
- [ ] Validate the actual shipped dependencies and signatures.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Build and independently install every package. Repeat final acceptance in lesson 12. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-01, CC-02, CC-03, CC-05, CC-08, CC-09, CC-10, CC-11, CC-12, CC-13, CC-14, CC-15, CC-16, CC-17, CC-18, CC-19, CC-20, CC-21, CC-22, CC-23, CC-24, CC-25, CC-143, CC-227, CC-228, CC-229, CC-230, CC-231, CC-232, CC-233, CC-234

## Source references

- Requirements · CCP-018
- Production · PROD-06
- content-creator-pro-engineering-guide.html#PROD-06
- content-creator-pro-engineering-plan.md · L739–747
- PRODUCT_SPEC.md · L446, 494
- FEATURE_GAP_AUDIT.md · L318
- content-creator-pro-production-gaps.md · L76, 78, 80, 82, 84, 86
- Historical evidence · .github/workflows/installers.yml; src-tauri/tauri.conf.json; BUILDING.md; validation/linux-packaging.json
- Full source crosswalk · trace/tickets.json → CC-240


---

# CC-241 · Verify PROD-07 — Project-owned settings, canonical timing and edit consistency

CC-241  /  Workflow acceptance  /  Core editing QA  /  Lesson 02 · Make every edit survive a restart

## What this covers

Baseline (Partial). Versioned JSON, simple timeline transforms and validation exist. Time is represented with floating-point seconds.

Gap to close. Dimensions, frame rate, background, encoder, burn-in and ducking are global frontend preferences rather than project data/undo. Canonical rational/integer time, original source timestamps, full attachment mappings, schema migrations and one Rust editing authority remain missing.

## Intended outcome

Reopen two projects with different settings and preserve each exactly. Edit mixed-rate/variable-rate footage without drift, migrate older projects and apply all related time changes atomically through undo/redo.

## Code-complete checklist

- [ ] Migrate a v1 project and verify the nine-second edit after reopening two projects.
- [ ] Reopen two projects with different settings and preserve each exactly.
- [ ] Edit mixed-rate/variable-rate footage without drift, migrate older projects and apply all related time changes atomically through undo/redo.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Migrate a v1 project and verify the nine-second edit after reopening two projects. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-01, CC-26, CC-27, CC-28, CC-29, CC-30, CC-31, CC-32, CC-33, CC-35, CC-50, CC-215

## Source references

- Requirements · CCP-001, CCP-003
- Production · PROD-07
- content-creator-pro-engineering-guide.html#PROD-07
- content-creator-pro-engineering-plan.md · L749–757
- FEATURE_GAP_AUDIT.md · L301, 303
- content-creator-pro-production-gaps.md · L90, 92, 94, 96, 98, 100
- Historical evidence · crates/creator-core/src/model.rs::Project; frontend/app.js::retimeClip; frontend/app.js::savePreferences; crates/creator-core/src/model.rs::split_clip; crates/creator-core/src/model.rs::delete_range; frontend/app.js::remember; frontend/app.js::doAction
- Full source crosswalk · trace/tickets.json → CC-241


---

# CC-242 · Verify PROD-08 — Native whole-screen/window capture on all three platforms

CC-242  /  Workflow acceptance  /  Capture QA  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Baseline (Partial. Native capture unverified). FFmpeg X11, Windows GDI/DirectShow and macOS AVFoundation command adapters exist.

Gap to close. Wayland capture is explicitly rejected. Native portal/PipeWire, Windows Graphics Capture and ScreenCaptureKit workflows are missing, along with complete display/window selection, mixed-DPI coordinates and display/source-change recovery.

## Intended outcome

Choose a real screen/window and capture it on qualified X11/Wayland/Windows/macOS desktops. Move/resize windows or change displays and preserve intended framing, correct permission behavior and usable saved footage.

## Code-complete checklist

- [ ] Exercise display and window selection, permission denial, resizing and session loss on each desktop.
- [ ] Choose a real screen/window and capture it on qualified X11/Wayland/Windows/macOS desktops.
- [ ] Move/resize windows or change displays and preserve intended framing, correct permission behavior and usable saved footage.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Exercise display and window selection, permission denial, resizing and session loss on each desktop. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-12, CC-63, CC-64, CC-65, CC-67, CC-68, CC-70, CC-72, CC-79, CC-80, CC-228, CC-229, CC-230, CC-231

## Source references

- Requirements · CCP-012
- Production · PROD-08
- content-creator-pro-engineering-guide.html#PROD-08
- content-creator-pro-engineering-plan.md · L759–767
- FEATURE_GAP_AUDIT.md · L312
- content-creator-pro-production-gaps.md · L101, 103, 105, 107, 109, 111
- Historical evidence · src-tauri/src/capture.rs::capture_args; src-tauri/src/capture.rs::CaptureSession; frontend/app.js::recordingPanel
- Full source crosswalk · trace/tickets.json → CC-242


---

# CC-243 · Verify PROD-09 — Device preflight, independent audio and synchronized source acquisition

CC-243  /  Workflow acceptance  /  Audio capture QA  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Baseline (Partial. Hardware behavior unverified). Adapters can map microphone/system audio separately and extract independent lossless tracks after recording.

Gap to close. Capability flags identify input backends rather than verified samples/frames/permissions. Novice device/loopback discovery, live meters, shared monotonic clocks, source offsets and drift/reconnect behavior are incomplete.

## Intended outcome

Verify actual mic and computer-sound samples before recording, capture them separately, edit their levels independently and retain synchronization over long recordings and source interruptions. Avoid silently duplicating or dropping audio.

## Code-complete checklist

- [ ] Match flash and tone events across streams and prove independent mic and system levels.
- [ ] Verify actual mic and computer-sound samples before recording, capture them separately, edit their levels independently and retain synchronization over long recordings and source interruptions.
- [ ] Avoid silently duplicating or dropping audio.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Match flash and tone events across streams and prove independent mic and system levels. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-19, CC-64, CC-65, CC-66, CC-69, CC-71, CC-72, CC-73, CC-78, CC-79, CC-80, CC-228, CC-229, CC-231

## Source references

- Requirements · CCP-013
- Production · PROD-09
- content-creator-pro-engineering-guide.html#PROD-09
- content-creator-pro-engineering-plan.md · L769–777
- FEATURE_GAP_AUDIT.md · L313
- content-creator-pro-production-gaps.md · L112, 114, 116, 118, 120, 122
- Historical evidence · src-tauri/src/capture.rs::CaptureSession; src-tauri/src/capture.rs::RecordingConfig; src-tauri/src/commands.rs::get_system_info
- Full source crosswalk · trace/tickets.json → CC-243


---

# CC-244 · Verify PROD-10 — Countdown, pause/resume, take controls and recording shortcuts

CC-244  /  Workflow acceptance  /  Capture QA  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Baseline (Partial). Start/stop recording and an in-window elapsed timer exist.

Gap to close. Visible countdown, true recording pause/resume, restart/discard active take, global remappable controls, focus markers, tray/minimized controls and capture exclusion of those controls are missing.

## Intended outcome

Operate recording from the keyboard or minimized controls, pause/resume without timestamp discontinuity, mark a focus point and restart/discard a take deliberately. Keep controller/camera-preview windows out of the recorded picture where supported.

## Code-complete checklist

- [ ] Pause twice, mark focus, minimize and restart a take through the keyboard controls.
- [ ] Operate recording from the keyboard or minimized controls, pause/resume without timestamp discontinuity, mark a focus point and restart/discard a take deliberately.
- [ ] Keep controller/camera-preview windows out of the recorded picture where supported.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Pause twice, mark focus, minimize and restart a take through the keyboard controls. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-55, CC-63, CC-66, CC-75, CC-79, CC-80

## Source references

- Requirements · CCP-014
- Production · PROD-10
- content-creator-pro-engineering-guide.html#PROD-10
- content-creator-pro-engineering-plan.md · L779–787
- FEATURE_GAP_AUDIT.md · L314
- content-creator-pro-production-gaps.md · L123, 125, 127, 129, 131, 133
- Historical evidence · src-tauri/src/main.rs; src-tauri/src/commands.rs::start_recording; src-tauri/src/commands.rs::stop_recording; frontend/app.js::updateRecordingStatus
- Full source crosswalk · trace/tickets.json → CC-244


---

# CC-245 · Verify PROD-11 — Scheduled, overnight and interruption-recoverable recording

CC-245  /  Workflow acceptance  /  Capture QA  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Baseline (Missing for the required workflow). Capture writes one Matroska file and can report a recovery path after failure.

Gap to close. No scheduler, local-time/missed-run state, capture segment journal, low-disk preflight, repair/reopen workflow or qualified long-recording device/storage recovery exists.

## Intended outcome

Schedule a take, handle a sleeping/blocked machine honestly, and recover usable synchronized segments after process failure, storage exhaustion or device loss. Normal OS permission requirements must remain respected.

## Code-complete checklist

- [ ] Run an overnight schedule and recover fragments after storage pressure or forced termination.
- [ ] Schedule a take, handle a sleeping/blocked machine honestly, and recover usable synchronized segments after process failure, storage exhaustion or device loss.
- [ ] Normal OS permission requirements must remain respected.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Run an overnight schedule and recover fragments after storage pressure or forced termination. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-64, CC-76, CC-77, CC-80, CC-135

## Source references

- Requirements · CCP-015, CCP-029
- Production · PROD-11
- content-creator-pro-engineering-guide.html#PROD-11
- content-creator-pro-engineering-plan.md · L789–797
- FEATURE_GAP_AUDIT.md · L315, 329
- content-creator-pro-production-gaps.md · L134, 136, 138, 140, 142, 144
- Historical evidence · src-tauri/src/main.rs; src-tauri/src/capture.rs; crates/creator-core/src/model.rs::atomic_write; src-tauri/src/commands.rs::checkpoint_project; src-tauri/src/capture.rs; src-tauri/src/jobs.rs
- Full source crosswalk · trace/tickets.json → CC-245


---

# CC-246 · Verify PROD-12 — Optional live webcam PiP with independent editing

CC-246  /  Workflow acceptance  /  Capture + graphics QA  /  Lesson 05 · Record a recoverable, editable take

## What this covers

Baseline (Partial. Hardware behavior unverified). Camera is off by default. Enabling it can bake a fixed lower-right inset into the saved screen video.

Gap to close. Live preflight/recording preview and separate clean-screen/camera sources are missing. The inset cannot be freely moved, resized, cropped, mirrored, reshaped, hidden, swapped or automatically kept away from zoom targets/captions after recording.

## Intended outcome

Record with or without a camera, then reposition/reshape/remove its independent synchronized layer. Save/reopen and export the same composition. Support agreed screen/presenter/both/side-by-side layouts and imported-video insets.

## Code-complete checklist

- [ ] Inspect clean camera and screen, then move the live inset after Stop. Check zero opens when off.
- [ ] Record with or without a camera, then reposition/reshape/remove its independent synchronized layer.
- [ ] Save/reopen and export the same composition.
- [ ] Support agreed screen/presenter/both/side-by-side layouts and imported-video insets.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Inspect clean camera and screen, then move the live inset after Stop. Check zero opens when off. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-64, CC-69, CC-71, CC-73, CC-78, CC-80, CC-103, CC-104, CC-105, CC-193, CC-228, CC-229

## Source references

- Requirements · CCP-013, CCP-026, CCP-048
- Production · PROD-12
- content-creator-pro-engineering-guide.html#PROD-12
- content-creator-pro-engineering-plan.md · L799–807
- PRODUCT_SPEC.md · L434
- DESIGN_SPEC.md · L267
- FEATURE_GAP_AUDIT.md · L313, 326, 348
- content-creator-pro-production-gaps.md · L145, 147, 149, 151, 153, 155
- Historical evidence · src-tauri/src/capture.rs::CaptureSession; src-tauri/src/capture.rs::RecordingConfig; src-tauri/src/commands.rs::get_system_info; frontend/app.js::fitComposition; crates/creator-core/src/export.rs::build_export_command; src-tauri/src/capture.rs::capture_args; src-tauri/src/capture.rs::RecordingConfig; src-tauri/src/capture.rs::capture_args; frontend/app.js::recordingPanel; crates/creator-core/src/model.rs::Project
- Full source crosswalk · trace/tickets.json → CC-246


---

# CC-247 · Verify PROD-13 — Pointer telemetry, editable cursor and pulse/ripple effects

CC-247  /  Workflow acceptance  /  Graphics QA  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Baseline (Missing). The system cursor is baked into captured pixels. Hidden markup and unused pulse CSS do not create an exported cursor effect.

Gap to close. Timestamped pointer/click/shape/hotspot metadata, cursor-free capture, DPI/crop transforms, editable styles/smoothing/idle fade and hotspot-anchored enlarge-pulse-shrink/ripple/halo rendering are absent.

## Intended outcome

Record a pointer action, cut/retime/move its clip and preserve the event on the right frame and location. Change pointer size/style and export without a duplicate baked cursor or a jumping click target. Label unsupported capture cases clearly.

## Code-complete checklist

- [ ] Retiming must move a pointer event while its enlarged arrow tip remains on the target.
- [ ] Record a pointer action, cut/retime/move its clip and preserve the event on the right frame and location.
- [ ] Change pointer size/style and export without a duplicate baked cursor or a jumping click target.
- [ ] Label unsupported capture cases clearly.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Retiming must move a pointer event while its enlarged arrow tip remains on the target. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-28, CC-65, CC-67, CC-70, CC-72, CC-74, CC-90, CC-91, CC-127, CC-222, CC-228, CC-230

## Source references

- Requirements · CCP-052, CCP-B05
- Production · PROD-13
- content-creator-pro-engineering-guide.html#PROD-13
- content-creator-pro-engineering-plan.md · L809–817
- PRODUCT_SPEC.md · L29, 445
- DESIGN_SPEC.md · L274
- FEATURE_GAP_AUDIT.md · L35, 309, 352
- content-creator-pro-production-gaps.md · L159, 161, 163, 165, 167, 169
- Historical evidence · crates/creator-core/src/model.rs::TextOverlay; src-tauri/src/capture.rs::capture_args; frontend/app.js::panelMarkup; frontend/index.html; frontend/styles.css; frontend/app.js::panelMarkup; crates/creator-core/src/model.rs::Project
- Full source crosswalk · trace/tickets.json → CC-247


---

# CC-248 · Verify PROD-14 — Manual focus, sidebar zoom and live-video Ken Burns/pan

CC-248  /  Workflow acceptance  /  Graphics QA  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Baseline (Missing). Viewer magnification exists for inspection. The hand toggle does not apply a viewer translation.

Gap to close. No exportable Focus here interval, zoom-in/hold/zoom-out, A-to-B pan, live-video Ken Burns path or editable camera-path object exists.

## Intended outcome

Select a time slice, point to the sidebar and apply a readable ease/hold/return zoom or pan. Refine it, undo it, save/reopen and export the same move without hiding the demonstrated control.

## Code-complete checklist

- [ ] Animate the 18–25 second sidebar example and verify the moving content stays readable.
- [ ] Select a time slice, point to the sidebar and apply a readable ease/hold/return zoom or pan.
- [ ] Refine it, undo it, save/reopen and export the same move without hiding the demonstrated control.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Animate the 18–25 second sidebar example and verify the moving content stays readable. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-92, CC-93, CC-94, CC-105, CC-228

## Source references

- Requirements · CCP-025
- Production · PROD-14
- content-creator-pro-engineering-guide.html#PROD-14
- content-creator-pro-engineering-plan.md · L819–827
- FEATURE_GAP_AUDIT.md · L325
- content-creator-pro-production-gaps.md · L170, 172, 174, 176, 178, 180
- Historical evidence · frontend/app.js::panelMarkup; frontend/app.js click handler; crates/creator-core/src/export.rs::build_export_command
- Full source crosswalk · trace/tickets.json → CC-248


---

# CC-249 · Verify PROD-15 — Automatic zoom suggestions and pointer-follow framing

CC-249  /  Workflow acceptance  /  Automation QA  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Baseline (Missing). The interface reports the capability unavailable.

Gap to close. Click/dwell/marker analysis, target clustering, dead zones, readable hold periods, a unified focus path, smooth nearby transitions and manual-override/idempotence rules are absent.

## Intended outcome

Generate sensible focus moves from a real recording, review/adjust them, rerun without duplicates and preserve manual decisions. Cuts and retiming must keep the focus on the action shown in the finished video.

## Code-complete checklist

- [ ] Cluster a real capture into one focus path and protect a manual target on the second pass.
- [ ] Generate sensible focus moves from a real recording, review/adjust them, rerun without duplicates and preserve manual decisions.
- [ ] Cuts and retiming must keep the focus on the action shown in the finished video.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Cluster a real capture into one focus path and protect a manual target on the second pass. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-74, CC-93, CC-94, CC-126, CC-222

## Source references

- Requirements · CCP-B01
- Production · PROD-15
- content-creator-pro-engineering-guide.html#PROD-15
- content-creator-pro-engineering-plan.md · L829–837
- PRODUCT_SPEC.md · L25, 436
- FEATURE_GAP_AUDIT.md · L31, 305
- content-creator-pro-production-gaps.md · L181, 183, 185, 187, 189, 191
- Historical evidence · frontend/app.js::panelMarkup; src-tauri/src/commands.rs::get_system_info; crates/creator-core/src/model.rs::Project
- Full source crosswalk · trace/tickets.json → CC-249


---

# CC-250 · Verify PROD-16 — Offline speech recognition and model lifecycle

CC-250  /  Workflow acceptance  /  Speech QA  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Baseline (Missing). No speech worker or model inference is connected.

Gap to close. Whisper CPU/CUDA/Metal/MLX execution, language detection/selection, narration-source selection, word alignment and model download/hash/license/cache/offline-import/delete workflows are missing.

## Intended outcome

Install or import a model, disconnect the network, transcribe the intended source and produce usable timed words. Cancel/resume safely, handle model errors and keep CPU operation available without requiring a cloud account.

## Code-complete checklist

- [ ] Verify a local model pack and run transcription offline after removal and reinstallation.
- [ ] Install or import a model, disconnect the network, transcribe the intended source and produce usable timed words.
- [ ] Cancel/resume safely, handle model errors and keep CPU operation available without requiring a cloud account.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Verify a local model pack and run transcription offline after removal and reinstallation. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-106, CC-107, CC-108, CC-139, CC-141, CC-145, CC-184, CC-222, CC-228

## Source references

- Requirements · CCP-016, CCP-017, CCP-B02
- Production · PROD-16
- content-creator-pro-engineering-guide.html#PROD-16
- content-creator-pro-engineering-plan.md · L839–847
- PRODUCT_SPEC.md · L26
- FEATURE_GAP_AUDIT.md · L32, 306, 316–317
- content-creator-pro-production-gaps.md · L195, 197, 199, 201, 203, 205
- Historical evidence · src-tauri/src/commands.rs::get_system_info; frontend/app.js::panelMarkup; Cargo.toml; frontend/app.js::panelMarkup; frontend/app.js::doAction; crates/creator-core/src/model.rs::Caption; crates/creator-core/src/export.rs::build_export_command; src-tauri/src/commands.rs::get_system_info; src-tauri/src/capture.rs::capture_args; crates/creator-core/src/export.rs::Encoder
- Full source crosswalk · trace/tickets.json → CC-250


---

# CC-251 · Verify PROD-17 — Editable captions, eight styles and subtitle delivery

CC-251  /  Workflow acceptance  /  Speech + graphics QA  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Baseline (Partial). Users can add manual timed captions, burn them into export and write SRT.

Gap to close. The GUI lacks full update/delete/timing correction. Automatic words, eight presets/karaoke, wrapping/safe-area placement, imported or multiple-language captions and qualified additional subtitle formats are missing.

## Intended outcome

Generate/import captions, correct/delete/retime words, choose a style and verify preview, burned output and sidecars after editing and reopening. Qualify VTT and broader iTT/CEA-608 workflows against the supported containers.

## Code-complete checklist

- [ ] Round-trip eight caption styles and inspect SRT cue text after a mid-sentence edit.
- [ ] Generate/import captions, correct/delete/retime words, choose a style and verify preview, burned output and sidecars after editing and reopening.
- [ ] Qualify VTT and broader iTT/CEA-608 workflows against the supported containers.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Round-trip eight caption styles and inspect SRT cue text after a mid-sentence edit. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-57, CC-105, CC-108, CC-109, CC-112, CC-113, CC-114, CC-126, CC-184, CC-218, CC-219, CC-222, CC-228

## Source references

- Requirements · CCP-B02
- Production · PROD-17
- Comparison · FCP-18
- content-creator-pro-engineering-guide.html#PROD-17
- content-creator-pro-engineering-plan.md · L849–857
- PRODUCT_SPEC.md · L26
- FEATURE_GAP_AUDIT.md · L32, 216, 306
- content-creator-pro-production-gaps.md · L206, 208, 210, 212, 214, 216
- Historical evidence · frontend/app.js::panelMarkup; frontend/app.js::doAction; crates/creator-core/src/model.rs::Caption; crates/creator-core/src/export.rs::build_export_command
- Full source crosswalk · trace/tickets.json → CC-251


---

# CC-252 · Verify PROD-18 — Transcript export and editing the video through its transcript

CC-252  /  Workflow acceptance  /  Speech QA  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Baseline (Partial). TXT export concatenates manually entered caption text in edited order. SRT uses caption intervals.

Gap to close. No recognized transcript editor, sentence-based delete/restore, original-versus-finished scope, timestamps/speaker/source options or Markdown/timed JSON output exists. Manual captions have empty word arrays, so a cut through a sentence cannot remove just its deleted words from the exported text.

## Intended outcome

Transcribe, delete or restore a sentence, splice/retime the video, then export original and finished transcripts that accurately reflect their respective media. Preserve the source words and timing across save/reopen.

## Code-complete checklist

- [ ] Export original and finished text independently after a deleted line, insert and speed change.
- [ ] Transcribe, delete or restore a sentence, splice/retime the video, then export original and finished transcripts that accurately reflect their respective media.
- [ ] Preserve the source words and timing across save/reopen.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Export original and finished text independently after a deleted line, insert and speed change. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-31, CC-108, CC-109, CC-110, CC-111, CC-130, CC-218, CC-219, CC-228

## Source references

- Requirements · CCP-023, CCP-049
- Production · PROD-18
- content-creator-pro-engineering-guide.html#PROD-18
- content-creator-pro-engineering-plan.md · L859–867
- FEATURE_GAP_AUDIT.md · L323, 349
- content-creator-pro-production-gaps.md · L217, 219, 221, 223, 225, 227
- Historical evidence · crates/creator-core/src/model.rs::Word; crates/creator-core/src/model.rs::delete_range; frontend/app.js::panelMarkup; crates/creator-core/src/model.rs::transcript_txt; src-tauri/src/commands.rs::export_transcript; frontend/app.js::panelMarkup
- Full source crosswalk · trace/tickets.json → CC-252


---

# CC-253 · Verify PROD-19 — Automatic pause and filler-sound removal

CC-253  /  Workflow acceptance  /  Speech QA  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Baseline (Missing). Manual time-range deletion exists.

Gap to close. Audio-based pause/disfluency detection, contextual handling of uh/um/hmm/mmm/humm and meaningful oh, useful-wait protection, Natural/Tighter strength, padded/crossfaded boundaries and review/restore are missing.

## Intended outcome

Clean a real narrated demo without truncating words or deleting necessary reading/loading/action time. Preview proposed cuts, restore individual ones and undo the whole pass while retaining synchronization with picture, camera, captions and focus.

## Code-complete checklist

- [ ] Build a protected speech corpus including quoted fillers and useful silent actions.
- [ ] Clean a real narrated demo without truncating words or deleting necessary reading/loading/action time.
- [ ] Preview proposed cuts, restore individual ones and undo the whole pass while retaining synchronization with picture, camera, captions and focus.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Build a protected speech corpus including quoted fillers and useful silent actions. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-115, CC-116, CC-117, CC-126, CC-222

## Source references

- Requirements · CCP-B06
- Production · PROD-19
- content-creator-pro-engineering-guide.html#PROD-19
- content-creator-pro-engineering-plan.md · L869–877
- PRODUCT_SPEC.md · L30, 437
- DESIGN_SPEC.md · L269
- FEATURE_GAP_AUDIT.md · L36, 310
- content-creator-pro-production-gaps.md · L228, 230, 232, 234, 236, 238
- Historical evidence · frontend/app.js::panelMarkup; src-tauri/src/commands.rs::get_system_info
- Full source crosswalk · trace/tickets.json → CC-253


---

# CC-254 · Verify PROD-20 — Voice denoise, hum removal, clarity and level matching

CC-254  /  Workflow acceptance  /  Audio DSP QA  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Baseline (Missing). Volume controls and final export limiting exist.

Gap to close. A coherent per-source cleanup chain with denoise/hum removal, voice isolation/EQ, level matching and bypass is absent. Peak limiting alone does not clean speech.

## Intended outcome

Apply cleanup to the chosen narration, audition before/after and preserve intelligibility, natural pauses and sync. Hear the same cleanup in preview and export, with reversible per-source settings.

## Code-complete checklist

- [ ] Run a level-matched A/B test through noise reduction and check compensated latency.
- [ ] Apply cleanup to the chosen narration, audition before/after and preserve intelligibility, natural pauses and sync.
- [ ] Hear the same cleanup in preview and export, with reversible per-source settings.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Run a level-matched A/B test through noise reduction and check compensated latency. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-118, CC-126

## Source references

- Requirements · CCP-021
- Production · PROD-20
- Comparison · FCP-17
- content-creator-pro-engineering-guide.html#PROD-20
- content-creator-pro-engineering-plan.md · L879–887
- FEATURE_GAP_AUDIT.md · L215, 321
- content-creator-pro-production-gaps.md · L239, 241, 243, 245, 247, 249
- Historical evidence · crates/creator-core/src/export.rs::build_export_command; frontend/app.js::panelMarkup
- Full source crosswalk · trace/tickets.json → CC-254


---

# CC-255 · Verify PROD-21 — Drag-based and precision timeline editing

CC-255  /  Workflow acceptance  /  Core editing QA  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Baseline (Partial). Ruler range selection, numeric timing, split and ripple-delete exist for the simple model.

Gap to close. Clip-body move/reorder, trim handles, duplicate, real snapping, frame nudges, trim-before/after and roll/slip/slide/J-L/three-point workflows are incomplete or absent.

## Intended outcome

Move/trim/insert clips with pointer and keyboard at frame precision, without selection/trim gesture conflicts. Keep connected content in sync and preserve edits through undo, save/reopen and export.

## Code-complete checklist

- [ ] Separate selection from move and trim. Verify one-frame nudges, ripple and independent audio edits.
- [ ] Move/trim/insert clips with pointer and keyboard at frame precision, without selection/trim gesture conflicts.
- [ ] Keep connected content in sync and preserve edits through undo, save/reopen and export.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Separate selection from move and trim. Verify one-frame nudges, ripple and independent audio edits. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-40, CC-53, CC-55, CC-56, CC-61, CC-81, CC-82, CC-83, CC-85, CC-87, CC-209

## Source references

- Requirements · CCP-003, CCP-019
- Production · PROD-21
- Comparison · FCP-02
- content-creator-pro-engineering-guide.html#PROD-21
- content-creator-pro-engineering-plan.md · L889–897
- FEATURE_GAP_AUDIT.md · L200, 303, 319
- content-creator-pro-production-gaps.md · L253, 255, 257, 259, 261, 263
- Historical evidence · crates/creator-core/src/model.rs::split_clip; crates/creator-core/src/model.rs::delete_range; frontend/app.js::remember; frontend/app.js::doAction; frontend/app.js::openMenu; frontend/app.js::openPanel; frontend/app.js::selectionAt; frontend/app.js::panelMarkup
- Full source crosswalk · trace/tickets.json → CC-255


---

# CC-256 · Verify PROD-22 — Importing, splicing and layering videos, images and graphics

CC-256  /  Workflow acceptance  /  Core editing QA  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Baseline (Partial). Video imports append to one nonoverlapping primary sequence. Audio imports become independent layers.

Gap to close. Insert-at-selection, replace-picture-keep-narration, multiple video overlays, alpha/blend handling, still-image/SVG/logo import and full drag/drop assembly are missing. A graphics-importer error message does not correspond to an implemented importer.

## Intended outcome

Insert or replace a chosen interval and overlay an image/video while retaining intended narration. Verify duration, crop, alpha, source sound, save/reopen and final compositing.

## Code-complete checklist

- [ ] Insert, replace and overlay the same three seconds, comparing duration and narration.
- [ ] Insert or replace a chosen interval and overlay an image/video while retaining intended narration.
- [ ] Verify duration, crop, alpha, source sound, save/reopen and final compositing.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Insert, replace and overlay the same three seconds, comparing duration and narration. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-84, CC-85, CC-104, CC-156

## Source references

- Requirements · CCP-022
- Production · PROD-22
- content-creator-pro-engineering-guide.html#PROD-22
- content-creator-pro-engineering-plan.md · L899–907
- DESIGN_SPEC.md · L268
- FEATURE_GAP_AUDIT.md · L322
- content-creator-pro-production-gaps.md · L264, 266, 268, 270, 272, 274
- Historical evidence · crates/creator-core/src/model.rs::add_media; crates/creator-core/src/model.rs::validate; crates/creator-core/src/media.rs::parse_probe; frontend/app.js::importMedia
- Full source crosswalk · trace/tickets.json → CC-256


---

# CC-257 · Verify PROD-23 — Connected elements, grouped demo steps and nested scenes

CC-257  /  Workflow acceptance  /  Core editing QA  /  Lesson 02 · Make every edit survive a restart

## What this covers

Baseline (Missing for the required model). Simple time remapping handles current primary video/audio/text/caption objects.

Gap to close. No explicit attachment graph for camera/cursor/zoom/graphics/cues, compound scenes, secondary storylines, pinned independent timing or deleted-anchor handling exists.

## Intended outcome

Move or retime a demo step and have its narration, focus, camera, captions and cues follow according to their attachment policy. Edit a nested scene, restore it and preserve fixed events deliberately.

## Code-complete checklist

- [ ] Move a grouped scene, verify source-attached versus fixed cues and reject a nested cycle.
- [ ] Move or retime a demo step and have its narration, focus, camera, captions and cues follow according to their attachment policy.
- [ ] Edit a nested scene, restore it and preserve fixed events deliberately.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Move a grouped scene, verify source-attached versus fixed cues and reject a nested cycle. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-27, CC-29, CC-33, CC-82, CC-85, CC-86, CC-110, CC-117, CC-124, CC-125

## Source references

- Requirements · CCP-003, CCP-031
- Production · PROD-23
- Comparison · FCP-01, FCP-03
- content-creator-pro-engineering-guide.html#PROD-23
- content-creator-pro-engineering-plan.md · L909–917
- PRODUCT_SPEC.md · L435
- DESIGN_SPEC.md · L266
- FEATURE_GAP_AUDIT.md · L199, 201, 303, 331
- content-creator-pro-production-gaps.md · L275, 277, 279, 281, 283, 285
- Historical evidence · crates/creator-core/src/model.rs::split_clip; crates/creator-core/src/model.rs::delete_range; frontend/app.js::remember; frontend/app.js::doAction; crates/creator-core/src/model.rs::Project
- Full source crosswalk · trace/tickets.json → CC-257


---

# CC-258 · Verify PROD-24 — Advanced speed changes, holds, reverse and transitions

CC-258  /  Workflow acceptance  /  Media engine QA  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Baseline (Partial). Constant positive speed and pitch-preserving exported audio retiming exist, with representative historical core/render tests.

Gap to close. Freeze/hold, reverse/replay, variable ramps, one-click waiting removal, transition controls, reviewed jump-cut smoothing and optical-flow slow motion remain missing.

## Intended outcome

Retime or hold a selected action while preserving linked source mappings and intelligible audio. Preview artifacts, adjust/revert and obtain the same timing and transitions in the exported file.

## Code-complete checklist

- [ ] Test holds, reverse, transitions and pitch through a variable-speed map.
- [ ] Retime or hold a selected action while preserving linked source mappings and intelligible audio.
- [ ] Preview artifacts, adjust/revert and obtain the same timing and transitions in the exported file.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Test holds, reverse, transitions and pitch through a variable-speed map. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-28, CC-87, CC-88, CC-89, CC-196, CC-215, CC-219

## Source references

- Requirements · CCP-024, CCP-039
- Production · PROD-24
- Comparison · FCP-11
- content-creator-pro-engineering-guide.html#PROD-24
- content-creator-pro-engineering-plan.md · L919–927
- FEATURE_GAP_AUDIT.md · L209, 324, 339
- content-creator-pro-production-gaps.md · L286, 288, 290, 292, 294, 296
- Historical evidence · frontend/app.js::retimeClip; crates/creator-core/src/model.rs::Clip; crates/creator-core/src/export.rs::tempo_chain; crates/creator-core/src/export.rs::build_export_command
- Full source crosswalk · trace/tickets.json → CC-258


---

# CC-259 · Verify PROD-25 — Broadcast graphics, annotations, title cards and chapters

CC-259  /  Workflow acceptance  /  Graphics QA  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Baseline (Partial). Simple timed text overlays are implemented.

Gap to close. Editable lower thirds, headlines, topic ribbons, corner cards, metric/step cards, logos/split comparisons, arrows/shapes/highlighters, reusable templates and real title/end/chapter objects are missing.

## Intended outcome

Choose a graphic for the selected slice, edit its text/style, position it, handle long text and reuse it. Preserve editable children, chapter metadata, timing and correct output after reopen.

## Code-complete checklist

- [ ] Build a reusable editable lower third and verify long text, safe areas and chapter output.
- [ ] Choose a graphic for the selected slice, edit its text/style, position it, handle long text and reuse it.
- [ ] Preserve editable children, chapter metadata, timing and correct output after reopen.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Build a reusable editable lower third and verify long text, safe areas and chapter output. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-95, CC-96, CC-99, CC-100, CC-127, CC-192, CC-208, CC-210, CC-218, CC-223

## Source references

- Requirements · CCP-027, CCP-B05
- Production · PROD-25
- Comparison · FCP-10
- content-creator-pro-engineering-guide.html#PROD-25
- content-creator-pro-engineering-plan.md · L929–937
- PRODUCT_SPEC.md · L29, 445
- FEATURE_GAP_AUDIT.md · L35, 208, 309, 327
- content-creator-pro-production-gaps.md · L297, 299, 301, 303, 305, 307
- Historical evidence · crates/creator-core/src/model.rs::TextOverlay; src-tauri/src/capture.rs::capture_args; frontend/app.js::panelMarkup; crates/creator-core/src/model.rs::TextOverlay; frontend/app.js::panelMarkup; crates/creator-core/src/export.rs::text_filter
- Full source crosswalk · trace/tickets.json → CC-259


---

# CC-260 · Verify PROD-26 — Direct placement and combined Enter/During/Exit animation

CC-260  /  Workflow acceptance  /  Desktop UI QA  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Baseline (Partial). Text position can be dragged. Text has one fade OR slide entrance/exit and a shared transition duration.

Gap to close. All-element resize/rotate/group/z-order/lock/nudge, independent timings, combined slide-and-fade, During motion, pop/draw/typewriter, ghost poses and full easing/keyframes are missing. Current transition duration fitting is silently clamped.

## Intended outcome

Drag any supported element into place, select independent entry/hold/exit behavior and adjust it visibly. Frame- versus recording-attached transforms must behave correctly through zooms, cuts, aspect changes and export.

## Code-complete checklist

- [ ] Move a slide-and-fade object after animation and verify the new resting pose.
- [ ] Drag any supported element into place, select independent entry/hold/exit behavior and adjust it visibly.
- [ ] Frame- versus recording-attached transforms must behave correctly through zooms, cuts, aspect changes and export.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Move a slide-and-fade object after animation and verify the new resting pose. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-95, CC-96, CC-97, CC-98, CC-99, CC-112, CC-205, CC-208, CC-223

## Source references

- Requirements · CCP-043, CCP-053
- Production · PROD-26
- Comparison · FCP-09
- content-creator-pro-engineering-guide.html#PROD-26
- content-creator-pro-engineering-plan.md · L939–947
- FEATURE_GAP_AUDIT.md · L207, 343, 353
- content-creator-pro-production-gaps.md · L308, 310, 312, 314, 316, 318
- Historical evidence · frontend/app.js::animationStyle; frontend/app.js overlay pointer handlers; crates/creator-core/src/model.rs::TextOverlay; crates/creator-core/src/export.rs::text_filter; crates/creator-core/src/model.rs::Animation; crates/creator-core/src/model.rs::TextOverlay; src-tauri/src/main.rs
- Full source crosswalk · trace/tickets.json → CC-260


---

# CC-261 · Verify PROD-27 — Backgrounds, frames, crop and multi-aspect layouts

CC-261  /  Workflow acceptance  /  Graphics QA  /  Lesson 06 · Build selection, focus and direct manipulation

## What this covers

Baseline (Partial). Solid background color, dimensions and basic fit/padding exist.

Gap to close. Wallpapers, gradients, custom/animated backgrounds, blur, frame/corner/shadow controls, full crop/Fit-Fill and reusable readable 16:9/9:16/1:1/4:5 layouts are incomplete.

## Intended outcome

Change an edit between landscape and social layouts while keeping screen text, camera, captions and graphics readable. Save each layout independently and export the intended framing/background.

## Code-complete checklist

- [ ] Render the same camera and background across every aspect variant and verify independent layouts.
- [ ] Change an edit between landscape and social layouts while keeping screen text, camera, captions and graphics readable.
- [ ] Save each layout independently and export the intended framing/background.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Render the same camera and background across every aspect variant and verify independent layouts. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-101, CC-102, CC-103, CC-104, CC-105, CC-129, CC-207, CC-213

## Source references

- Requirements · CCP-026, CCP-B04
- Production · PROD-27
- content-creator-pro-engineering-guide.html#PROD-27
- content-creator-pro-engineering-plan.md · L949–957
- PRODUCT_SPEC.md · L28
- FEATURE_GAP_AUDIT.md · L34, 308, 326
- content-creator-pro-production-gaps.md · L319, 321, 323, 325, 327, 329
- Historical evidence · frontend/app.js::state.export; crates/creator-core/src/export.rs::ExportSettings; frontend/app.js::fitComposition; crates/creator-core/src/export.rs::build_export_command; src-tauri/src/capture.rs::capture_args
- Full source crosswalk · trace/tickets.json → CC-261


---

# CC-262 · Verify PROD-28 — Audio timeline editing, music fit, fades, ducking and stems

CC-262  /  Workflow acceptance  /  Audio DSP QA  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Baseline (Partial). User-imported audio, numeric placement/gain/fades, simple roles and export-side ducking exist.

Gap to close. Waveform-driven drag/trim/delete, music fitting/loop crossfades, source-event cues, narration-only preview-consistent ducking, mute/solo/pan, buses/subroles/channels and separate stems remain incomplete.

## Intended outcome

Place music and effects on the selected range, fit and fade them, hear the true mix in preview and export without clipping or unexpected ducking. Export selected stems with an explicit recombination policy.

## Code-complete checklist

- [ ] Test a music loop, snap, fades, stems and voice-only ducking against the shared mixer.
- [ ] Place music and effects on the selected range, fit and fade them, hear the true mix in preview and export without clipping or unexpected ducking.
- [ ] Export selected stems with an explicit recombination policy.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Test a music loop, snap, fades, stems and voice-only ducking against the shared mixer. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-41, CC-42, CC-98, CC-119, CC-121, CC-122, CC-123, CC-128, CC-192, CC-217, CC-220, CC-223

## Source references

- Requirements · CCP-020, CCP-040
- Production · PROD-28
- Comparison · FCP-05, FCP-17
- content-creator-pro-engineering-guide.html#PROD-28
- content-creator-pro-engineering-plan.md · L959–967
- FEATURE_GAP_AUDIT.md · L203, 215, 320, 340
- content-creator-pro-production-gaps.md · L330, 332, 334, 336, 338, 340
- Historical evidence · frontend/app.js::syncMedia; frontend/app.js::panelMarkup; crates/creator-core/src/model.rs::AudioClip; crates/creator-core/src/export.rs::build_export_command; crates/creator-core/src/model.rs::AudioRole; crates/creator-core/src/export.rs::build_export_command
- Full source crosswalk · trace/tickets.json → CC-262


---

# CC-263 · Verify PROD-29 — Licensed sound/music catalog, attention cues and beat/shot analysis

CC-263  /  Workflow acceptance  /  Audio + content QA  /  Lesson 07 · Turn narration into editable words and sound

## What this covers

Baseline (Missing). Users can import their own audio. There is no integrated reusable asset/analysis system.

Gap to close. Snap/pop/whoosh/impact/riser packs, serious-tension/calm/confident music choices, license/credit records, cue audition/normalization, beat grids and shot/edit detection are missing.

## Intended outcome

Select an appropriate reusable asset, audition it, attach it to the intended event and retain its provenance. Analyze beats/shots locally and make reviewable rhythm suggestions without damaging narration or promising engagement results.

## Code-complete checklist

- [ ] Audit source licenses, then attach a beat marker and snap across a ripple cut.
- [ ] Select an appropriate reusable asset, audition it, attach it to the intended event and retain its provenance.
- [ ] Analyze beats/shots locally and make reviewable rhythm suggestions without damaging narration or promising engagement results.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Audit source licenses, then attach a beat marker and snap across a ripple cut. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-10, CC-120, CC-123, CC-127, CC-128, CC-142, CC-144, CC-192, CC-211

## Source references

- Requirements · CCP-020, CCP-027, CCP-033
- Production · PROD-29
- Comparison · FCP-08
- content-creator-pro-engineering-guide.html#PROD-29
- content-creator-pro-engineering-plan.md · L969–977
- FEATURE_GAP_AUDIT.md · L206, 320, 327, 333
- content-creator-pro-production-gaps.md · L341, 343, 345, 347, 349, 351
- Historical evidence · frontend/app.js::syncMedia; frontend/app.js::panelMarkup; crates/creator-core/src/model.rs::AudioClip; crates/creator-core/src/export.rs::build_export_command; crates/creator-core/src/model.rs::TextOverlay; frontend/app.js::panelMarkup; crates/creator-core/src/export.rs::text_filter; src-tauri/src/main.rs; crates/creator-core/src/model.rs::Project
- Full source crosswalk · trace/tickets.json → CC-263


---

# CC-264 · Verify PROD-30 — One-click polish and range-scoped automation

CC-264  /  Workflow acceptance  /  Automation QA  /  Lesson 08 · Make one click safe to repeat

## What this covers

Baseline (Missing for the promised outcomes). Timeline chooser and closable nested panels work in the frontend. Many automation panels explain unavailable capabilities.

Gap to close. Polish recording, Focus/Follow/Pan, Add impact, automatic music, Hide this, Make a short and destination finishing lack complete analysis-to-edit pipelines. Scope, review, manual-edit preservation and duplicate-free reapplication are not implemented across these recipes.

## Intended outcome

Select a slice or project, run an action, inspect its changes, adjust ordinary timeline objects and undo once. Closing/reopening a panel must preserve selection, and repeating an action must not duplicate or overwrite newer manual work.

## Code-complete checklist

- [ ] Run Polish twice with a rejected candidate, pin one edit and undo the second pass.
- [ ] Select a slice or project, run an action, inspect its changes, adjust ordinary timeline objects and undo once.
- [ ] Closing/reopening a panel must preserve selection, and repeating an action must not duplicate or overwrite newer manual work.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Run Polish twice with a rejected candidate, pin one edit and undo the second pass. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-02, CC-53, CC-61, CC-81, CC-92, CC-94, CC-124, CC-125, CC-126, CC-127, CC-128, CC-129, CC-130, CC-191, CC-192, CC-209, CC-211, CC-222, CC-223, CC-228

## Source references

- Requirements · CCP-019, CCP-050, CCP-B01, CCP-B06
- Production · PROD-30
- content-creator-pro-engineering-guide.html#PROD-30
- content-creator-pro-engineering-plan.md · L979–987
- PRODUCT_SPEC.md · L25, 30
- DESIGN_SPEC.md · L265
- FEATURE_GAP_AUDIT.md · L31, 36, 305, 310, 319, 350
- content-creator-pro-production-gaps.md · L352, 354, 356, 358, 360, 362
- Historical evidence · frontend/app.js::openMenu; frontend/app.js::openPanel; frontend/app.js::selectionAt; frontend/app.js::panelMarkup; frontend/index.html; frontend/styles.css; frontend/app.js::openPanel; specs/DESIGN_SPEC.md; specs/README.md; frontend/app.js::panelMarkup; src-tauri/src/commands.rs::get_system_info; crates/creator-core/src/model.rs::Project; frontend/app.js::panelMarkup; src-tauri/src/commands.rs::get_system_info
- Full source crosswalk · trace/tickets.json → CC-264


---

# CC-265 · Verify PROD-31 — Full Manim authoring and managed rendering runtimes

CC-265  /  Workflow acceptance  /  Animation runtime QA  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Baseline (Missing). An already rendered animation can be imported as ordinary video.

Gap to close. First-class pinned ManimGL and separate Manim Community adapters, arbitrary multi-file Python/assets/fonts/TeX/plugins, editable source, manual/no-model rendering, managed dependencies and source-linked clips are absent. Internal Python objects do not automatically become separately draggable native elements. That requires exposed bindings.

## Intended outcome

Create or import a custom project, choose the exact engine, render and refine it without a model, then insert an alpha-capable result and reopen its source from the timeline. Preserve runtime and asset versions for reproducibility.

## Code-complete checklist

- [ ] Render transparent scenes with both engines and reopen the exact multi-file source without a model.
- [ ] Create or import a custom project, choose the exact engine, render and refine it without a model, then insert an alpha-capable result and reopen its source from the timeline.
- [ ] Preserve runtime and asset versions for reproducibility.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Render transparent scenes with both engines and reopen the exact multi-file source without a model. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-146, CC-147, CC-148, CC-149, CC-150, CC-151, CC-152, CC-153, CC-155, CC-156, CC-181, CC-212

## Source references

- Requirements · CCP-054
- Production · PROD-31
- content-creator-pro-engineering-guide.html#PROD-31
- content-creator-pro-engineering-plan.md · L989–997
- PRODUCT_SPEC.md · L444
- FEATURE_GAP_AUDIT.md · L354
- content-creator-pro-production-gaps.md · L366, 368, 370, 372, 374, 376
- Historical evidence · frontend/app.js::panelMarkup; src-tauri/src/main.rs; specs/MANIM_INTEGRATION.md; specs/MANIM_TOOLS.json
- Full source crosswalk · trace/tickets.json → CC-265


---

# CC-266 · Verify PROD-32 — OpenAI API, Ollama/Qwen and vLLM connections

CC-266  /  Workflow acceptance  /  Provider integration QA  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Baseline (Missing). No provider requests, model connections or model credential store are implemented.

Gap to close. Connection/model discovery, testing, streaming, conversation history, tool/vision capability checks, secure credentials, selected-context routing, user-controlled Stop/resource controls and accurate local/server/cloud labels are absent. An enforced local-only policy is not implemented for future provider operations.

## Intended outcome

Connect each qualified provider, generate/refine the same animation task and handle errors/cancellation. Keep keys out of projects/logs/workers and ensure local-only never switches to cloud. Text-only models must not claim frame inspection.

## Code-complete checklist

- [ ] Run the same task across three adapters. Verify local-only mode and credential isolation.
- [ ] Connect each qualified provider, generate/refine the same animation task and handle errors/cancellation.
- [ ] Keep keys out of projects/logs/workers and ensure local-only never switches to cloud.
- [ ] Text-only models must not claim frame inspection.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Run the same task across three adapters. Verify local-only mode and credential isolation. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-157, CC-158, CC-159, CC-160, CC-181, CC-212

## Source references

- Requirements · CCP-017, CCP-055
- Production · PROD-32
- content-creator-pro-engineering-guide.html#PROD-32
- content-creator-pro-engineering-plan.md · L999–1007
- PRODUCT_SPEC.md · L444
- FEATURE_GAP_AUDIT.md · L317, 355
- content-creator-pro-production-gaps.md · L377, 379, 381, 383, 385, 387
- Historical evidence · src-tauri/src/main.rs; src-tauri/src/commands.rs::get_system_info; specs/MANIM_INTEGRATION.md; src-tauri/src/commands.rs::get_system_info; frontend/app.js::panelMarkup; Cargo.toml
- Full source crosswalk · trace/tickets.json → CC-266


---

# CC-267 · Verify PROD-33 — Manim tools, generation/repair loop and safe timeline insertion

CC-267  /  Workflow acceptance  /  Security + tools QA  /  Lesson 10 · Add custom animation without handing Python the editor

## What this covers

Baseline (Missing). Nineteen tool contracts exist as specifications. No working Manim broker registers them.

Gap to close. Runtime/docs lookup, revisioned source operations, static/runtime scene discovery, validation/render/status/cancel, frame inspection, dependency/control workflows and atomic insert/update/restore are missing. Schemas are not an executable or isolated tool system.

## Intended outcome

Generate code, diagnose/fix a failed render, inspect verified frames, cancel safely and insert/update the intended range. Preserve last good output and reject stale completions. Verify actual frame rate, duration, color and alpha before insertion.

## Code-complete checklist

- [ ] Validate 19 contracts, repair an invalid render and reject insertion against a stale revision.
- [ ] Generate code, diagnose/fix a failed render, inspect verified frames, cancel safely and insert/update the intended range.
- [ ] Preserve last good output and reject stale completions.
- [ ] Verify actual frame rate, duration, color and alpha before insertion.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Validate 19 contracts, repair an invalid render and reject insertion against a stale revision. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-149, CC-150, CC-151, CC-154, CC-155, CC-156, CC-161, CC-162, CC-163, CC-164, CC-165, CC-166, CC-167, CC-168, CC-169, CC-170, CC-171, CC-172, CC-173, CC-174, CC-175, CC-176, CC-177, CC-178, CC-179, CC-180, CC-181, CC-212

## Source references

- Requirements · CCP-056
- Production · PROD-33
- content-creator-pro-engineering-guide.html#PROD-33
- content-creator-pro-engineering-plan.md · L1009–1017
- PRODUCT_SPEC.md · L444
- DESIGN_SPEC.md · L276
- FEATURE_GAP_AUDIT.md · L356
- content-creator-pro-production-gaps.md · L388, 390, 392, 394, 396, 398
- Historical evidence · src-tauri/src/main.rs; specs/MANIM_TOOLS.json; specs/MANIM_INTEGRATION.md
- Full source crosswalk · trace/tickets.json → CC-267


---

# CC-268 · Verify PROD-34 — Complete CPU operation and optional NVIDIA/Apple/MLX acceleration

CC-268  /  Workflow acceptance  /  Compute systems QA  /  Lesson 09 · Qualify CPU, NVIDIA and Apple acceleration

## What this covers

Baseline (Partial. Hardware acceptance unverified). CPU encoding works for the implemented subset. NVENC/VideoToolbox export adapters and small probes exist. Recording uses software libx264.

Gap to close. GPU capture/decode/composition, inference workers including MLX, per-stage Auto selection, memory/resource scheduling and robust CPU fallback are missing or unqualified. Export encoder support does not establish those other stages.

## Intended outcome

Run every released feature on the qualified CPU baseline, then qualify optional acceleration per stage on real hardware. Handle low memory or backend failure without changing the requested result or blocking recording/playback.

## Code-complete checklist

- [ ] Force CPU and simulate a missing or failed accelerator on physical NVIDIA and Apple hardware.
- [ ] Run every released feature on the qualified CPU baseline, then qualify optional acceleration per stage on real hardware.
- [ ] Handle low memory or backend failure without changing the requested result or blocking recording/playback.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Force CPU and simulate a missing or failed accelerator on physical NVIDIA and Apple hardware. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-06, CC-10, CC-11, CC-19, CC-22, CC-37, CC-45, CC-107, CC-131, CC-132, CC-133, CC-134, CC-135, CC-136, CC-137, CC-138, CC-139, CC-140, CC-141, CC-142, CC-143, CC-144, CC-145, CC-153, CC-226, CC-228, CC-230, CC-231, CC-232, CC-233, CC-234

## Source references

- Requirements · CCP-016, CCP-017
- Production · PROD-34
- content-creator-pro-engineering-guide.html#PROD-34
- content-creator-pro-engineering-plan.md · L1019–1027
- PRODUCT_SPEC.md · L438, 493
- FEATURE_GAP_AUDIT.md · L316–317
- content-creator-pro-production-gaps.md · L399, 401, 403, 405, 407, 409
- Historical evidence · src-tauri/src/commands.rs::get_system_info; src-tauri/src/capture.rs::capture_args; crates/creator-core/src/export.rs::Encoder; src-tauri/src/commands.rs::get_system_info; frontend/app.js::panelMarkup; Cargo.toml
- Full source crosswalk · trace/tickets.json → CC-268


---

# CC-269 · Verify PROD-35 — Media organization, alternative takes and content search

CC-269  /  Workflow acceptance  /  Media library QA  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Baseline (Partial). Imported files can be displayed and filtered by filename/display text.

Gap to close. Libraries/events, keywords/ratings/smart collections, take auditions/A-B versions, timeline/source indexing, transcript/OCR/visual search and useful source-aware navigation are missing. The Workspace tab changes selection styling but does not provide a separate collection workflow.

## Intended outcome

Find a spoken phrase or screen, compare takes, organize reusable media and seek to the correct source/sequence interval after cuts and relinking. Preserve organization and alternatives after reopening.

## Code-complete checklist

- [ ] Index spoken and visible text, then search and audition takes after relinking.
- [ ] Find a spoken phrase or screen, compare takes, organize reusable media and seek to the correct source/sequence interval after cuts and relinking.
- [ ] Preserve organization and alternatives after reopening.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Index spoken and visible text, then search and audition takes after relinking. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-51, CC-182, CC-183, CC-184, CC-207

## Source references

- Requirements · CCP-032, CCP-034
- Production · PROD-35
- Comparison · FCP-03, FCP-06, FCP-08
- content-creator-pro-engineering-guide.html#PROD-35
- content-creator-pro-engineering-plan.md · L1029–1037
- FEATURE_GAP_AUDIT.md · L201, 204, 206, 332, 334
- content-creator-pro-production-gaps.md · L413, 415, 417, 419, 421, 423
- Historical evidence · frontend/app.js::renderProject; frontend/app.js asset search handler; crates/creator-core/src/model.rs::Project; frontend/app.js asset search handler; src-tauri/src/main.rs
- Full source crosswalk · trace/tickets.json → CC-269


---

# CC-270 · Verify PROD-36 — Multicam synchronization and angle switching

CC-270  /  Workflow acceptance  /  Multicam QA  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Baseline (Missing). There is no multicamera/angle project or render model.

Gap to close. Waveform/timecode sync, manual offset/drift correction, angle view/switches, independent master audio and reviewable automatic directing are absent.

## Intended outcome

Import several cameras and a master microphone, synchronize, switch angles, edit/retime the result and preserve sync and chosen audio through save/reopen/export.

## Code-complete checklist

- [ ] Offset and drift a second camera, switch angles and maintain the master microphone.
- [ ] Import several cameras and a master microphone, synchronize, switch angles, edit/retime the result and preserve sync and chosen audio through save/reopen/export.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Offset and drift a second camera, switch angles and maintain the master microphone. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-185, CC-186, CC-187, CC-210

## Source references

- Requirements · CCP-035
- Production · PROD-36
- Comparison · FCP-04
- content-creator-pro-engineering-guide.html#PROD-36
- content-creator-pro-engineering-plan.md · L1039–1047
- PRODUCT_SPEC.md · L440
- FEATURE_GAP_AUDIT.md · L202, 335
- content-creator-pro-production-gaps.md · L424, 426, 428, 430, 432, 434
- Historical evidence · crates/creator-core/src/model.rs::Project; crates/creator-core/src/export.rs::build_export_command
- Full source crosswalk · trace/tickets.json → CC-270


---

# CC-271 · Verify PROD-37 — Color correction, matching and end-to-end HDR

CC-271  /  Workflow acceptance  /  Color science QA  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Baseline (Missing). No color-editing pipeline exists. Ordinary output normalizes to yuv420p.

Gap to close. Webcam exposure/white balance, shot matching, wheels/curves/LUTs/scopes, declared input/working/output spaces, 10-bit/HDR, tone mapping and metadata validation are missing.

## Intended outcome

Correct and match supported footage without distorting product-interface colors, preview in a declared display pipeline and deliver correctly tagged SDR/HDR at the promised precision. Save/reopen must preserve the grade.

## Code-complete checklist

- [ ] Grade camera footage without tinting UI colors and verify precision and HDR metadata.
- [ ] Correct and match supported footage without distorting product-interface colors, preview in a declared display pipeline and deliver correctly tagged SDR/HDR at the promised precision.
- [ ] Save/reopen must preserve the grade.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Grade camera footage without tinting UI colors and verify precision and HDR metadata. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-188, CC-189

## Source references

- Requirements · CCP-036, CCP-038
- Production · PROD-37
- Comparison · FCP-15, FCP-16
- content-creator-pro-engineering-guide.html#PROD-37
- content-creator-pro-engineering-plan.md · L1049–1057
- PRODUCT_SPEC.md · L441
- FEATURE_GAP_AUDIT.md · L213–214, 336, 338
- content-creator-pro-production-gaps.md · L435, 437, 439, 441, 443, 445
- Historical evidence · crates/creator-core/src/export.rs::build_export_command; frontend/app.js::panelMarkup; crates/creator-core/src/export.rs::build_export_command
- Full source crosswalk · trace/tickets.json → CC-271


---

# CC-272 · Verify PROD-38 — Privacy masks, keying, background removal and object tracking

CC-272  /  Workflow acceptance  /  Imaging + privacy QA  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Baseline (Missing). No functional mask/segmentation/tracker model or exporter is present.

Gap to close. Static/tracked blur/mosaic/opaque masks, chroma/luma keying, segmentation, background replacement, label/effect attachment, occlusion/lost-track correction and advanced surface/3D-camera tracking are unimplemented.

## Intended outcome

Hide or isolate the selected target for the entire edited interval, correct tracking failures and verify no sensitive frame is exposed by cuts, transitions, motion or export. Preserve layer/alpha behavior and reversible controls.

## Code-complete checklist

- [ ] Sweep all frames for uncovered test secrets after occlusion, motion and transitions.
- [ ] Hide or isolate the selected target for the entire edited interval, correct tracking failures and verify no sensitive frame is exposed by cuts, transitions, motion or export.
- [ ] Preserve layer/alpha behavior and reversible controls.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Sweep all frames for uncovered test secrets after occlusion, motion and transitions. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-42, CC-89, CC-190, CC-191, CC-193, CC-194, CC-204

## Source references

- Requirements · CCP-037, CCP-B05
- Production · PROD-38
- Comparison · FCP-12, FCP-13
- content-creator-pro-engineering-guide.html#PROD-38
- content-creator-pro-engineering-plan.md · L1059–1067
- PRODUCT_SPEC.md · L29, 442
- FEATURE_GAP_AUDIT.md · L35, 210–211, 309, 337
- content-creator-pro-production-gaps.md · L446, 448, 450, 452, 454, 456
- Historical evidence · crates/creator-core/src/model.rs::Project; crates/creator-core/src/export.rs::build_export_command; crates/creator-core/src/model.rs::TextOverlay; src-tauri/src/capture.rs::capture_args; frontend/app.js::panelMarkup
- Full source crosswalk · trace/tickets.json → CC-272


---

# CC-273 · Verify PROD-39 — Stabilization, rolling-shutter repair and motion blur

CC-273  /  Workflow acceptance  /  Imaging QA  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Baseline (Missing). No qualifying stabilization or motion-aware processing path exists.

Gap to close. Shake correction, rolling-shutter repair, crop preview, natural motion blur and qualified CPU/accelerated artifact handling are absent.

## Intended outcome

Analyze representative footage, show the framing/artifact tradeoff, allow strength/bypass changes and export the same reviewed result, including retimed footage.

## Code-complete checklist

- [ ] Review stabilization crop and optical-flow artifacts on moving software labels.
- [ ] Analyze representative footage, show the framing/artifact tradeoff, allow strength/bypass changes and export the same reviewed result, including retimed footage.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Review stabilization crop and optical-flow artifacts on moving software labels. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-88, CC-89, CC-93, CC-195, CC-196

## Source references

- Requirements · CCP-039
- Production · PROD-39
- Comparison · FCP-14
- content-creator-pro-engineering-guide.html#PROD-39
- content-creator-pro-engineering-plan.md · L1069–1077
- FEATURE_GAP_AUDIT.md · L212, 339
- content-creator-pro-production-gaps.md · L457, 459, 461, 463, 465, 467
- Historical evidence · crates/creator-core/src/export.rs::build_export_command
- Full source crosswalk · trace/tickets.json → CC-273


---

# CC-274 · Verify PROD-40 — Professional camera/RAW, depth/Cinematic, 360 and spatial media

CC-274  /  Workflow acceptance  /  Formats QA  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Baseline (Missing as qualified workflows). Generic FFprobe/FFmpeg import can handle some media. This is not qualification of specialized editing.

Gap to close. Declared camera/profile support, RAW/depth/focus controls where feasible, camera metadata/color/timecode interpretation, 360 projection/orientation and paired-eye spatial composition/metadata are absent.

## Intended outcome

Publish and test an explicit supported-format matrix. Import, edit, preview and export each supported format with correct metadata and controls. Identify unsupported formats without promising universal proprietary-format compatibility.

## Code-complete checklist

- [ ] Build an import, edit and output matrix with camera samples, 360 seams and stereo order.
- [ ] Publish and test an explicit supported-format matrix.
- [ ] Import, edit, preview and export each supported format with correct metadata and controls.
- [ ] Identify unsupported formats without promising universal proprietary-format compatibility.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Build an import, edit and output matrix with camera samples, 360 seams and stereo order. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-197, CC-198, CC-199, CC-200

## Source references

- Requirements · CCP-042, CCP-044
- Production · PROD-40
- Comparison · FCP-19
- content-creator-pro-engineering-guide.html#PROD-40
- content-creator-pro-engineering-plan.md · L1079–1087
- FEATURE_GAP_AUDIT.md · L217, 342, 344
- content-creator-pro-production-gaps.md · L468, 470, 472, 474, 476, 478
- Historical evidence · crates/creator-core/src/media.rs::probe_media; crates/creator-core/src/model.rs::Project; crates/creator-core/src/model.rs::Project; crates/creator-core/src/export.rs::build_export_command
- Full source crosswalk · trace/tickets.json → CC-274


---

# CC-275 · Verify PROD-41 — Advanced motion authoring, effect extensions and ecosystem equivalents

CC-275  /  Workflow acceptance  /  Extensions QA  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Baseline (Missing). Simple text animation is available. There is no advanced motion/effect authoring system.

Gap to close. Property curves/keyframes/easing, adjustment clips, effect ordering, reusable parameterized 2D/3D motion and isolated/versioned extensions are absent. Separately scoped equivalents to broader Motion/Creator Studio/iPad workflows are also unfinished, including advanced template/particle authoring, asset/image tools, live drawing/multicam and automated montage/adaptive music.

## Intended outcome

Author and reuse an effect/template, refine generated animation and reproduce it after reopen. Qualify extension failures and versioning. Treat ecosystem equivalents as independently implemented desktop capabilities, not access to another product’s proprietary assets.

## Code-complete checklist

- [ ] Remove an effect extension and verify the fallback render and restored pin.
- [ ] Author and reuse an effect/template, refine generated animation and reproduce it after reopen.
- [ ] Qualify extension failures and versioning.
- [ ] Treat ecosystem equivalents as independently implemented desktop capabilities, not access to another product’s proprietary assets.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Remove an effect extension and verify the fallback render and restored pin. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-97, CC-99, CC-187, CC-203, CC-204, CC-205, CC-206, CC-207, CC-208, CC-209, CC-210, CC-211

## Source references

- Requirements · CCP-027, CCP-043
- Production · PROD-41
- content-creator-pro-engineering-guide.html#PROD-41
- content-creator-pro-engineering-plan.md · L1089–1097
- FEATURE_GAP_AUDIT.md · L327, 343
- content-creator-pro-production-gaps.md · L479, 481, 483, 485, 487, 489
- Historical evidence · crates/creator-core/src/model.rs::Animation; crates/creator-core/src/model.rs::TextOverlay; src-tauri/src/main.rs; crates/creator-core/src/model.rs::TextOverlay; frontend/app.js::panelMarkup; crates/creator-core/src/export.rs::text_filter
- Full source crosswalk · trace/tickets.json → CC-275


---

# CC-276 · Verify PROD-42 — Qualified 1080p/4K60 exports and destination-specific finishing

CC-276  /  Workflow acceptance  /  Delivery QA  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Baseline (Partial. Target throughput unverified). MP4/MOV/WebM/GIF/MP3/WAV graphs, configurable dimensions/fps, progress and cancellation exist. Small CPU MP4/WAV cases were rendered and inspected.

Gap to close. Full platform codec qualification, named source/1080p/1440p/4K and LinkedIn/YouTube/Shorts/Reels/chat presets, rational rates/VFR conform, explicit upscaling notices, GIF loop controls, estimates and finished-file/folder actions remain incomplete. Sustained 4K60 performance has not been established.

## Intended outcome

Export representative real projects at the promised dimensions/rates on qualified hardware, verify duration/sync/frames/audio and play the result in target players. Correctly apply captions/layouts and report conversion or unsupported output choices.

## Code-complete checklist

- [ ] Verify installed CPU 1080p60 and 4K60 output, subtitles, framing and target-player playback.
- [ ] Export representative real projects at the promised dimensions/rates on qualified hardware, verify duration/sync/frames/audio and play the result in target players.
- [ ] Correctly apply captions/layouts and report conversion or unsupported output choices.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Verify installed CPU 1080p60 and 4K60 output, subtitles, framing and target-player playback. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-05, CC-07, CC-37, CC-39, CC-100, CC-102, CC-113, CC-114, CC-129, CC-130, CC-131, CC-137, CC-140, CC-213, CC-214, CC-215, CC-216, CC-217, CC-218, CC-219, CC-220, CC-221, CC-225, CC-228, CC-229, CC-230, CC-231, CC-232, CC-233, CC-234

## Source references

- Requirements · CCP-028, CCP-B03
- Production · PROD-42
- content-creator-pro-engineering-guide.html#PROD-42
- content-creator-pro-engineering-plan.md · L1099–1107
- PRODUCT_SPEC.md · L27
- FEATURE_GAP_AUDIT.md · L33, 307, 328
- content-creator-pro-production-gaps.md · L490, 492, 494, 496, 498, 500
- Historical evidence · crates/creator-core/src/export.rs::ExportSettings; frontend/app.js::panelMarkup; validation/ffmpeg-integration-tests.log; crates/creator-core/src/export.rs::build_export_command; src-tauri/src/jobs.rs::Jobs; frontend/app.js::panelMarkup
- Full source crosswalk · trace/tickets.json → CC-276


---

# CC-277 · Verify PROD-43 — FCPXML/OTIO editorial interchange

CC-277  /  Workflow acceptance  /  Interchange QA  /  Lesson 11 · Turn professional workflows into small actions

## What this covers

Baseline (Missing). Current project exchange is the app’s own JSON.

Gap to close. Versioned FCPXML/OTIO adapters, a qualified FCPXML 1.15 subset, round-trip tests and loss/bake reports are absent.

## Intended outcome

Exchange a declared supported edit subset, verify source/timing/layout metadata and expose unsupported effects or fonts explicitly. Arbitrary lossless native-project interchange must not be inferred from XML parsing.

## Code-complete checklist

- [ ] Run FCPXML and OTIO through independent consumers, compare the edit and review the loss report.
- [ ] Exchange a declared supported edit subset, verify source/timing/layout metadata and expose unsupported effects or fonts explicitly.
- [ ] Arbitrary lossless native-project interchange must not be inferred from XML parsing.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Run FCPXML and OTIO through independent consumers, compare the edit and review the loss report. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-201, CC-202, CC-203

## Source references

- Requirements · CCP-041
- Production · PROD-43
- Comparison · FCP-20
- content-creator-pro-engineering-guide.html#PROD-43
- content-creator-pro-engineering-plan.md · L1109–1117
- PRODUCT_SPEC.md · L443
- FEATURE_GAP_AUDIT.md · L218, 341
- content-creator-pro-production-gaps.md · L501, 503, 505, 507, 509, 511
- Historical evidence · crates/creator-core/src/model.rs::Project; src-tauri/src/commands.rs::open_project; src-tauri/src/commands.rs::save_project
- Full source crosswalk · trace/tickets.json → CC-277


---

# CC-278 · Verify PROD-44 — Batch variants, mastering and durable/distributed delivery

CC-278  /  Workflow acceptance  /  Delivery systems QA  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Baseline (Missing for the required workflow). In-memory export workers exist and the interface follows one current job.

Gap to close. Persistent multi-output queues, landscape/vertical/social variants, independent destination settings, retry/resume, broader mastering/still/image-sequence outputs and optional trusted distributed rendering are missing.

## Intended outcome

Queue multiple versions, restart or interrupt workers and recover without losing settings or overwriting good output. Verify every result, preserve job provenance and qualify any optional remote worker against the local render contract.

## Code-complete checklist

- [ ] Interrupt a batch of independent aspect variants, recover it and preserve existing outputs.
- [ ] Queue multiple versions, restart or interrupt workers and recover without losing settings or overwriting good output.
- [ ] Verify every result, preserve job provenance and qualify any optional remote worker against the local render contract.
- [ ] Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
- [ ] Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.

## Acceptance and failure test

Exercise the linked implementation tests on the same installed candidate. Interrupt a batch of independent aspect variants, recover it and preserve existing outputs. Repeat after a restart. Omit a required proof and verify that release qualification fails.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-34, CC-54, CC-122, CC-130, CC-135, CC-213, CC-220, CC-221, CC-224, CC-225, CC-226, CC-234

## Source references

- Requirements · CCP-028, CCP-040, CCP-045
- Production · PROD-44
- Comparison · FCP-20
- content-creator-pro-engineering-guide.html#PROD-44
- content-creator-pro-engineering-plan.md · L1119–1127
- FEATURE_GAP_AUDIT.md · L218, 328, 340, 345
- content-creator-pro-production-gaps.md · L512, 514, 516, 518, 520, 522
- Historical evidence · src-tauri/src/jobs.rs::Jobs; frontend/app.js::pollJob; crates/creator-core/src/export.rs::build_export_command; src-tauri/src/jobs.rs::Jobs; frontend/app.js::panelMarkup; crates/creator-core/src/model.rs::AudioRole; crates/creator-core/src/export.rs::build_export_command
- Full source crosswalk · trace/tickets.json → CC-278


---

# CC-279 · Decide readiness against every mapped obligation

CC-279  /  Release decision  /  Release owner  /  Lesson 12 · Qualify delivery and block incomplete releases

## What this covers

Only a reviewed candidate with complete build, workflow and environment evidence can close the entire scope.

## Intended outcome

The release decision names a single revision and reports every unresolved requirement or rejected release condition.

## Code-complete checklist

- [ ] Resolve all original and comparison rows to ticket evidence.
- [ ] Verify nine exact payloads and signed reports for the same build.
- [ ] Review CPU and optional backend qualifications with real devices.
- [ ] Reject lost edits, exposed masks, unavailable platforms and unverified requirements.
- [ ] Distinguish bounded format compatibility from full parity.
- [ ] Archive the decision and protect the previous version.

## Acceptance and failure test

Remove a required Mac proof and a privacy result from a candidate. The review must block release and point to both missing reports. Repeat with the intact evidence set.

## Evidence required to close

Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.

## Prerequisites

CC-02, CC-234, CC-235, CC-236, CC-237, CC-238, CC-239, CC-240, CC-241, CC-242, CC-243, CC-244, CC-245, CC-246, CC-247, CC-248, CC-249, CC-250, CC-251, CC-252, CC-253, CC-254, CC-255, CC-256, CC-257, CC-258, CC-259, CC-260, CC-261, CC-262, CC-263, CC-264, CC-265, CC-266, CC-267, CC-268, CC-269, CC-270, CC-271, CC-272, CC-273, CC-274, CC-275, CC-276, CC-277, CC-278

## Source references

- Requirements · CCP-004, CCP-016, CCP-018, CCP-037, CCP-051, CCP-B07
- Production · PROD-06, PROD-34, PROD-38, PROD-42, PROD-44
- content-creator-pro-engineering-guide.html#l12
- content-creator-pro-engineering-plan.md · L62, 680
- PRODUCT_SPEC.md · L21, 23–24
- FEATURE_GAP_AUDIT.md · L246, 248
- README.md · L24
- content-creator-pro-production-gaps.md · L524, 539, 541
- Full source crosswalk · trace/tickets.json → CC-279
