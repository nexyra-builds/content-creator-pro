//! CC-58 · Implement interruptible liquid transitions in Rust
//! Assignment: planning/tickets/CC-58.md
//! Prerequisites: CC-48, CC-49

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-58 · Implement interruptible liquid transitions in Rust
///
/// Elastic decoration must not change edit times, hit targets or video playback.
///
/// Buttons, pills, panels and focus changes settle smoothly and react immediately to interruption.
///
/// # Implementation checklist
/// - [ ] `CC-58.01` Track position and velocity using elapsed-time damped springs with bounded transforms and long-frame subdivision.
/// - [ ] `CC-58.02` Redirect interrupted transitions from current motion and stop redraws after settling.
/// - [ ] `CC-58.03` Start tuning near 0.98 scale and 100 ms press, 160–220 ms selection, 200 ms drawers, 220 ms cards and 140–220 ms undo.
/// - [ ] `CC-58.04` Keep labels crisp, stable hit regions and direct manipulation of playhead, sliders, boundaries and focus handles.
/// - [ ] `CC-58.05` Avoid full-window blur and idle animation loops.
/// - [ ] `CC-58.06` Honor reduced motion and simplify decoration on software drawing without changing exported effects.
///
/// # Required behavior and failure handling
/// Rapidly reverse a panel transition during a precise trim. Validate no overshoot of edit coordinates, no idle redraw loop and identical rendered video with reduced motion enabled.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
///
/// The first key is the initial decorative state at time zero. Subsequent
/// keys are target changes at elapsed times, not interpolated waypoints.
/// An initial target may also have time zero. Append a target when interrupted
/// and retain the preceding keys: replay preserves position and velocity without
/// adding transient UI state to the shared project motion types.
///
/// A settled result equals the active target exactly. The caller then stops
/// scheduling redraws and can replace the history with that one settled key.
/// Callers keep logical layout, labels, hit regions and editing coordinates
/// independent of this sample, and simplify decoration on software renderers.
/// Keep at most 1,024 keys and a 24-hour elapsed horizon in a transient curve;
/// these bounds limit replay work, not project duration or authored effects.
pub fn sample_liquid_motion(
    ctx: &TaskContext,
    curve: &MotionCurve,
    elapsed: Duration,
    reduced_motion: bool,
) -> Result<MotionSample, Failure> {
    use std::sync::atomic::Ordering;

    const INVALID: Failure = Failure::Invalid("CC-58");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-58"))
        } else {
            Ok(())
        }
    };
    check()?;
    const MAX_ELAPSED: Duration = Duration::from_secs(24 * 60 * 60);
    if curve.keys.len() > 1_024 || elapsed > MAX_ELAPSED {
        return Err(INVALID);
    }
    let (start, first) = curve.keys.first().ok_or(INVALID)?;
    if !start.is_zero() {
        return Err(INVALID);
    }
    let values = |sample: &MotionSample| {
        [
            f64::from(sample.offset.x),
            f64::from(sample.offset.y),
            f64::from(sample.scale),
            f64::from(sample.opacity),
        ]
    };
    let mut previous = Duration::ZERO;
    for (at, sample) in &curve.keys {
        check()?;
        if *at < previous
            || *at > MAX_ELAPSED
            || values(sample).iter().any(|v| !v.is_finite())
            || sample.scale <= 0.0
            || !(0.0..=1.0).contains(&sample.opacity)
        {
            return Err(INVALID);
        }
        previous = *at;
    }
    // CC-58.06. Reduced motion changes only this UI decoration. It neither
    // evaluates project effects nor delays the accepted input command.
    if reduced_motion {
        return Ok(
            curve.keys[curve.keys.partition_point(|(at, _)| *at <= elapsed) - 1]
                .1
                .clone(),
        );
    }

    // CC-58.01–03. A lightly damped spring has a small elastic response
    // and settles near the 160–220 ms selection/drawer starting range.
    // The exact damped step keeps sampling independent of display cadence.
    // Subdivide a delayed frame at 120 Hz, with at most 120 normal steps;
    // an analytic tail accounts for longer suspension without a catch-up loop.
    const OMEGA: f64 = 48.0;
    const DAMPING: f64 = 0.8;
    let decay_rate = DAMPING * OMEGA;
    let frequency = OMEGA * (1.0 - DAMPING * DAMPING).sqrt();
    let advance = |position: &mut [f64; 4],
                   velocity: &mut [f64; 4],
                   target: [f64; 4],
                   duration: Duration|
     -> Result<(), Failure> {
        if duration.is_zero() || (*position == target && velocity.iter().all(|v| *v == 0.0)) {
            return Ok(());
        }
        let mut lower = [0.0; 4];
        let mut upper = [0.0; 4];
        let mut epsilon = [0.0; 4];
        for axis in 0..4 {
            let span = (position[axis] - target[axis]).abs();
            // Bound overshoot using this segment's displacement and inherited
            // velocity. Appending a future target cannot change an earlier arc.
            let margin = (span * 0.1).max(velocity[axis].abs() / OMEGA);
            lower[axis] = (position[axis].min(target[axis]) - margin).max(-f64::from(f32::MAX));
            upper[axis] = (position[axis].max(target[axis]) + margin).min(f64::from(f32::MAX));
            epsilon[axis] = (span * 0.0001).max(match axis {
                0 | 1 => 0.01,
                2 => 0.0001,
                _ => 0.001,
            });
        }
        lower[2] = lower[2].max(f64::from(f32::from_bits(1)));
        lower[3] = lower[3].max(0.0);
        upper[3] = upper[3].min(1.0);
        let seconds = duration.as_secs_f64();
        let normal = seconds.min(1.0);
        let steps = (normal * 120.0).ceil().max(1.0) as usize;
        let tail = seconds - normal;
        for step in 0..steps + usize::from(tail > 0.0) {
            check()?;
            let dt = if step < steps {
                normal / steps as f64
            } else {
                tail
            };
            let attenuation = (-decay_rate * dt).exp();
            let (sine, cosine) = (frequency * dt).sin_cos();
            let mut settled = true;
            for axis in 0..4 {
                let displacement = position[axis] - target[axis];
                let speed = velocity[axis];
                let next = target[axis]
                    + attenuation
                        * (displacement * cosine
                            + (speed + decay_rate * displacement) * sine / frequency);
                let next_speed = attenuation
                    * (speed * cosine
                        - (decay_rate * speed + OMEGA * OMEGA * displacement) * sine / frequency);
                position[axis] = next.clamp(lower[axis], upper[axis]);
                velocity[axis] = if (next <= lower[axis] && next_speed < 0.0)
                    || (next >= upper[axis] && next_speed > 0.0)
                {
                    0.0
                } else {
                    next_speed
                };
                settled &= (position[axis] - target[axis]).abs() <= epsilon[axis]
                    && velocity[axis].abs() <= epsilon[axis] * OMEGA;
            }
            if settled {
                *position = target;
                *velocity = [0.0; 4];
                break;
            }
        }
        Ok(())
    };

    let mut position = values(first);
    let mut velocity = [0.0; 4];
    let mut target = position;
    let mut cursor = Duration::ZERO;
    for (at, sample) in curve
        .keys
        .iter()
        .skip(1)
        .take_while(|(at, _)| *at <= elapsed)
    {
        check()?;
        advance(&mut position, &mut velocity, target, *at - cursor)?;
        // CC-58.02. Only the target changes on interruption. In particular,
        // do not replace current velocity with zero or queue a second animation.
        target = values(sample);
        cursor = *at;
    }
    advance(&mut position, &mut velocity, target, elapsed - cursor)?;
    check()?;
    Ok(MotionSample {
        offset: Point {
            x: position[0] as f32,
            y: position[1] as f32,
        },
        scale: position[2] as f32,
        opacity: position[3] as f32,
    })
}
