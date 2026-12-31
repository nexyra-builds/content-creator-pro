//! CC-04 CC-44 CC-45 CC-54 CC-84 CC-119 CC-131–CC-135 CC-142 CC-144.
//! Typed stream protocol between a local controller and an expendable process.
//! Never pass a decoder buffer through the UI thread or keep a list of every frame.
#![deny(unsafe_op_in_unsafe_fn)]
mod contain;
mod supervisor;
use creator_resources::Budget;
pub use creator_streams::{AUDIO_RATE, VIDEO_FPS};
use serde::{Deserialize, Serialize};
pub use supervisor::{Client, Live, Outcome, Progress, calibrate, probe};
pub const BINS: usize = 640;
pub const WIRE: &str = "ccp-analysis/3";
pub const MIB: u64 = 1024 * 1024;
/// CC-45. Reserve decoder surfaces first. Budget changes govern future requests.
pub fn cache_limit(b: Budget) -> usize {
    b.cache_bytes.min(128 * MIB) as usize
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Route {
    pub device: Option<String>,
    pub selected: String,
    pub reason: String,
    pub cpu_ns: u64,
    pub device_ns: Option<u64>,
    #[serde(default)]
    pub warmup_ns: Option<u64>,
    #[serde(default)]
    pub mlx_peak_bytes: Option<usize>,
    #[serde(default)]
    pub battery_percent: Option<(u8, u8)>,
    #[serde(default)]
    pub video_wall_ms: Option<u64>,
}
/// CC-45 / CC-132 / CC-142. Times cover equal RGB conversion and ordered
/// scene-scoring batches, not decoding, playback, or the user's project.
pub const PROFILE_LEVELS: [u8; 9] = [20, 30, 40, 50, 60, 70, 80, 90, 100];
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub settings: creator_resources::Settings,
    pub workers: usize,
    pub baseline_ns: u64,
    pub elapsed_ns: u64,
    pub route: Route,
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Audio {
    pub samples: u64,
    pub peaks: Vec<f32>,
    pub peak: f32,
    pub rms: f32,
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Video {
    pub frames: u64,
    pub motion: Vec<f32>,
    /// Source microseconds and first matching sensitivity percentage.
    pub shots: Vec<(u64, u8)>,
    pub markers: Vec<u16>,
    pub changes: u64,
    pub pool: String,
    pub route: Route,
    /// CC-44. One display image per summary, excluded from CLI diagnostics.
    // CC-44. Raw bytes follow the header, keeping binary data out of JSON.
    #[serde(skip)]
    pub cover: Vec<u8>,
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Report {
    pub video: Option<Video>,
    pub audio: Option<Audio>,
    pub notes: Vec<String>,
    pub parallel: bool,
    pub threads: usize,
    pub elapsed_ms: u64,
}
#[derive(Debug, Serialize, Deserialize)]
pub enum Event {
    Runtime(Route),
    Calibrated(Vec<Profile>),
    Progress {
        video: u64,
        audio: u64,
        series: Series,
    },
    Finished(Report),
    Error(String),
}
/// CC-44. Exactly one fixed-size lane per progress event. These are
/// provisional, never written into the cache or used for editing decisions.
#[derive(Debug, Serialize, Deserialize)]
pub enum Series {
    Motion(Vec<f32>),
    Peaks(Vec<f32>),
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Packet {
    pub version: String,
    pub event: Event,
}
impl Report {
    /// CC-34 / CC-45. The cache stores a small JSON header followed by RGB bytes.
    /// No user-controlled size fields determine the allowed binary tail.
    pub fn packed(&self) -> Option<Vec<u8>> {
        let mut data = serde_json::to_vec(self).ok()?;
        data.push(b'\n');
        if let Some(v) = &self.video {
            data.extend_from_slice(&v.cover);
        }
        Some(data)
    }
    /// CC-34 / CC-45. Validate the same report format on cache and project reads.
    pub fn unpack(data: &[u8]) -> Option<Self> {
        let split = data.iter().position(|&b| b == b'\n')?;
        let mut value: Self = serde_json::from_slice(&data[..split]).ok()?;
        let pixels = &data[split + 1..];
        match &mut value.video {
            Some(v) if pixels.len() == creator_streams::VIDEO_BYTES => v.cover = pixels.to_vec(),
            None if pixels.is_empty() => (),
            _ => return None,
        }
        value.valid().then_some(value)
    }
    /// CC-04. Cap and validate the response before caching or handing it to Iced.
    pub fn valid(&self) -> bool {
        let series = |v: &[f32]| v.len() == BINS && v.iter().all(|f| f.is_finite() && *f >= 0.);
        (self.audio.is_some() || self.video.is_some())
            && self.audio.as_ref().is_none_or(|a| {
                a.samples > 0 && series(&a.peaks) && a.peak.is_finite() && a.rms.is_finite()
            })
            && self.video.as_ref().is_none_or(|v| {
                v.frames > 0
                    && series(&v.motion)
                    && v.cover.len() == 320 * 180 * 3
                    && v.shots.len() <= BINS * 16
                    && v.shots.iter().all(|&(_, s)| s <= 100)
                    && v.shots.windows(2).all(|pair| pair[0].0 < pair[1].0)
                    && v.markers.len() <= BINS
                    && v.markers.iter().all(|&p| (p as usize) < BINS)
            })
    }
}
