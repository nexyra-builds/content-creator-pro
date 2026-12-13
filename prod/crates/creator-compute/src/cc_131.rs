//! CC-131 · Guarantee a complete forced CPU path
//! Assignment: planning/tickets/CC-131.md
//! Prerequisites: CC-08, CC-37, CC-41

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-131 · Guarantee a complete forced CPU path
///
/// Separate optional acceleration from the media and application baseline so no supported operation requires a vendor compute runtime.
///
/// A CPU-only machine can complete each released workflow at the requested output settings.
///
/// # Implementation checklist
/// - [ ] `CC-131.01` Implement CPU drawing, capture readback, software decode, full effect composition, audio mixing and software encoding.
/// - [ ] `CC-131.02` Retain CPU speech, frame analysis and software-capable motion graphics paths with installed optional packs.
/// - [ ] `CC-131.03` Ensure CPU-only selection avoids vendor codec and compute libraries while allowing ordinary OS display and capture services.
/// - [ ] `CC-131.04` Preserve all effects, frame rates and output sizes even when processing takes longer.
/// - [ ] `CC-131.05` Surface genuine unsupported profiles without lowering settings.
///
/// # Required behavior and failure handling
/// Run the agreed workflows without a discrete GPU and with optional runtimes removed. Verify a 4K60 CPU export retains all effects and unsupported parameters return an actionable error.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
#[allow(unused_variables)]
pub fn plan_cpu_only_route(
    ctx: &TaskContext,
    profile: &DeliveryProfile,
    stages: &[Stage],
) -> Result<Vec<StageRoute>, Failure> {
    ctx.pending("CC-131")
}
