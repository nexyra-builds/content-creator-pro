//! CC-98 · Fit animation handles to the visible interval
//! Assignment: planning/tickets/CC-98.md
//! Prerequisites: CC-82, CC-97

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-98 · Fit animation handles to the visible interval
///
/// Silently clamping entry and exit durations makes short graphics difficult to control.
///
/// One timeline clip exposes start, hold and end with clear feedback on timing conflicts.
///
/// # Implementation checklist
/// - [x] `CC-98.01` Initialize visibility from the selection and move phases with the clip body.
/// - [x] `CC-98.02` Attach Enter to the start and Exit to the end with independent drag handles.
/// - [x] `CC-98.03` Fit unlocked phases proportionally on a short clip and display adjusted values.
/// - [x] `CC-98.04` Preserve locked durations and explain impossible fits without modifying them.
/// - [x] `CC-98.05` Link optional sounds to the entrance separately and expose custom timing without arbitrary ceilings.
///
/// # Required behavior and failure handling
/// On 18–25 s use a 0.4 s entrance and 0.3 s exit. Verify boundaries at 18.4 and 24.7. Trim below 0.7 s with both locked and confirm an actionable conflict.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn fit_animation_handles(
    ctx: &TaskContext,
    pose: &CanvasPose,
    length: i64,
) -> Result<[i64; 2], Failure> {
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-98"));
    }
    let Some(m) = pose.motion else {
        return Ok([0, 0]);
    };
    let mut times = [0_i64; 2];
    let mut free = length;
    let mut wanted = 0_i128;
    for i in 0..2 {
        if m[2 * i] == 0 {
            continue;
        }
        let n = m[3 + i]
            .checked_mul(48)
            .filter(|v| *v >= 0)
            .ok_or(Failure::Invalid("Invalid duration."))?;
        times[i] = n;
        if pose.phase_locks[i] {
            if n > free {
                return Err(Failure::Invalid(
                    "Locked animation is longer than this clip. Unlock a phase or extend the clip.",
                ));
            }
            free -= n;
        } else {
            wanted += i128::from(n);
        }
    }
    if wanted > i128::from(free) {
        if !pose.phase_locks[0] {
            times[0] = (i128::from(times[0]) * i128::from(free) / wanted) as i64;
        }
        if !pose.phase_locks[1] {
            times[1] = free - if pose.phase_locks[0] { 0 } else { times[0] };
        }
    }
    Ok(times)
}
