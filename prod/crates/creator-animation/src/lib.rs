//! CC-146, CC-147, CC-148, CC-149, CC-150, CC-151, CC-152, CC-153, CC-155, CC-156
//! Typed animation operations. Each module owns a single Jira contract.
#![cfg_attr(not(windows), forbid(unsafe_code))]
#![cfg_attr(windows, deny(unsafe_code))]
/// CC-146 · Persist versioned animation source and complete replay metadata
pub mod cc_146;
/// CC-147 · Build animation authoring in the existing Graphics panel
pub mod cc_147;
/// CC-148 · Install and roll back pinned scene runtime packs
pub mod cc_148;
/// CC-149 · Confine arbitrary Python execution on Linux
#[cfg(target_os = "linux")]
pub mod cc_149;
/// CC-150 · Confine authored scenes in a Windows worker
pub mod cc_150;
/// CC-151 · Confine authored scenes in a signed macOS helper
pub mod cc_151;
/// CC-152 · Implement the pinned 3b1b ManimGL adapter
pub mod cc_152;
/// CC-153 · Qualify the independent Manim Community adapter
pub mod cc_153;
/// CC-155 · Verify rendered scene artifacts before timeline use
pub mod cc_155;
/// CC-156 · Fit generated clips to the requested edit scope
pub mod cc_156;
