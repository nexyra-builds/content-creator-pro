//! CC-92 · Build Focus here for a selected sidebar
//! Assignment: planning/tickets/CC-92.md
//! Prerequisites: CC-52, CC-81

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-92 · Build Focus here for a selected sidebar
///
/// A camera move must preserve enough UI context to explain the action while footage keeps playing.
///
/// Selecting a sidebar produces an editable zoom, hold and return over the chosen seconds.
///
/// # Implementation checklist
/// - [ ] `CC-92.01` Invert viewer Fit, crop, inspection zoom and HiDPI transforms into a normalized target rectangle.
/// - [ ] `CC-92.02` Accept a dragged or resized target and ask for one only if ambiguous.
/// - [ ] `CC-92.03` Expand for context and fit a union of required controls inside the safe area.
/// - [ ] `CC-92.04` Evaluate clamped smoothstep easing with initial 0.35 s, 6.30 s and 0.35 s phases for 18–25 s.
/// - [ ] `CC-92.05` Shorten ramps proportionally for short ranges and expose strength, target, duration and easing.
/// - [ ] `CC-92.06` Attach the path to the source and omit editor outlines in export.
///
/// # Required behavior and failure handling
/// Focus the sidebar for 18–25 s and scrub its live controls. Verify unchanged surrounding footage and a correct return after a short selection, retime and reopen.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn focus_selected_region(
    ctx: &TaskContext,
    selection: &Selection,
    target: Rect,
    magnification: f32,
) -> Result<CameraPath, Failure> {
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-92"));
    }
    let Selection::Range(span) = selection else {
        return Err(Failure::Invalid("Choose a video interval to focus."));
    };
    let (a, b) = (span.start, span.end_exclusive);
    let (x, y, w, h) = (
        target.origin.x,
        target.origin.y,
        target.width,
        target.height,
    );
    if a.rate != b.rate
        || a.ticks < 0
        || b.ticks.saturating_sub(a.ticks) < 3
        || ![x, y, w, h, magnification].into_iter().all(f32::is_finite)
        || x < 0.
        || y < 0.
        || w <= 0.
        || h <= 0.
        || x + w > 1.000001
        || y + h > 1.000001
        || !(1.0..=8.).contains(&magnification)
    {
        return Err(Failure::Invalid(
            "Choose a valid target inside the recording.",
        ));
    }
    // The inspector provides the bounding union of the required controls
    // in normalized image coordinates. Preserve the frame aspect and leave
    // a ten percent margin on each side, bounded by the source edges.
    let extent = (1. / magnification).max(w.max(h) / 0.8).min(1.);
    let focus = Rect {
        origin: Point {
            x: (x + w * 0.5 - extent * 0.5).clamp(0., 1. - extent),
            y: (y + h * 0.5 - extent * 0.5).clamp(0., 1. - extent),
        },
        width: extent,
        height: extent,
    };
    let full = Rect {
        origin: Point { x: 0., y: 0. },
        width: 1.,
        height: 1.,
    };
    let ramp = (((u64::from(a.rate.numerator.get()) * 35)
        .div_ceil(100 * u64::from(a.rate.denominator.get()))) as i64)
        .min((b.ticks - a.ticks) / 20)
        .max(1);
    Ok(CameraPath {
        keyframes: vec![
            (a, full.clone()),
            (
                Timestamp {
                    ticks: a.ticks + ramp,
                    ..a
                },
                focus.clone(),
            ),
            (
                Timestamp {
                    ticks: b.ticks - ramp,
                    ..a
                },
                focus,
            ),
            (b, full),
        ],
        locked: vec![span.clone()],
    })
}
