//! CC-81, CC-82, CC-83, CC-84, CC-85, CC-86, CC-87, CC-88, CC-89
//! Typed timeline operations. Each module owns a single Jira contract.
#![forbid(unsafe_code)]
/// CC-81 · Unify selection, snapping and drag interpretation
pub mod cc_081;
/// CC-82 · Implement precise trims and magnetic assembly
pub mod cc_082;
/// CC-83 · Implement roll, slip, slide and split-audio edits
pub mod cc_083;
/// CC-84 · Import video, audio, images and safe graphics
pub mod cc_084;
/// CC-85 · Distinguish insert, replacement and picture-over-voice
pub mod cc_085;
/// CC-86 · Expose connected groups and nested demo steps
pub mod cc_086;
/// CC-87 · Add pitch-preserving speed presets and editable waiting segments
pub mod cc_087;
/// CC-88 · Map ramps, freezes, reverse and replay
pub mod cc_088;
/// CC-89 · Make cut transitions and jump-cut smoothing reviewable
pub mod cc_089;
