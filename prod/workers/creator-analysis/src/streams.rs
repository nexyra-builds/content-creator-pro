//! CC-44 CC-45 CC-119 CC-142 CC-144. Bounded streams reduce each input
//! into fit-to-view bins and one cover. Originals stay outside the result.
use crate::{batch::Pool, route::Scorer, send};
use creator_analysis::{Audio, BINS, Event, Series, Video};
use creator_compute::cc_142::Peaks;
use creator_streams::{AUDIO_RATE, VIDEO_FPS};
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering::*},
    },
    time::{Duration, Instant},
};
#[derive(Default)]
pub struct Counts {
    video: AtomicU64,
    audio: AtomicU64,
}
impl Counts {
    fn update(&self, last: &mut Instant, series: impl FnOnce() -> Series) -> Result<(), String> {
        if last.elapsed() >= Duration::from_millis(200) {
            *last = Instant::now();
            send(Event::Progress {
                video: self.video.load(Relaxed),
                audio: self.audio.load(Relaxed),
                series: series(),
            })?;
        }
        Ok(())
    }
}
fn bin(n: u64, rate: usize, d: u64) -> usize {
    ((n as u128 * 1000 * BINS as u128 / (d as u128 * rate as u128)).min((BINS - 1) as u128))
        as usize
}
/// CC-119. Preserve absolute peaks, including values over unity. Use f64
/// for the square sum. One pass, no time-sized sample or waveform vector.
pub fn audio(
    path: &Path,
    d: u64,
    cancel: Arc<AtomicBool>,
    counts: &Counts,
) -> Result<Audio, String> {
    let mut out = Audio {
        peaks: vec![0.; BINS],
        ..Default::default()
    };
    let mut squares = 0f64;
    let mut last = Instant::now();
    let mut slot = 0;
    let mut next_boundary = 0;
    creator_streams::audio(path, 1, cancel, |bytes| {
        for frame in bytes.chunks_exact(4) {
            let sample = f32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]).abs();
            if !sample.is_finite() {
                return Err("Non-finite audio samples.".into());
            }
            // CC-119. Compute a boundary once per occupied bin. The ceiling
            // gives the first sample at the next bin even for fractional
            // durations. Decoder padding after the end stays in the last bin.
            if out.samples >= next_boundary {
                slot = bin(out.samples, AUDIO_RATE, d);
                next_boundary = if slot == BINS - 1 {
                    u64::MAX
                } else {
                    ((slot + 1) as u128 * d as u128 * AUDIO_RATE as u128)
                        .div_ceil(1000 * BINS as u128)
                        .min(u64::MAX as u128) as u64
                };
            }
            out.peaks[slot] = out.peaks[slot].max(sample);
            out.peak = out.peak.max(sample);
            squares += f64::from(sample).powi(2);
            out.samples += 1;
        }
        counts.audio.store(out.samples, Relaxed);
        counts.update(&mut last, || Series::Peaks(out.peaks.clone()))
    })?;
    out.rms = (squares / out.samples.max(1) as f64).sqrt() as f32;
    Ok(out)
}
/// CC-142. Each conversion batch is ordered, with the last normalized plane
/// retained as predecessor across batch boundaries. Elapsed times are on the
/// 4 Hz analysis grid, never represented as original frame-accurate timestamps.
pub fn video(
    path: &Path,
    d: u64,
    cancel: Arc<AtomicBool>,
    counts: &Counts,
    decode: usize,
    convert: usize,
    max_pixels: u64,
    mut scorer: Scorer,
) -> Result<Video, String> {
    let pool = Pool::new(convert);
    let mut v = Video {
        motion: vec![0.; BINS],
        pool: pool.name(),
        ..Default::default()
    };
    // CC-45. Retain the high-water number of RGB buffers, no more than
    // one 32-frame batch. Small inputs only allocate what they actually use.
    let mut batch: [Vec<u8>; 32] = std::array::from_fn(|_| Vec::new());
    let mut filled = 0;
    let mut n = 0u64;
    let mut best_detail = 0u64;
    let mut prev = None::<Vec<f32>>;
    let mut peaks = Peaks::default();
    let mut last = Instant::now();
    let mut flush = |batch: &[Vec<u8>], v: &mut Video| -> Result<(), String> {
        if batch.is_empty() {
            return Ok(());
        }
        if cancel.load(Acquire) {
            return Err("Analysis cancelled.".into());
        }
        for (frame, rgb) in pool.convert(batch)?.into_iter().zip(batch) {
            if cancel.load(Acquire) {
                return Err("Analysis cancelled.".into());
            }
            let score = prev.as_ref().map_or(0., |p| scorer.score(&frame, p));
            let point = bin(v.frames, VIDEO_FPS, d);
            v.motion[point] = v.motion[point].max(score);
            if peaks.push(score, 0.6, rgb) {
                let mark = bin(v.frames.saturating_sub(1), VIDEO_FPS, d) as u16;
                if v.markers.last() != Some(&mark) {
                    v.markers.push(mark);
                }
                v.changes += 1;
            }
            v.frames += 1;
            prev = Some(frame);
        }
        Ok(())
    };
    creator_streams::video(path, decode, max_pixels, cancel.clone(), |rgb| {
        // CC-44. Prefer a representative, detailed frame over a blank
        // opening slate. A decimated gradient estimate needs no extra image.
        let detail = rgb
            .chunks_exact(960)
            .step_by(4)
            .map(|row| {
                row[1..]
                    .iter()
                    .step_by(12)
                    .zip(row[13..].iter().step_by(12))
                    .map(|(a, b)| u64::from(a.abs_diff(*b)))
                    .sum::<u64>()
            })
            .sum::<u64>();
        if n == 0 || detail > best_detail {
            best_detail = detail;
            v.cover.clear();
            v.cover.extend_from_slice(rgb);
        }
        batch[filled].clear();
        batch[filled].extend_from_slice(rgb);
        filled += 1;
        n += 1;
        if filled == batch.len() {
            flush(&batch, &mut v)?;
            filled = 0;
        }
        counts.video.store(n, Relaxed);
        counts.update(&mut last, || Series::Motion(v.motion.clone()))
    })?;
    flush(&batch[..filled], &mut v)?;
    v.route = scorer.route;
    Ok(v)
}
