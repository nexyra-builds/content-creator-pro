//! CC-143 · Isolate an optional signed arm64 MLX worker
//! Assignment: planning/tickets/CC-143.md
//! Prerequisites: CC-19, CC-131, CC-132

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-143 · Isolate an optional signed arm64 MLX worker
///
/// Bind MLX through a narrow Rust ownership layer so optional acceleration cannot prevent the editor from launching.
///
/// Apple silicon can activate a verified local helper while Intel and the base app load without MLX.
///
/// # Implementation checklist
/// - [ ] `CC-143.01` Pin the MLX C binding, libraries and compatible Mac deployment target.
/// - [ ] `CC-143.02` Implement checked FFI handles with a single owner and one release per resource.
/// - [ ] `CC-143.03` Verify architecture, helper signature, runtime library paths and model-independent startup.
/// - [ ] `CC-143.04` Keep the editor free of strong MLX linkage and omit the helper from Intel builds.
/// - [ ] `CC-143.05` Surface missing or incompatible helper status without blocking ordinary editing.
///
/// # Required behavior and failure handling
/// Inspect the base binary load graph. On M1 remove or corrupt the helper and verify CPU startup, import and recording still work. Intel must never attempt to load it.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
#[allow(unused_variables)]
pub fn activate_mlx_worker(
    ctx: &TaskContext,
    helper: &FileRecord,
    platform: Platform,
    signer: &SignerRef,
) -> Result<WorkerReport, Failure> {
    ctx.pending("CC-143")
}
