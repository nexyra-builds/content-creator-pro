# CC-142-sub-1 | Add AMD HIP and rocBLAS parity for the existing scene-scoring worker

Authorized additive scope: hardware-acceleration parity, 2026-12-13.
Initial status: **Remaining**. Current status comes from `prod/planning/progress.tsv`; this specification is not implementation evidence.

Insert immediately after **CC-142**, ordinal **1**, before the next original ticket.
The insertion anchor is an ordering reference, not a native Jira parent key.

## Purpose and intended outcome

Add a native AMD session alongside the current CUDA/MLX scene sessions and select it by actual qualified adapter identity.

An eligible AMD GPU or APU can compute the same timestamp-preserving normalized-luma scores as the CPU reference; unsupported or slower Auto candidates remain on CPU.

## Prerequisites and downstream work

Prerequisites: [CC-132](CC-132.md), [CC-133](CC-133.md), [CC-135](CC-135.md), [CC-135-sub-1](CC-135-sub-1.md), [CC-135-sub-2](CC-135-sub-2.md), [CC-139](CC-139.md), [CC-142](CC-142.md).

Blocks: [CC-214-sub-2](CC-214-sub-2.md), [CC-263](CC-263.md), [CC-268](CC-268.md), [CC-268-sub-1](CC-268-sub-1.md).

The expanded graph includes the additive gate edges in `trace/subtask-dependencies.json`. Original ticket specifications remain unchanged.

## Existing function mappings

Read the complete original owner tickets and these functions' comments together with this subticket. The first mapping is the primary implementation owner. Supporting changes are authorized only for the integration described here.

| Existing source | Function |
| --- | --- |
| `prod/crates/creator-accelerate/src/lib.rs` | `Engine::open` |
| `prod/crates/creator-accelerate/src/lib.rs` | `Engine::mean_abs_diff` |
| `prod/workers/creator-analysis/src/route.rs` | `qualify` |
| `prod/workers/creator-analysis/src/route.rs` | `Scorer::score` |
| `prod/crates/creator-compute/src/cc_142.rs` | `score_cpu_shot_changes` |

At implementation, add this subticket's numbered checklist to its primary mapped function documentation without removing any original requirements. New adapter bindings/helpers are permitted only where explicitly authorized below. Do not add pending runtime stubs to represent planning work.

## Implementation checklist

- [ ] `CC-142-sub-1.01` Add an isolated AMD HIP plus hipBLAS/rocBLAS session for supported native Windows/Linux tuples, with a pinned coherent ABI/runtime and trusted native library/dependency discovery; missing runtimes leave CPU startup usable.
- [ ] `CC-142-sub-1.02` Extend Engine candidate selection and real backend identity without replacing the working NVIDIA CUDA or Apple MLX sessions; remove the analysis router assumption that every non-macOS accelerator is CUDA.
- [ ] `CC-142-sub-1.03` Compute the existing full-range 160x90 normalized float mean absolute difference using equivalent AXPY/ASUM operations or a scoped equivalent; preserve immutable host inputs, newer-frame PTS, batch predecessor handling and existing shot-suggestion semantics.
- [ ] `CC-142-sub-1.04` Reuse bounded device buffers, stream and BLAS handle on their owning worker thread; check every API result, finish synchronization before scalar use, clean up safely and reject nonfinite/out-of-range results.
- [ ] `CC-142-sub-1.05` Qualify numerical agreement against the existing CPU reference using its current tolerance and transfer-inclusive comparison; Auto chooses AMD only when the complete scoring operation benefits, while explicit preference still requires correctness and capacity.
- [ ] `CC-142-sub-1.06` Apply shared admission and same-input bounded CPU recovery to allocation, launch, device-loss and timeout failures; expose actual AMD adapter/runtime and fallback cause in Performance diagnostics.
- [ ] `CC-142-sub-1.07` Keep the capability limited to scene scoring: successful HIP/BLAS work must not mark AMD decode, encode, graphics, speech or offline audio as ready.

## API and integration direction

- This ticket explicitly authorizes the required AMD adapter module beside cuda.rs/mlx.rs and the corresponding loader bindings in creator-accelerate. They must implement the existing Engine/session contract and carry this subticket checklist when implementation begins.
- No requirement to replace the scoring operation with a custom kernel, add a new scene detector or assume all ROCm releases support every AMD consumer device.

## Scope boundaries

- CC-142 remains the CPU scene reference; this subtask supplies the missing AMD backend, not a duplicate CPU detector.
- No installer development or tests; do not infer native qualification from Linux compilation or a different GPU family.

## Verification and evidence

Use directly relevant existing checks and native manual runs only; never write new tests or add test cases. Record unavailable hardware as unqualified, not passed. A successful build alone does not establish the requested operation.

Retain exact revision, existing command, input/profile digest, OS/architecture, device/driver/runtime, preferred and actual backend, output verification and raw timings where measured. Human UAT requires recorded human acceptance; this planning record supplies none.

Never write new tests or add test cases. Use only directly relevant existing checks and native manual runs. Installer development remains deferred. Do not claim performance, native qualification, implementation completion or human UAT from this planning record.

## Official API references

These references describe candidate capabilities, not application support. Pin compatible versions when implementing; a rolling `latest` URL is not a dependency lock.

- [hipBLAS API reference](https://rocm.docs.amd.com/projects/hipBLAS/en/latest/reference/hipblas-api-functions.html) — consulted 2026-12-13. hipblasSaxpy and hipblasSasum provide a float difference/reduction route through the AMD rocBLAS backend; handle and stream lifetimes remain caller-owned.
- [hipBLAS on Windows](https://rocm.docs.amd.com/projects/hipBLAS/en/latest/install/Windows_Install_Guide.html) — consulted 2026-12-13. Use compatible HIP/hipBLAS/rocBLAS components. hipBLAS cuBLAS backend is unsupported on Windows; retain the existing NVIDIA implementation.
- [AMD ROCm compatibility matrix](https://rocm.docs.amd.com/en/latest/compatibility/compatibility-matrix.html) — consulted 2026-12-13. Qualify supported AMD GPU/APU and native OS/driver/runtime combinations independently.
