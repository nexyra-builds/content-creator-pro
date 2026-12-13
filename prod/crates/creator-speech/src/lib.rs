//! CC-106, CC-107, CC-108, CC-109, CC-110, CC-111, CC-112, CC-113, CC-114, CC-115, CC-116, CC-117
//! Typed speech operations. Each module owns a single Jira contract.
#![forbid(unsafe_code)]
/// CC-106 · Manage verified local speech model packs
pub mod cc_106;
/// CC-107 · Transcribe selected narration with whisper.cpp on CPU
pub mod cc_107;
/// CC-108 · Align words across chunk boundaries and retain uncertainty
pub mod cc_108;
/// CC-109 · Edit caption wording and repair untimed legacy cues
pub mod cc_109;
/// CC-110 · Cut and restore video through transcript selections
pub mod cc_110;
/// CC-111 · Export original and finished transcripts without rendering video
pub mod cc_111;
/// CC-112 · Provide eight editable offline caption styles
pub mod cc_112;
/// CC-113 · Import and deliver timed SRT and WebVTT tracks
pub mod cc_113;
/// CC-114 · Qualify iTT and CEA-608 separately by output profile
pub mod cc_114;
/// CC-115 · Detect pauses and acoustic hesitations independently of text
pub mod cc_115;
/// CC-116 · Calibrate conservative cleanup for meaning and screen action
pub mod cc_116;
/// CC-117 · Preview and commit synchronized cleanup cuts
pub mod cc_117;
