//! CC-18 · Build a signed managed MSI with repair and rollback
//! Assignment: planning/tickets/CC-18.md
//! Prerequisites: CC-16

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-18 · Build a signed managed MSI with repair and rollback
///
/// Support Windows Installer lifecycle management for enterprise users.
///
/// Administrators can install, repair, upgrade and remove the same version used in the desktop channel.
///
/// # Implementation checklist
/// - [ ] `CC-18.01` Author Product.wxs with stable UpgradeCode, component identity, x64 architecture and explicit upgrade rules.
/// - [ ] `CC-18.02` Build with pinned WiX against the verified shared payload.
/// - [ ] `CC-18.03` Sign and verify the MSI, checking all external process exits.
/// - [ ] `CC-18.04` Support quiet installation with logs, reboot-required results, repair and removal.
/// - [ ] `CC-18.05` Protect per-user data and handle conflicts with an EXE installation.
/// - [ ] `CC-18.06` Emit content-creator-pro-{version}-windows-x64.msi using the exact version in the candidate inventory. Bind its SHA-256 to the tested binary and target.
///
/// # Required behavior and failure handling
/// Run msiexec with /qn /norestart and verbose logs. Inject an upgrade failure and verify rollback restores the usable old app and preserves previous projects.
///
/// # Evidence to close
/// Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.
#[allow(unused_variables)]
pub fn build_managed_msi(
    ctx: &TaskContext,
    signed_stage: &Payload,
    upgrade_code: &str,
    signer: &SignerRef,
) -> Result<Package, Failure> {
    ctx.pending("CC-18")
}
