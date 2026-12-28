//! CC-48 · Implement the Nexyra visual tokens and type system
//! Assignment: planning/tickets/CC-48.md
//! Prerequisites: CC-47

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-48 · Implement the Nexyra visual tokens and type system
///
/// A shared Rust theme keeps the supplied workspace recognizable across drawing backends.
///
/// Controls, text and timeline items retain their identity across scale and theme changes.
///
/// # Implementation checklist
/// - [ ] `CC-48.01` Apply shell #071521, panel #0c2030, outline #244761 and text #e7f0f8 with #9bb0c3 secondary.
/// - [ ] `CC-48.02` Define the blue primary gradient, aqua focus, violet graphics, coral audio and gold cue badges with textual distinctions.
/// - [ ] `CC-48.03` Use the 4 px spacing grid, 29 px shell, 17 px panels, 23–27 px viewer and 6–9 px cards.
/// - [ ] `CC-48.04` Implement the dark rim, fine inner borders, pill controls and separate 2 px focus ring.
/// - [ ] `CC-48.05` Qualify licensed fonts or metric-compatible fallbacks with tabular time numerals and readable scale.
/// - [ ] `CC-48.06` Preserve 44 px touch targets and 12 px trim hit zones.
///
/// # Required behavior and failure handling
/// Review fixed-size theme snapshots on GPU and software renderers. Substitute an unavailable font and ensure no labels disappear or lose contrast.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn resolve_nexyra_theme(
    ctx: &TaskContext,
    scale: f32,
    high_contrast: bool,
) -> Result<ThemeTokens, Failure> {
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-48"));
    }
    if !scale.is_finite() || scale <= 0. {
        return Err(Failure::Invalid("CC-48"));
    }
    // CC-48.01/.02/.05. Keep the requested logical type multiplier
    // independent of the display palette and the physical monitor DPI.
    Ok(ThemeTokens {
        surface: if high_contrast {
            [0, 0, 0, 255]
        } else {
            [0x07, 0x15, 0x21, 255]
        },
        text: if high_contrast {
            [255; 4]
        } else {
            [0xe7, 0xf0, 0xf8, 255]
        },
        focus: [0x43, 0xe4, 0xef, 255],
        type_scale: scale,
    })
}
