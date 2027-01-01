//! CC-04 · Provisional typed boundaries for the Jira work packages.
//! These are in-process design contracts, not validated wire messages, durable schemas,
//! provider secrets, or authorization mechanisms. The owning tickets define further
//! invariants. Keep native handles and platform SDK types on the worker side.
#![forbid(unsafe_code)]
pub use std::{
    num::NonZeroU32,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

/// CC-01 · SHA-256 identity of a byte stream.
pub type Digest = [u8; 32];
/// CC-01 · Reproducible inventory entry.
#[derive(Clone, PartialEq)]
pub struct FileRecord {
    pub path: PathBuf,
    pub sha256: Digest,
    pub bytes: u64,
}
/// CC-02 · Source requirement, designated owner and acceptance tickets.
pub struct RequirementLink {
    pub requirement: String,
    pub owner: String,
    pub gates: Vec<String>,
}
/// CC-02 · Durable evidence from an earlier run, never fabricated at review time.
pub struct Proof {
    pub ticket: String,
    pub build: Digest,
    pub platform: Platform,
    pub record: FileRecord,
    pub reviewer: String,
}
/// CC-279 · Explicit release disposition, including outstanding evidence.
pub enum Review {
    Blocked(Vec<String>),
    Pending(Vec<String>),
    Accepted(Vec<Proof>),
}
/// CC-04 · Out-of-process service identity.
#[derive(Clone, Copy, Debug)]
pub enum WorkerKind {
    Capture,
    Render,
    Analysis,
    Animation,
    Mlx,
}
/// CC-04 · Correlation fields and bounded execution deadline.
pub struct WorkerRequest {
    /// CC-45 / CC-134. A submitted command owns one resource demand.
    /// Its owner resubmits it if admission is deferred.
    pub class: WorkClass,
    pub demand: ResourceBudget,
    pub generation: u64,
    pub version: u16,
    pub worker: WorkerKind,
    pub job: JobHandle,
    pub deadline: SystemTime,
    pub stage: Stage,
}
/// CC-04 · Negotiated service identity and readiness.
pub struct WorkerReport {
    pub version: u16,
    pub worker: WorkerKind,
    pub binary: Digest,
    pub ready: bool,
    pub capabilities: Vec<Capability>,
}
/// CC-05 · Measured frame and sample positions from existing artifacts.
pub struct TimingReport {
    pub artifact: FileRecord,
    pub frames: u64,
    pub frame_rate: Rate,
    pub sample_rate: NonZeroU32,
    pub onsets: Vec<Timestamp>,
}
/// CC-06 · No entitlements, artificial quotas or plan gates.
pub enum AccessDecision {
    Available,
    /// CC-06.08. Retain the operation until resources return or the owner cancels.
    Deferred(String),
    NeedsDevice(String),
    NeedsPermission(String),
    Unavailable(String),
}
/// CC-09 · Native deployment targets with separate Apple architectures.
pub enum Platform {
    LinuxX64,
    WindowsX64,
    MacArm64,
    MacX64,
}
/// CC-09 · Pinned source and build inputs for one target.
pub struct BuildSpec {
    pub target: Platform,
    pub version: String,
    pub commit: String,
    pub toolchain: String,
    pub lockfile: Digest,
}
/// CC-10 · Redistribution and credit record.
#[derive(Clone, PartialEq)]
pub struct Credit {
    pub work: Digest,
    pub author: String,
    pub license: String,
    pub notice: String,
    pub source: String,
}
/// CC-11 · One isolated native staging tree.
pub struct Payload {
    pub build: BuildSpec,
    pub root: PathBuf,
    pub files: Vec<FileRecord>,
}
/// CC-13 · Platform-specific package coupled to the exact build.
pub struct Package {
    pub build: BuildSpec,
    pub container: FileRecord,
    pub signatures: Vec<FileRecord>,
}
/// CC-16 · Protected signing identity reference without key material.
pub struct SignerRef(pub String);

/// CC-26 · Positive rational ticks per second or dimensionless rate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rate {
    pub numerator: NonZeroU32,
    pub denominator: NonZeroU32,
}
/// CC-26 · Integer position with its own clock basis.
#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timestamp {
    pub ticks: i64,
    pub rate: Rate,
}
/// CC-26 · Explicit conversion policy at a sink.
pub enum Rounding {
    Floor,
    Ceiling,
    NearestEven,
    ExactOnly,
}
/// CC-27 · Half-open span in a shared clock.
#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeSpan {
    pub start: Timestamp,
    pub end_exclusive: Timestamp,
}
/// CC-27 · Immutable media identity independent of its current location.
#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SourceId(pub Digest);
/// CC-27 · Timeline instance distinct from every reuse of the same source.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ClipId(pub u128);
/// CC-84.02. Original stream characteristics travel with the asset identity.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StreamInfo {
    pub index: u32,
    pub kind: String,
    pub codec: String,
    pub time_base_num: u32,
    pub time_base_den: u32,
    /// CC-214. Exact stream length in native ticks when the container provides it.
    #[serde(default)]
    pub duration_ts: Option<u64>,
    pub width: u32,
    pub height: u32,
    pub frame_rate_num: u32,
    pub frame_rate_den: u32,
    pub sample_rate: u32,
    pub channels: u32,
    pub rotation: i32,
    pub alpha: bool,
    /// Source alpha interpretation. None means the container did not declare it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub premultiplied: Option<bool>,
}

/// CC-32 / CC-50. Saved probe output never grants access to a media path.
#[derive(Clone, PartialEq)]
pub struct MediaMetadata {
    pub format: String,
    pub duration_ms: u64,
    pub width: u32,
    pub height: u32,
}
/// CC-27 · Authorized local file and track inventory.
#[derive(Clone, PartialEq)]
pub struct MediaSource {
    pub id: SourceId,
    /// CC-30 / CC-36 / CC-84. Original display label, independent of a relocated
    /// storage path. Older snapshots may omit it; this never grants file access.
    pub display_name: Option<String>,
    pub original: FileRecord,
    pub streams: Vec<StreamDescriptor>,
    pub metadata: Option<MediaMetadata>,
    /// CC-35.03. Version-one sampled fingerprint for candidate narrowing.
    /// Full SHA-256 remains authoritative; older projects may omit this hint.
    pub sampled_sha256: Option<Digest>,
}
/// CC-35.01–05. Inspect does not grant permission to read stored media.
/// Locate and Folder are explicit grants from the native picker.
pub enum RelinkAction<'a> {
    Inspect,
    Locate(&'a Path),
    Folder(&'a Path),
    Verify(&'a RelinkCandidate),
}
/// CC-35.02–05. A preview describes observed bytes, never an inferred match.
#[derive(Clone)]
pub struct RelinkCandidate {
    pub original_id: SourceId,
    pub file: FileRecord,
    pub metadata: Option<MediaMetadata>,
    pub sampled_sha256: Digest,
    pub verified: bool,
}
/// CC-35.01–05. Search outcomes keep ambiguous and inaccessible originals visible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelinkState {
    Ready,
    Missing,
    Changed,
    Inaccessible,
    Ambiguous,
    Matched,
}
/// CC-35.02, .06. Only a fresh Verify returns a detached replacement;
/// applying it still requires the project's revision-checked undo command.
#[derive(Clone)]
pub struct RelinkReport {
    pub state: RelinkState,
    pub candidates: Vec<RelinkCandidate>,
    pub replacement: Option<MediaSource>,
    pub notices: Vec<String>,
}
/// CC-27 · One placement of an original interval.
#[derive(Clone, PartialEq)]
pub struct Occurrence {
    pub id: ClipId,
    pub source: SourceId,
    pub stream: u32,
    pub original: TimeSpan,
    pub sequence: TimeSpan,
}
/// CC-28 · One mapping interval. Descending endpoints represent reverse, equal endpoints a hold.
#[derive(Clone, PartialEq)]
pub struct TimeSegment {
    pub sequence: TimeSpan,
    pub from: Timestamp,
    pub to: Timestamp,
    pub knots: Vec<(Timestamp, Timestamp)>,
}
/// CC-28 · Forward and inverse lookup inputs.
#[derive(Clone, PartialEq)]
pub struct TimeMap {
    pub clip: ClipId,
    pub segments: Vec<TimeSegment>,
}
/// CC-29.01–04. Role belongs to a particular placement, never a source.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum AttachmentRole {
    #[default]
    Generic,
    Scene,
    Camera,
    Narration,
    Mask,
    Cursor,
    Word,
    Label,
    Focus,
    Sound,
}

/// CC-29.03 / CC-28.06. Both modes follow the trigger. An output-time
/// effect keeps its authored length when its parent changes speed.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum AttachmentTiming {
    #[default]
    Source,
    Output,
}

/// CC-29.01–06. Legacy links are manual. Only explicitly managed children
/// may be removed without a decision. A mix index binds one specific lane.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct AttachmentPolicy {
    pub role: AttachmentRole,
    pub generated: bool,
    pub timing: AttachmentTiming,
    pub mix_lane: Option<u32>,
}

/// CC-29 · Optional parent distinguishes linked and fixed-time placements.
#[derive(Clone, PartialEq)]
pub struct Attachment {
    pub policy: AttachmentPolicy,
    pub child: ClipId,
    pub parent: Option<ClipId>,
    pub offset: Timestamp,
}
/// CC-30 · Optimistic concurrency token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Revision(pub u64);
/// CC-30.02–04. Authored gain reduction, in dB below the unducked level.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DuckingSettings {
    pub reduction_db: f32,
    pub attack_ms: u32,
    pub release_ms: u32,
}

/// CC-30.02. Ordered instances, including disabled adjustments.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProjectEffect {
    pub target: ClipId,
    pub effect: String,
    pub version: String,
    pub enabled: bool,
    pub parameters: std::collections::BTreeMap<String, f32>,
}

/// CC-30.04. A manual decision may have no model. Keep both identity
/// and version for model-generated decisions, even on another machine.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationDecision {
    pub target: ClipId,
    pub operation: String,
    pub model_id: Option<String>,
    pub model_version: Option<String>,
    pub choice: String,
    pub pinned: bool,
}

/// CC-119. Fade handles in project samples at authoring time. Retain the
/// original source interval so a seek, trim or split samples the same curve.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClipMix {
    pub muted: bool,
    pub solo: bool,
    pub pan: i16,
    pub envelope: Option<ClipFades>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClipFades {
    pub offset: i64,
    pub span: i64,
    pub duration: i64,
    pub fade_in: i64,
    pub fade_out: i64,
}

/// CC-81/82/85. Half-open source and destination spans in 48 kHz ticks.
/// Bit 0 targets picture, bit 1 targets sound. A linked placement has both.
/// Bit 2 alone is a still overlay on the Graphics row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Splice {
    pub id: u64,
    pub source: Digest,
    pub offset: i64,
    pub start: i64,
    pub len: i64,
    pub lanes: u8,
    /// CC-119. Missing values preserve the original main row and unity gain.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gain: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mix: Option<ClipMix>,
    /// CC-87. Original duration at 48 kHz. Missing means normal speed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_len: Option<i64>,
    /// CC-85 / CC-87. A separately placed embedded soundtrack, never a voice-over.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paired_audio: Option<u64>,
}

/// CC-118/119. Half-open source ticks on one specific audio occurrence.
/// Gains in percent for speech, background, low noise and high noise.
/// The schema version pins the separator and reconstruction order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AcousticEdit {
    pub clip: u64,
    pub start: i64,
    pub end: i64,
    pub gains: [u8;4],
    /// CC-118. Split interview channels can carry different voices during
    /// the same turn. Missing means both use the first percentage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub right_speech: Option<u8>,
    /// CC-118. Optional stereo gains for the five speech bands and
    /// three residual pairs, in render order. No voice profiles or PCM.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bands: Option<[u8;16]>,
    /// CC-118. Retired event estimates for this interval (bit 0 burst,
    /// bit 1 impact, bit 2 residual noise). Gains fully define playback.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed_events: Option<u8>,
}

/// CC-82.06. The inverse of a timeline edit in a portable packet.
/// Never includes a path, media bytes, a nested inverse or a device grant.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimelineInverse {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shots:Vec<([u8;32],u64,bool)>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub buses: std::collections::BTreeMap<u32, (String, bool)>,
    #[serde(default)]
    pub chapters:Vec<Chapter>,
    #[serde(default)]
    pub connections:std::collections::BTreeMap<u64,u64>,
    /// CC-82/102. Reconstruct the previous timeline and composition together.
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub composition:Option<(LayoutBook,CompositionLayout,Option<CaptionStyle>,std::collections::BTreeMap<u64,(String,i16,i16,u16,Option<u32>)>)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub acoustic: Vec<AcousticEdit>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transitions: Vec<Transition>,
    pub splices: Option<Vec<Splice>>,
    pub captions: Vec<SubtitleTrack>,
    pub effects: Vec<ProjectEffect>,
    pub automation: Vec<AutomationDecision>,
    pub audio_rows: u32,
    pub track_types: std::collections::BTreeMap<u32, String>,
    pub layer_labels: std::collections::BTreeMap<u64, String>,
}

/// CC-147.03. Editable source only. This is never a runtime pin or a render grant.
#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneSources {
    /// Folder-relative media keyed by portable path. Omit empty maps so
    /// pre-resource source digests and old project revisions remain valid.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub resources: std::collections::BTreeMap<String, String>,
    pub files: std::collections::BTreeMap<String, String>,
    pub active: String,
    pub scene: Option<String>,
}

/// CC-146/156. Authored inputs and provenance, never a permission to execute.
#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneBinding {
    pub sources: SceneSources,
    pub runtime_digest: Digest,
    pub source_digest: Digest,
    pub output_digest: Digest,
    pub verification_id: String,
    pub output_id: String,
    pub frames: u64,
    pub fps: u32,
    pub fps_denominator: u32,
    pub native_fps: u32,
    pub timing: String,
    pub width: u32,
    pub height: u32,
    pub source_revision: u64,
}


/// CC-213. Output options are data only, never file paths or commands.
#[derive(Debug,Clone,Default,PartialEq,serde::Serialize,serde::Deserialize)]
pub struct DeliveryDraft {
    pub fields:std::collections::BTreeMap<String,String>,
    pub match_recording:bool,
}
/// CC-92/93. Source ticks on one occurrence. Targets are basis points of
/// the composed picture, before captions and preview-only inspection zoom.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CameraMove {
    /// New parallax moves belong to their clip. Older moves animate the stack.
    /// Preserve an absent field separately from explicit false so CC-32 can
    /// reproduce the original bytes of both snapshots and embedded undo data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer_only: Option<bool>,
    /// Absent on legacy, interval-fitted moves. New scans use projected
    /// camera speed independently of source playback and selection length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scan_speed: Option<u16>,
    /// Use the authored interval to time the entire Ken Burns path or Focus return.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fit_highlight: Option<bool>,
    /// Hold at each target, in 48 kHz timeline ticks. Omit for the original
    /// selection-length Focus or uninterrupted Ken Burns schedule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pause_ticks: Option<i64>,
    /// Background, middle and foreground. Travel at 1920px, zoom %, blur.
    pub depth: [[u16;3];3],
    /// Virtual camera over front-facing planes. Distances in camera units.
    pub perspective: bool,
    pub distance: [u16;3],
    pub travel: u16,
    pub grain: u16,
    pub warmth: i16,
    pub overscan: u16,
    pub start: i64,
    pub end: i64,
    pub mode: CameraMode,
    pub curve: CameraCurve,
    pub points: Vec<[u16; 2]>,
    pub zoom: u16,
    pub speed: u16,
    pub shape: CameraShape,
    pub size: [u16; 2],
    pub ink: [u8; 3],
    pub glow: bool,
    pub fade: bool,
    pub vignette: bool,
    pub tint: [u8; 3],
    pub opacity: u16,
    pub blur: u16,
}
#[derive(Debug, Copy, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum CameraMode { Focus, KenBurns, Parallax }
#[derive(Debug, Copy, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum CameraCurve { Linear, Smooth, Spline }
#[derive(Debug, Copy, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum CameraShape { None, Circle, Square, Rectangle }
impl Default for CameraMove {
    fn default() -> Self {
        Self {
            layer_only:Some(false),scan_speed:None,fit_highlight:None,pause_ticks:None,perspective:false,distance:[1500,500,0],travel:150,grain:0,warmth:0,
            depth:[[20,102,0],[60,108,0],[150,118,0]], overscan:110,
            start: 0, end: 0, mode: CameraMode::Focus, curve: CameraCurve::Smooth,
            points: Vec::new(), zoom: 200, speed: 100, shape: CameraShape::None,
            size: [1600, 1100], ink: [50, 229, 248], glow: false, fade: true,
            vignette: false, tint: [0; 3], opacity: 60, blur: 0,
        }
    }
}
/// CC-102. Alternative layouts share media and the current splice timeline.
#[derive(Debug,Clone,Default,PartialEq,serde::Serialize,serde::Deserialize)]
pub struct CompositionLayout {
    #[serde(default, skip_serializing_if="std::collections::BTreeMap::is_empty")]
    pub camera: std::collections::BTreeMap<u64, Vec<CameraMove>>,
    #[serde(default)]
    pub variant:u64,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub delivery:Option<DeliveryDraft>,
    pub size:[u32;2],
    pub caption:[u8;2],
    pub frame:Option<FrameRecipe>,
    pub poses:std::collections::BTreeMap<u64,CanvasPose>,
    pub focus:std::collections::BTreeMap<u64,(i64,i64,[u16;4],u16,bool)>,
}
#[derive(Debug,Clone,Default,PartialEq,serde::Serialize,serde::Deserialize)]
pub struct LayoutBook {
    /// Parallax group keyed by the first allocated graphics row, back to front.
    #[serde(default, skip_serializing_if="std::collections::BTreeMap::is_empty")]
    pub parallax: std::collections::BTreeMap<u32,Vec<u32>>,
    #[serde(default, skip_serializing_if="std::collections::BTreeMap::is_empty")]
    pub camera: std::collections::BTreeMap<u64, Vec<CameraMove>>,
    #[serde(default)]
    pub variant:u64,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub delivery:Option<DeliveryDraft>,
    pub size:[u32;2],
    pub caption:[u8;2],
    pub saved:Vec<CompositionLayout>,
}
/// CC-101. Percentages are relative to the short edge of the delivery frame.
#[derive(Debug,Clone,Default,PartialEq,serde::Serialize,serde::Deserialize)]
pub struct FrameRecipe {
    pub kind:u8,pub media:Option<Digest>,pub fill:bool,
    pub tint:u8,pub edge:u8,pub inset:u8,pub radius:u8,pub stroke:u8,
    pub shadow:u8,pub blur:u8,pub opacity:u8,pub crop:[u8;4],
}
/// CC-99. Native group children. All dimensions refer to the design canvas.
#[derive(Debug,Clone,Default,PartialEq,serde::Serialize,serde::Deserialize)]
pub struct GraphicCard {
    pub kind:String, pub title:String,pub detail:String,pub accent:u8,
    pub padding:u8,pub border:u8,pub divider:u8,pub fill:bool,
    pub thumbnail:Option<Digest>,
}
/// CC-95. Rest pose in normalized composition coordinates.
#[derive(Debug,Clone,Default,PartialEq,serde::Serialize,serde::Deserialize)]
#[serde(default,deny_unknown_fields)]
pub struct CanvasPose {
    pub rect:[f32;4],
    pub locked:bool,
    pub group:u64,
    pub z:i32,
    pub crop:[u8;4],
    pub transparency:u8,
    pub blend:u8,
    pub degrees:i16,
    pub snap:bool,
    pub card:Option<GraphicCard>,
    pub pinned:bool,
    /// Presets, enter/exit milliseconds, endpoint offsets (percent),
    /// intensity, speed and interpolation. None uses the static pose.
    pub motion:Option<[i64;10]>,
    pub phase_locks:[bool;2],
    pub entrance_sound:Option<(u64,i64)>,
    /// Occurrence and the source camera at the moment of attachment.
    pub recording:Option<(u64,[f32;3])>,
}
/// CC-30.02–05 / CC-185.05. Empty fields describe an earlier v2
/// document with no explicit choice. Device probes, UI preferences and
/// provider account data have no representation in this contract.
#[derive(Clone, Default, PartialEq)]
pub struct ProjectIntent {
    pub shots:Vec<([u8;32],u64,bool)>,
    pub buses:std::collections::BTreeMap<u32,(String,bool)>,
    pub chapters:Vec<Chapter>,
    pub connections:std::collections::BTreeMap<u64,u64>,
    /// CC-31. Keep legacy titles separate from renderable splice graphics.
    pub legacy_import: Option<LegacyImport>,
    pub animation: Option<std::sync::Arc<SceneSources>>,
    /// CC-147/156. Occurrence to verification ID and percent-of-canvas translation.
    /// CC-92. Source ticks and normalized target (left, top, right, bottom
    /// in basis points), strength in percent and smoothstep selection.
    pub layouts_v1:LayoutBook,
    pub frame_recipe:Option<FrameRecipe>,
    pub poses: std::collections::BTreeMap<u64,CanvasPose>,
    pub focus: std::collections::BTreeMap<u64,(i64,i64,[u16;4],u16,bool)>,
    pub scene_placements: std::collections::BTreeMap<u64,(String,i16,i16,u16,Option<u32>)>,
    pub animation_media: std::collections::BTreeMap<String, SceneBinding>,
    /// CC-84.02. Older documents have only the basic StreamDescriptor fields.
    pub stream_info: std::collections::BTreeMap<Digest, Vec<StreamInfo>>,
    pub acoustic: Vec<AcousticEdit>,
    pub transitions: Vec<Transition>,
    /// CC-85 / CC-119. Historical high-water mark for additional rows.
    pub audio_rows: u32,
    /// Typed additions keyed by track index. Missing entries use legacy audio roles.
    pub track_types: std::collections::BTreeMap<u32, String>,
    /// Stable row IDs are 0 for graphics, 1 for video, 2 + track index.
    /// Absent means the default label. An empty value retires an unoccupied row.
    pub layer_labels: std::collections::BTreeMap<u64, String>,
    pub splices: Option<Vec<Splice>>,
    pub timeline_inverse: Option<Box<TimelineInverse>>,
    /// CC-118. Original source and audio stream, absent when bypassed.
    pub trade_show: std::collections::BTreeMap<[u8; 32], u32>,
    pub delivery: Option<DeliveryProfile>,
    pub working_color: Option<String>,
    pub preferred: Vec<(Stage, Backend)>,
    pub ducking: Option<DuckingSettings>,
    pub burn_in: bool,
    pub captions: Vec<SubtitleTrack>,
    pub caption_style: Option<CaptionStyle>,
    pub words: Vec<SpokenWord>,
    pub effects: Vec<ProjectEffect>,
    pub automation: Vec<AutomationDecision>,
    pub locked: Vec<ClipId>,
    pub audio_locked: bool,
    pub angles: Vec<AngleSync>,
}
/// CC-30 · Portable editing and output preferences.
#[derive(Clone, PartialEq)]
pub struct ProjectSettings {
    pub intent: ProjectIntent,
    pub timeline_rate: Rate,
    pub audio_rate: NonZeroU32,
    pub layouts: Vec<LayoutVariant>,
}
/// CC-30 · Project-owned inputs for a specific revision.
pub struct ProjectSnapshot {
    pub project_id: String,
    pub revision: Revision,
    pub settings: ProjectSettings,
    pub media: Vec<MediaSource>,
    pub clips: Vec<Occurrence>,
    pub attachments: Vec<Attachment>,
    pub maps: Vec<TimeMap>,
    pub graphics: Vec<Overlay>,
    pub audio: Vec<AudioTrack>,
    /// CC-36.02. Authored dependency files and their explicit redistribution terms.
    pub dependencies: Vec<ProjectDependency>,
    /// CC-36.02. Required runtime/effect versions, independent of host paths.
    pub dependency_versions: Vec<DependencyVersion>,
}
/// CC-36.02. Regenerated caches and credentials have no dependency kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DependencyKind {
    /// CC-36 / CC-78. Original streams and timing for a recorded take.
    Recording,
    Subtitle,
    SourceGraphic,
    Font,
    AnimationSource,
}
/// CC-36.02, .04–06. Logical paths retain relative source dependencies.
/// A credit alone does not authorize redistribution of the corresponding bytes.
#[derive(Clone, PartialEq)]
pub struct ProjectDependency {
    pub logical_path: PathBuf,
    pub kind: DependencyKind,
    pub file: FileRecord,
    pub redistributable: bool,
    pub credit: Credit,
    pub version: Option<String>,
}
/// CC-36.02. Stable dependency identity and pinned version.
#[derive(Clone, PartialEq)]
pub struct DependencyVersion {
    pub name: String,
    pub version: String,
}
/// CC-36.01, .05–06. Creation snapshots the supplied revision. Opening
/// publishes only into a vacant destination after all declared bytes verify.
pub enum PortableCommand<'a> {
    Create {
        snapshot: &'a ProjectSnapshot,
        selected: &'a [SourceId],
    },
    Open {
        bundle: &'a FileRecord,
        originals: &'a [FileRecord],
    },
    /// CC-36 / CC-50. Compute the selected document's identity while
    /// pinning it. Snapshots and known bundles still require Open.
    OpenDocument {
        threads: usize,
        path: &'a Path,
        identity: &'a mut Option<FileRecord>,
    },
}
/// CC-36.06. Missing dependencies never replace the live project.
pub enum PortableResult {
    Ready {
        file: FileRecord,
        project: Option<ProjectUpdate>,
        /// CC-36.03. Publication succeeded; a directory durability follow-up
        /// must not be mistaken for a rejected operation and retried blindly.
        maintenance_pending: bool,
    },
    NeedsDependencies(Vec<String>),
}
/// CC-33 · Proposed changes, not committed until the transaction owner approves.
pub struct EditPlan {
    pub expected: Revision,
    /// CC-33. Newly authorized originals belong to the same undo group.
    pub media: Vec<MediaSource>,
    pub removed: Vec<ClipId>,
    pub upsert: Vec<Occurrence>,
    /// CC-88. Complete replacement maps, in the proposed occurrence's output clock.
    pub maps: Vec<TimeMap>,
    pub links: Vec<Attachment>,
    pub overlays: Vec<Overlay>,
    /// CC-33. Nonempty proposals supply the ordered mix, including unchanged lanes.
    pub audio: Vec<AudioTrack>,
    pub warnings: Vec<String>,
}
/// CC-33. Preview never moves the journal head. Release submits one Apply
/// against the original revision, even after any number of previews.
#[derive(Clone, Copy)]
pub enum EditAction<'a> {
    /// CC-30 / CC-33. Journal a project-owned settings change at the current revision.
    Settings(&'a ProjectSettings),
    /// CC-33 / CC-119. One journal entry owns the original and its timeline placement.
    PlaceMedia(&'a ProjectSettings, &'a MediaSource),
    /// CC-33 / CC-51 / CC-84. A picker or a confirmed card removal is one edit.
    PlaceBatch(&'a ProjectSettings, &'a [MediaSource]),
    /// CC-51. Register originals without creating timeline occurrences.
    ImportBatch(&'a ProjectSettings, &'a [MediaSource]),
    RemoveMedia(SourceId),
    Preview(&'a EditPlan),
    Apply(&'a EditPlan),
    /// CC-35.06. Change verified locations while retaining immutable identities.
    Relink(&'a [MediaSource]),
    Cancel,
    Undo,
    Redo,
}
/// CC-33. Only an explicit retention floor retires reachable undo steps.
/// Recovery snapshots are independent of the undo stack.
#[derive(Clone, Copy)]
pub enum HistoryRetention {
    KeepAll,
    Since(Revision),
}
/// CC-33. Supplied by the command owner for this project and revision.
pub struct EditRequest<'a> {
    pub expected: Revision,
    pub action: EditAction<'a>,
    pub scope: &'a Selection,
    pub locked: &'a [ClipId],
    pub audio_locked: bool,
    pub retention: HistoryRetention,
}
/// CC-32 / CC-33. Open and Edit resolve the committed head under the
/// writer lock. Create refuses to overwrite an existing project.
#[derive(Clone, Copy)]
pub enum ProjectCommand<'a> {
    Create(&'a ProjectSnapshot),
    Save(&'a ProjectSnapshot),
    Open,
    /// CC-32. Read an already committed revision for background publication.
    ReadRevision,
    Edit(&'a EditRequest<'a>),
}
/// CC-32 / CC-33. A durable WAL commit remains authoritative if follow-up
/// checkpoint or backup work must be recovered on the next open.
pub struct ProjectUpdate {
    pub project: ProjectSnapshot,
    /// CC-32. SHA-256 of the exact canonical document validated in the
    /// committed store. Uncommitted core previews carry no durable identity.
    pub document_digest: Option<[u8; 32]>,
    pub receipt: CommitReceipt,
    pub maintenance_pending: bool,
}
/// CC-33 · Atomic history record identity.
pub struct CommitReceipt {
    pub revision: Revision,
    pub inverse_id: String,
    pub invalidated: Vec<TimeSpan>,
}
/// CC-34 · Durable work identity bound to a project revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobHandle {
    pub project_id: String,
    pub revision: Revision,
    pub job_id: String,
}
/// CC-34 · Expiring exclusive job ownership.
pub struct Lease {
    pub job: JobHandle,
    pub owner: String,
    pub generation: u64,
    pub expires: SystemTime,
}
/// CC-34.01, .04. The input is a live caller grant. Only its digest
/// belongs to the queue. The project and job IDs come from TaskContext.
pub struct JobSpec<'a> {
    pub scope: String,
    pub input: FileRecord,
    pub config_digest: Digest,
    pub lease_duration: Duration,
    pub indivisible: bool,
    /// CC-34.03. Observe cancellation during long input reads. This
    /// live signal is never serialized as part of the request.
    pub cancelled: &'a dyn Fn() -> bool,
}
/// CC-34.02–06. A worker must present its actual attempt for every write.
/// Retry and recovery require renewed source and staging authorization.
#[derive(Clone, Copy)]
pub enum JobAction<'a> {
    Inspect,
    Submit(&'a JobSpec<'a>),
    Claim {
        spec: &'a JobSpec<'a>,
        owner: &'a str,
        staging: &'a Path,
    },
    Retry {
        spec: &'a JobSpec<'a>,
        owner: &'a str,
        staging: &'a Path,
    },
    Heartbeat {
        spec: &'a JobSpec<'a>,
        lease: &'a Lease,
        progress_bytes: u64,
    },
    /// An independent, complete unit. Never a live progress sample.
    Checkpoint {
        lease: &'a Lease,
        ordinal: u64,
        chunk: &'a FileRecord,
    },
    Complete {
        spec: &'a JobSpec<'a>,
        lease: &'a Lease,
        output: &'a FileRecord,
        progress_bytes: u64,
    },
    Cancel(&'a Lease),
    CancelQueued(&'a JobSpec<'a>),
    Fail(&'a Lease),
}
/// CC-34.03, .06. Stale output remains available for review only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobState {
    Queued,
    Running,
    Cancelled,
    Failed,
    Stale,
    Completed,
}
/// CC-34.01–06. Inspection conveys no permission to run a job. Only a
/// successful claim or retry hands the worker a fresh writable staging file.
pub struct DurableJob {
    pub handle: JobHandle,
    pub scope: String,
    pub input_digest: Digest,
    pub config_digest: Digest,
    pub indivisible: bool,
    pub attempt: u64,
    pub state: JobState,
    pub progress_bytes: u64,
    pub lease: Option<Lease>,
    pub staging: Option<PathBuf>,
    pub chunks: Vec<(u64, FileRecord)>,
    pub result: Option<FileRecord>,
}
/// CC-38 · Owned decoded image surface with explicit pixel layout.
pub struct VideoFrame {
    pub pts: Timestamp,
    pub size: [u32; 2],
    pub stride: usize,
    pub format: String,
    pub color_space: String,
    pub pixels: Vec<u8>,
}
/// CC-38 · Requested slice of decoded picture and sound.
pub struct MediaBuffers {
    pub video: Vec<VideoFrame>,
    pub audio: Vec<AudioBuffer>,
}
/// CC-39 · Editor-only state is separated before delivery.
pub struct ScenePlan {
    pub content: RenderPlan,
    pub editor_guides: Vec<Overlay>,
}
/// CC-39 · Immutable media-only render inputs shared by preview and export.
pub struct RenderPlan {
    pub revision: Revision,
    pub layout: LayoutVariant,
    pub clips: Vec<Occurrence>,
    pub graphics: Vec<Overlay>,
    pub mix: MixPlan,
    pub maps: Vec<TimeMap>,
}
/// CC-40 · Latest seek generation and master clock.
pub struct Transport {
    pub generation: u64,
    pub playing: bool,
    pub position: Timestamp,
}
/// CC-40 · Native transport command.
pub enum TransportAction {
    Play,
    Pause,
    Seek(Timestamp),
    Step(i32),
}
/// CC-41 · PCM block in interleaved channel order.
pub struct AudioBuffer {
    pub pts: Timestamp,
    pub sample_rate: NonZeroU32,
    pub channels: u16,
    pub samples: Vec<f32>,
}
/// CC-41 · Semantic bus identity.
#[derive(Clone, PartialEq)]
pub enum AudioRole {
    Voice,
    System,
    Music,
    Effect,
    Subrole(String),
}
/// CC-41 · Independently addressable mix lane.
#[derive(Clone, PartialEq)]
pub struct AudioTrack {
    pub source: SourceId,
    pub stream: u32,
    pub scope: TimeSpan,
    pub role: AudioRole,
    pub gain: GainEnvelope,
    pub muted: bool,
}
/// CC-41 · Sample-domain bus plan.
pub struct MixPlan {
    /// CC-39/41/118. Source processing frozen with the timeline revision.
    pub trade_show: std::collections::BTreeMap<[u8; 32], u32>,
    pub sample_rate: NonZeroU32,
    pub tracks: Vec<AudioTrack>,
    pub delay_samples: u64,
}
/// CC-43 · Derivative-to-original PTS mapping.
pub struct ProxyIndex {
    pub source: SourceId,
    pub proxy: FileRecord,
    pub timestamps: Vec<(Timestamp, Timestamp)>,
}
/// CC-44 · A single viewport cell for a revision.
pub struct TimelineTile {
    pub revision: Revision,
    pub lane: usize,
    pub range: TimeSpan,
    pub thumbnail: Option<VideoFrame>,
    pub peaks: Vec<(f32, f32)>,
}
/// CC-45 / CC-134. Lower is earlier. Equal classes preserve submission order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WorkClass {
    Realtime,
    Visible,
    Background,
}
/// CC-45 · Temporary resource ceiling, never a project quota.
#[derive(Clone, Copy, Debug, Default)]
pub struct ResourceBudget {
    pub ram_bytes: u64,
    pub gpu_bytes: u64,
    pub scratch_bytes: u64,
    pub threads: usize,
}
/// CC-45 · Resources returned at lease expiry.
pub struct Reservation {
    pub lease: Lease,
    pub granted: ResourceBudget,
}

/// CC-48 · Skin values in RGBA and logical pixels.
pub struct ThemeTokens {
    pub surface: [u8; 4],
    pub text: [u8; 4],
    pub focus: [u8; 4],
    pub type_scale: f32,
}
/// CC-49 · Coordinates in the specified view or media space.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}
/// CC-49 · Bounds without implicit coordinate conversion.
#[derive(Clone, PartialEq)]
pub struct Rect {
    pub origin: Point,
    pub width: f32,
    pub height: f32,
}
/// CC-49 · Layout regions, absent when collapsed.
pub struct WorkspaceLayout {
    pub header: Rect,
    pub rail: Rect,
    pub assets: Option<Rect>,
    pub viewer: Rect,
    pub inspector: Option<Rect>,
    pub timeline: Rect,
}
/// CC-50 · Empty projects have no synthetic media.
pub struct DesktopSession {
    pub project: Option<ProjectSnapshot>,
    pub dirty: bool,
    pub workers: Vec<WorkerReport>,
    pub view: ViewState,
}
/// CC-50 · Explicit resolution of unsaved work.
pub enum UnsavedChoice {
    Save(PathBuf),
    Discard,
    Cancel,
}
/// CC-51 · Scope of asset search.
pub enum AssetLibrary {
    Project,
    Local,
}
/// CC-52 · View-only position and scale.
pub struct ViewState {
    pub viewport: Rect,
    pub pan: Point,
    pub zoom: f32,
    pub transport: Option<Transport>,
    pub presenter_notes: Option<String>,
}
/// CC-52 · Viewer gestures excluded from the rendered scene.
pub enum ViewerAction {
    Fit,
    Fill,
    Pan(Point),
    Zoom(f32),
    /// CC-52.04. A point in the fitted picture, in logical viewer units.
    PickTarget { point: Point, fitted: [f32; 2] },
    Playback(TransportAction),
}
/// CC-53 · Current level of the nested inspector.
pub enum Panel {
    Chooser,
    Focus,
    Impact,
    Music,
    Captions,
    Cleanup,
    More,
    Tools,
    Export,
    Graphics,
    Camera,
}
/// CC-53 · Navigation local to the active panel stack.
pub enum PanelAction {
    Push(Panel),
    Back,
    Close,
}
/// CC-54 · Distinguish waiting from completion.
pub enum JobProgress {
    Queued(JobHandle),
    Running(JobHandle, u64, Option<u64>),
    Failed(JobHandle, String),
    Cancelled(JobHandle),
    Finished(JobHandle, Vec<FileRecord>),
}
/// CC-54 · Localized status and next safe action.
pub struct UiNotice {
    pub message_key: String,
    pub retry_command: Option<String>,
}
/// CC-55 · User-configurable command chord.
pub struct Shortcut {
    pub command: String,
    pub scope: String,
    pub keys: Vec<String>,
}
/// CC-56 · Semantic focus tree.
pub struct AccessibleNode {
    pub role: String,
    pub label: String,
    pub enabled: bool,
    pub commands: Vec<String>,
    pub children: Vec<AccessibleNode>,
}
/// CC-57 · Ordered localized strings with a missing-key inventory.
pub struct LocaleCatalog {
    pub locale: String,
    pub entries: Vec<(String, String)>,
    pub missing: Vec<String>,
}
/// CC-58 · Time-dependent visual interpolation.
#[derive(Clone, PartialEq)]
pub struct MotionCurve {
    pub keys: Vec<(Duration, MotionSample)>,
}
/// CC-58 · Decorative transform, independent of hit targets.
#[derive(Clone, PartialEq)]
pub struct MotionSample {
    pub offset: Point,
    pub scale: f32,
    pub opacity: f32,
}
/// CC-59 · Monotonic frame observations.
pub struct FrameTiming {
    pub processing: Duration,
    pub input_to_present: Option<Duration>,
    pub missed_deadline: bool,
}
/// CC-59 · Measured response distribution.
pub struct LatencySummary {
    pub samples: u64,
    pub p50: Duration,
    pub p95: Duration,
    pub p99: Duration,
    pub missed: u64,
}

/// CC-63 · Common recorder lifecycle.
pub enum CaptureState {
    Idle,
    Preflight,
    AwaitingConsent,
    Countdown,
    Recording,
    Paused,
    Finalizing,
    Recoverable,
    Failed(String),
}
/// CC-63 · Correlated asynchronous state input.
pub struct CaptureEvent {
    pub at: Timestamp,
    pub next: CaptureState,
    pub take_id: String,
    pub reason: Option<String>,
}
/// CC-64 · Specific display, window or independent device.
#[derive(Clone, PartialEq)]
pub enum DeviceChoice {
    Display(String),
    Window(String),
    Microphone(String),
    SystemAudio(String),
    Camera(String),
}
/// CC-64 · Explicit capture choices including optional camera.
#[derive(Clone)]
pub struct CaptureConfig {
    pub target: DeviceChoice,
    pub extra_devices: Vec<DeviceChoice>,
    pub profile: VideoProfile,
    pub pointer: bool,
    pub pointer_metadata: bool,
    pub destination: PathBuf,
}
/// CC-64 · Host-issued consent per device.
pub struct CaptureGrant {
    pub source: DeviceChoice,
    pub scope_id: String,
    pub expiry: Option<SystemTime>,
}
/// CC-64 · User-visible preflight findings.
pub struct CaptureReadiness {
    pub grants: Vec<CaptureGrant>,
    pub samples: Vec<StreamDescriptor>,
    pub blockers: Vec<String>,
}
/// CC-65 · Native stream clock and media role.
#[derive(Clone, PartialEq)]
pub struct StreamDescriptor {
    pub index: u32,
    pub device: Option<DeviceChoice>,
    pub codec: String,
    pub time_base: Rate,
    pub geometry: Option<Rect>,
}
/// CC-65 · Acquisition record with native timestamps.
pub struct CapturePacket {
    pub stream: u32,
    pub pts: Timestamp,
    pub media: PacketData,
}
/// CC-65 · Typed sample or coordinate change.
pub enum PacketData {
    Image(VideoFrame),
    Sound(AudioBuffer),
    Geometry(Rect),
    Pointer(PointerSample),
}
/// CC-65 · Take index retaining independent tracks and recoverable fragments.
pub struct TakeManifest {
    pub take_id: String,
    pub streams: Vec<StreamDescriptor>,
    pub fragments: Vec<FileRecord>,
    pub clock_maps: Vec<TimeMap>,
}
/// CC-66 · Correspondence of a device timestamp with the host clock.
pub struct ClockObservation {
    pub stream: u32,
    pub device: Timestamp,
    pub host: Timestamp,
}
/// CC-74 · Pointer tip and sprite origin stay distinct under scaling.
pub struct PointerSample {
    pub at: Timestamp,
    pub tip: Point,
    pub hotspot: Point,
    pub shape: String,
    pub scale: f32,
    pub click: Option<bool>,
}
/// CC-75 · Explicit action at a take boundary.
pub enum RecorderControl {
    StartCountdown,
    Pause,
    Resume,
    MarkFocus,
    Stop,
    Cancel,
}
/// CC-76 · Confirmed local-time intent with resolved instants.
pub struct ScheduledTake {
    pub config: CaptureConfig,
    pub zone: String,
    pub start: SystemTime,
    pub stop: Option<SystemTime>,
}
/// CC-78 · Time-bound independent picture and audio placement.
pub struct Inset {
    pub clip: ClipId,
    pub area: Region,
    pub shape: String,
    pub include_audio: bool,
}
/// CC-81 · A local selection never implies the full project.
pub enum Selection {
    Moment(Timestamp),
    Range(TimeSpan),
    Clips(Vec<ClipId>),
    WholeVideo,
}
/// CC-81 · Drag in a fixed layout and project revision.
pub struct Drag {
    pub start: Point,
    pub end: Point,
    pub anchor: Timestamp,
    pub revision: Revision,
}
/// CC-82 · Distinct editing commands retain handle semantics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrimKind {
    // CC-81–83. Direct edges and explicit precision actions share the planner.
    Head,
    Tail,
    Join,
    Duplicate,
    Link,
    Overwrite { from: i64, to: i64 },
    Split,
    RippleDelete,
    Before,
    After,
    Roll,
    Slip,
    Slide,
    SplitAudio,
}
/// CC-85 · Splice intent with explicit replacement behavior.
pub enum PlacementMode {
    Insert,
    Replace,
    Overlay,
    PictureOverVoice,
}
/// CC-89. Closed set of filter choices. Project files cannot supply filter expressions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all="snake_case")]
pub enum TransitionStyle {
    FadeIn,
    FadeOut,
    Fade,
    Dissolve,
    MatchCut,
    Iris,
    Wipe,
    Passing,
    WhipPan,
    SmashCut,
    JCut,
    LCut,
    PictureInPicture,
    TriangleWipe,
    VWipe,
    SawtoothWipe,
    SpecialWipe,
    ArrowheadWipe,
    ShapeWipe,
    RadialWipe,
    MatrixWipe,
    WaterfallWipe,
    JpegImageWipe,
    CrossFade,
    Pixelate,
    CheckerBoard,
    Slide,
    Stretch,
    RandomDissolve,
    PictureArrange,
    ChromaKeyColor,
    NonRed,
    Luminance,
    Hue,
}
/// Half-open range in 48 kHz sequence ticks, anchored to Video or Graphics occurrences.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    pub style: TransitionStyle,
    pub start: i64,
    pub end: i64,
    pub cut: i64,
    pub left: u64,
    pub right: u64,
    pub fit: bool,
    pub bypass: bool,
}
/// CC-92 · Timed source or viewer rectangle.
#[derive(Clone, PartialEq)]
pub struct Region {
    pub range: TimeSpan,
    pub bounds: Rect,
}
/// CC-94 · Camera path with approved segments protected.
pub struct CameraPath {
    pub keyframes: Vec<(Timestamp, Rect)>,
    pub locked: Vec<TimeSpan>,
}
/// CC-95 · Editable visual object, independent of final pixels.
#[derive(Clone, PartialEq)]
pub struct Overlay {
    pub id: ClipId,
    pub placement: Region,
    pub layer: i32,
    pub text: Option<String>,
    pub source: Option<SourceId>,
    pub motion: Vec<MotionCurve>,
}
/// CC-100 · Named chapter tied to the sequence.
#[derive(Debug,Clone,PartialEq,serde::Serialize,serde::Deserialize)]
pub struct Chapter {
    pub at: Option<i64>,
    pub source:Option<(u64,Digest,i64)>,
    pub title: String,
}
/// CC-101 · Reversible frame decoration.
#[derive(Clone, PartialEq)]
pub struct FrameStyle {
    pub background: Background,
    pub padding: f32,
    pub radius: f32,
    pub blur: f32,
    pub shadow: f32,
}
/// CC-101 · Source-backed or generated background.
#[derive(Clone, PartialEq)]
pub enum Background {
    None,
    Solid([u8; 4]),
    Gradient(Vec<[u8; 4]>),
    Image(SourceId),
    Wallpaper(String),
}
/// CC-102 · Independent aspect-specific composition.
#[derive(Clone, PartialEq)]
pub struct LayoutVariant {
    pub aspect: Rate,
    pub crop: Rect,
    pub style: FrameStyle,
    pub layers: Vec<Overlay>,
}

/// CC-106 · Model version and intact local weight inventory.
pub struct ModelPack {
    pub name: String,
    pub version: String,
    pub weights: Vec<FileRecord>,
    pub license: String,
}
/// CC-106 · Consent-gated runtime management.
pub enum PackAction {
    Install,
    ImportOffline,
    Replace,
    Rollback,
    Remove,
}
/// CC-107 · Source-preserving recognition result.
pub struct Transcript {
    pub language: String,
    pub words: Vec<SpokenWord>,
}
/// CC-108 · Word identity remains stable as the edit changes.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WordId(pub u128);
/// CC-108 · No invented alignment for unmeasured speech.
#[derive(Clone, PartialEq)]
pub struct SpokenWord {
    pub id: WordId,
    pub source: SourceId,
    pub text: String,
    pub timing: Option<TimeSpan>,
    pub confidence: Option<f32>,
    pub speaker: Option<String>,
}
/// CC-31. Approved assumptions travel with this copy across Save As and
/// history. Keep the source identity without granting access to its path.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LegacyImport {
    pub name: String,
    pub source_sha256: Digest,
    pub assumptions: String,
    pub titles: Vec<LegacyTitle>,
    /// Original cue ordinal, sequence interval and text when there was
    /// no unique source for a word. Never treat these as aligned speech.
    pub unlinked_words: Vec<(u64, TimeSpan, String)>,
}
/// CC-31. The browser's normalized anchor and title transitions have no
/// direct splice equivalent. Retain the authored values for reconciliation.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LegacyTitle {
    pub text: String,
    pub scope: TimeSpan,
    pub x: f64,
    pub y: f64,
    pub font_size: f64,
    pub color: Option<String>,
    pub enter: Option<String>,
    pub exit: Option<String>,
    pub transition_ns: i64,
}
/// CC-109 · Display text may differ from original recognition.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CaptionCue {
    pub text: String,
    pub scope: Option<TimeSpan>,
    pub words: Vec<WordId>,
    /// CC-31.04. A partial edit crossed text without source word timings.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub needs_alignment: bool,
}
/// CC-111 · Standalone transcript formats.
pub enum TextFormat {
    Plain { timestamps: bool },
    MarkdownChapters,
    WordTimedJson,
}
/// CC-112 · Caption style independent of transcript wording.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptionStyle {
    pub preset: String,
    pub font: String,
    pub size: f32,
    pub text_rgba: [u8; 4],
    pub emphasis_rgba: [u8; 4],
    pub position: Point,
}
/// CC-112. Built-in bottom strip, distinct from imported subtitle formats.
pub const CAPTION_BAND: &str = "Nexyra caption band";
/// CC-113 · Structured subtitle track with language and cues.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SubtitleTrack {
    pub format: String,
    pub language: String,
    pub cues: Vec<CaptionCue>,
}
/// CC-113 · Distinct read and write directions.
pub enum SubtitleTransfer {
    Import(FileRecord),
    Export {
        track: SubtitleTrack,
        destination: PathBuf,
    },
}
/// CC-115 · Reviewable possible pause or filler.
pub struct SpeechCandidate {
    pub span: TimeSpan,
    pub token: Option<String>,
    pub confidence: f32,
    pub protected_reason: Option<String>,
}
/// CC-119 · Gain breakpoints expressed in dB at exact audio times.
#[derive(Clone, PartialEq)]
pub struct GainEnvelope {
    pub points: Vec<(Timestamp, f32)>,
}
/// CC-124 · Frozen reproducible recipe identity.
pub struct RecipeInput {
    pub project:u128,
    pub variant:u64,
    pub model:String,
    pub parameters:Digest,
    pub candidates:Vec<RecipeCandidate>,
    pub name: String,
    pub expected: Revision,
    pub scope: Selection,
    pub analysis: Digest,
}
pub struct RecipeCandidate {
    pub identity:Digest,
    pub clip:Splice,
    pub bounds:[i64;2],
    pub reason:String,
}
/// CC-125 · Uncommitted proposals with explicit review choices.
pub struct RecipeDraft {
    pub input: RecipeInput,
    pub proposals: Vec<EditPlan>,
    pub approved: Vec<usize>,
}
/// CC-131 · Processing stages are routed independently.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Stage {
    Capture,
    Decode,
    Draw,
    Compose,
    Mix,
    Speech,
    SceneAnalysis,
    Animate,
    Encode,
    Publish,
}
/// CC-132 · Independent compute and media backends.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Backend {
    Cpu,
    Nvdec,
    Nvenc,
    Cuda,
    Metal,
    VideoToolbox,
    Mlx,
    Graphics(String),
}
/// CC-132 · Observed result scoped to a device and profile.
pub struct Capability {
    /// CC-132 / CC-133. Median wall time for the exact operation, including
    /// required transfers. Absence is never treated as zero cost.
    pub median_ns: Option<u64>,
    pub headroom_ok: bool,
    pub adapter: String,
    pub stage: Stage,
    pub backend: Backend,
    pub profile: VideoProfile,
    pub status: ProbeStatus,
}
/// CC-132 · Unprobed capability is distinct from a confirmed failure.
pub enum ProbeStatus {
    Untested,
    Verified(Digest),
    /// CC-132. Ephemeral, timed and checked on this device. Never persisted as release evidence.
    Measured,
    Busy,
    Unavailable(String),
    Failed(String),
}
/// CC-133 · User preference without disabling CPU recovery.
pub enum RoutingMode {
    Automatic,
    CpuOnly,
    Preferred(Vec<(Stage, Backend)>),
}
/// CC-133 · Explain actual versus requested execution.
pub struct StageRoute {
    pub stage: Stage,
    pub preferred: Backend,
    pub selected: Backend,
    pub reason: String,
}
/// CC-142 · Normalized change score attached to the newer sample.
pub struct ShotScore {
    pub pts: Timestamp,
    pub difference: f32,
    pub suggested: bool,
}

/// CC-146 · Pinned scene engine family.
pub enum SceneEngine {
    ManimGl,
    ManimCommunity,
}
/// CC-146 · Runtime identity independent of provider.
pub struct RuntimePin {
    pub pin_id: String,
    pub engine: SceneEngine,
    pub version: String,
    pub digest: Digest,
}
/// CC-146 · Immutable source reference.
pub struct AnimationRevision {
    pub project_id: String,
    pub revision: Revision,
}
/// CC-146 · Inputs needed to reopen an authored animation.
pub struct AnimationManifest {
    pub source: AnimationRevision,
    pub runtime: RuntimePin,
    pub files: Vec<SceneFile>,
    pub controls: Vec<SceneControl>,
    pub assets: Vec<SourceId>,
}
/// CC-147 · Editable prompt or local source session.
pub struct AnimationDraft {
    pub classes: Vec<String>,
    pub diagnostic: Option<String>,
    pub selection: Selection,
    pub source: Option<AnimationManifest>,
    pub prompt: Option<String>,
}
/// CC-148 · Capabilities of installed pins.
pub struct RuntimeReport {
    pub engine: SceneEngine,
    pub available: Vec<RuntimePin>,
    pub limitations: Vec<String>,
}
/// CC-152/155. Only canonical, verified chapters may reach the viewer.
/// The session cache holds compressed movies, never executable scene state.
#[derive(Default)]
pub struct SceneSegment {
    pub frames: u64,
    pub expected: u64,
    pub media: Option<FileRecord>,
}
pub type SceneCache = std::sync::Arc<std::sync::Mutex<
    std::collections::VecDeque<(Digest, std::sync::Arc<Vec<u8>>, u64, Digest)>
>>;
/// CC-147. Only bounded counters and host-defined phases cross into the UI.
pub struct SceneProgress {
    pub segments: Vec<SceneSegment>,
    pub workers: usize,
    pub reused: usize,
    pub renderer: &'static str,
    pub live_size: (u32, u32, u32),
    /// Completed and total bytes during publication of a verified scene.
    pub copied: Option<(u64, u64)>,
    pub phase: &'static str,
    pub frames: u64,
    pub expected: u64,
    pub started: std::time::Instant,
    pub line: Option<u32>,
}
/// CC-149 · Restricted host grants for an untrusted scene.
pub struct IsolationPolicy {
    pub cache: SceneCache,
    pub cache_bytes: u64,
    pub segment: Option<usize>,
    pub device: Option<u32>,
    pub abort_group: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub progress: std::sync::Arc<std::sync::Mutex<SceneProgress>>,
    pub inputs: Vec<SceneFileId>,
    pub budget: ResourceBudget,
    pub deadline: Duration,
}
/// CC-149 · Opaque worker session rather than an OS handle.
pub struct IsolatedSession {
    pub session_id: String,
    pub policy: Digest,
    pub source: AnimationRevision,
}
/// CC-154 · Call correlation and contract identity, arguments bound separately.
pub struct ToolInvocation {
    pub name: String,
    pub contract_version: String,
    pub call_id: String,
    pub request_digest: Digest,
}
/// CC-154 · Explicit capability selection per operation.
pub struct ToolScope {
    pub grant_id: String,
    pub allowed_tools: Vec<String>,
    pub files: Vec<SceneFileId>,
    pub expiry: SystemTime,
}
/// CC-154 · Broker-owned authorization token. Implement validated construction inside the trust boundary.
pub struct AuthorizedCall {
    invocation: ToolInvocation,
    scope: ToolScope,
}
impl AuthorizedCall {
    /// CC-154 · Read the broker-bound identity without allowing mutation.
    pub fn invocation(&self) -> &ToolInvocation {
        &self.invocation
    }

    /// CC-154 · Inspect the scope that must still apply at execution time.
    pub fn scope(&self) -> &ToolScope {
        &self.scope
    }
}
/// CC-155 · Worker-reported artifact before independent inspection.
pub struct SceneArtifact {
    pub output_id: String,
    pub source_digest: Digest,
    pub media: FileRecord,
}
/// CC-155 · Receipt must be revalidated against trusted storage before mutation.
pub struct VerifiedScene {
    pub verification_id: String,
    pub output_id: String,
    pub expected_source_digest: Digest,
    pub output_digest: Digest,
}
/// CC-157 · No API keys or other secrets in project data.
pub struct ConnectionProfile {
    pub provider: String,
    pub endpoint: String,
    pub model: String,
    pub credential_ref: Option<String>,
}
/// CC-157 · Explicit share scope bound to a single destination.
pub struct SharedContext {
    pub destination: String,
    pub grant_id: String,
    pub prompt: String,
    pub approved_files: Vec<SceneFileId>,
}
/// CC-158 · Model response cannot directly execute a tool.
pub struct ProviderTurn {
    pub available_models: Vec<String>,
    /// CC-157. Only provider-reported totals, including the tool continuation.
    pub usage_tokens: Option<u64>,
    pub message: String,
    pub requested: Vec<ToolInvocation>,
}
/// CC-163 · Offline reference index operations.
pub enum ReferenceQuery {
    Search {
        query: String,
        collections: Vec<String>,
        cursor: Option<String>,
    },
    Read {
        id: String,
        lines: Option<std::ops::RangeInclusive<u64>>,
    },
}
/// CC-163 · Text with pin and line provenance.
pub struct ReferenceExcerpt {
    pub pin_id: String,
    pub reference_id: String,
    pub first_line: u64,
    pub text: String,
}
/// CC-166 · Scoped host reference, never an arbitrary host path.
#[derive(Clone)]
pub struct SceneFileId(pub String);
/// CC-166 · Binary content stays behind host references.
pub struct SceneFile {
    pub file: SceneFileId,
    pub digest: Digest,
    pub text: Option<String>,
}
/// CC-167 · One stable identity per requested side effect.
pub struct IdempotencyKey(pub String);
/// CC-168 · File transaction staged under a single expected revision.
pub enum FileChange {
    Create {
        relative_name: String,
        text: String,
    },
    Replace {
        file: SceneFileId,
        expected: Digest,
        text: String,
    },
    Delete {
        file: SceneFileId,
        expected: Digest,
    },
    Rename {
        file: SceneFileId,
        expected: Digest,
        relative_name: String,
    },
}
/// CC-169 · Static discovery can remain incomplete.
pub struct SceneInventory {
    pub candidates: Vec<String>,
    pub unresolved: Vec<SceneFileId>,
}
/// CC-171 · Execution requires explicit runtime mode.
pub enum ValidationMode {
    Syntax,
    Runtime,
}
/// CC-171 · Distinguishes synchronous diagnostics from queued work.
pub enum ValidationReport {
    Syntax(Vec<String>),
    Runtime(JobHandle),
}
/// CC-172 · User-selected timing conversion policy.
pub struct TimingPolicy {
    pub allow_frame_resampling_preserving_duration: bool,
    pub length: LengthPolicy,
}
/// CC-172 · Explicit duration handling.
pub enum LengthPolicy {
    Retime,
    RequireExact,
    TrimEnd,
    HoldLastFrame,
}
/// CC-172 · Render contract passed to a pinned worker.
pub struct SceneRequest {
    /// CC-170–175. Desktop playback keeps its existing sparse preview cache.
    pub broker_pass: Option<BrokerPass>,
    pub source: AnimationRevision,
    pub pin: RuntimePin,
    pub scene_id: String,
    pub quality: SceneQuality,
    pub target: VideoProfile,
    pub frames: u64,
    pub timing: TimingPolicy,
    pub budget_profile_id: String,
}
#[derive(Clone,Copy,PartialEq)]
pub enum BrokerPass { Inspect, Movie, Sequence }
/// CC-172 · Draft output cannot silently replace final output.
pub enum SceneQuality {
    Draft,
    Final,
}
/// CC-175 · Preview-only compositing background.
pub enum PreviewBackground {
    Checkerboard,
    Black,
    White,
    Transparent,
}
/// CC-176 · Requested dependency and justification.
pub struct DependencyRequest {
    pub package: String,
    pub version: String,
    pub reason: String,
}
/// CC-176 · Non-executing proposal delivered for human review.
pub struct DependencyProposal {
    pub source: AnimationRevision,
    pub requests: Vec<DependencyRequest>,
    pub warnings: Vec<String>,
}
/// CC-177 · Revision-bound control tied to a host-verified schema and default.
pub struct SceneControl {
    pub key: String,
    pub schema_id: String,
    pub default_id: String,
    pub binding_id: String,
}
/// CC-178 · Stale timeline requests cannot move edits to a different selection.
pub struct TimelineTarget {
    pub timeline_id: String,
    pub expected_revision: Revision,
    pub scope_id: String,
    pub selection: Selection,
}

/// CC-182 · Non-destructive alternatives and selected take.
pub struct TakeGroup {
    pub alternatives: Vec<SourceId>,
    pub chosen: SourceId,
    pub tags: Vec<String>,
}
/// CC-183 · Time-indexed local search result.
pub struct SearchHit {
    pub source: SourceId,
    pub span: TimeSpan,
    pub text: String,
    pub screen_area: Option<Rect>,
}
/// CC-185.01–04. Origin of the surviving calibration.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum AngleMethod {
    Timecode,
    Waveform,
    Manual,
}

/// CC-185.03–05. Paired source PTS, independent of the edited sequence.
#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnglePoint {
    pub camera: Timestamp,
    pub reference: Timestamp,
    pub confidence: f32,
}

/// CC-185. The authoritative sequence mapping lives in TimeMap at this
/// clip ID. Offset is the camera start minus the microphone start. Drift
/// is reference elapsed time per camera second, minus unity, in ppb.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AngleSync {
    pub clip: ClipId,
    pub master: SourceId,
    pub master_stream: u32,
    pub camera: SourceId,
    pub offset: Timestamp,
    pub drift_ppb: i64,
    pub confidence: f32,
    pub method: AngleMethod,
    pub points: Vec<AnglePoint>,
    pub dropped: Vec<TimeSpan>,
    pub uncertain: Vec<TimeSpan>,
}
/// CC-189 · Explicit transform for source and destination profiles.
pub struct ColorTransform {
    pub source: String,
    pub destination: String,
    pub matrix: [[f32; 3]; 3],
    pub lut: Option<FileRecord>,
}
/// CC-201 · Directional interchange operation.
pub enum InterchangeRequest {
    Import(FileRecord),
    Export {
        snapshot: ProjectSnapshot,
        destination: PathBuf,
    },
}
/// CC-202 · Visible losses and artifacts from editorial exchange.
pub struct InterchangeReport {
    pub snapshot: Option<ProjectSnapshot>,
    pub file: Option<FileRecord>,
    pub losses: Vec<String>,
}
/// CC-204 · Editable mask keyframe.
pub struct Contour {
    pub pts: Timestamp,
    pub vertices: Vec<Point>,
    pub feather: f32,
}
/// CC-208 · Time-bound freehand input.
pub struct DrawingStroke {
    pub samples: Vec<(Timestamp, Point)>,
    pub color: [u8; 4],
    pub width: f32,
}
/// CC-213 · Exact profile, independent of backend.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VideoProfile {
    pub width: u32,
    pub height: u32,
    pub pixel_aspect: Rate,
    pub fps: Rate,
    pub codec: String,
    pub color_space: String,
    pub alpha_mode: String,
}
/// CC-213 · Explicit image, audio and container intent.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeliveryProfile {
    pub container: String,
    pub video: Option<VideoProfile>,
    pub audio_codec: Option<String>,
    pub audio_rate: Option<NonZeroU32>,
    pub bitrate: Option<u64>,
}
/// CC-213 · Unknown estimates stay unknown.
pub struct DeliveryEstimate {
    /// CC-213. Composition checks accompany the exact encoded preview.
    pub review: Vec<String>,
    pub profile: DeliveryProfile,
    pub bytes: Option<u64>,
    pub duration: Option<Duration>,
}
/// CC-219 · Finished text and timed sidecars after sequence edits.
pub struct EditedText {
    pub transcript: Transcript,
    pub tracks: Vec<SubtitleTrack>,
}
/// CC-221 · Published file plus independent inspection record.
pub struct PublishedOutput {
    pub file: FileRecord,
    pub profile: DeliveryProfile,
    pub inspection: FileRecord,
}
