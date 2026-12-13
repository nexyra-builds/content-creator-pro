//! CC-184 · Qualify spoken languages independently of the interface
//! Assignment: planning/tickets/CC-184.md
//! Prerequisites: CC-02, CC-107, CC-112, CC-183

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-184 · Qualify spoken languages independently of the interface
///
/// The audit identifies a version-specific 23-language expansion in the reference product. Test recognition, transcript search and caption generation with the actual local engines.
///
/// Each supported capability has a published language matrix with no assumed equivalence to UI localization.
///
/// # Implementation checklist
/// - [ ] `CC-184.01` Reconcile reference languages with available licensed packs and log unmatched locales.
/// - [ ] `CC-184.02` Use native-reviewed audio, names and punctuation.
/// - [ ] `CC-184.03` Score transcription, search, timing and protected disfluencies per language.
/// - [ ] `CC-184.04` Qualify optional local translation separately.
/// - [ ] `CC-184.05` Expose manual correction and downgrade unsupported cleanup to review.
/// - [ ] `CC-184.06` Do not copy another product’s hardware restriction.
///
/// # Required behavior and failure handling
/// Switch UI locale while replaying two distinct spoken languages. Verify output selection, Unicode and search survive. An untested language cannot receive a production label.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
#[allow(unused_variables)]
pub fn review_spoken_language(
    ctx: &TaskContext,
    locale: &str,
    model: &ModelPack,
    measurements: &[Proof],
) -> Result<Review, Failure> {
    ctx.pending("CC-184")
}
