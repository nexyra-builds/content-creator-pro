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
/// CC-144.01–04. The signed worker owns its MLX handles and supplies
/// its synchronous reduction. Planes are full-range CC-142 thumbnails.
pub fn score_mlx_shot_changes(
    ctx: &TaskContext,
    mut worker: impl FnMut(&[f32], &[f32]) -> Result<f32, String>,
    frames: &[(Timestamp, &[f32])],
    reference: &[ShotScore],
) -> Result<Vec<ShotScore>, Failure> {
    use crate::cc_142::{SAMPLES, delta};
    use std::sync::atomic::Ordering;
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-144"));
    }
    if !cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        return Err(Failure::Unavailable("CC-144"));
    }
    if frames.len() != reference.len() {
        return Err(Failure::Invalid("CC-144"));
    }
    let mut scores = Vec::new();
    scores
        .try_reserve_exact(frames.len())
        .map_err(|_| Failure::Unavailable("CC-144"))?;
    let mut previous: Option<(Timestamp, &[f32])> = None;
    for batch in frames.chunks(32) {
        for &(pts, plane) in batch {
            if ctx.cancelled.load(Ordering::Acquire) {
                return Err(Failure::Cancelled("CC-144"));
            }
            let expected = &reference[scores.len()];
            if plane.len() != SAMPLES
                || !plane.iter().all(|v| (0.0..=1.0).contains(v))
                || pts != expected.pts
                || !(0.0..=1.0).contains(&expected.difference)
            {
                return Err(Failure::Invalid("CC-144"));
            }
            let prior = previous.replace((pts, plane)).filter(|(a, _)| {
                i128::from(a.ticks)
                    * i128::from(a.rate.denominator.get())
                    * i128::from(pts.rate.numerator.get())
                    <= i128::from(pts.ticks)
                        * i128::from(pts.rate.denominator.get())
                        * i128::from(a.rate.numerator.get())
            });
            let difference = if let Some((_, before)) = prior {
                let actual = worker(plane, before).map_err(|_| Failure::Unavailable("CC-144"))?;
                if ctx.cancelled.load(Ordering::Acquire) {
                    return Err(Failure::Cancelled("CC-144"));
                }
                if !(0.0..=1.0).contains(&actual) || (actual - expected.difference).abs() > 0.00001
                {
                    return Err(Failure::Unavailable("CC-144"));
                }
                // Keep the CPU decision for values within one tolerance of
                // its reference, including color-only and flash suppression.
                if actual != expected.difference {
                    let checked = delta(plane, before);
                    if checked != expected.difference {
                        return Err(Failure::Invalid("CC-144"));
                    }
                    checked
                } else {
                    actual
                }
            } else {
                if expected.difference != 0. || expected.suggested {
                    return Err(Failure::Invalid("CC-144"));
                }
                0.
            };
            scores.push(ShotScore {
                pts,
                difference,
                suggested: expected.suggested,
            });
        }
    }
    Ok(scores)
}
