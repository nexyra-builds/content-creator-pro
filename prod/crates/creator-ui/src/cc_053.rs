//! CC-53 · Implement the timeline chooser and nested inspector
//! Assignment: planning/tickets/CC-53.md
//! Prerequisites: CC-51, CC-52

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-53 · Implement the timeline chooser and nested inspector
///
/// A contextual chooser replaces the older always-visible action strip and retains the reference Tools and Export inspector.
///
/// A user can invoke an edit, inspect options and close the panel without losing work.
///
/// # Implementation checklist
/// - [ ] `CC-53.01` Open the chooser on a timeline click with Focus here, Add impact, Add music, Captions, Clean up and More.
/// - [ ] `CC-53.02` Show Pan across, Picture in picture, Insert clip, Add graphic, pointer and advanced actions in context.
/// - [ ] `CC-53.03` Display This moment, This clip, At playhead or Whole video with affected time and explicit duration.
/// - [ ] `CC-53.04` Never expand an empty selection to the full project automatically.
/// - [ ] `CC-53.05` Reuse Tools and Export with Add Elements, Position, Aspect, Background and Stroke controls.
/// - [ ] `CC-53.06` Keep Back, Close and Escape local to the current panel and preserve committed changes.
/// - [ ] `CC-53.07` Show mixed values for multi-selection.
///
/// # Required behavior and failure handling
/// Select 18–25 s and open and close nested panels by mouse and keyboard. Confirm the duration stays seven seconds and an empty range cannot trigger a global edit.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
#[allow(unused_variables)]
pub fn navigate_timeline_inspector(
    ctx: &TaskContext,
    selection: &Selection,
    stack: &[Panel],
    action: PanelAction,
) -> Result<Vec<Panel>, Failure> {
    use std::sync::atomic::Ordering;
    const INVALID: Failure = Failure::Invalid("CC-53");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-53"))
        } else {
            Ok(())
        }
    };
    check()?;

    // CC-53.03–04. Only an explicit WholeVideo selection can address the
    // complete project. Empty and reversed ranges cannot be silently
    // promoted to WholeVideo by entering an effect drawer.
    let active = match selection {
        Selection::WholeVideo => true,
        Selection::Moment(t) => t.ticks >= 0,
        Selection::Clips(ids) => !ids.is_empty(),
        Selection::Range(span) => {
            let (a, b) = (span.start, span.end_exclusive);
            if a.ticks < 0 || b.ticks < 0 {
                false
            } else {
                // Compare exact rational seconds using checked wide math;
                // a mixed-rate selection does not permit float rounding.
                let left = i128::from(a.ticks)
                    .checked_mul(i128::from(a.rate.denominator.get()))
                    .and_then(|v| v.checked_mul(i128::from(b.rate.numerator.get())));
                let right = i128::from(b.ticks)
                    .checked_mul(i128::from(b.rate.denominator.get()))
                    .and_then(|v| v.checked_mul(i128::from(a.rate.numerator.get())));
                left.zip(right).is_some_and(|(left, right)| right > left)
            }
        }
    };

    // The provisional contract does not derive Clone for Panel. Reconstruct
    // only the documented panel identities, without altering project state.
    let copy = |panel: &Panel| match panel {
        Panel::Chooser => Panel::Chooser,
        Panel::Focus => Panel::Focus,
        Panel::Impact => Panel::Impact,
        Panel::Music => Panel::Music,
        Panel::Captions => Panel::Captions,
        Panel::Cleanup => Panel::Cleanup,
        Panel::More => Panel::More,
        Panel::Tools => Panel::Tools,
        Panel::Export => Panel::Export,
        Panel::Graphics => Panel::Graphics,
        Panel::Camera => Panel::Camera,
    };
    let mut next = Vec::new();
    next.try_reserve_exact(stack.len().saturating_add(1))
        .map_err(|_| Failure::Unavailable("CC-53"))?;
    for panel in stack {
        check()?;
        next.push(copy(panel));
    }
    match action {
        PanelAction::Close => next.clear(),
        PanelAction::Back => {
            next.pop();
        }
        PanelAction::Push(panel) => {
            if !active
                && matches!(
                    &panel,
                    Panel::Focus
                        | Panel::Impact
                        | Panel::Music
                        | Panel::Captions
                        | Panel::Cleanup
                        | Panel::Graphics
                        | Panel::Camera
                )
            {
                return Err(INVALID);
            }
            // Repeating a click on the open drawer does not grow the stack
            // or create a duplicate history position. Tools, More and Export
            // remain browsable without selecting an effect scope.
            if let Some(position) = next.iter().rposition(|previous| {
                std::mem::discriminant(previous) == std::mem::discriminant(&panel)
            }) {
                next.truncate(position + 1);
            } else {
                next.push(panel);
            }
        }
    }
    check()?;
    Ok(next)
}
