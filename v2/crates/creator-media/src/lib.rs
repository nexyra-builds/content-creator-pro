//! CC-37, CC-38, CC-39, CC-40, CC-41, CC-42, CC-43, CC-44, CC-45
//! Typed media operations. Each module owns a single Jira contract.
#![forbid(unsafe_code)]
/// CC-37 · Qualify one CPU-capable composition engine
pub mod cc_037;
/// CC-38 · Define the typed Rust render-worker boundary
pub mod cc_038;
/// CC-39 · Compile an immutable scene plan for preview and export
pub mod cc_039;
/// CC-40 · Synchronize transport, bounded playback and scrubbing
pub mod cc_040;
/// CC-41 · Build one role-aware mixer and stem contract
pub mod cc_041;
/// CC-42 · Compare preview and export before and after encoding
pub mod cc_042;
/// CC-43 · Generate time-indexed proxies and optimized media
pub mod cc_043;
/// CC-44 · Virtualize visible lanes, thumbnails and waveform tiles
pub mod cc_044;
/// CC-45 · Budget workers, frame pools and cache bytes without quotas
pub mod cc_045;
