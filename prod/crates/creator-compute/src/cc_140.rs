//! CC-140 · Verify VideoToolbox hardware decode and encode
//! Assignment: planning/tickets/CC-140.md
//! Prerequisites: CC-132, CC-133, CC-135

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-140 · Verify VideoToolbox hardware decode and encode
///
/// Distinguish genuine hardware sessions from a VideoToolbox API call that may internally use software.
///
/// Intel and Apple silicon report the actual working codec backend independently of MLX.
///
/// # Implementation checklist
/// - [ ] `CC-140.01` Probe supported H.264 decoding and encoding at the requested profile.
/// - [ ] `CC-140.02` Require a hardware session for the hardware probe and query UsingHardwareAcceleratedVideoEncoder.
/// - [ ] `CC-140.03` Keep separate evidence for decoding, encoding and composition.
/// - [ ] `CC-140.04` Report software fallback in Auto and respect CPU only.
/// - [ ] `CC-140.05` Exercise the path without MLX installed.
///
/// # Required behavior and failure handling
/// Run on M1 and Intel, then force a software-only session. A successful software-assisted export must not be recorded as a hardware pass.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
#[allow(unused_variables)]
pub fn inspect_videotoolbox_sessions(
    ctx: &TaskContext,
    source: &MediaSource,
    output: &VideoProfile,
) -> Result<Vec<Capability>, Failure> {
    ctx.pending("CC-140")
}
