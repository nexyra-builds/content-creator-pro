//! CC-17 · Build a signed per-user NSIS setup EXE
//! Assignment: planning/tickets/CC-17.md
//! Prerequisites: CC-16

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-17 · Build a signed per-user NSIS setup EXE
///
/// Support ordinary Windows installation and silent deployment from the verified stage.
///
/// The Windows x64 EXE installs one discoverable application with a signed uninstaller.
///
/// # Implementation checklist
/// - [ ] `CC-17.01` Author setup.nsi against the common staged list and accept an explicit OUTFILE.
/// - [ ] `CC-17.02` Install per user and handle Unicode paths and desktop registration.
/// - [ ] `CC-17.03` Sign the generated uninstaller and final EXE and verify both.
/// - [ ] `CC-17.04` Support interactive and /S flows with recorded completion codes.
/// - [ ] `CC-17.05` Prevent or explicitly migrate an existing managed install without removing projects.
/// - [ ] `CC-17.06` Emit content-creator-pro-{version}-windows-x64.exe using the exact version in the candidate inventory. Bind its SHA-256 to the tested binary and target.
///
/// # Required behavior and failure handling
/// Run interactive and silent installs on separate snapshots and launch as a standard user. Install over a conflicting MSI and confirm the documented safe behavior without data loss.
///
/// # Evidence to close
/// Attach CI run, revision, target triple, toolchain, output digest and native verification log. Include failure logs and any outstanding qualification gaps.
#[allow(unused_variables)]
pub fn build_per_user_setup(
    ctx: &TaskContext,
    signed_stage: &Payload,
    signer: &SignerRef,
) -> Result<Package, Failure> {
    ctx.pending("CC-17")
}
