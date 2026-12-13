//! CC-118, CC-119, CC-120, CC-121, CC-122, CC-123
//! Typed audio operations. Each module owns a single Jira contract.
#![forbid(unsafe_code)]
/// CC-118 · Clean and level narration with reversible processing
pub mod cc_118;
/// CC-119 · Arrange music and effects using editable waveform lanes
pub mod cc_119;
/// CC-120 · Build beat and shot suggestions with dialogue protection
pub mod cc_120;
/// CC-121 · Fit music to scope and duck only beneath chosen speech
pub mod cc_121;
/// CC-122 · Route subroles and export recoverable channel stems
pub mod cc_122;
/// CC-123 · Curate licensed sound cues and music moods with credits
pub mod cc_123;
