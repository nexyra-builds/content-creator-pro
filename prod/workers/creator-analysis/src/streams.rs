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
/// retained across batch boundaries. Only progress uses quarter-second units.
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
    // CC-144. IOKit exposes a system-wide level, not per-app energy.
    // Never infer battery use from a missing sensor, UPS or a charging Mac.
    #[cfg(target_os = "macos")]
    let level = || -> Option<u8> {
        use core_foundation::{
            array::{CFArray, CFArrayRef},
            base::{CFType, CFTypeRef, TCFType},
            dictionary::{CFDictionary, CFDictionaryRef},
            number::CFNumber,
            string::CFString,
        };
        #[link(name = "IOKit", kind = "framework")]
        unsafe extern "C" {
            fn IOPSCopyPowerSourcesInfo() -> CFTypeRef;
            fn IOPSCopyPowerSourcesList(info: CFTypeRef) -> CFArrayRef;
            fn IOPSGetPowerSourceDescription(info: CFTypeRef, handle: CFTypeRef)
            -> CFDictionaryRef;
        }
        // SAFETY: Use the documented Copy/Get ownership rules. Each handle
        // is borrowed only while its parent snapshot and list remain live.
        unsafe {
            let info = IOPSCopyPowerSourcesInfo();
            if info.is_null() {
                return None;
            }
            let snapshot = CFType::wrap_under_create_rule(info);
            let list = IOPSCopyPowerSourcesList(snapshot.as_CFTypeRef());
            if list.is_null() {
                return None;
            }
            let sources = CFArray::<CFType>::wrap_under_create_rule(list);
            for handle in sources.iter() {
                let ptr =
                    IOPSGetPowerSourceDescription(snapshot.as_CFTypeRef(), handle.as_CFTypeRef());
                if ptr.is_null() {
                    continue;
                }
                let data = CFDictionary::<CFString, CFType>::wrap_under_get_rule(ptr);
                let text = |key: &str| data.find(&CFString::new(key))?.downcast::<CFString>();
                if text("Type") != Some(CFString::new("InternalBattery"))
                    || text("Power Source State") != Some(CFString::new("Battery Power"))
                {
                    continue;
                }
                let number = |key: &str| {
                    data.find(&CFString::new(key))?
                        .downcast::<CFNumber>()?
                        .to_i64()
                };
                let current = number("Current Capacity")?;
                let max = number("Max Capacity")?;
                if max > 0 && (0..=max).contains(&current) {
                    return Some((current.checked_mul(100)? / max) as u8);
                }
            }
            None
        }
    };
    #[cfg(target_os = "macos")]
    let initial = level();
    let wall = Instant::now();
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
    let mut times = [0i64; 32];
    let mut prev_time = None;
    let mut candidates = vec![None::<(u64, u8)>; BINS * 16];
    let mut flush = |batch: &[Vec<u8>], times: &[i64], v: &mut Video| -> Result<(), String> {
        if batch.is_empty() {
            return Ok(());
        }
        if cancel.load(Acquire) {
            return Err("Analysis cancelled.".into());
        }
        let frames = pool.convert(batch)?;
        let mut scores = [0.; 32];
        let mut start = 0;
        let mut run = Vec::with_capacity(33);
        while start < frames.len() {
            run.clear();
            if start == 0
                && prev_time.is_some_and(|t| times[0] > t)
                && let Some(p) = prev.as_deref()
            {
                run.push(p);
            }
            let first = start + usize::from(run.is_empty());
            run.push(frames[start].as_slice());
            start += 1;
            while start < frames.len() && times[start] > times[start - 1] {
                run.push(frames[start].as_slice());
                start += 1;
            }
            if cancel.load(Acquire) {
                return Err("Analysis cancelled.".into());
            }
            if start > first {
                let values = scorer.score(&run);
                scores[first..start].copy_from_slice(&values[..start - first]);
            }
        }
        for (index, ((frame, rgb), &pts)) in frames.into_iter().zip(batch).zip(times).enumerate() {
            let prior = prev_time.replace(pts);
            if prior.is_some_and(|t| pts <= t) {
                prev = None;
                peaks = Peaks::default();
            }
            if cancel.load(Acquire) {
                return Err("Analysis cancelled.".into());
            }
            let mut score = scores[index];
            // CC-144. Resolve uncertain decisions in f64 on the original
            // planes before committing any marker or advancing history.
            if scorer.route.selected != "CPU"
                && let Some(p) = prev.as_ref()
                && peaks.borderline(score)
            {
                score = creator_compute::cc_142::delta(&frame, p);
            }
            let point = bin(pts.max(0) as u64, 1_000_000, d);
            v.motion[point] = v.motion[point].max(score);
            peaks.push(score, 0.6, rgb);
            if let (Some(t), Some(level)) = (prior, peaks.minimum)
                && t >= 0
            {
                let time = t as u64;
                // Keep the strongest peak per subdivision on very long sources.
                let index = (time as u128 * candidates.len() as u128 / (u128::from(d) * 1000))
                    .min((candidates.len() - 1) as u128) as usize;
                if candidates[index].is_none_or(|(_, old)| level < old) {
                    candidates[index] = Some((time, level));
                }
            }
            v.frames += 1;
            prev = Some(frame);
        }
        Ok(())
    };
    creator_streams::video(path, decode, max_pixels, cancel.clone(), |rgb, pts| {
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
        times[filled] = pts;
        batch[filled].clear();
        batch[filled].extend_from_slice(rgb);
        filled += 1;
        n += 1;
        if filled == batch.len() {
            flush(&batch, &times, &mut v)?;
            filled = 0;
        }
        counts.video.store(
            (pts.max(0) as u64) / (1_000_000 / VIDEO_FPS as u64) + 1,
            Relaxed,
        );
        counts.update(&mut last, || Series::Motion(v.motion.clone()))
    })?;
    flush(&batch[..filled], &times, &mut v)?;
    v.shots = candidates.into_iter().flatten().collect();
    for &(time, level) in &v.shots {
        if level <= 60 {
            let mark = bin(time, 1_000_000, d) as u16;
            if v.markers.last() != Some(&mark) {
                v.markers.push(mark);
            }
            v.changes += 1;
        }
    }
    scorer.route.video_wall_ms = Some(wall.elapsed().as_millis() as u64);
    #[cfg(target_os = "macos")]
    {
        scorer.route.battery_percent = initial.zip(level());
    }
    v.route = scorer.route;
    Ok(v)
}
