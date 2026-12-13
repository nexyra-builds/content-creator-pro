//! CC-138 · Qualify accelerated drawing and composition separately
//! Assignment: planning/tickets/CC-138.md
//! Prerequisites: CC-47, CC-131, CC-133, CC-135

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-138 · Qualify accelerated drawing and composition separately
///
/// Share media semantics between software and wgpu or Metal while measuring independent GPU kernels and surface copies.
///
/// Only supported, equivalent drawing and effect paths are automatically selected.
///
/// # Implementation checklist
/// - [ ] `CC-138.01` Test native software and wgpu drawing separately from the video compositor.
/// - [ ] `CC-138.02` Qualify compatible NVIDIA filters and Metal effects with CPU implementations.
/// - [ ] `CC-138.03` Preserve alpha, glyph layout, mask coverage, focus geometry, pointer timing and color across transfers.
/// - [ ] `CC-138.04` Keep audio on the shared CPU mix and benchmark complete transfer and rendering cost.
/// - [ ] `CC-138.05` Skip unsupported kernels and preserve the CPU equivalent.
///
/// # Required behavior and failure handling
/// Compare matched CPU and GPU frames on the same project including a protected field, text and animated pointer. Disable one GPU effect and verify it renders on CPU instead of disappearing.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
#[allow(unused_variables)]
pub fn probe_graphics_stages(
    ctx: &TaskContext,
    scene: &ScenePlan,
    adapter: &str,
    cpu_frames: &[VideoFrame],
) -> Result<Vec<Capability>, Failure> {
    ctx.pending("CC-138")
}
