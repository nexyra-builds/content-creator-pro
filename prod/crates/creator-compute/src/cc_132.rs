//! CC-132 · Replace one-frame checks with per-profile probes
//! Assignment: planning/tickets/CC-132.md
//! Prerequisites: CC-131

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-132 · Replace one-frame checks with per-profile probes
///
/// Probe actual hardware behavior asynchronously so unavailable devices never appear ready based on a build flag.
///
/// The diagnostic panel distinguishes supported, unavailable, busy, failed and untested stages for the exact requested profile.
///
/// # Implementation checklist
/// - [ ] `CC-132.01` Start CPU processing before optional probes.
/// - [ ] `CC-132.02` Key results by stage, OS, driver, device ID, worker digest, codec, profile, pixel format, dimensions and rational frame rate.
/// - [ ] `CC-132.03` Exercise real decode, transfer, filter, encode and mux operations and confirm device use and playable output.
/// - [ ] `CC-132.04` Invalidate results on driver or binary changes, memory failure or device loss.
/// - [ ] `CC-132.05` Include copy and initialization cost in measured throughput.
///
/// # CC-135-sub-1 implementation checklist
/// - [ ] `CC-135-sub-1.01` Discover actual adapter identity, runtime and driver on the existing background startup/configuration path; support Windows/Linux NVIDIA or AMD and native Apple silicon M1 onward without inferring backend from OS or vendor alone.
/// - [ ] `CC-135-sub-1.02` Extend Backend, Capability and saved settings compatibly with explicit AMD media/compute identities and operation profiles: video codec/format/size/rate, speech verified model digest/precision/audio format, and graphics or audio operation/version/input properties.
/// - [ ] `CC-135-sub-1.03` Qualify draw, decode, compose, scene analysis, speech, eligible audio processing and encode independently; a codec engine must not require CUDA/ROCm compute eligibility and a failed operation must not disable unrelated qualified routes.
/// - [ ] `CC-135-sub-1.04` Add persisted per-stage device/backend preferences and preferred-versus-actual diagnostics in the existing Performance page; migrate existing settings without resetting CPU/RAM percentages, mode or saved choices.
/// - [ ] `CC-135-sub-1.05` Retain fresh-profile 80% CPU/80% RAM and Prefer device defaults. CPU only skips optional processing runtime loads; Auto requires a complete-operation benefit; Prefer device still requires correctness, resources and an exact qualified profile.
/// - [ ] `CC-135-sub-1.06` Represent untested, unavailable, busy and failed separately; preserve a stale saved preference for user visibility when hardware disappears, select a safe actual route and explain why.
/// - [ ] `CC-135-sub-1.07` Bound optional discovery/probe work, publish usable CPU state independently and reject stale asynchronous results after settings or device changes; never load GPU runtimes on the UI or real-time audio thread.
///
/// # Required behavior and failure handling
/// Supply a device that accepts 64×64 but fails at 4K. Confirm only the tested profile is enabled, and changing the driver invalidates its old result.
///
/// # Evidence to close
/// Attach the hardware and driver manifest, forced backend, input digest, raw measurements, fallback result and reproducible commands.
#[allow(unused_variables)]
pub fn probe_stage_profile(
    ctx: &TaskContext,
    platform: Platform,
    stage: Stage,
    backend: Backend,
    profile: &VideoProfile,
) -> Result<Capability, Failure> {
    ctx.pending("CC-132")
}
