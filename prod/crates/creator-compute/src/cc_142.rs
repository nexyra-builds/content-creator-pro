//! CC-142 · Create the Rust reference detector for shot suggestions
//! Assignment: planning/tickets/CC-142.md
//! Prerequisites: CC-120, CC-131

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-142 · Create the Rust reference detector for shot suggestions
///
/// Implement a model-free, timestamp-preserving baseline that validates GPU implementations and produces reviewable markers.
///
/// A user can inspect and accept meaningful scene transitions without automatic cuts to speech.
///
/// # Implementation checklist
/// - [ ] `CC-142.01` Convert decoded frames using consistent color and range into 160×90 full-range luma thumbnails.
/// - [ ] `CC-142.02` Batch 32 new frames with the last predecessor except at stream start and discontinuities.
/// - [ ] `CC-142.03` Convert samples to float before subtraction and emit the mean absolute normalized difference at the newer PTS.
/// - [ ] `CC-142.04` Calibrate local peaks against a rolling baseline and suppress flashes, scrolls and cursor-only changes.
/// - [ ] `CC-142.05` Evaluate a color-histogram fallback on equal-luma misses and expose sensitivity and individual approval.
///
/// # Required behavior and failure handling
/// Black to white to white must score 1 then 0. Put a cut at a batch boundary and test duplicate and variable-rate frames, a flash and a scroll. Verify no automatic destructive edit occurs.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
pub fn score_cpu_shot_changes(
    ctx: &TaskContext,
    previous: Option<&VideoFrame>,
    frames: &[VideoFrame],
    sensitivity: f32,
) -> Result<Vec<ShotScore>, Failure> {
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-142"));
    }
    if !(0.0..=1.0).contains(&sensitivity) {
        return Err(Failure::Invalid("CC-142"));
    }
    let plane = |frame: &VideoFrame| -> Result<Vec<f32>, Failure> {
        match (frame.format.as_str(), frame.size, frame.stride) {
            ("gray8", [160, 90], 160) if frame.pixels.len() == SAMPLES => {
                Ok(frame.pixels.iter().map(|x| *x as f32 / 255.).collect())
            }
            ("rgb24", [320, 180], 960) if frame.pixels.len() == SAMPLES * 12 => {
                Ok(thumbnail(&frame.pixels))
            }
            _ => Err(Failure::Invalid("CC-142")),
        }
    };
    let mut scores = Vec::with_capacity(frames.len());
    let mut prev = previous.map(plane).transpose()?;
    let mut peaks = Peaks::default();
    let mut previous_pts = previous.map(|p| p.pts);
    if let Some(frame) = previous {
        peaks.push(0., sensitivity, &frame.pixels);
    }
    for batch in frames.chunks(32) {
        for frame in batch {
            if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
                return Err(Failure::Cancelled("CC-142"));
            }
            let p = plane(frame)?;
            if let Some(a) = previous_pts.replace(frame.pts) {
                let b = frame.pts;
                let lhs = i128::from(a.ticks)
                    * i128::from(a.rate.denominator.get())
                    * i128::from(b.rate.numerator.get());
                let rhs = i128::from(b.ticks)
                    * i128::from(b.rate.denominator.get())
                    * i128::from(a.rate.numerator.get());
                if rhs < lhs {
                    // A timestamp reset begins a new run, never a cut.
                    prev = None;
                    peaks = Peaks::default();
                }
            }
            let score = prev.as_ref().map_or(0., |a| delta(a, &p));
            if peaks.push(score, sensitivity, &frame.pixels)
                && let Some(last) = scores.last_mut()
            {
                let last: &mut ShotScore = last;
                last.suggested = true;
            }
            scores.push(ShotScore {
                pts: frame.pts,
                difference: score,
                suggested: false,
            });
            prev = Some(p);
        }
    }
    Ok(scores)
}
/// CC-142. Decoded full-range RGB24 at 320 by 180. Average each 2×2
/// square in normalized BT.709 luma. A malformed frame produces no pixels.
pub const SAMPLES: usize = 160 * 90;
pub fn thumbnail(rgb: &[u8]) -> Vec<f32> {
    if rgb.len() != SAMPLES * 12 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(SAMPLES);
    for pair in rgb.chunks_exact(1920) {
        let (top, bottom) = pair.split_at(960);
        for (a, b) in top.chunks_exact(6).zip(bottom.chunks_exact(6)) {
            let sum =
                |i: usize| (a[i] as u32 + a[i + 3] as u32 + b[i] as u32 + b[i + 3] as u32) as f32;
            out.push((sum(0) * 0.2126 + sum(1) * 0.7152 + sum(2) * 0.0722) * (1. / 1020.));
        }
    }
    out
}
/// CC-142 / CC-144. Compare equally sized normalized planes. The f64 accumulator
/// is the CPU reference for the optional FP32 worker kernels.
pub fn delta(a: &[f32], b: &[f32]) -> f32 {
    if a.is_empty() || a.len() != b.len() {
        return f32::NAN;
    }
    (a.iter()
        .zip(b)
        .map(|(a, b)| (a - b).abs() as f64)
        .sum::<f64>()
        / a.len() as f64) as f32
}
/// CC-142. Delay decisions by one observation to reject short flashes and
/// sustained motion. Mark the preceding sample, never perform an edit here.
#[derive(Default)]
pub struct Peaks {
    prev: f32,
    baseline: f32,
    left: f32,
    chroma: Option<[[u32; 16]; 2]>,
}
impl Peaks {
    pub fn push(&mut self, now: f32, sensitivity: f32, rgb: &[u8]) -> bool {
        // CC-142.05. Luma alone misses changes between equally bright
        // colors. Compare two signed opponent-color distributions, sampled
        // at the same positions in each RGB thumbnail. Spread mass between
        // adjacent bins to avoid a hard cut from a one-code-value shift.
        // Preserve the raw luma difference in the published score.
        let mut evidence = now;
        if rgb.len() == SAMPLES * 12 {
            let mut bins = [[0u32; 16]; 2];
            for row in rgb.chunks_exact(960).step_by(2) {
                for pixel in row.chunks_exact(6) {
                    for (axis, channel) in [0, 2].into_iter().enumerate() {
                        let value =
                            (255 + usize::from(pixel[channel]) - usize::from(pixel[1])) * 15;
                        let bin = value / 510;
                        let fraction = (value % 510) as u32;
                        bins[axis][bin] += 510 - fraction;
                        if bin < 15 {
                            bins[axis][bin + 1] += fraction;
                        }
                    }
                }
            }
            if let Some(old) = self.chroma.replace(bins) {
                let difference: u32 = old
                    .iter()
                    .flatten()
                    .zip(bins.iter().flatten())
                    .map(|(a, b)| a.abs_diff(*b))
                    .sum();
                let chroma = difference as f32 / (4. * 510. * SAMPLES as f32);
                evidence = evidence.max(chroma);
            }
        } else {
            self.chroma = None;
        }
        let now = evidence;
        let threshold = (0.30 - 0.24 * sensitivity.clamp(0., 1.)).max(self.baseline * 2.6);
        let yes = self.prev > threshold && self.left < self.prev * 0.72 && now < self.prev * 0.72;
        self.baseline += 0.08 * (self.prev - self.baseline);
        self.left = self.prev;
        self.prev = now;
        yes
    }
}
