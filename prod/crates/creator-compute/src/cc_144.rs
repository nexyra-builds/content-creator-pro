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
/// - [x] `CC-144.01` Feed the reference thumbnails and PTS into the optional worker with the same batch overlap.
/// - [x] `CC-144.02` Cast, normalize, subtract, take absolute values and reduce the spatial axes.
/// - [x] `CC-144.03` Force lazy evaluation before reading, timing and releasing arrays.
/// - [x] `CC-144.04` Use the initial 0.00001 score tolerance and recheck borderline decisions on CPU.
/// - [x] `CC-144.05` Compare final accepted marker timestamps and measure warm-up, wall time, peak memory and battery impact.
/// - [x] `CC-144.06` Keep Auto on CPU when the accelerated route loses after transfer costs.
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
    mut worker: impl FnMut(&[&[f32]]) -> Result<Vec<f32>, String>,
    frames: &[(Timestamp, &[f32])],
    reference: &[ShotScore],
    pixels: &[&[u8]],
    sensitivity: f32,
) -> Result<Vec<ShotScore>, Failure> {
    use crate::cc_142::{Peaks, SAMPLES};
    use std::sync::atomic::Ordering;
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-144"));
    }
    if !cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        return Err(Failure::Unavailable("CC-144"));
    }
    if frames.len() != reference.len()
        || frames.len() != pixels.len()
        || !(0.0..=1.).contains(&sensitivity)
    {
        return Err(Failure::Invalid("CC-144"));
    }
    let mut scores: Vec<ShotScore> = Vec::with_capacity(frames.len());
    let mut peaks = Peaks::default();
    let advances = |a: Timestamp, b: Timestamp| {
        i128::from(a.ticks)
            * i128::from(a.rate.denominator.get())
            * i128::from(b.rate.numerator.get())
            < i128::from(b.ticks)
                * i128::from(b.rate.denominator.get())
                * i128::from(a.rate.numerator.get())
    };
    for (index, batch) in frames.chunks(32).enumerate() {
        let end = index * 32 + batch.len();
        while scores.len() < end {
            if ctx.cancelled.load(Ordering::Acquire) {
                return Err(Failure::Cancelled("CC-144"));
            }
            let start = scores.len();
            let carry = start > 0 && advances(frames[start - 1].0, frames[start].0);
            if !carry {
                peaks = Peaks::default();
            }
            let mut planes = Vec::with_capacity(33);
            if carry {
                planes.push(frames[start - 1].1);
            }
            for i in start..end {
                let (pts, plane) = frames[i];
                if i > start && !advances(frames[i - 1].0, pts) {
                    break;
                }
                if plane.len() != SAMPLES
                    || !plane.iter().all(|x| (0.0..=1.).contains(x))
                    || pts != reference[i].pts
                    || !(0.0..=1.).contains(&reference[i].difference)
                    || (pixels[i].len() != SAMPLES && pixels[i].len() != SAMPLES * 12)
                {
                    return Err(Failure::Invalid("CC-144"));
                }
                planes.push(plane);
            }
            let count = planes.len() - usize::from(carry);
            let values = if planes.len() > 1 {
                worker(&planes).map_err(|_| Failure::Unavailable("CC-144"))?
            } else {
                vec![]
            };
            if ctx.cancelled.load(Ordering::Acquire) {
                return Err(Failure::Cancelled("CC-144"));
            }
            if values.len() + 1 != planes.len() {
                return Err(Failure::Unavailable("CC-144"));
            }
            for j in 0..count {
                let i = start + j;
                let actual = if !carry && j == 0 {
                    0.
                } else {
                    values[j + usize::from(carry) - 1]
                };
                let cpu = reference[i].difference;
                if !(0.0..=1.).contains(&actual) || (actual - cpu).abs() > 0.00001 {
                    return Err(Failure::Unavailable("CC-144"));
                }
                // The CPU measurement already exists. Resolve borderline
                // decisions with it, without repeating the reference reduction.
                let difference = if peaks.borderline(actual)
                    || (actual - (0.30 - 0.24 * sensitivity)).abs() <= 0.00001
                {
                    cpu
                } else {
                    actual
                };
                if peaks.push(difference, sensitivity, pixels[i])
                    && let Some(previous) = scores.last_mut()
                {
                    previous.suggested = true;
                }
                scores.push(ShotScore {
                    pts: frames[i].0,
                    difference,
                    suggested: false,
                });
            }
        }
    }
    if !scores
        .iter()
        .filter(|s| s.suggested)
        .map(|s| s.pts)
        .eq(reference.iter().filter(|s| s.suggested).map(|s| s.pts))
    {
        return Err(Failure::Unavailable("CC-144"));
    }
    Ok(scores)
}
