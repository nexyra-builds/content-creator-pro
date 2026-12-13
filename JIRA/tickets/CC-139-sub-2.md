# CC-139-sub-2 | Add separately qualified Vulkan speech for supported Windows and Linux devices

Authorized additive scope: hardware-acceleration parity, 2026-12-13.
Initial status: **Remaining**. Current status comes from `prod/planning/progress.tsv`; this specification is not implementation evidence.

Insert immediately after **CC-139**, ordinal **2**, before the next original ticket.
The insertion anchor is an ordering reference, not a native Jira parent key.

## Purpose and intended outcome

Provide a cross-vendor local speech option for a compatible device even when its CUDA or HIP compute runtime is unavailable.

Vulkan speech is selectable only for its own validated device/model profile and preserves the same local transcript and recovery behavior.

## Prerequisites and downstream work

Prerequisites: [CC-106](CC-106.md), [CC-107](CC-107.md), [CC-108](CC-108.md), [CC-132](CC-132.md), [CC-133](CC-133.md), [CC-134](CC-134.md), [CC-135](CC-135.md), [CC-135-sub-1](CC-135-sub-1.md), [CC-135-sub-2](CC-135-sub-2.md), [CC-139](CC-139.md).

Blocks: [CC-250](CC-250.md), [CC-268](CC-268.md), [CC-268-sub-1](CC-268-sub-1.md).

The expanded graph includes the additive gate edges in `trace/subtask-dependencies.json`. Original ticket specifications remain unchanged.

## Existing function mappings

Read the complete original owner tickets and these functions' comments together with this subticket. The first mapping is the primary implementation owner. Supporting changes are authorized only for the integration described here.

| Existing source | Function |
| --- | --- |
| `prod/crates/creator-compute/src/cc_132.rs` | `probe_stage_profile` |
| `prod/crates/creator-compute/src/cc_133.rs` | `choose_stage_routes` |
| `prod/crates/creator-speech/src/cc_107.rs` | `transcribe_cpu_narration` |
| `prod/crates/creator-speech/src/cc_108.rs` | `stitch_recognition_chunks` |

At implementation, add this subticket's numbered checklist to its primary mapped function documentation without removing any original requirements. New adapter bindings/helpers are permitted only where explicitly authorized below. Do not add pending runtime stubs to represent planning work.

## Implementation checklist

- [ ] `CC-139-sub-2.01` Add an optional whisper.cpp GGML_VULKAN worker using a pinned revision and actual supported physical-device/feature information; enumerate actual backend identity and distinguish integrated, discrete and software devices.
- [ ] `CC-139-sub-2.02` Qualify the exact verified model format/precision and source-audio contract independently of CUDA/HIP, UI rendering or Vulkan API presence. Unsupported model/device features return unavailable instead of silently enabling software under a GPU label.
- [ ] `CC-139-sub-2.03` Reuse CC-107 narration selection/language/cancellation and CC-108 sample-time alignment and overlap ownership. Load only local verified models and preserve the prior transcript until replacement is verified.
- [ ] `CC-139-sub-2.04` Use foundation memory reservations, bounded contexts/queues and cached qualification. Vulkan on an AMD APU shares host-memory accounting where applicable; do not count shared memory as a second independent capacity pool.
- [ ] `CC-139-sub-2.05` Expose Vulkan as an independently qualified speech preference in Settings > Performance with actual adapter and fallback reason. Auto chooses it only with correctness and complete-cost benefit under the active budget.
- [ ] `CC-139-sub-2.06` Use the shared one-retry CPU recovery contract for eligible device loss/OOM; preserve verified segments and word identity and reject stale results on cancellation or revision changes.

## API and integration direction

- Use ggml_backend_dev_get_props and its backend registration/device ID rather than inferring Vulkan eligibility from vendor or OS. Device enumeration is discovery; a real model run supplies qualification.
- The Vulkan candidate is independent of HIP; its execution order follows HIP for readability, but HIP availability is not a runtime prerequisite.
- This ticket explicitly permits the minimal optional Vulkan speech adapter/worker binding and shared IPC support needed by the mapped probe, route and speech functions.
- transcribe_cpu_narration remains the CPU-only baseline and shared narration contract. Add the explicitly authorized optional GPU worker adapter beside it; never silently route the forced-CPU function through HIP or Vulkan.

## Scope boundaries

- Windows and Linux/Ubuntu scope; preserve Apple Metal as the native Mac speech route rather than adding a MoltenVK dependency.
- No new speech UI features, cloud calls, installers or GPU audio callback work.
- Never author tests or add test cases.

## Verification and evidence

Run directly relevant existing checks and native offline speech scenarios on a supported AMD device with HIP absent, and on supported NVIDIA hardware if declaring that route. Exercise CPU-only override, unavailable Vulkan, cancellation and eligible failure through existing controls; document unqualified combinations.

Retain worker/model/runtime and device/driver identity, supported feature inventory, exact forced route, CPU transcript/alignment review, raw cold/warm complete-job timings including transfers, memory use and local recovery observation. No native Vulkan evidence is claimed by this planning record.

Never write new tests or add test cases. Use only directly relevant existing checks and native manual runs. Installer development remains deferred. Do not claim performance, native qualification, implementation completion or human UAT from this planning record.

## Official API references

These references describe candidate capabilities, not application support. Pin compatible versions when implementing; a rolling `latest` URL is not a dependency lock.

- [whisper.cpp Vulkan backend](https://github.com/ggml-org/whisper.cpp) — consulted 2026-12-13. GGML_VULKAN is a separate cross-vendor GPU build option, not evidence that every Vulkan GPU/model qualifies.
- [ggml device registry and properties](https://github.com/ggml-org/whisper.cpp/blob/master/ggml/include/ggml-backend.h) — consulted 2026-12-13. ggml_backend_dev_count/get/get_props/memory expose backend/device inventory; explicit library load paths support the existing trusted worker boundary.
- [Vulkan physical-device feature query](https://docs.vulkan.org/refpages/latest/refpages/source/vkGetPhysicalDeviceFeatures2.html) — consulted 2026-12-13. vkGetPhysicalDeviceFeatures2 reports fine-grained supported features through its pNext chain; requires Vulkan 1.1 or the documented extension equivalent.
