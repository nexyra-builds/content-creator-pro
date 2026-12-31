//! CC-04, CC-43, CC-44, CC-45, CC-84, CC-131, CC-134, CC-142.
//! Pull-based analysis decoders. Call on a scheduled blocking worker only.
//! Bounded reads and pipe backpressure keep memory independent of duration.
//! The sampled streams are for analysis and never replace delivery media.
#![forbid(unsafe_code)]

mod cache;
mod decoder;
pub use cache::Cache;
use std::{
    path::Path,
    sync::{Arc, atomic::AtomicBool},
};

pub const VIDEO_WIDTH: usize = 320;
pub const VIDEO_HEIGHT: usize = 180;
pub const VIDEO_FPS: usize = 4;
pub const VIDEO_BYTES: usize = VIDEO_WIDTH * VIDEO_HEIGHT * 3;
pub const AUDIO_RATE: usize = 16_000;
pub const AUDIO_BYTES: usize = 4096 * 4;

/// CC-43, CC-44, CC-142. Every callback borrows exactly one 320×180
/// RGB24 image (172,800 bytes) and its presentation time in microseconds.
/// max_pixels bounds the admitted full-size coded frame before scaling.
/// Discard provisional results on error, including a missing video track.
pub fn video(
    path: &Path,
    threads: usize,
    max_pixels: u64,
    cancel: Arc<AtomicBool>,
    receive: impl FnMut(&[u8], i64) -> Result<(), String>,
) -> Result<(), String> {
    decoder::stream(
        decoder::Kind::Video { max_pixels },
        path,
        threads,
        cancel,
        receive,
    )
}

/// CC-44, CC-115, CC-119. Mono 16 kHz IEEE f32 little-endian. Each full
/// chunk contains 4,096 samples. The last chunk can be shorter and is
/// always sample-aligned. Discard provisional results on stream errors.
pub fn audio(
    path: &Path,
    threads: usize,
    cancel: Arc<AtomicBool>,
    mut receive: impl FnMut(&[u8]) -> Result<(), String>,
) -> Result<(), String> {
    decoder::stream(decoder::Kind::Audio, path, threads, cancel, |data, _| {
        receive(data)
    })
}
