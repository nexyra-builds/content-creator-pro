//! CC-136 · Qualify NVDEC and hardware frame transfers
//! Assignment: planning/tickets/CC-136.md
//! Prerequisites: CC-38, CC-132, CC-133, CC-135

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-136 · Qualify NVDEC and hardware frame transfers
///
/// Add optional decoding on real Windows and Linux devices using the installed FFmpeg stack.
///
/// Supported streams use verified device surfaces while incompatible clips continue on software.
///
/// # Implementation checklist
/// - [ ] `CC-136.01` Consult device capabilities before probing the actual bundled binary.
/// - [ ] `CC-136.02` Decode the 120-frame HD fixture with hardware output and inspect surfaces and counts.
/// - [ ] `CC-136.03` Download 8-bit 4:2:0 surfaces through NV12 and negotiate appropriate formats for other profiles.
/// - [ ] `CC-136.04` Preserve PTS, color range, dimensions and buffer lifetime during transfers.
/// - [ ] `CC-136.05` Compare sustained throughput including copies with CPU.
///
/// # Required behavior and failure handling
/// Run separately on Windows and Linux with a supported driver, a missing driver and an unsupported profile. Decode must continue on CPU without incorrectly disabling independent NVENC.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
#[allow(unused_variables)]
pub fn probe_nvdec_transfer(
    ctx: &TaskContext,
    source: &MediaSource,
    surface_budget: &ResourceBudget,
) -> Result<Capability, Failure> {
    ctx.pending("CC-136")
}
