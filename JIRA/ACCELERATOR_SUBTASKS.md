# Hardware-acceleration parity: additive JIRA tasks

Research and authorization date: **2026-12-13**. The user requested new tasks for
hardware-aware audio, video and graphics across Windows/Linux NVIDIA and AMD,
and native Apple silicon Macs from M1 onward. The original 279 tickets remain
unchanged. This extension adds **14 tickets and 90 checklist items**, bringing
the execution plan to **293 tickets and 1,763 checklist items**.

All 14 additions start as **Remaining**. Creating requirements does not complete
an accelerator, qualify a device, improve measured performance or grant UAT.
The existing implementation counts remain 32 CodeComplete, 36 Partial and
0 human UAT; Remaining becomes 225. Consult the
[live register](../prod/TASK_COMPLETION_LIST.md) for subsequent changes.

## Exact insertion order

Use the [complete 293-ticket execution order](EXECUTION_ORDER.md), which includes
every original ticket and each inserted task. The machine-readable equivalent
is [execution-order.json](trace/execution-order.json). Subtickets appear directly
after their anchor, in ordinal order, before the next original ticket.

| New ticket | Added implementation scope |
| --- | --- |
| [CC-135-sub-1](tickets/CC-135-sub-1.md) | Actual adapter inventory, operation profiles and saved per-stage Performance overrides |
| [CC-135-sub-2](tickets/CC-135-sub-2.md) | Qualification cache, shared-memory budgets, live-work priority and bounded recovery |
| [CC-136-sub-1](tickets/CC-136-sub-1.md) | AMD decode qualification: D3D11VA/AMF, VA-API and optional supported rocDecode |
| [CC-137-sub-1](tickets/CC-137-sub-1.md) | Independent AMD H.264 encoder qualification and CPU-frame input |
| [CC-138-sub-1](tickets/CC-138-sub-1.md) | NVIDIA/AMD/Metal graphics composition and existing effects |
| [CC-139-sub-1](tickets/CC-139-sub-1.md) | AMD HIP local speech |
| [CC-139-sub-2](tickets/CC-139-sub-2.md) | Independently qualified Vulkan speech on Windows/Linux |
| [CC-140-sub-1](tickets/CC-140-sub-1.md) | Actual playback/render decoder integration and bounded hardware-surface ownership |
| [CC-142-sub-1](tickets/CC-142-sub-1.md) | AMD scene-scoring parity through HIP and hipBLAS/rocBLAS |
| [CC-145-sub-1](tickets/CC-145-sub-1.md) | M1-and-newer CPU/Metal/optional-MLX speech compatibility and verified model formats |
| [CC-145-sub-2](tickets/CC-145-sub-2.md) | Useful offline waveform/level-analysis and existing cleanup offloads |
| [CC-214-sub-1](tickets/CC-214-sub-1.md) | Actual NVENC/AMD/VideoToolbox H.264/AAC project export integration |
| [CC-214-sub-2](tickets/CC-214-sub-2.md) | Qualified offloads for existing proxies, thumbnails and batched analysis |
| [CC-268-sub-1](tickets/CC-268-sub-1.md) | Native parity qualification and honest evidence coverage |

The early AMD encoder ticket qualifies a session/profile; production export
waits for the CC-214 CPU H.264/AAC baseline. AMD scene scoring follows the
CC-142 reference detector. Apple speech integration follows its existing Metal,
optional-worker and MLX implementation tickets. These prerequisites determine
placement even when the earlier conceptual plan grouped topics differently.

The [additive gate edges](trace/subtask-dependencies.json) connect the new work
to existing graphics, audio, speech, derivative, delivery and accelerator gates.
CC-214-sub-1 supplies staged hardware output to the later CC-221 validation and
atomic-publication implementation; CC-221 explicitly depends on it.
CC-268-sub-1 also blocks CC-279, so original completion cannot hide open additive
scope. Every prerequisite precedes its dependent in the combined graph.
Installer tasks retain their original references and remain deferred.

## Research decisions

Each ticket includes dated official references, API entrypoints, existing
function mappings, implementation direction, failure behavior and relevant
existing-check/native-run evidence requirements. The references describe
candidate capabilities; no upstream feature is treated as implemented here.

- **Independent media and compute capabilities.** NVIDIA's dedicated media
  encoder and AMD's media paths are qualified separately from CUDA/HIP. Missing
  ROCm must not prevent an otherwise working AMD decoder or encoder.
  [NVIDIA NVENC](https://docs.nvidia.com/video-technologies/video-codec-sdk/13.0/nvenc-application-note/index.html),
  [AMD AMF](https://github.com/GPUOpen-LibrariesAndSDKs/AMF/wiki/FFmpeg-and-AMF-HW-Acceleration).
- **Pin coherent native versions.** AMD's current SDK release notes and older
  rocDecode component pages describe different platform coverage. Record the
  exact runtime/component/driver tuple and inspect the deployed FFmpeg build;
  rolling documentation does not make newer command options available locally.
  [ROCm release notes](https://rocm.docs.amd.com/en/latest/about/release-notes.html),
  [compatibility matrix](https://rocm.docs.amd.com/en/latest/compatibility/compatibility-matrix.html).
- **Graphics uses its own qualification.** The repository pins wgpu 0.19.4.
  Device features, limits and texture formats guide candidate selection;
  an actual media operation must still qualify independently of UI drawing.
  [Pinned Adapter API](https://docs.rs/wgpu/0.19.4/wgpu/struct.Adapter.html).
- **Audio includes speech and useful offline processing.** whisper.cpp supplies
  candidate CUDA, HIP, Vulkan and Metal backends. Existing CPU playback/mixing
  stays independent of GPU waits; offline reductions must preserve the current
  numerical contract. RNNoise remains the specified CPU cleanup candidate.
  [whisper.cpp](https://github.com/ggml-org/whisper.cpp),
  [RNNoise C API](https://github.com/xiph/rnnoise/blob/main/include/rnnoise.h).
- **M1 onward is capability-based.** Query actual VideoToolbox sessions and Metal
  features. MLX remains optional, with its own OS/runtime and local-model format
  requirements. Current upstream MLX requirements do not silently raise the
  whole application's deployment target.
  [Actual VideoToolbox decode](https://developer.apple.com/documentation/videotoolbox/kvtdecompressionpropertykey_usinghardwareacceleratedvideodecoder.md),
  [MLX requirements](https://ml-explore.github.io/mlx/build/html/install.html).

## Source of truth and maintenance

The unchanged original source is [trace/tickets.json](trace/tickets.json).
The new source is [trace/subtasks.json](trace/subtasks.json), with explicit
downstream additions in [trace/subtask-dependencies.json](trace/subtask-dependencies.json).
The original import CSV, Markdown tickets, HTML register, BACKLOG, checksum
manifest and original provenance crosswalk remain historical baseline inputs.
They intentionally still describe 279 tickets. Use the expanded order and live
register for the full current plan.

Generated subticket Markdown is mirrored byte-for-byte into `prod/planning`.
Function paths in those tickets are relative to the repository root; the first
mapping is also recorded in `prod/planning/entrypoints.tsv`. No runtime stubs
were created. Before implementing a subticket, add its exact numbered checklist
to its mapped function documentation and follow the original owner comments
together with the new requirements. The planner requires those comments before
accepting a progress claim for a subticket. New bindings/helpers are allowed
only where the subticket explicitly requires them.

From the repository root, after editing authorized manifests:

```bash
python3 tools/jira_subtasks.py build
python3 tools/jira_index.py build
python3 tools/jira_subtasks.py check
python3 tools/jira_index.py check
(cd prod && cargo run --locked --offline -p creator-plan -- --write)
```

Consult a new ticket exactly like an original:

```bash
python3 tools/jira_index.py task CC-139-sub-1 --workspace prod
(cd prod && cargo run --locked --offline -p creator-plan -- CC-139-sub-1)
```

Never write new tests or add test cases. Use only directly relevant existing
checks and native observations, retain actual limitations, and leave installers
deferred. The tools validate records and ordering; they do not certify runtime
behavior or update a remote Jira service.

## Optional Jira import

[accelerator-subtasks-import.csv](accelerator-subtasks-import.csv) contains
**only these 14 new Task records**, in insertion order. It does not reimport or
update the original 279 issues. The `CC-…-sub-…` portion of each summary is the
permanent external reference requested by the user, not a Jira-generated issue
key or a claim that Jira's native Sub-task issue type is being used.

After an authorized import, reconcile each new summary's exact external ID to
the actual native Jira key before creating prerequisite links or ranking issues.
Use [expanded-dependencies.csv](trace/expanded-dependencies.csv) for the combined
dependency graph and [execution-order.json](trace/execution-order.json) for rank.
CSV creation order alone does not establish Jira board rank or dependency links.
The retained original `reconcile.py` handles the original-only export format;
do not pass the expanded export to it or strip the `-sub-N` suffix.

No remote issues, links or ranking changes were made by this local planning update.
