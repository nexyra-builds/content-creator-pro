//! CC-213, CC-214, CC-216, CC-217, CC-218, CC-220, CC-221, CC-224, CC-226
//! Typed delivery operations. Each module owns a single Jira contract.
#![forbid(unsafe_code)]
/// CC-213 · Create editable destination variants with honest estimates
pub mod cc_213;
/// CC-214 · Implement CPU-first H.264 and AAC MP4 profiles
pub mod cc_214;
/// CC-216 · Qualify MOV and WebM container combinations
pub mod cc_216;
/// CC-217 · Deliver animated GIF and standalone MP3 and WAV
pub mod cc_217;
/// CC-218 · Package caption, transcript, chapter and credit sidecars
pub mod cc_218;
/// CC-220 · Render declared masters, frame sequences, stills and audio stems
pub mod cc_220;
/// CC-221 · Validate and atomically publish each destination
pub mod cc_221;
/// CC-224 · Persist and recover multi-output batches
pub mod cc_224;
/// CC-226 · Restrict optional rendering to trusted workers
pub mod cc_226;
