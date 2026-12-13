//! CC-240 · Verify PROD-06 — Windows/macOS/AppImage releases and clean-machine acceptance
//! Assignment: planning/tickets/CC-240.md
//! Prerequisites: CC-01, CC-02, CC-03, CC-05, CC-08, CC-09, CC-10, CC-11, CC-12, CC-13, CC-14, CC-15, CC-16, CC-17, CC-18, CC-19, CC-20, CC-21, CC-22, CC-23, CC-24, CC-25, CC-143, CC-227, CC-228, CC-229, CC-230, CC-231, CC-232, CC-233, CC-234

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-240 · Verify PROD-06 — Windows/macOS/AppImage releases and clean-machine acceptance
///
/// Baseline (Partial. Platform acceptance unverified). Actual Linux DEB/RPM packages were built and inspected. Native --version/--self-check work. Windows/macOS/AppImage build recipes exist.  Gap to close. Actual Windows EXE/MSI, Apple-silicon/Intel Mac DMG and Linux AppImage deliveries remain missing. Clean-machine install/launch/record/export/upgrade/uninstall, signing/notarization, signed updates and beginner-friendly runtime provisioning remain unqualified or absent.
///
/// Install real release artifacts on each supported clean OS/architecture without developer tools. Grant normal OS permissions, record/edit/export, upgrade without project loss and uninstall cleanly. Validate the actual shipped dependencies and signatures.
///
/// # Implementation checklist
/// - [ ] `CC-240.01` Build and independently install every package. Repeat final acceptance in lesson 12.
/// - [ ] `CC-240.02` Install real release artifacts on each supported clean OS/architecture without developer tools.
/// - [ ] `CC-240.03` Grant normal OS permissions, record/edit/export, upgrade without project loss and uninstall cleanly.
/// - [ ] `CC-240.04` Validate the actual shipped dependencies and signatures.
/// - [ ] `CC-240.05` Run the linked regression cases against the same candidate. Reproduce at least one failure or cancellation and verify the promised recovery.
/// - [ ] `CC-240.06` Attach the revision, environment, steps, expected and observed results, and artifact hashes. Keep the gate open if a required environment is untested.
///
/// # Required behavior and failure handling
/// Exercise the linked implementation tests on the same installed candidate. Build and independently install every package. Repeat final acceptance in lesson 12. Repeat after a restart. Omit a required proof and verify that release qualification fails.
///
/// # Evidence to close
/// Record the signed candidate digest, test ID, OS and hardware, inputs, expected and observed results, a failure trace and reviewer. Missing proof keeps the decision open.
#[allow(unused_variables)]
pub fn review_installer_matrix(
    ctx: &TaskContext,
    packages: &[Package],
    clean_machines: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-240")
}
