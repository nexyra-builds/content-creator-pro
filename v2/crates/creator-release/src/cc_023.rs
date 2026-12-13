//! CC-23 · Build the Intel managed PKG
//! Assignment: planning/tickets/CC-23.md
//! Prerequisites: CC-19

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-23 · Build the Intel managed PKG
///
/// Add the plan's proposed Apple Installer option for managed x86-64 systems.
///
/// The Intel PKG installs the native Intel application without needing an Apple silicon runtime.
///
/// # Implementation checklist
/// - [ ] `CC-23.01` Choose the verified x86-64 signed payload and check deployment target.
/// - [ ] `CC-23.02` Build with productbuild and Developer ID Installer targeting /Applications.
/// - [ ] `CC-23.03` Verify the managed package's signature, component identity and declared version.
/// - [ ] `CC-23.04` Keep its macos-x64 name distinct from arm64 and record its receipt.
/// - [ ] `CC-23.05` Emit content-creator-pro-{version}-macos-x64.pkg using the exact version in the candidate inventory. Bind its SHA-256 to the tested binary and target.
///
/// # Required behavior and failure handling
/// Install on an Intel Mac without MLX and inspect the resulting application. Supplying an arm64-only payload must fail before promotion.
///
/// # Evidence to close
/// Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.
#[allow(unused_variables)]
pub fn build_intel_pkg(
    ctx: &TaskContext,
    signed_bundle: &Payload,
    installer_identity: &SignerRef,
) -> Result<Package, Failure> {
    ctx.pending("CC-23")
}
