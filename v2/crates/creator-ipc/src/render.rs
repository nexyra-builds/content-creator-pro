//! CC-38 · Value types for the compositor. The offline file probe uses a
//! separate command and does not implement this protocol.

use crate::Fault;
use std::num::NonZeroU32;

/// CC-38 · Media policy for a single request, separate from cache availability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourcePolicy {
    Original,
    ProxyAllowed,
}

/// CC-38 · Preview and delivery must consume a shared, immutable composition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    Preview,
    Delivery,
}

/// CC-38 · The request envelope owns revision, project ID and lease.
/// The sequence interval is half open, measured in the declared tick rate.
/// Layout and profile IDs resolve only against this exact snapshot.
#[derive(Clone, Debug)]
pub struct RenderRequest {
    pub project_digest: [u8; 32],
    pub sequence_id: u128,
    pub ticks_per_second: NonZeroU32,
    pub start_tick: i64,
    pub end_tick: i64,
    pub layout_id: u128,
    pub source_policy: SourcePolicy,
    pub quality: Quality,
    pub output_profile: u128,
    pub seek_generation: u64,
}

impl RenderRequest {
    /// CC-38, CC-39 · Reject empty or reversed ranges and proxy delivery.
    pub fn validate(&self) -> Result<(), Fault> {
        if self.start_tick >= self.end_tick
            || (self.quality == Quality::Delivery && self.source_policy != SourcePolicy::Original)
        {
            return Err(Fault::InvalidInput);
        }
        Ok(())
    }
}

/// CC-38 · CPU surface layouts for the initial typed transport.
#[derive(Debug, Clone, Copy)]
pub enum PixelFormat {
    Rgba8,
    Rgba16Float,
}

/// CC-38 · Declare straight versus premultiplied channels at the worker boundary.
#[derive(Debug, Clone, Copy)]
pub enum AlphaMode {
    Opaque,
    Straight,
    Premultiplied,
}

/// CC-38 · Color metadata follows the frame, including range and transfer function.
#[derive(Debug, Clone, Copy)]
pub struct ColorTags {
    pub primaries: u16,
    pub transfer: u16,
    pub matrix: u16,
    pub full_range: bool,
}

/// CC-38 · Owned CPU bytes and sequence timing in the requested clock.
#[derive(Debug)]
pub struct VideoResult {
    pub seek_generation: u64,
    pub pts: i64,
    pub duration_ticks: NonZeroU32,
    pub width: NonZeroU32,
    pub height: NonZeroU32,
    pub stride_bytes: usize,
    pub pixel_format: PixelFormat,
    pub color: ColorTags,
    pub alpha: AlphaMode,
    pub pixels: Box<[u8]>,
}

impl VideoResult {
    /// CC-38.02, .06 · Check generation, presentation interval and bounded
    /// row access before handing off a frame. The exclusive end may equal the cut.
    ///
    /// ```rust
    /// use creator_ipc::{Fault, render::*};
    /// let mut request = RenderRequest {
    ///     project_digest: [1; 32], sequence_id: 1, ticks_per_second: 60.try_into().unwrap(),
    ///     start_tick: -1, end_tick: 1, layout_id: 2, source_policy: SourcePolicy::Original,
    ///     quality: Quality::Delivery, output_profile: 3, seek_generation: 9,
    /// };
    /// let mut frame = VideoResult {
    ///     seek_generation: 9, pts: -1, duration_ticks: 2.try_into().unwrap(),
    ///     width: 1.try_into().unwrap(), height: 2.try_into().unwrap(), stride_bytes: 8,
    ///     pixel_format: PixelFormat::Rgba16Float, alpha: AlphaMode::Straight,
    ///     color: ColorTags { primaries: 1, transfer: 1, matrix: 0, full_range: true },
    ///     pixels: Box::new([0; 16]),
    /// };
    /// assert_eq!(frame.validate(&request), Ok(()));
    /// request.seek_generation += 1;
    /// assert_eq!(frame.validate(&request), Err(Fault::StaleRequest));
    /// frame.seek_generation = request.seek_generation;
    /// for pts in [-2, 0, 1] {
    ///     frame.pts = pts;
    ///     assert_eq!(frame.validate(&request), Err(Fault::InvalidInput));
    /// }
    /// request.end_tick = i64::MAX;
    /// frame.pts = i64::MAX - 1;
    /// assert_eq!(frame.validate(&request), Err(Fault::InvalidInput));
    /// frame.pts -= 1;
    /// frame.stride_bytes = usize::MAX;
    /// assert_eq!(frame.validate(&request), Err(Fault::InvalidInput));
    /// frame.stride_bytes = 8;
    /// assert_eq!(frame.validate(&request), Ok(()));
    /// ```
    pub fn validate(&self, request: &RenderRequest) -> Result<(), Fault> {
        request.validate()?;
        if self.seek_generation != request.seek_generation {
            return Err(Fault::StaleRequest);
        }
        let end = self
            .pts
            .checked_add(i64::from(self.duration_ticks.get()))
            .ok_or(Fault::InvalidInput)?;
        if self.pts < request.start_tick || end > request.end_tick {
            return Err(Fault::InvalidInput);
        }
        let bpp = match self.pixel_format {
            PixelFormat::Rgba8 => 4,
            PixelFormat::Rgba16Float => 8,
        };
        let row = (self.width.get() as usize)
            .checked_mul(bpp)
            .ok_or(Fault::InvalidInput)?;
        let size = self.stride_bytes.checked_mul(self.height.get() as usize);
        if self.stride_bytes < row || size != Some(self.pixels.len()) {
            return Err(Fault::InvalidInput);
        }
        Ok(())
    }
}

/// CC-38, CC-41 · A channel layout lists ordered channel IDs. Float samples
/// are interleaved in that order and the start position is an audio sample.
#[derive(Debug)]
pub struct AudioResult {
    pub seek_generation: u64,
    pub first_sample: i64,
    pub sample_rate: NonZeroU32,
    pub channel_layout: Box<[u16]>,
    pub role_id: u128,
    pub samples: Box<[f32]>,
}

impl AudioResult {
    /// CC-38.03, .06 · Reject stale blocks, out-of-range sample positions,
    /// empty layouts, partial frames and invalid numeric samples.
    ///
    /// ```rust
    /// use creator_ipc::{Fault, render::*};
    /// let mut request = RenderRequest {
    ///     project_digest: [1; 32], sequence_id: 1, ticks_per_second: 90_000.try_into().unwrap(),
    ///     start_tick: -2, end_tick: 2, layout_id: 2, source_policy: SourcePolicy::ProxyAllowed,
    ///     quality: Quality::Preview, output_profile: 3, seek_generation: 9,
    /// };
    /// let mut audio = AudioResult {
    ///     seek_generation: 9, first_sample: -1, sample_rate: 48_000.try_into().unwrap(),
    ///     channel_layout: Box::new([1, 2]), role_id: 4, samples: Box::new([0.0; 6]),
    /// };
    /// // [-16/15, 16/15) admits exactly the three stereo frames at -1, 0 and 1.
    /// assert_eq!(audio.validate(&request), Ok(()));
    /// for first in [-2, 0] {
    ///     audio.first_sample = first;
    ///     assert_eq!(audio.validate(&request), Err(Fault::InvalidInput));
    /// }
    /// request.end_tick = 15;
    /// audio.first_sample = 6; // Sample 8 belongs to the next request.
    /// assert_eq!(audio.validate(&request), Err(Fault::InvalidInput));
    /// audio.first_sample = 5;
    /// assert_eq!(audio.validate(&request), Ok(()));
    /// request.seek_generation += 1;
    /// assert_eq!(audio.validate(&request), Err(Fault::StaleRequest));
    /// audio.seek_generation = request.seek_generation;
    /// request.ticks_per_second = 1.try_into().unwrap();
    /// request.end_tick = i64::MAX;
    /// audio.first_sample = i64::MAX - 1;
    /// assert_eq!(audio.validate(&request), Err(Fault::InvalidInput));
    /// audio.first_sample = 0;
    /// audio.samples[0] = f32::NAN;
    /// assert_eq!(audio.validate(&request), Err(Fault::InvalidInput));
    /// audio.samples = Box::new([0.0; 5]);
    /// assert_eq!(audio.validate(&request), Err(Fault::InvalidInput));
    /// ```
    pub fn validate(&self, request: &RenderRequest) -> Result<(), Fault> {
        request.validate()?;
        if self.seek_generation != request.seek_generation {
            return Err(Fault::StaleRequest);
        }
        if self.channel_layout.is_empty()
            || self.samples.is_empty()
            || !self.samples.len().is_multiple_of(self.channel_layout.len())
        {
            return Err(Fault::InvalidInput);
        }
        // A sample belongs to [start, end) iff its integer index belongs to
        // [ceil(start * rate), ceil(end * rate)). i64 × u32 fits in i128,
        // including negation for a Euclidean ceiling during negative preroll.
        let sample_edge = |tick: i64| {
            let scaled = i128::from(tick) * i128::from(self.sample_rate.get());
            -(-scaled).div_euclid(i128::from(request.ticks_per_second.get()))
        };
        let frames = self.samples.len() / self.channel_layout.len();
        let last = self
            .first_sample
            .checked_add(i64::try_from(frames - 1).map_err(|_| Fault::InvalidInput)?)
            .ok_or(Fault::InvalidInput)?;
        if i128::from(self.first_sample) < sample_edge(request.start_tick)
            || i128::from(last) >= sample_edge(request.end_tick)
            || !self.samples.iter().all(|sample| sample.is_finite())
        {
            return Err(Fault::InvalidInput);
        }
        Ok(())
    }
}
