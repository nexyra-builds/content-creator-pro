//! CC-21 · Build the arm64 managed PKG
//! Assignment: planning/tickets/CC-21.md
//! Prerequisites: CC-19

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-21 · Build the arm64 managed PKG
///
/// Implement the engineering plan's additional managed installation format for Apple silicon.
///
/// Apple Installer deploys the signed arm64 app to Applications with a verifiable receipt.
///
/// # Implementation checklist
/// - [ ] `CC-21.01` Use the same arm64 app as the matching DMG.
/// - [ ] `CC-21.02` Invoke productbuild with Developer ID Installer and /Applications as the destination.
/// - [ ] `CC-21.03` Inspect component paths and version and isolate the arm64 PKG filename.
/// - [ ] `CC-21.04` Verify the PKG signature and preserve the receipt for lifecycle testing.
/// - [ ] `CC-21.05` Emit content-creator-pro-{version}-macos-arm64.pkg using the exact version in the candidate inventory. Bind its SHA-256 to the tested binary and target.
///
/// # Required behavior and failure handling
/// Install on a clean M1 user environment and inspect the installed architecture. Reject a wrong signing identity or a package containing a different revision.
///
/// # Evidence to close
/// Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.
#[allow(unused_variables)]
pub fn build_apple_silicon_pkg(
    ctx: &TaskContext,
    signed_bundle: &Payload,
    installer_identity: &SignerRef,
) -> Result<Package, Failure> {
    ctx.pending("CC-21")
}
