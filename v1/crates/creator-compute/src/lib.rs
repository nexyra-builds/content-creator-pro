//! CC-131, CC-132, CC-133, CC-134, CC-135, CC-136, CC-137, CC-138, CC-139, CC-140, CC-141, CC-142, CC-143, CC-144, CC-145
//! Typed compute operations. Each module owns a single Jira contract.
#![forbid(unsafe_code)]
/// CC-131 · Guarantee a complete forced CPU path
pub mod cc_131;
/// CC-132 · Replace one-frame checks with per-profile probes
pub mod cc_132;
/// CC-133 · Route each processing stage independently
pub mod cc_133;
/// CC-134 · Protect live capture and playback from accelerator contention
pub mod cc_134;
/// CC-135 · Recover a failed accelerator without damaging output
pub mod cc_135;
/// CC-136 · Qualify NVDEC and hardware frame transfers
pub mod cc_136;
/// CC-137 · Qualify NVENC independently at 1080p60 and 4K60
pub mod cc_137;
/// CC-138 · Qualify accelerated drawing and composition separately
pub mod cc_138;
/// CC-139 · Probe CUDA speech and analysis on Linux and Windows
pub mod cc_139;
/// CC-140 · Verify VideoToolbox hardware decode and encode
pub mod cc_140;
/// CC-141 · Integrate local Metal transcription independently of MLX
pub mod cc_141;
/// CC-142 · Create the Rust reference detector for shot suggestions
pub mod cc_142;
/// CC-143 · Isolate an optional signed arm64 MLX worker
pub mod cc_143;
/// CC-144 · Compute MLX scene scores and compare them to Rust
pub mod cc_144;
/// CC-145 · Offer offline MLX Whisper using verified local models
pub mod cc_145;
