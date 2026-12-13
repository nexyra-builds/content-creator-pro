//! CC-22 · Build the Intel drag-install DMG
//! Assignment: planning/tickets/CC-22.md
//! Prerequisites: CC-19

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-22 · Build the Intel drag-install DMG
///
/// Prepare an independently qualified Finder distribution for Intel Macs.
///
/// An Intel user can install a native x86-64 app without any dependency on MLX.
///
/// # Implementation checklist
/// - [ ] `CC-22.01` Copy the Intel signed bundle into clean image staging with ditto.
/// - [ ] `CC-22.02` Add an Applications link, generate the DMG and sign its distinct disk identifier.
/// - [ ] `CC-22.03` Verify all required x86-64 slices and reject mandatory Apple silicon helpers.
/// - [ ] `CC-22.04` Use the macos-x64 artifact name and record the exact version.
/// - [ ] `CC-22.05` Emit content-creator-pro-{version}-macos-x64.dmg using the exact version in the candidate inventory. Bind its SHA-256 to the tested binary and target.
///
/// # Required behavior and failure handling
/// Copy from the mounted DMG and eject it on Intel hardware. A missing x86-64 helper or an MLX loader dependency must fail the check.
///
/// # Evidence to close
/// Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.
#[allow(unused_variables)]
pub fn build_intel_dmg(
    ctx: &TaskContext,
    signed_bundle: &Payload,
    signer: &SignerRef,
) -> Result<Package, Failure> {
    ctx.pending("CC-22")
}
