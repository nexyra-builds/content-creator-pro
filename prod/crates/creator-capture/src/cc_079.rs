//! CC-79 · Keep presenter notes and capture warnings out of the take
//! Assignment: planning/tickets/CC-79.md
//! Prerequisites: CC-04, CC-64

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-79 · Keep presenter notes and capture warnings out of the take
///
/// Expose local script, notes and preparation checklist alongside recording controls for a beginner.
///
/// A presenter can follow notes and notice capture problems without embedding private text into the demo.
///
/// # Implementation checklist
/// - [ ] `CC-79.01` Store notes separately from the composition.
/// - [ ] `CC-79.02` Allow a preflight checklist and compact notes display.
/// - [ ] `CC-79.03` Detect whether the controller can be excluded.
/// - [ ] `CC-79.04` Offer a separate display or hide sensitive notes when exclusion is unavailable.
/// - [ ] `CC-79.05` Surface dropped frames, overload and remaining disk while minimized.
///
/// # Required behavior and failure handling
/// Record a test window with a distinctive note and induce overload. Check captured pixels and audio for the note and confirm a visible warning.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn prepare_private_presenter_notes(
    ctx: &TaskContext,
    controller_may_be_captured: bool,
    notes: &str,
    display: Rect,
) -> Result<ViewState, Failure> {
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-79"));
    }
    if ![
        display.origin.x,
        display.origin.y,
        display.width,
        display.height,
    ]
    .into_iter()
    .all(f32::is_finite)
        || display.width <= 0.
        || display.height <= 0.
    {
        return Err(Failure::Invalid("CC-79"));
    }
    // A window selection alone cannot prove the controller is excluded.
    // None prevents even a placeholder from being drawn during preview.
    let viewport = Rect {
        width: display.width.min(480.),
        height: (display.height * 0.24).clamp(72., 160.).min(display.height),
        ..display
    };
    Ok(ViewState {
        viewport,
        pan: Point { x: 0., y: 0. },
        zoom: 1.,
        transport: None,
        presenter_notes: (!controller_may_be_captured).then(|| notes.to_owned()),
    })
}
