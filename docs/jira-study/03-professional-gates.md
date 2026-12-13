# Professional workflows, delivery and acceptance study

Study date: 2026-12-12. Read the full text of all **98 ticket files, CC-182 through CC-279**, including their checklists, acceptance/failure scenarios, evidence, dependencies and source references. These tickets contain **556 checklist items**: 35 Engineering tickets, 44 Workflow acceptance tickets, 11 Qualification tickets, seven Integration tickets and one Release decision.

Also examined the structured [workflow definitions](../../JIRA/trace/workflows.json), all 21 [professional comparisons](../../JIRA/trace/professional-comparison.json), all nine [release artifact definitions](../../JIRA/trace/release-artifacts.json), all 140 [requirement mappings](../../JIRA/trace/requirements.csv), and the corresponding [ticket records](../../JIRA/trace/tickets.json). All 44 workflow prerequisite lists and gate mappings agree with the ticket JSON. This checks specification relationships; it does not establish implementation or acceptance.

## How to reason about this part of the project

The product's professional features depend on the same small set of guarantees: stable source identity, exact source-to-sequence timing, explicit edit scope, independent layers and audio roles, one reversible commit, immutable render inputs, and preserved prior good output. A feature can look correct in an isolated preview while breaking those guarantees after a cut, retime, relink, restart or export. Each ticket's negative case is therefore part of the feature contract.

Three categories of information must remain distinct. The original workflow baseline describes the earlier web-shell source; the Rust workspace progress files declare later implementation state; recorded native acceptance establishes what a specific candidate actually did. For example, PROD-35's historical description says there are no libraries, while the current project context records CC-182 as code complete. That is a historical snapshot, not permission to delete the original baseline or assume the full PROD-35 workflow has passed.

The 44 production tickets are separate verification work, not duplicate implementation tasks. Every one requires the same installed candidate, the relevant implementation regressions, at least one failure/cancellation and recovery, a restart, and candidate/environment/observed-result evidence. An absent required proof must keep the gate open. A completed leaf function does not close its workflow automatically.

## Professional feature groups

| Group | Implementation / qualification tickets | Production gate | What must remain true |
| --- | --- | --- | --- |
| Libraries, takes, offline search, spoken-language qualification | CC-182–184, CC-207 | CC-269 / PROD-35; speech also CC-250/251 | A search hit identifies source PTS and every surviving sequence occurrence. Removed ranges stay distinguishable. Audition is nonmutating until an undoable swap. UI language is separate from supported speech languages. |
| Multicam and live angles | CC-185–187, CC-210 | CC-270 / PROD-36 | Account for both offset and drift, dropped spans and confidence. Picture switches never duplicate or replace the chosen master microphone. Live capture retains independent originals. |
| Camera grading and color management | CC-188–189 | CC-271 / PROD-37 | Protect screen-interface colors independently of camera grading. Pin effect order/configuration and verify precision through input, working, display and encoded output stages, including after reopen. |
| Privacy masks, keying, tracking and advanced solves | CC-190–191, CC-193–194, CC-204 | CC-272 / PROD-38 | Cover every contributing layer before blending; protection survives crop, zoom, reverse, retime, transitions and aspect changes. Uncertain tracking requires conservative coverage or a blocked affected delivery. |
| Stabilization, interpolation and blur | CC-195–196 | CC-273 / PROD-39; retiming also CC-258 | Show crop/artifact tradeoffs and bypass. Preserve masks and user framing. Sampling must not cross unrelated shot boundaries or alter event timing on CPU fallback. |
| Camera/RAW, depth, spherical and stereo formats | CC-197–200 | CC-274 / PROD-40 | Qualify container/profile/OS capabilities explicitly. RAW settings participate in proxy identity. Editable depth, spherical orientation and stereo eye order are different contracts. Unsupported metadata cannot be silently flattened. |
| FCPXML and OTIO interchange | CC-201–202, CC-203 | CC-277 / PROD-43 | Version the supported subset. Import into a new validated project, preserve originals, and report element-level losses with Bake/Omit/Cancel. Independent consumer round trips establish compatibility. |
| Motion authoring, extensions, assets and drawing | CC-203–208, CC-210–211 | CC-275 / PROD-41; overlaps CC-259/260/261/263 | Deterministic seeds, versioned dependencies, editable children and authoritative manual corrections survive duration/layout changes. Extension failure preserves project source and a clearly identified last good render. |
| Beginner completion | CC-192, CC-209 | Several gates, especially CC-239/255/264/275 | Observe real first-time users, keyboard-only and reduced-motion workflows. Measure task errors and correct outputs; a polished demo or an engagement claim does not replace usability evidence. |

### Details that can easily be missed

- CC-183 requires offline text search to remain usable without optional visual models. Rebuilding a deleted derived index must resolve the same surviving frames after retime and relink. Source filenames alone do not satisfy this.
- CC-185 aligns mixed-rate cameras against timecode or several waveform windows. A single offset estimate cannot establish long-take drift correction. Low-confidence repeated sounds require visible uncertainty and manual correction.
- CC-188's screen protection and CC-190's privacy protection serve different purposes, but both depend on explicit layer ownership and transform order. A global final-frame color adjustment can tint the protected interface; a late privacy overlay can leak samples that have already blended.
- CC-189 requires checking the precision of every active effect and LUT. A 10-bit encoder cannot recover precision lost in an earlier 8-bit effect. Color tags alone do not prove that the pixels passed through the intended transform.
- CC-194 and CC-204 retain user correction keys across reanalysis. Track confidence is interval/frame-specific; a prior successful solve is not permission to hide uncertainty in a later span. Planar tracking, camera solving and 2D object tracking must not share an unsupported success claim.
- CC-205 is broader than a color-preset manager: it includes editable keys, easing, behaviors, particles, 2D/3D scenes, alpha and versioned dependency packaging. CC-206 adds isolated execution and separately versioned workflow commands; it does not establish compatibility with a particular commercial plug-in.
- CC-207 requires source/author/license/hash/credit lineage, model revision and output digest where relevant. A portable project must identify restricted originals as unresolved external links when redistribution is not permitted. Optional inference failure must not disable ordinary offline asset editing.
- CC-192's 45-second template and example segment boundaries are editable examples. They cannot become duration/effect quotas or populate the default empty viewer automatically.
- CC-203's 21 versioned comparison categories are bounded requirements. Motion, Compressor, Creator Studio and iPad comparisons remain separate. The source's reference-product descriptions do not establish current external product behavior or exhaustive parity.

## Delivery is a revision-bound transaction

[CC-213](../../JIRA/tickets/CC-213.md) makes each destination layout independently editable. It requires honest conversion/size/time/backend estimates and local-file delivery; exporting a YouTube or LinkedIn variant does not authorize publishing it.

[CC-214](../../JIRA/tickets/CC-214.md) establishes the complete CPU H.264/AAC path at supported sizes and rational rates. It explicitly separates offline export throughput from real-time recording performance. [CC-216](../../JIRA/tickets/CC-216.md) and [CC-217](../../JIRA/tickets/CC-217.md) require format-specific preflight: video/audio/pixel/alpha/container compatibility must be checked before writing an output. GIF deliberately has no audio; standalone sound export must not require video rendering.

[CC-218](../../JIRA/tickets/CC-218.md) and [CC-219](../../JIRA/tickets/CC-219.md) keep original transcripts, finished transcripts and timed subtitles distinct. A deleted phrase must disappear from finished text while remaining in the immutable original; unresolved alignment must stay visible. Sidecars belong to the same pinned revision as their picture and sound. Asset credits are required provenance, not permission to add publisher branding to the video.

[CC-220](../../JIRA/tickets/CC-220.md) requires deterministic image-sequence naming/counts and an explicit stem recombination policy. Nonlinear master processing and baked ducking affect whether separately rendered stems can be summed to the master. A channel label does not prove the correct mix was routed there.

[CC-221](../../JIRA/tickets/CC-221.md) is the common publication boundary: pin revision, sources, layout, settings and dependencies; render to unique staging on the destination volume; independently inspect decoded output; atomically replace only on success. Disk loss, cancellation or bad timestamps must leave the previous destination checksum intact.

[CC-224](../../JIRA/tickets/CC-224.md) persists each output as a separate child job with its own provenance, attempt, status and digest. Interrupted indivisible files restart in fresh staging; only verified safe chunks may resume. One child's failure cannot invalidate finished siblings. [CC-225](../../JIRA/tickets/CC-225.md) exercises this with a long 4K project, moved originals, wrong same-name media and disk pressure. Final delivery must not silently substitute a proxy.

[CC-226](../../JIRA/tickets/CC-226.md) adds explicitly authorized remote workers, authenticated transport, dependency/source/engine digests, measured transfer-versus-compute costs, signed result verification and local recovery. Local-only mode must never delegate or transfer assets. Stateful effects stay local until boundary/overlap behavior has been qualified.

### The timing acceptance case is concrete

[CC-215](../../JIRA/tickets/CC-215.md) starts from a **12-second** full-frame 60 fps, 48 kHz source, ripple-deletes `[2,4)` and then applies 2× pitch-preserving retime to edited `[3,5)`. After save/quit/reopen, actual installed-app output must contain nine seconds, 540 frames and 432,000 logical samples per channel, with the declared AAC padding allowance. Flash frames are 30, 225 and 450; the proposed tone-offset tolerance is 20 ms. A shifted tone and incorrect cut must fail. Supplied reference output is not a substitute for rendering through the installed application, and the scenario does not qualify sustained 4K throughput by itself.

## Evidence and release boundaries

[CC-212](../../JIRA/tickets/CC-212.md), [CC-219](../../JIRA/tickets/CC-219.md), [CC-222](../../JIRA/tickets/CC-222.md), [CC-223](../../JIRA/tickets/CC-223.md), [CC-225](../../JIRA/tickets/CC-225.md) and [CC-229](../../JIRA/tickets/CC-229.md) exercise complete journeys. They test cancellation, stale results, user corrections, repeated application, persistence, scope and decoded outputs, not merely whether UI controls exist.

[CC-227](../../JIRA/tickets/CC-227.md) requires authenticated updates and recoverable migration with project copies. [CC-228](../../JIRA/tickets/CC-228.md) defines the common installed/offline suite: a clean normal-user environment, real devices, model-free and consented-model modes, forced CPU exports, independent playback, upgrade and removal retaining projects. Developer FFmpeg installations, mocked UI and a cross-compilation result cannot establish that installed suite.

The original release inventory contains nine independent artifacts:

| Target | Artifacts | Build tickets | Native qualification |
| --- | --- | --- | --- |
| Linux x64 | DEB, RPM, AppImage | CC-13–15 | CC-230 |
| Windows x64 | EXE, MSI | CC-17–18 | CC-231 |
| Apple Silicon | DMG, PKG | CC-20–21 | CC-232 |
| Intel Mac | DMG, PKG | CC-22–23 | CC-233 |

Each needs its own identity/signature, clean-install, offline CPU export, capture/edit/reopen, upgrade and data-preserving removal proofs. The Mac containers additionally require notarization. Hardware/backend claims require the actual target devices; one package or hardware generation cannot stand in for an untested one.

[CC-234](../../JIRA/tickets/CC-234.md) verifies the exact nine-file candidate and independently authenticates its signed evidence bindings. Merely generating a well-shaped manifest is insufficient. [CC-279](../../JIRA/tickets/CC-279.md) has **46 direct prerequisites**: CC-02, CC-234 and all CC-235–278 production gates. It rejects missing proof, lost edits, exposed masks, missing platforms and unsupported claims against one reviewed revision.

The user's current direction defers installer work. These requirements remain cataloged and unresolved where applicable; this learning exercise does not authorize packaging, signing, publishing, a remote Jira update or a release decision.

## Before working on one of these tickets

1. Open the exact `JIRA/tickets/CC-xxx.md` file and its complete `trace/tickets.json` record. Read every checklist item, failure scenario, prerequisite and source citation. Inspect `blocks` too: it identifies consumers whose contract the change may affect.
2. Follow `trace/requirements.csv` and the relevant workflow/comparison record to understand the complete capability. For release work, consult `trace/release-artifacts.json`; for provenance, use the ticket's source-line and archive references. A lead owner is a starting point, not sole ownership of acceptance.
3. Locate the selected Rust workspace's `planning/entrypoints.tsv`, concrete callers and `planning/progress.tsv`. Identify source assumptions that no longer match the historical baseline. Do not copy old statuses over current records.
4. State the observable success and failure behavior at the user boundary. Include save/reopen, undo, source relocation, timing/geometry transforms, missing dependencies and stale/cancelled work where required. Pin the fixture, candidate and environment for any claim.
5. Preserve the baseline for a real performance comparison when relevant. Avoid treating cache lookup, synthetic alignment, backend compute, software redraw and physical input-to-present latency as the same workload.
6. Update implementation status only on evidence, retain downstream workflow and human-UAT distinctions, and use the user's required per-task description/status/performance report.

No application code, original JIRA file, task status or release evidence was changed by this study. No build, runtime test, benchmark or human UAT was performed.

## Complete ticket reading ledger

Every linked file below was read in full. Check counts come from the preserved ticket specification, not completion claims.

| Ticket | Scope | Checklist items |
| --- | --- | ---: |
| [CC-182](../../JIRA/tickets/CC-182.md) | Organize libraries and audition alternate takes | 7 |
| [CC-183](../../JIRA/tickets/CC-183.md) | Find spoken phrases and visible controls offline | 6 |
| [CC-184](../../JIRA/tickets/CC-184.md) | Qualify spoken languages independently of the interface | 6 |
| [CC-185](../../JIRA/tickets/CC-185.md) | Synchronize camera angles using timecode and waveform alignment | 5 |
| [CC-186](../../JIRA/tickets/CC-186.md) | Switch camera angles without changing the master voice | 6 |
| [CC-187](../../JIRA/tickets/CC-187.md) | Add a desktop live multicamera workflow | 6 |
| [CC-188](../../JIRA/tickets/CC-188.md) | Correct webcam lighting and match selected camera shots | 6 |
| [CC-189](../../JIRA/tickets/CC-189.md) | Preserve color intent through high-precision HDR and SDR delivery | 6 |
| [CC-190](../../JIRA/tickets/CC-190.md) | Enforce complete privacy-mask coverage across frames | 6 |
| [CC-191](../../JIRA/tickets/CC-191.md) | Protect a selected region with Hide this | 6 |
| [CC-192](../../JIRA/tickets/CC-192.md) | Validate the editable narrated-demo recipe with first-time creators | 6 |
| [CC-193](../../JIRA/tickets/CC-193.md) | Isolate presenters and key backgrounds with editable edges | 6 |
| [CC-194](../../JIRA/tickets/CC-194.md) | Track subjects, masks and attached graphics through occlusion | 7 |
| [CC-195](../../JIRA/tickets/CC-195.md) | Stabilize shaky recordings and correct rolling shutter | 6 |
| [CC-196](../../JIRA/tickets/CC-196.md) | Qualify optical-flow retiming and motion-aware blur | 6 |
| [CC-197](../../JIRA/tickets/CC-197.md) | Qualify professional camera profiles and RAW decoding | 6 |
| [CC-198](../../JIRA/tickets/CC-198.md) | Qualify depth-aware and Cinematic focus controls | 6 |
| [CC-199](../../JIRA/tickets/CC-199.md) | Implement spherical preview, orientation and 360-degree export | 6 |
| [CC-200](../../JIRA/tickets/CC-200.md) | Preserve paired-eye spatial video through edits | 6 |
| [CC-201](../../JIRA/tickets/CC-201.md) | Implement a documented FCPXML 1.15 exchange adapter | 6 |
| [CC-202](../../JIRA/tickets/CC-202.md) | Implement and validate OpenTimelineIO exchange | 5 |
| [CC-203](../../JIRA/tickets/CC-203.md) | Maintain a versioned professional feature comparison | 6 |
| [CC-204](../../JIRA/tickets/CC-204.md) | Add advanced rotoscoping and surface or camera tracking | 11 |
| [CC-205](../../JIRA/tickets/CC-205.md) | Author reusable motion templates and ordered adjustment layers | 11 |
| [CC-206](../../JIRA/tickets/CC-206.md) | Run versioned effect extensions outside the editor | 7 |
| [CC-207](../../JIRA/tickets/CC-207.md) | Build licensed asset discovery and optional local image tools | 13 |
| [CC-208](../../JIRA/tickets/CC-208.md) | Capture and retime editable live drawing | 5 |
| [CC-209](../../JIRA/tickets/CC-209.md) | Verify professional coverage and beginner completion with real users | 7 |
| [CC-210](../../JIRA/tickets/CC-210.md) | Qualify desktop live-angle capture and timed drawing | 6 |
| [CC-211](../../JIRA/tickets/CC-211.md) | Create reviewable montages and adaptive music edits | 5 |
| [CC-212](../../JIRA/tickets/CC-212.md) | Generate, repair and replace an editable animation | 5 |
| [CC-213](../../JIRA/tickets/CC-213.md) | Create editable destination variants with honest estimates | 5 |
| [CC-214](../../JIRA/tickets/CC-214.md) | Implement CPU-first H.264 and AAC MP4 profiles | 5 |
| [CC-215](../../JIRA/tickets/CC-215.md) | Automate the nine-second edit acceptance scenario | 6 |
| [CC-216](../../JIRA/tickets/CC-216.md) | Qualify MOV and WebM container combinations | 5 |
| [CC-217](../../JIRA/tickets/CC-217.md) | Deliver animated GIF and standalone MP3 and WAV | 5 |
| [CC-218](../../JIRA/tickets/CC-218.md) | Package caption, transcript, chapter and credit sidecars | 5 |
| [CC-219](../../JIRA/tickets/CC-219.md) | Reconcile edited transcripts and subtitles after retiming | 5 |
| [CC-220](../../JIRA/tickets/CC-220.md) | Render declared masters, frame sequences, stills and audio stems | 5 |
| [CC-221](../../JIRA/tickets/CC-221.md) | Validate and atomically publish each destination | 6 |
| [CC-222](../../JIRA/tickets/CC-222.md) | Polish, review, undo and export a narrated take | 5 |
| [CC-223](../../JIRA/tickets/CC-223.md) | Combine a moving headline and snap on a selected slice | 5 |
| [CC-224](../../JIRA/tickets/CC-224.md) | Persist and recover multi-output batches | 6 |
| [CC-225](../../JIRA/tickets/CC-225.md) | Recover a long 4K project and finish a multi-output batch | 5 |
| [CC-226](../../JIRA/tickets/CC-226.md) | Restrict optional rendering to trusted workers | 6 |
| [CC-227](../../JIRA/tickets/CC-227.md) | Authenticate updates and recover interrupted upgrades | 5 |
| [CC-228](../../JIRA/tickets/CC-228.md) | Run the installed offline creator acceptance suite | 7 |
| [CC-229](../../JIRA/tickets/CC-229.md) | Install, record, edit and finish a window demo | 5 |
| [CC-230](../../JIRA/tickets/CC-230.md) | Certify DEB, RPM and AppImage on real Linux desktops | 6 |
| [CC-231](../../JIRA/tickets/CC-231.md) | Certify EXE and MSI on clean Windows x64 | 6 |
| [CC-232](../../JIRA/tickets/CC-232.md) | Certify DMG and PKG on M1 and newer Macs | 6 |
| [CC-233](../../JIRA/tickets/CC-233.md) | Certify Intel DMG and PKG without MLX | 5 |
| [CC-234](../../JIRA/tickets/CC-234.md) | Block promotion unless every artifact and signed proof passes | 7 |
| [CC-235](../../JIRA/tickets/CC-235.md) | Verify PROD-01 — Native Rust interface, gel/water motion and measured responsiveness | 6 |
| [CC-236](../../JIRA/tickets/CC-236.md) | Verify PROD-02 — Common preview/export rendering and audio behavior | 5 |
| [CC-237](../../JIRA/tickets/CC-237.md) | Verify PROD-03 — Proxies, virtualized timelines, bounded caches and incremental media analysis | 6 |
| [CC-238](../../JIRA/tickets/CC-238.md) | Verify PROD-04 — Disk-backed history, durable jobs, relinking and portable projects | 5 |
| [CC-239](../../JIRA/tickets/CC-239.md) | Verify PROD-05 — Complete keyboard editing, accessibility, localization and workspace control | 5 |
| [CC-240](../../JIRA/tickets/CC-240.md) | Verify PROD-06 — Windows/macOS/AppImage releases and clean-machine acceptance | 6 |
| [CC-241](../../JIRA/tickets/CC-241.md) | Verify PROD-07 — Project-owned settings, canonical timing and edit consistency | 5 |
| [CC-242](../../JIRA/tickets/CC-242.md) | Verify PROD-08 — Native whole-screen/window capture on all three platforms | 5 |
| [CC-243](../../JIRA/tickets/CC-243.md) | Verify PROD-09 — Device preflight, independent audio and synchronized source acquisition | 5 |
| [CC-244](../../JIRA/tickets/CC-244.md) | Verify PROD-10 — Countdown, pause/resume, take controls and recording shortcuts | 5 |
| [CC-245](../../JIRA/tickets/CC-245.md) | Verify PROD-11 — Scheduled, overnight and interruption-recoverable recording | 5 |
| [CC-246](../../JIRA/tickets/CC-246.md) | Verify PROD-12 — Optional live webcam PiP with independent editing | 6 |
| [CC-247](../../JIRA/tickets/CC-247.md) | Verify PROD-13 — Pointer telemetry, editable cursor and pulse/ripple effects | 6 |
| [CC-248](../../JIRA/tickets/CC-248.md) | Verify PROD-14 — Manual focus, sidebar zoom and live-video Ken Burns/pan | 5 |
| [CC-249](../../JIRA/tickets/CC-249.md) | Verify PROD-15 — Automatic zoom suggestions and pointer-follow framing | 5 |
| [CC-250](../../JIRA/tickets/CC-250.md) | Verify PROD-16 — Offline speech recognition and model lifecycle | 5 |
| [CC-251](../../JIRA/tickets/CC-251.md) | Verify PROD-17 — Editable captions, eight styles and subtitle delivery | 5 |
| [CC-252](../../JIRA/tickets/CC-252.md) | Verify PROD-18 — Transcript export and editing the video through its transcript | 5 |
| [CC-253](../../JIRA/tickets/CC-253.md) | Verify PROD-19 — Automatic pause and filler-sound removal | 5 |
| [CC-254](../../JIRA/tickets/CC-254.md) | Verify PROD-20 — Voice denoise, hum removal, clarity and level matching | 5 |
| [CC-255](../../JIRA/tickets/CC-255.md) | Verify PROD-21 — Drag-based and precision timeline editing | 5 |
| [CC-256](../../JIRA/tickets/CC-256.md) | Verify PROD-22 — Importing, splicing and layering videos, images and graphics | 5 |
| [CC-257](../../JIRA/tickets/CC-257.md) | Verify PROD-23 — Connected elements, grouped demo steps and nested scenes | 5 |
| [CC-258](../../JIRA/tickets/CC-258.md) | Verify PROD-24 — Advanced speed changes, holds, reverse and transitions | 5 |
| [CC-259](../../JIRA/tickets/CC-259.md) | Verify PROD-25 — Broadcast graphics, annotations, title cards and chapters | 5 |
| [CC-260](../../JIRA/tickets/CC-260.md) | Verify PROD-26 — Direct placement and combined Enter/During/Exit animation | 5 |
| [CC-261](../../JIRA/tickets/CC-261.md) | Verify PROD-27 — Backgrounds, frames, crop and multi-aspect layouts | 5 |
| [CC-262](../../JIRA/tickets/CC-262.md) | Verify PROD-28 — Audio timeline editing, music fit, fades, ducking and stems | 5 |
| [CC-263](../../JIRA/tickets/CC-263.md) | Verify PROD-29 — Licensed sound/music catalog, attention cues and beat/shot analysis | 5 |
| [CC-264](../../JIRA/tickets/CC-264.md) | Verify PROD-30 — One-click polish and range-scoped automation | 5 |
| [CC-265](../../JIRA/tickets/CC-265.md) | Verify PROD-31 — Full Manim authoring and managed rendering runtimes | 5 |
| [CC-266](../../JIRA/tickets/CC-266.md) | Verify PROD-32 — OpenAI API, Ollama/Qwen and vLLM connections | 6 |
| [CC-267](../../JIRA/tickets/CC-267.md) | Verify PROD-33 — Manim tools, generation/repair loop and safe timeline insertion | 6 |
| [CC-268](../../JIRA/tickets/CC-268.md) | Verify PROD-34 — Complete CPU operation and optional NVIDIA/Apple/MLX acceleration | 5 |
| [CC-269](../../JIRA/tickets/CC-269.md) | Verify PROD-35 — Media organization, alternative takes and content search | 5 |
| [CC-270](../../JIRA/tickets/CC-270.md) | Verify PROD-36 — Multicam synchronization and angle switching | 4 |
| [CC-271](../../JIRA/tickets/CC-271.md) | Verify PROD-37 — Color correction, matching and end-to-end HDR | 5 |
| [CC-272](../../JIRA/tickets/CC-272.md) | Verify PROD-38 — Privacy masks, keying, background removal and object tracking | 5 |
| [CC-273](../../JIRA/tickets/CC-273.md) | Verify PROD-39 — Stabilization, rolling-shutter repair and motion blur | 4 |
| [CC-274](../../JIRA/tickets/CC-274.md) | Verify PROD-40 — Professional camera/RAW, depth/Cinematic, 360 and spatial media | 6 |
| [CC-275](../../JIRA/tickets/CC-275.md) | Verify PROD-41 — Advanced motion authoring, effect extensions and ecosystem equivalents | 6 |
| [CC-276](../../JIRA/tickets/CC-276.md) | Verify PROD-42 — Qualified 1080p/4K60 exports and destination-specific finishing | 5 |
| [CC-277](../../JIRA/tickets/CC-277.md) | Verify PROD-43 — FCPXML/OTIO editorial interchange | 5 |
| [CC-278](../../JIRA/tickets/CC-278.md) | Verify PROD-44 — Batch variants, mastering and durable/distributed delivery | 5 |
| [CC-279](../../JIRA/tickets/CC-279.md) | Decide readiness against every mapped obligation | 6 |
