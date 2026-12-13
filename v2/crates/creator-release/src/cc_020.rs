//! CC-20 · Build the arm64 drag-install DMG
//! Assignment: planning/tickets/CC-20.md
//! Prerequisites: CC-19

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-20 · Build the arm64 drag-install DMG
///
/// Package the native Apple silicon application for Finder installation on M1 and newer hardware.
///
/// The DMG contains one properly signed arm64 app that launches after copying to Applications.
///
/// # Implementation checklist
/// - [ ] `CC-20.01` Stage a clean disk directory and use ditto to preserve the signed bundle.
/// - [ ] `CC-20.02` Provide the Applications link and build the image with hdiutil.
/// - [ ] `CC-20.03` Sign the DMG using Developer ID Application and a distinct disk identifier.
/// - [ ] `CC-20.04` Verify the arm64 payload, version and matrix filename before notarization.
/// - [ ] `CC-20.05` Emit content-creator-pro-{version}-macos-arm64.dmg using the exact version in the candidate inventory. Bind its SHA-256 to the tested binary and target.
///
/// # Required behavior and failure handling
/// Mount and inspect the image on M1. Reject an Intel-only embedded executable or an app that resolves libraries from the mounted image after copying.
///
/// # Evidence to close
/// Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.
#[allow(unused_variables)]
pub fn build_apple_silicon_dmg(
    ctx: &TaskContext,
    signed_bundle: &Payload,
    signer: &SignerRef,
) -> Result<Package, Failure> {
    ctx.pending("CC-20")
}
