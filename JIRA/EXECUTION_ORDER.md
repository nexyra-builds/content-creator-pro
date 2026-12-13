# Integrated JIRA execution order

Generated from the original ticket manifest plus authorized subtickets and additive dependency edges.

**293 tickets = 279 original + 14 additive.** All prerequisites precede their dependents. Original ticket numbers and requirements are preserved.

Subtickets follow their anchor in numeric ordinal order. Sequence positions are navigation only, never replacement ticket IDs. Installer tasks retain their historical position but remain deferred under the current execution directive.

See [the additive scope guide](ACCELERATOR_SUBTASKS.md) for research, import instructions and scope. Current implementation status is in [the live register](../prod/TASK_COMPLETION_LIST.md).

| Position | Ticket | Scope | Prerequisites |
| ---: | --- | --- | --- |
| 1 | [CC-01](tickets/CC-01.md) | Freeze and reproduce the 0.1.0 development baseline | — |
| 2 | [CC-02](tickets/CC-02.md) | Bind release decisions to the requirements register | CC-01 |
| 3 | [CC-03](tickets/CC-03.md) | Keep the engineering acceptance guide usable and auditable | CC-02 |
| 4 | [CC-04](tickets/CC-04.md) | Define typed Rust commands and supervision across workers | CC-02 |
| 5 | [CC-05](tickets/CC-05.md) | Reproduce the HD and UHD timing fixtures | CC-01 |
| 6 | [CC-06](tickets/CC-06.md) | Enforce free local operation without artificial quotas | CC-01, CC-02 |
| 7 | [CC-07](tickets/CC-07.md) | Keep publisher branding out of every export | CC-01, CC-02 |
| 8 | [CC-08](tickets/CC-08.md) | Create native desktop and worker entry points | CC-01, CC-04 |
| 9 | [CC-09](tickets/CC-09.md) | Build each supported Rust target on a native runner | CC-01 |
| 10 | [CC-10](tickets/CC-10.md) | Audit distributable media runtimes and publish corresponding source | CC-01 |
| 11 | [CC-11](tickets/CC-11.md) | Stage a self-contained native payload for each target | CC-08, CC-09, CC-10 |
| 12 | [CC-12](tickets/CC-12.md) | Prepare a relocatable Linux runtime and launcher | CC-11 |
| 13 | [CC-13](tickets/CC-13.md) | Produce the Ubuntu and Debian amd64 DEB | CC-12 |
| 14 | [CC-14](tickets/CC-14.md) | Produce the signed Fedora x86-64 RPM | CC-12 |
| 15 | [CC-15](tickets/CC-15.md) | Produce the portable x86-64 AppImage | CC-12 |
| 16 | [CC-16](tickets/CC-16.md) | Sign and verify publisher-owned Windows binaries | CC-11 |
| 17 | [CC-17](tickets/CC-17.md) | Build a signed per-user NSIS setup EXE | CC-16 |
| 18 | [CC-18](tickets/CC-18.md) | Build a signed managed MSI with repair and rollback | CC-16 |
| 19 | [CC-19](tickets/CC-19.md) | Stage and sign native Mac app bundles inside out | CC-11 |
| 20 | [CC-20](tickets/CC-20.md) | Build the arm64 drag-install DMG | CC-19 |
| 21 | [CC-21](tickets/CC-21.md) | Build the arm64 managed PKG | CC-19 |
| 22 | [CC-22](tickets/CC-22.md) | Build the Intel drag-install DMG | CC-19 |
| 23 | [CC-23](tickets/CC-23.md) | Build the Intel managed PKG | CC-19 |
| 24 | [CC-24](tickets/CC-24.md) | Notarize and staple all four Mac containers | CC-20, CC-21, CC-22, CC-23 |
| 25 | [CC-25](tickets/CC-25.md) | Install the first native shell on all targets | CC-11, CC-12 |
| 26 | [CC-26](tickets/CC-26.md) | Represent source, sequence and sample clocks exactly | CC-01 |
| 27 | [CC-27](tickets/CC-27.md) | Identify media separately from timeline occurrences | CC-26 |
| 28 | [CC-28](tickets/CC-28.md) | Map source events through constant and variable retiming | CC-27 |
| 29 | [CC-29](tickets/CC-29.md) | Connect timeline elements and nested scenes to their anchors | CC-27, CC-28 |
| 30 | [CC-30](tickets/CC-30.md) | Define a project-owned v2 document | CC-04, CC-29 |
| 31 | [CC-31](tickets/CC-31.md) | Migrate v1 projects without altering the originals | CC-30 |
| 32 | [CC-32](tickets/CC-32.md) | Create a transactional local project and snapshot store | CC-30 |
| 33 | [CC-33](tickets/CC-33.md) | Commit edits through one reversible Rust command path | CC-32 |
| 34 | [CC-34](tickets/CC-34.md) | Persist worker jobs and recover expired leases | CC-32, CC-33 |
| 35 | [CC-35](tickets/CC-35.md) | Relink missing originals by verified identity | CC-30, CC-33 |
| 36 | [CC-36](tickets/CC-36.md) | Create and reopen portable project bundles | CC-32, CC-35 |
| 37 | [CC-37](tickets/CC-37.md) | Qualify one CPU-capable composition engine | CC-26, CC-28 |
| 38 | [CC-38](tickets/CC-38.md) | Define the typed Rust render-worker boundary | CC-04, CC-30, CC-37 |
| 39 | [CC-39](tickets/CC-39.md) | Compile an immutable scene plan for preview and export | CC-38 |
| 40 | [CC-40](tickets/CC-40.md) | Synchronize transport, bounded playback and scrubbing | CC-39 |
| 41 | [CC-41](tickets/CC-41.md) | Build one role-aware mixer and stem contract | CC-38, CC-39 |
| 42 | [CC-42](tickets/CC-42.md) | Compare preview and export before and after encoding | CC-39, CC-40, CC-41 |
| 43 | [CC-43](tickets/CC-43.md) | Generate time-indexed proxies and optimized media | CC-34, CC-39 |
| 44 | [CC-44](tickets/CC-44.md) | Virtualize visible lanes, thumbnails and waveform tiles | CC-33, CC-38 |
| 45 | [CC-45](tickets/CC-45.md) | Budget workers, frame pools and cache bytes without quotas | CC-34, CC-38, CC-41 |
| 46 | [CC-46](tickets/CC-46.md) | Measure long-project behavior and offline cache recovery | CC-40, CC-43, CC-44, CC-45 |
| 47 | [CC-47](tickets/CC-47.md) | Qualify the native Rust UI on every platform | CC-08 |
| 48 | [CC-48](tickets/CC-48.md) | Implement the Nexyra visual tokens and type system | CC-47 |
| 49 | [CC-49](tickets/CC-49.md) | Build the reference workspace and adaptive layouts | CC-48 |
| 50 | [CC-50](tickets/CC-50.md) | Restore the brand-only viewer and safe New Video flow | CC-33, CC-49 |
| 51 | [CC-51](tickets/CC-51.md) | Wire header, rail and searchable two-column assets | CC-49, CC-50 |
| 52 | [CC-52](tickets/CC-52.md) | Connect playback transport and inspection-only navigation | CC-40, CC-49 |
| 53 | [CC-53](tickets/CC-53.md) | Implement the timeline chooser and nested inspector | CC-51, CC-52 |
| 54 | [CC-54](tickets/CC-54.md) | Surface asynchronous jobs and recoverable UI errors | CC-34, CC-49 |
| 55 | [CC-55](tickets/CC-55.md) | Centralize commands and editable keyboard shortcuts | CC-53 |
| 56 | [CC-56](tickets/CC-56.md) | Expose semantic navigation and assistive editing | CC-49, CC-54, CC-55 |
| 57 | [CC-57](tickets/CC-57.md) | Externalize and qualify multilingual UI catalogs | CC-48, CC-55 |
| 58 | [CC-58](tickets/CC-58.md) | Implement interruptible liquid transitions in Rust | CC-48, CC-49 |
| 59 | [CC-59](tickets/CC-59.md) | Measure native frame pacing and editing latency | CC-44, CC-52, CC-54, CC-58 |
| 60 | [CC-60](tickets/CC-60.md) | Create deterministic upright visual regression checks | CC-49, CC-50, CC-51, CC-53, CC-58 |
| 61 | [CC-61](tickets/CC-61.md) | Teach first-time users one reversible edit | CC-04, CC-50, CC-53, CC-56, CC-58 |
| 62 | [CC-62](tickets/CC-62.md) | Support searchable commands and workspace layouts | CC-04, CC-55 |
| 63 | [CC-63](tickets/CC-63.md) | Create the native recorder state machine | CC-04, CC-26 |
| 64 | [CC-64](tickets/CC-64.md) | Preflight the selected sources and recording destination | CC-63 |
| 65 | [CC-65](tickets/CC-65.md) | Persist independent stream packets and geometry events | CC-27, CC-63 |
| 66 | [CC-66](tickets/CC-66.md) | Synchronize device clocks through pauses and reconnects | CC-26, CC-65 |
| 67 | [CC-67](tickets/CC-67.md) | Implement native Wayland portal and PipeWire video | CC-63, CC-65, CC-66 |
| 68 | [CC-68](tickets/CC-68.md) | Implement X11 screen and window recording | CC-63, CC-65, CC-66 |
| 69 | [CC-69](tickets/CC-69.md) | Capture Linux microphone, monitor audio and optional camera independently | CC-64, CC-66 |
| 70 | [CC-70](tickets/CC-70.md) | Capture desktop windows through Windows.Graphics.Capture | CC-63, CC-65, CC-66 |
| 71 | [CC-71](tickets/CC-71.md) | Separate WASAPI recording and Media Foundation camera sources | CC-64, CC-66 |
| 72 | [CC-72](tickets/CC-72.md) | Implement ScreenCaptureKit content filters and system sound | CC-63, CC-65, CC-66 |
| 73 | [CC-73](tickets/CC-73.md) | Synchronize AVFoundation camera and microphone samples | CC-64, CC-66 |
| 74 | [CC-74](tickets/CC-74.md) | Record consent-scoped pointer metadata and fallback capabilities | CC-67, CC-68, CC-70, CC-72 |
| 75 | [CC-75](tickets/CC-75.md) | Implement countdown, pause and compact recording controls | CC-63, CC-66, CC-74 |
| 76 | [CC-76](tickets/CC-76.md) | Run local scheduled and overnight recordings with explicit consent | CC-34, CC-64, CC-75 |
| 77 | [CC-77](tickets/CC-77.md) | Journal independently recoverable recording fragments | CC-32, CC-65, CC-66 |
| 78 | [CC-78](tickets/CC-78.md) | Record live picture-in-picture while retaining independent originals | CC-39, CC-41, CC-64, CC-66, CC-69, CC-71, CC-73, CC-77 |
| 79 | [CC-79](tickets/CC-79.md) | Keep presenter notes and capture warnings out of the take | CC-04, CC-64 |
| 80 | [CC-80](tickets/CC-80.md) | Run real-device capture, drift and recovery acceptance | CC-67, CC-68, CC-70, CC-72, CC-74, CC-75, CC-76, CC-77, CC-78, CC-79 |
| 81 | [CC-81](tickets/CC-81.md) | Unify selection, snapping and drag interpretation | CC-28, CC-33, CC-53, CC-55 |
| 82 | [CC-82](tickets/CC-82.md) | Implement precise trims and magnetic assembly | CC-29, CC-81 |
| 83 | [CC-83](tickets/CC-83.md) | Implement roll, slip, slide and split-audio edits | CC-82 |
| 84 | [CC-84](tickets/CC-84.md) | Import video, audio, images and safe graphics | CC-27, CC-35, CC-51 |
| 85 | [CC-85](tickets/CC-85.md) | Distinguish insert, replacement and picture-over-voice | CC-82, CC-84 |
| 86 | [CC-86](tickets/CC-86.md) | Expose connected groups and nested demo steps | CC-82, CC-85 |
| 87 | [CC-87](tickets/CC-87.md) | Add pitch-preserving speed presets and editable waiting segments | CC-41, CC-82 |
| 88 | [CC-88](tickets/CC-88.md) | Map ramps, freezes, reverse and replay | CC-87 |
| 89 | [CC-89](tickets/CC-89.md) | Make cut transitions and jump-cut smoothing reviewable | CC-82, CC-88 |
| 90 | [CC-90](tickets/CC-90.md) | Reconstruct editable pointer movement in source space | CC-74, CC-81, CC-84 |
| 91 | [CC-91](tickets/CC-91.md) | Pulse the actual arrow around its pointing hotspot | CC-90 |
| 92 | [CC-92](tickets/CC-92.md) | Build Focus here for a selected sidebar | CC-52, CC-81 |
| 93 | [CC-93](tickets/CC-93.md) | Add live Ken Burns pan and pointer-follow modes | CC-90, CC-92 |
| 94 | [CC-94](tickets/CC-94.md) | Suggest useful zooms and resolve a single camera path | CC-92, CC-93 |
| 95 | [CC-95](tickets/CC-95.md) | Enable direct drag, selection and resize for all overlays | CC-39, CC-81, CC-84 |
| 96 | [CC-96](tickets/CC-96.md) | Edit placement, layer order and attachment space | CC-92, CC-95 |
| 97 | [CC-97](tickets/CC-97.md) | Provide independent Enter, During and Exit animation | CC-96 |
| 98 | [CC-98](tickets/CC-98.md) | Fit animation handles to the visible interval | CC-82, CC-97 |
| 99 | [CC-99](tickets/CC-99.md) | Ship editable broadcast groups and callout templates | CC-96, CC-97 |
| 100 | [CC-100](tickets/CC-100.md) | Create title cards, endings and exportable chapters | CC-86, CC-99 |
| 101 | [CC-101](tickets/CC-101.md) | Support every background and frame control | CC-84, CC-96 |
| 102 | [CC-102](tickets/CC-102.md) | Preserve independent aspect-ratio variants | CC-101 |
| 103 | [CC-103](tickets/CC-103.md) | Edit the independent live webcam layout after recording | CC-78, CC-95, CC-102 |
| 104 | [CC-104](tickets/CC-104.md) | Layer multiple imported video insets with explicit sound | CC-85, CC-103 |
| 105 | [CC-105](tickets/CC-105.md) | Resolve conflicts among focus, captions, graphics and PiP | CC-92, CC-99, CC-102, CC-103 |
| 106 | [CC-106](tickets/CC-106.md) | Manage verified local speech model packs | CC-34, CC-54 |
| 107 | [CC-107](tickets/CC-107.md) | Transcribe selected narration with whisper.cpp on CPU | CC-106 |
| 108 | [CC-108](tickets/CC-108.md) | Align words across chunk boundaries and retain uncertainty | CC-107 |
| 109 | [CC-109](tickets/CC-109.md) | Edit caption wording and repair untimed legacy cues | CC-108 |
| 110 | [CC-110](tickets/CC-110.md) | Cut and restore video through transcript selections | CC-82, CC-108, CC-109 |
| 111 | [CC-111](tickets/CC-111.md) | Export original and finished transcripts without rendering video | CC-28, CC-109, CC-110 |
| 112 | [CC-112](tickets/CC-112.md) | Provide eight editable offline caption styles | CC-105, CC-109 |
| 113 | [CC-113](tickets/CC-113.md) | Import and deliver timed SRT and WebVTT tracks | CC-109, CC-110, CC-112 |
| 114 | [CC-114](tickets/CC-114.md) | Qualify iTT and CEA-608 separately by output profile | CC-113 |
| 115 | [CC-115](tickets/CC-115.md) | Detect pauses and acoustic hesitations independently of text | CC-41, CC-108 |
| 116 | [CC-116](tickets/CC-116.md) | Calibrate conservative cleanup for meaning and screen action | CC-115 |
| 117 | [CC-117](tickets/CC-117.md) | Preview and commit synchronized cleanup cuts | CC-110, CC-116 |
| 118 | [CC-118](tickets/CC-118.md) | Clean and level narration with reversible processing | CC-52 |
| 119 | [CC-119](tickets/CC-119.md) | Arrange music and effects using editable waveform lanes | CC-41, CC-82 |
| 120 | [CC-120](tickets/CC-120.md) | Build beat and shot suggestions with dialogue protection | CC-82, CC-108, CC-119 |
| 121 | [CC-121](tickets/CC-121.md) | Fit music to scope and duck only beneath chosen speech | CC-118, CC-119, CC-120 |
| 122 | [CC-122](tickets/CC-122.md) | Route subroles and export recoverable channel stems | CC-119, CC-121 |
| 123 | [CC-123](tickets/CC-123.md) | Curate licensed sound cues and music moods with credits | CC-119 |
| 124 | [CC-124](tickets/CC-124.md) | Build stable recipe identities and immutable analysis inputs | CC-34, CC-81, CC-86 |
| 125 | [CC-125](tickets/CC-125.md) | Commit reviewed automation as one reversible transaction | CC-54, CC-124 |
| 126 | [CC-126](tickets/CC-126.md) | Orchestrate Polish my recording from narration to focus | CC-94, CC-105, CC-112, CC-117, CC-118, CC-121, CC-125 |
| 127 | [CC-127](tickets/CC-127.md) | Add impact to a single event with coordinated sound and motion | CC-91, CC-94, CC-98, CC-123, CC-125 |
| 128 | [CC-128](tickets/CC-128.md) | Apply Add music to an explicit selection | CC-121, CC-123, CC-125 |
| 129 | [CC-129](tickets/CC-129.md) | Create a reviewable short without altering the original | CC-29, CC-102, CC-105, CC-110, CC-125 |
| 130 | [CC-130](tickets/CC-130.md) | Finish approved layouts for LinkedIn and YouTube | CC-102, CC-105, CC-111, CC-113, CC-125 |
| 131 | [CC-131](tickets/CC-131.md) | Guarantee a complete forced CPU path | CC-08, CC-37, CC-41 |
| 132 | [CC-132](tickets/CC-132.md) | Replace one-frame checks with per-profile probes | CC-131 |
| 133 | [CC-133](tickets/CC-133.md) | Route each processing stage independently | CC-132 |
| 134 | [CC-134](tickets/CC-134.md) | Protect live capture and playback from accelerator contention | CC-133 |
| 135 | [CC-135](tickets/CC-135.md) | Recover a failed accelerator without damaging output | CC-133, CC-134 |
| 136 | [CC-135-sub-1](tickets/CC-135-sub-1.md) | Extend device inventory and Performance overrides to operation-specific NVIDIA, AMD and Apple routes | CC-49, CC-55, CC-131, CC-132, CC-133, CC-134, CC-135 |
| 137 | [CC-135-sub-2](tickets/CC-135-sub-2.md) | Apply shared-memory budgets, qualification caching and bounded recovery across accelerator routes | CC-45, CC-131, CC-132, CC-133, CC-134, CC-135, CC-135-sub-1 |
| 138 | [CC-136](tickets/CC-136.md) | Qualify NVDEC and hardware frame transfers | CC-38, CC-132, CC-133, CC-135 |
| 139 | [CC-136-sub-1](tickets/CC-136-sub-1.md) | Qualify AMD decode profiles and hardware transfers independently of ROCm compute | CC-38, CC-132, CC-133, CC-135, CC-135-sub-1, CC-135-sub-2, CC-136 |
| 140 | [CC-137](tickets/CC-137.md) | Qualify NVENC independently at 1080p60 and 4K60 | CC-132, CC-133, CC-135 |
| 141 | [CC-137-sub-1](tickets/CC-137-sub-1.md) | Qualify AMD H.264 encoder sessions and CPU-input interoperability | CC-132, CC-133, CC-135, CC-135-sub-1, CC-135-sub-2, CC-137 |
| 142 | [CC-138](tickets/CC-138.md) | Qualify accelerated drawing and composition separately | CC-47, CC-131, CC-133, CC-135 |
| 143 | [CC-138-sub-1](tickets/CC-138-sub-1.md) | Implement cross-vendor GPU composition with equivalent CPU effects | CC-38, CC-39, CC-42, CC-47, CC-131, CC-133, CC-134, CC-135, CC-135-sub-1, CC-135-sub-2, CC-138 |
| 144 | [CC-139](tickets/CC-139.md) | Probe CUDA speech and analysis on Linux and Windows | CC-107, CC-133, CC-134, CC-135 |
| 145 | [CC-139-sub-1](tickets/CC-139-sub-1.md) | Integrate qualified AMD HIP speech on Windows and Linux | CC-106, CC-107, CC-108, CC-132, CC-133, CC-134, CC-135, CC-135-sub-1, CC-135-sub-2, CC-139 |
| 146 | [CC-139-sub-2](tickets/CC-139-sub-2.md) | Add separately qualified Vulkan speech for supported Windows and Linux devices | CC-106, CC-107, CC-108, CC-132, CC-133, CC-134, CC-135, CC-135-sub-1, CC-135-sub-2, CC-139 |
| 147 | [CC-140](tickets/CC-140.md) | Verify VideoToolbox hardware decode and encode | CC-132, CC-133, CC-135 |
| 148 | [CC-140-sub-1](tickets/CC-140-sub-1.md) | Connect qualified decode routes to playback and bounded hardware surfaces | CC-38, CC-39, CC-40, CC-52, CC-133, CC-134, CC-135, CC-135-sub-1, CC-135-sub-2, CC-136, CC-136-sub-1, CC-138, CC-138-sub-1, CC-140 |
| 149 | [CC-141](tickets/CC-141.md) | Integrate local Metal transcription independently of MLX | CC-107, CC-133, CC-134, CC-135 |
| 150 | [CC-142](tickets/CC-142.md) | Create the Rust reference detector for shot suggestions | CC-120, CC-131 |
| 151 | [CC-142-sub-1](tickets/CC-142-sub-1.md) | Add AMD HIP and rocBLAS parity for the existing scene-scoring worker | CC-132, CC-133, CC-135, CC-135-sub-1, CC-135-sub-2, CC-139, CC-142 |
| 152 | [CC-143](tickets/CC-143.md) | Isolate an optional signed arm64 MLX worker | CC-19, CC-131, CC-132 |
| 153 | [CC-144](tickets/CC-144.md) | Compute MLX scene scores and compare them to Rust | CC-135, CC-142, CC-143 |
| 154 | [CC-145](tickets/CC-145.md) | Offer offline MLX Whisper using verified local models | CC-107, CC-135, CC-143 |
| 155 | [CC-145-sub-1](tickets/CC-145-sub-1.md) | Qualify independent Apple speech routes from M1 through current Apple silicon | CC-106, CC-107, CC-108, CC-132, CC-133, CC-134, CC-135, CC-135-sub-1, CC-135-sub-2, CC-141, CC-143, CC-145 |
| 156 | [CC-145-sub-2](tickets/CC-145-sub-2.md) | Offload bounded offline audio analysis while preserving CPU playback and cleanup | CC-41, CC-44, CC-52, CC-118, CC-119, CC-132, CC-133, CC-134, CC-135, CC-135-sub-1, CC-135-sub-2, CC-138, CC-143, CC-145, CC-145-sub-1 |
| 157 | [CC-146](tickets/CC-146.md) | Persist versioned animation source and complete replay metadata | CC-04, CC-30 |
| 158 | [CC-147](tickets/CC-147.md) | Build animation authoring in the existing Graphics panel | CC-53, CC-146 |
| 159 | [CC-148](tickets/CC-148.md) | Install and roll back pinned scene runtime packs | CC-34, CC-146 |
| 160 | [CC-149](tickets/CC-149.md) | Confine arbitrary Python execution on Linux | CC-148 |
| 161 | [CC-150](tickets/CC-150.md) | Confine authored scenes in a Windows worker | CC-148 |
| 162 | [CC-151](tickets/CC-151.md) | Confine authored scenes in a signed macOS helper | CC-148 |
| 163 | [CC-152](tickets/CC-152.md) | Implement the pinned 3b1b ManimGL adapter | CC-148, CC-149, CC-150, CC-151 |
| 164 | [CC-153](tickets/CC-153.md) | Qualify the independent Manim Community adapter | CC-148, CC-149, CC-150, CC-151 |
| 165 | [CC-154](tickets/CC-154.md) | Implement the provider-neutral Manim dispatch boundary | CC-146 |
| 166 | [CC-155](tickets/CC-155.md) | Verify rendered scene artifacts before timeline use | CC-39, CC-146, CC-152, CC-153 |
| 167 | [CC-156](tickets/CC-156.md) | Fit generated clips to the requested edit scope | CC-85, CC-95, CC-154, CC-155 |
| 168 | [CC-157](tickets/CC-157.md) | Implement connection profiles and explicit context sharing | CC-154, CC-155 |
| 169 | [CC-158](tickets/CC-158.md) | Connect the OpenAI API to the local animation broker | CC-157 |
| 170 | [CC-159](tickets/CC-159.md) | Connect Ollama and an installed Qwen model | CC-157 |
| 171 | [CC-160](tickets/CC-160.md) | Connect a self-hosted vLLM endpoint | CC-157 |
| 172 | [CC-161](tickets/CC-161.md) | Define the optional local MCP adapter boundary | CC-154 |
| 173 | [CC-162](tickets/CC-162.md) | manim_get_runtime — Inspect Manim runtimes | CC-148, CC-154 |
| 174 | [CC-163](tickets/CC-163.md) | manim_search_reference — Search or read pinned reference material | CC-154, CC-162 |
| 175 | [CC-164](tickets/CC-164.md) | manim_read_selection — Read authorized editor context | CC-146, CC-154 |
| 176 | [CC-165](tickets/CC-165.md) | manim_inspect_project — Inspect an animation project | CC-146, CC-154 |
| 177 | [CC-166](tickets/CC-166.md) | manim_read_files — Read authorized project files | CC-154, CC-165 |
| 178 | [CC-167](tickets/CC-167.md) | manim_create_project — Create an authored Manim project | CC-146, CC-154, CC-162 |
| 179 | [CC-168](tickets/CC-168.md) | manim_apply_files — Atomically edit project files | CC-154, CC-166, CC-167 |
| 180 | [CC-169](tickets/CC-169.md) | manim_list_scenes — Discover scene candidates without execution | CC-154, CC-165 |
| 181 | [CC-170](tickets/CC-170.md) | manim_discover_scenes — Discover dynamic scenes in an isolated worker | CC-149, CC-150, CC-151, CC-154, CC-169 |
| 182 | [CC-171](tickets/CC-171.md) | manim_validate_scene — Validate syntax or run isolated validation | CC-149, CC-150, CC-151, CC-154, CC-169 |
| 183 | [CC-172](tickets/CC-172.md) | manim_render — Render a scene with an explicit delivery contract | CC-154, CC-155, CC-171 |
| 184 | [CC-173](tickets/CC-173.md) | manim_job_status — Read validation/render job status | CC-154, CC-172 |
| 185 | [CC-174](tickets/CC-174.md) | manim_cancel_job — Cancel an isolated job | CC-154, CC-173 |
| 186 | [CC-175](tickets/CC-175.md) | manim_preview_frames — Return actual rendered preview frames | CC-154, CC-157, CC-173 |
| 187 | [CC-176](tickets/CC-176.md) | manim_propose_dependencies — Propose app-managed dependency changes | CC-148, CC-154, CC-165 |
| 188 | [CC-177](tickets/CC-177.md) | manim_expose_controls — Expose optional editable scene parameters | CC-154, CC-168, CC-171 |
| 189 | [CC-178](tickets/CC-178.md) | manim_insert_timeline — Insert a verified animation into the timeline | CC-154, CC-156, CC-173 |
| 190 | [CC-179](tickets/CC-179.md) | manim_update_timeline — Update an existing animation clip | CC-154, CC-178 |
| 191 | [CC-180](tickets/CC-180.md) | manim_restore_revision — Restore project source as a new revision | CC-154, CC-168 |
| 192 | [CC-181](tickets/CC-181.md) | Close the draft, repair and verified insertion loop | CC-147, CC-156, CC-158, CC-159, CC-160, CC-162, CC-163, CC-164, CC-165, CC-166, CC-167, CC-168, CC-169, CC-170, CC-171, CC-172, CC-173, CC-174, CC-175, CC-176, CC-177, CC-178, CC-179, CC-180 |
| 193 | [CC-182](tickets/CC-182.md) | Organize libraries and audition alternate takes | CC-33, CC-35 |
| 194 | [CC-183](tickets/CC-183.md) | Find spoken phrases and visible controls offline | CC-28, CC-34, CC-108, CC-182 |
| 195 | [CC-184](tickets/CC-184.md) | Qualify spoken languages independently of the interface | CC-02, CC-107, CC-112, CC-183 |
| 196 | [CC-185](tickets/CC-185.md) | Synchronize camera angles using timecode and waveform alignment | CC-28, CC-29, CC-66 |
| 197 | [CC-186](tickets/CC-186.md) | Switch camera angles without changing the master voice | CC-41, CC-185 |
| 198 | [CC-187](tickets/CC-187.md) | Add a desktop live multicamera workflow | CC-78, CC-185, CC-186 |
| 199 | [CC-188](tickets/CC-188.md) | Correct webcam lighting and match selected camera shots | CC-39, CC-103 |
| 200 | [CC-189](tickets/CC-189.md) | Preserve color intent through high-precision HDR and SDR delivery | CC-39, CC-42, CC-188 |
| 201 | [CC-190](tickets/CC-190.md) | Enforce complete privacy-mask coverage across frames | CC-29, CC-39, CC-42, CC-96 |
| 202 | [CC-191](tickets/CC-191.md) | Protect a selected region with Hide this | CC-89, CC-96, CC-125, CC-190 |
| 203 | [CC-192](tickets/CC-192.md) | Validate the editable narrated-demo recipe with first-time creators | CC-61, CC-100, CC-103, CC-126, CC-127, CC-128, CC-129, CC-130, CC-191 |
| 204 | [CC-193](tickets/CC-193.md) | Isolate presenters and key backgrounds with editable edges | CC-39, CC-190 |
| 205 | [CC-194](tickets/CC-194.md) | Track subjects, masks and attached graphics through occlusion | CC-34, CC-190, CC-193 |
| 206 | [CC-195](tickets/CC-195.md) | Stabilize shaky recordings and correct rolling shutter | CC-39, CC-194 |
| 207 | [CC-196](tickets/CC-196.md) | Qualify optical-flow retiming and motion-aware blur | CC-28, CC-39, CC-42 |
| 208 | [CC-197](tickets/CC-197.md) | Qualify professional camera profiles and RAW decoding | CC-43, CC-189 |
| 209 | [CC-198](tickets/CC-198.md) | Qualify depth-aware and Cinematic focus controls | CC-197 |
| 210 | [CC-199](tickets/CC-199.md) | Implement spherical preview, orientation and 360-degree export | CC-197 |
| 211 | [CC-200](tickets/CC-200.md) | Preserve paired-eye spatial video through edits | CC-197 |
| 212 | [CC-201](tickets/CC-201.md) | Implement a documented FCPXML 1.15 exchange adapter | CC-28, CC-30, CC-36, CC-39 |
| 213 | [CC-202](tickets/CC-202.md) | Implement and validate OpenTimelineIO exchange | CC-28, CC-30, CC-36, CC-39 |
| 214 | [CC-203](tickets/CC-203.md) | Maintain a versioned professional feature comparison | CC-02 |
| 215 | [CC-204](tickets/CC-204.md) | Add advanced rotoscoping and surface or camera tracking | CC-194, CC-203 |
| 216 | [CC-205](tickets/CC-205.md) | Author reusable motion templates and ordered adjustment layers | CC-29, CC-39, CC-97, CC-203 |
| 217 | [CC-206](tickets/CC-206.md) | Run versioned effect extensions outside the editor | CC-34, CC-38, CC-205 |
| 218 | [CC-207](tickets/CC-207.md) | Build licensed asset discovery and optional local image tools | CC-36, CC-182, CC-203, CC-205 |
| 219 | [CC-208](tickets/CC-208.md) | Capture and retime editable live drawing | CC-29, CC-41, CC-78, CC-96, CC-205 |
| 220 | [CC-209](tickets/CC-209.md) | Verify professional coverage and beginner completion with real users | CC-42, CC-80, CC-183, CC-186, CC-189, CC-190, CC-192, CC-201, CC-202, CC-203, CC-205 |
| 221 | [CC-210](tickets/CC-210.md) | Qualify desktop live-angle capture and timed drawing | CC-187, CC-203, CC-208 |
| 222 | [CC-211](tickets/CC-211.md) | Create reviewable montages and adaptive music edits | CC-120, CC-121, CC-125, CC-182, CC-203 |
| 223 | [CC-212](tickets/CC-212.md) | Generate, repair and replace an editable animation | CC-147, CC-156, CC-179, CC-181 |
| 224 | [CC-213](tickets/CC-213.md) | Create editable destination variants with honest estimates | CC-08, CC-102 |
| 225 | [CC-214](tickets/CC-214.md) | Implement CPU-first H.264 and AAC MP4 profiles | CC-42, CC-131 |
| 226 | [CC-214-sub-1](tickets/CC-214-sub-1.md) | Integrate qualified NVIDIA AMD and Apple encoders into production MP4 delivery | CC-39, CC-41, CC-42, CC-133, CC-134, CC-135, CC-135-sub-1, CC-135-sub-2, CC-137, CC-137-sub-1, CC-138-sub-1, CC-140, CC-140-sub-1, CC-213, CC-214 |
| 227 | [CC-214-sub-2](tickets/CC-214-sub-2.md) | Reuse qualified acceleration for existing proxies thumbnails and batched analysis | CC-43, CC-44, CC-45, CC-133, CC-134, CC-135, CC-135-sub-1, CC-135-sub-2, CC-138-sub-1, CC-140-sub-1, CC-142, CC-142-sub-1, CC-144, CC-214, CC-214-sub-1 |
| 228 | [CC-215](tickets/CC-215.md) | Automate the nine-second edit acceptance scenario | CC-05, CC-25, CC-42, CC-87, CC-214 |
| 229 | [CC-216](tickets/CC-216.md) | Qualify MOV and WebM container combinations | CC-131, CC-213 |
| 230 | [CC-217](tickets/CC-217.md) | Deliver animated GIF and standalone MP3 and WAV | CC-131, CC-213 |
| 231 | [CC-218](tickets/CC-218.md) | Package caption, transcript, chapter and credit sidecars | CC-100, CC-111, CC-113, CC-123, CC-213 |
| 232 | [CC-219](tickets/CC-219.md) | Reconcile edited transcripts and subtitles after retiming | CC-111, CC-113, CC-117, CC-218 |
| 233 | [CC-220](tickets/CC-220.md) | Render declared masters, frame sequences, stills and audio stems | CC-122, CC-131, CC-213 |
| 234 | [CC-221](tickets/CC-221.md) | Validate and atomically publish each destination | CC-42, CC-214, CC-214-sub-1 |
| 235 | [CC-222](tickets/CC-222.md) | Polish, review, undo and export a narrated take | CC-126, CC-192, CC-221 |
| 236 | [CC-223](tickets/CC-223.md) | Combine a moving headline and snap on a selected slice | CC-42, CC-99, CC-123, CC-127, CC-221 |
| 237 | [CC-224](tickets/CC-224.md) | Persist and recover multi-output batches | CC-34, CC-213, CC-221 |
| 238 | [CC-225](tickets/CC-225.md) | Recover a long 4K project and finish a multi-output batch | CC-36, CC-46, CC-221, CC-224 |
| 239 | [CC-226](tickets/CC-226.md) | Restrict optional rendering to trusted workers | CC-224 |
| 240 | [CC-227](tickets/CC-227.md) | Authenticate updates and recover interrupted upgrades | CC-09, CC-11 |
| 241 | [CC-228](tickets/CC-228.md) | Run the installed offline creator acceptance suite | CC-06, CC-07, CC-25, CC-80, CC-135, CC-192, CC-213, CC-214, CC-215, CC-218, CC-221, CC-227 |
| 242 | [CC-229](tickets/CC-229.md) | Install, record, edit and finish a window demo | CC-80, CC-103, CC-221, CC-228 |
| 243 | [CC-230](tickets/CC-230.md) | Certify DEB, RPM and AppImage on real Linux desktops | CC-13, CC-14, CC-15, CC-136, CC-137, CC-138, CC-139, CC-228 |
| 244 | [CC-231](tickets/CC-231.md) | Certify EXE and MSI on clean Windows x64 | CC-17, CC-18, CC-136, CC-137, CC-138, CC-139, CC-228 |
| 245 | [CC-232](tickets/CC-232.md) | Certify DMG and PKG on M1 and newer Macs | CC-20, CC-21, CC-24, CC-138, CC-140, CC-141, CC-144, CC-145, CC-228 |
| 246 | [CC-233](tickets/CC-233.md) | Certify Intel DMG and PKG without MLX | CC-22, CC-23, CC-24, CC-140, CC-228 |
| 247 | [CC-234](tickets/CC-234.md) | Block promotion unless every artifact and signed proof passes | CC-02, CC-10, CC-24, CC-216, CC-217, CC-220, CC-224, CC-226, CC-227, CC-230, CC-231, CC-232, CC-233 |
| 248 | [CC-235](tickets/CC-235.md) | Verify PROD-01 — Native Rust interface, gel/water motion and measured responsiveness | CC-02, CC-04, CC-07, CC-08, CC-11, CC-25, CC-38, CC-46, CC-47, CC-48, CC-49, CC-50, CC-51, CC-52, CC-54, CC-58, CC-59, CC-60, CC-61, CC-138, CC-138-sub-1 |
| 249 | [CC-236](tickets/CC-236.md) | Verify PROD-02 — Common preview/export rendering and audio behavior | CC-04, CC-07, CC-37, CC-38, CC-39, CC-40, CC-41, CC-42, CC-43, CC-52, CC-119, CC-121, CC-138, CC-214, CC-215, CC-216, CC-221, CC-138-sub-1, CC-140-sub-1, CC-214-sub-1 |
| 250 | [CC-237](tickets/CC-237.md) | Verify PROD-03 — Proxies, virtualized timelines, bounded caches and incremental media analysis | CC-06, CC-43, CC-44, CC-45, CC-46, CC-59, CC-134, CC-225, CC-145-sub-2, CC-214-sub-2 |
| 251 | [CC-238](tickets/CC-238.md) | Verify PROD-04 — Disk-backed history, durable jobs, relinking and portable projects | CC-04, CC-06, CC-32, CC-33, CC-34, CC-35, CC-36, CC-45, CC-51, CC-54, CC-77, CC-84, CC-135, CC-221, CC-224, CC-225, CC-227 |
| 252 | [CC-239](tickets/CC-239.md) | Verify PROD-05 — Complete keyboard editing, accessibility, localization and workspace control | CC-47, CC-48, CC-49, CC-53, CC-55, CC-56, CC-57, CC-58, CC-60, CC-61, CC-62, CC-75, CC-192, CC-209 |
| 253 | [CC-240](tickets/CC-240.md) | Verify PROD-06 — Windows/macOS/AppImage releases and clean-machine acceptance | CC-01, CC-02, CC-03, CC-05, CC-08, CC-09, CC-10, CC-11, CC-12, CC-13, CC-14, CC-15, CC-16, CC-17, CC-18, CC-19, CC-20, CC-21, CC-22, CC-23, CC-24, CC-25, CC-143, CC-227, CC-228, CC-229, CC-230, CC-231, CC-232, CC-233, CC-234 |
| 254 | [CC-241](tickets/CC-241.md) | Verify PROD-07 — Project-owned settings, canonical timing and edit consistency | CC-01, CC-26, CC-27, CC-28, CC-29, CC-30, CC-31, CC-32, CC-33, CC-35, CC-50, CC-215 |
| 255 | [CC-242](tickets/CC-242.md) | Verify PROD-08 — Native whole-screen/window capture on all three platforms | CC-12, CC-63, CC-64, CC-65, CC-67, CC-68, CC-70, CC-72, CC-79, CC-80, CC-228, CC-229, CC-230, CC-231 |
| 256 | [CC-243](tickets/CC-243.md) | Verify PROD-09 — Device preflight, independent audio and synchronized source acquisition | CC-19, CC-64, CC-65, CC-66, CC-69, CC-71, CC-72, CC-73, CC-78, CC-79, CC-80, CC-228, CC-229, CC-231 |
| 257 | [CC-244](tickets/CC-244.md) | Verify PROD-10 — Countdown, pause/resume, take controls and recording shortcuts | CC-55, CC-63, CC-66, CC-75, CC-79, CC-80 |
| 258 | [CC-245](tickets/CC-245.md) | Verify PROD-11 — Scheduled, overnight and interruption-recoverable recording | CC-64, CC-76, CC-77, CC-80, CC-135 |
| 259 | [CC-246](tickets/CC-246.md) | Verify PROD-12 — Optional live webcam PiP with independent editing | CC-64, CC-69, CC-71, CC-73, CC-78, CC-80, CC-103, CC-104, CC-105, CC-193, CC-228, CC-229 |
| 260 | [CC-247](tickets/CC-247.md) | Verify PROD-13 — Pointer telemetry, editable cursor and pulse/ripple effects | CC-28, CC-65, CC-67, CC-70, CC-72, CC-74, CC-90, CC-91, CC-127, CC-222, CC-228, CC-230 |
| 261 | [CC-248](tickets/CC-248.md) | Verify PROD-14 — Manual focus, sidebar zoom and live-video Ken Burns/pan | CC-92, CC-93, CC-94, CC-105, CC-228 |
| 262 | [CC-249](tickets/CC-249.md) | Verify PROD-15 — Automatic zoom suggestions and pointer-follow framing | CC-74, CC-93, CC-94, CC-126, CC-222 |
| 263 | [CC-250](tickets/CC-250.md) | Verify PROD-16 — Offline speech recognition and model lifecycle | CC-106, CC-107, CC-108, CC-139, CC-141, CC-145, CC-184, CC-222, CC-228, CC-139-sub-1, CC-139-sub-2, CC-145-sub-1 |
| 264 | [CC-251](tickets/CC-251.md) | Verify PROD-17 — Editable captions, eight styles and subtitle delivery | CC-57, CC-105, CC-108, CC-109, CC-112, CC-113, CC-114, CC-126, CC-184, CC-218, CC-219, CC-222, CC-228 |
| 265 | [CC-252](tickets/CC-252.md) | Verify PROD-18 — Transcript export and editing the video through its transcript | CC-31, CC-108, CC-109, CC-110, CC-111, CC-130, CC-218, CC-219, CC-228 |
| 266 | [CC-253](tickets/CC-253.md) | Verify PROD-19 — Automatic pause and filler-sound removal | CC-115, CC-116, CC-117, CC-126, CC-222 |
| 267 | [CC-254](tickets/CC-254.md) | Verify PROD-20 — Voice denoise, hum removal, clarity and level matching | CC-118, CC-126, CC-145-sub-2 |
| 268 | [CC-255](tickets/CC-255.md) | Verify PROD-21 — Drag-based and precision timeline editing | CC-40, CC-53, CC-55, CC-56, CC-61, CC-81, CC-82, CC-83, CC-85, CC-87, CC-209 |
| 269 | [CC-256](tickets/CC-256.md) | Verify PROD-22 — Importing, splicing and layering videos, images and graphics | CC-84, CC-85, CC-104, CC-156 |
| 270 | [CC-257](tickets/CC-257.md) | Verify PROD-23 — Connected elements, grouped demo steps and nested scenes | CC-27, CC-29, CC-33, CC-82, CC-85, CC-86, CC-110, CC-117, CC-124, CC-125 |
| 271 | [CC-258](tickets/CC-258.md) | Verify PROD-24 — Advanced speed changes, holds, reverse and transitions | CC-28, CC-87, CC-88, CC-89, CC-196, CC-215, CC-219 |
| 272 | [CC-259](tickets/CC-259.md) | Verify PROD-25 — Broadcast graphics, annotations, title cards and chapters | CC-95, CC-96, CC-99, CC-100, CC-127, CC-192, CC-208, CC-210, CC-218, CC-223 |
| 273 | [CC-260](tickets/CC-260.md) | Verify PROD-26 — Direct placement and combined Enter/During/Exit animation | CC-95, CC-96, CC-97, CC-98, CC-99, CC-112, CC-205, CC-208, CC-223 |
| 274 | [CC-261](tickets/CC-261.md) | Verify PROD-27 — Backgrounds, frames, crop and multi-aspect layouts | CC-101, CC-102, CC-103, CC-104, CC-105, CC-129, CC-207, CC-213 |
| 275 | [CC-262](tickets/CC-262.md) | Verify PROD-28 — Audio timeline editing, music fit, fades, ducking and stems | CC-41, CC-42, CC-98, CC-119, CC-121, CC-122, CC-123, CC-128, CC-192, CC-217, CC-220, CC-223, CC-145-sub-2 |
| 276 | [CC-263](tickets/CC-263.md) | Verify PROD-29 — Licensed sound/music catalog, attention cues and beat/shot analysis | CC-10, CC-120, CC-123, CC-127, CC-128, CC-142, CC-144, CC-192, CC-211, CC-142-sub-1 |
| 277 | [CC-264](tickets/CC-264.md) | Verify PROD-30 — One-click polish and range-scoped automation | CC-02, CC-53, CC-61, CC-81, CC-92, CC-94, CC-124, CC-125, CC-126, CC-127, CC-128, CC-129, CC-130, CC-191, CC-192, CC-209, CC-211, CC-222, CC-223, CC-228 |
| 278 | [CC-265](tickets/CC-265.md) | Verify PROD-31 — Full Manim authoring and managed rendering runtimes | CC-146, CC-147, CC-148, CC-149, CC-150, CC-151, CC-152, CC-153, CC-155, CC-156, CC-181, CC-212 |
| 279 | [CC-266](tickets/CC-266.md) | Verify PROD-32 — OpenAI API, Ollama/Qwen and vLLM connections | CC-157, CC-158, CC-159, CC-160, CC-181, CC-212 |
| 280 | [CC-267](tickets/CC-267.md) | Verify PROD-33 — Manim tools, generation/repair loop and safe timeline insertion | CC-149, CC-150, CC-151, CC-154, CC-155, CC-156, CC-161, CC-162, CC-163, CC-164, CC-165, CC-166, CC-167, CC-168, CC-169, CC-170, CC-171, CC-172, CC-173, CC-174, CC-175, CC-176, CC-177, CC-178, CC-179, CC-180, CC-181, CC-212 |
| 281 | [CC-268](tickets/CC-268.md) | Verify PROD-34 — Complete CPU operation and optional NVIDIA/Apple/MLX acceleration | CC-06, CC-10, CC-11, CC-19, CC-22, CC-37, CC-45, CC-107, CC-131, CC-132, CC-133, CC-134, CC-135, CC-136, CC-137, CC-138, CC-139, CC-140, CC-141, CC-142, CC-143, CC-144, CC-145, CC-153, CC-226, CC-228, CC-230, CC-231, CC-232, CC-233, CC-234, CC-135-sub-1, CC-135-sub-2, CC-136-sub-1, CC-137-sub-1, CC-138-sub-1, CC-139-sub-1, CC-139-sub-2, CC-140-sub-1, CC-142-sub-1, CC-145-sub-1, CC-145-sub-2, CC-214-sub-1, CC-214-sub-2 |
| 282 | [CC-268-sub-1](tickets/CC-268-sub-1.md) | Extend the accelerator qualification gate to AMD and Apple M1 onward parity | CC-135-sub-1, CC-135-sub-2, CC-136-sub-1, CC-137-sub-1, CC-138-sub-1, CC-139-sub-1, CC-139-sub-2, CC-140-sub-1, CC-142-sub-1, CC-145-sub-1, CC-145-sub-2, CC-214-sub-1, CC-214-sub-2, CC-268 |
| 283 | [CC-269](tickets/CC-269.md) | Verify PROD-35 — Media organization, alternative takes and content search | CC-51, CC-182, CC-183, CC-184, CC-207 |
| 284 | [CC-270](tickets/CC-270.md) | Verify PROD-36 — Multicam synchronization and angle switching | CC-185, CC-186, CC-187, CC-210 |
| 285 | [CC-271](tickets/CC-271.md) | Verify PROD-37 — Color correction, matching and end-to-end HDR | CC-188, CC-189 |
| 286 | [CC-272](tickets/CC-272.md) | Verify PROD-38 — Privacy masks, keying, background removal and object tracking | CC-42, CC-89, CC-190, CC-191, CC-193, CC-194, CC-204 |
| 287 | [CC-273](tickets/CC-273.md) | Verify PROD-39 — Stabilization, rolling-shutter repair and motion blur | CC-88, CC-89, CC-93, CC-195, CC-196 |
| 288 | [CC-274](tickets/CC-274.md) | Verify PROD-40 — Professional camera/RAW, depth/Cinematic, 360 and spatial media | CC-197, CC-198, CC-199, CC-200 |
| 289 | [CC-275](tickets/CC-275.md) | Verify PROD-41 — Advanced motion authoring, effect extensions and ecosystem equivalents | CC-97, CC-99, CC-187, CC-203, CC-204, CC-205, CC-206, CC-207, CC-208, CC-209, CC-210, CC-211 |
| 290 | [CC-276](tickets/CC-276.md) | Verify PROD-42 — Qualified 1080p/4K60 exports and destination-specific finishing | CC-05, CC-07, CC-37, CC-39, CC-100, CC-102, CC-113, CC-114, CC-129, CC-130, CC-131, CC-137, CC-140, CC-213, CC-214, CC-215, CC-216, CC-217, CC-218, CC-219, CC-220, CC-221, CC-225, CC-228, CC-229, CC-230, CC-231, CC-232, CC-233, CC-234, CC-214-sub-1 |
| 291 | [CC-277](tickets/CC-277.md) | Verify PROD-43 — FCPXML/OTIO editorial interchange | CC-201, CC-202, CC-203 |
| 292 | [CC-278](tickets/CC-278.md) | Verify PROD-44 — Batch variants, mastering and durable/distributed delivery | CC-34, CC-54, CC-122, CC-130, CC-135, CC-213, CC-220, CC-221, CC-224, CC-225, CC-226, CC-234 |
| 293 | [CC-279](tickets/CC-279.md) | Decide readiness against every mapped obligation | CC-02, CC-234, CC-235, CC-236, CC-237, CC-238, CC-239, CC-240, CC-241, CC-242, CC-243, CC-244, CC-245, CC-246, CC-247, CC-248, CC-249, CC-250, CC-251, CC-252, CC-253, CC-254, CC-255, CC-256, CC-257, CC-258, CC-259, CC-260, CC-261, CC-262, CC-263, CC-264, CC-265, CC-266, CC-267, CC-268, CC-269, CC-270, CC-271, CC-272, CC-273, CC-274, CC-275, CC-276, CC-277, CC-278, CC-268-sub-1 |
