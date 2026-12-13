//! CC-144 · Compute MLX scene scores and compare them to Rust
//! Assignment: planning/tickets/CC-144.md
//! Prerequisites: CC-135, CC-142, CC-143

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-144 · Compute MLX scene scores and compare them to Rust
///
/// Run the same luma experiment using MLX array operations with full transfer and synchronization costs included.
///
/// Users receive equivalent scene suggestions on M1 whether the CPU or MLX worker is selected.
///
/// # Implementation checklist
/// - [ ] `CC-144.01` Feed the reference thumbnails and PTS into the optional worker with the same batch overlap.
/// - [ ] `CC-144.02` Cast, normalize, subtract, take absolute values and reduce the spatial axes.
/// - [ ] `CC-144.03` Force lazy evaluation before reading, timing and releasing arrays.
/// - [ ] `CC-144.04` Use the initial 0.00001 score tolerance and recheck borderline decisions on CPU.
/// - [ ] `CC-144.05` Compare final accepted marker timestamps and measure warm-up, wall time, peak memory and battery impact.
/// - [ ] `CC-144.06` Keep Auto on CPU when the accelerated route loses after transfer costs.
///
/// # Required behavior and failure handling
/// Compare the full reference corpus on M1 and repeat with a cut exactly between batches. Kill the worker mid-batch and verify one CPU retry with no duplicate or shifted marker.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
#[allow(unused_variables)]
pub fn score_mlx_shot_changes(
    ctx: &TaskContext,
    worker: &WorkerReport,
    frames: &[VideoFrame],
    reference: &[ShotScore],
) -> Result<Vec<ShotScore>, Failure> {
    ctx.pending("CC-144")
}
