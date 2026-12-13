//! CC-63, CC-64, CC-65, CC-66, CC-67, CC-68, CC-69, CC-70, CC-71, CC-72, CC-73, CC-74, CC-75, CC-76, CC-77, CC-78, CC-79
//! Typed capture operations. Each module owns a single Jira contract.
#![forbid(unsafe_code)]
/// CC-63 · Create the native recorder state machine
pub mod cc_063;
/// CC-64 · Preflight the selected sources and recording destination
pub mod cc_064;
/// CC-65 · Persist independent stream packets and geometry events
pub mod cc_065;
/// CC-66 · Synchronize device clocks through pauses and reconnects
pub mod cc_066;
/// CC-67 · Implement native Wayland portal and PipeWire video
pub mod cc_067;
/// CC-68 · Implement X11 screen and window recording
pub mod cc_068;
/// CC-69 · Capture Linux microphone, monitor audio and optional camera independently
pub mod cc_069;
/// CC-70 · Capture desktop windows through Windows.Graphics.Capture
pub mod cc_070;
/// CC-71 · Separate WASAPI recording and Media Foundation camera sources
pub mod cc_071;
/// CC-72 · Implement ScreenCaptureKit content filters and system sound
pub mod cc_072;
/// CC-73 · Synchronize AVFoundation camera and microphone samples
pub mod cc_073;
/// CC-74 · Record consent-scoped pointer metadata and fallback capabilities
pub mod cc_074;
/// CC-75 · Implement countdown, pause and compact recording controls
pub mod cc_075;
/// CC-76 · Run local scheduled and overnight recordings with explicit consent
pub mod cc_076;
/// CC-77 · Journal independently recoverable recording fragments
pub mod cc_077;
/// CC-78 · Record live picture-in-picture while retaining independent originals
pub mod cc_078;
/// CC-79 · Keep presenter notes and capture warnings out of the take
pub mod cc_079;
