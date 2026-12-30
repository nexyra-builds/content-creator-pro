//! CC-97 · Provide independent Enter, During and Exit animation
//! Assignment: planning/tickets/CC-97.md
//! Prerequisites: CC-96

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-97 · Provide independent Enter, During and Exit animation
///
/// A beginner should be able to combine a slide and fade while keeping the chosen resting position.
///
/// One action applies an editable preset with live preview and no manual keyframes.
///
/// # Implementation checklist
/// - [x] `CC-97.01` Supply Enter choices None, Fade, Slide, Slide + fade, Pop and Gentle zoom.
/// - [x] `CC-97.02` Supply During choices Still, Drift, Pulse and Move A to B.
/// - [x] `CC-97.03` Supply Exit choices None, Fade, Slide, Slide + fade and Shrink.
/// - [x] `CC-97.04` Support rise, draw and typewriter where applicable with direction, intensity, speed and duration.
/// - [x] `CC-97.05` Interpolate offset and opacity together relative to rest pose with ghost start and draggable endpoints.
/// - [x] `CC-97.06` Expose advanced curves and keyframes plus Remove animation and use the same CPU render evaluation in preview and export.
///
/// # Required behavior and failure handling
/// Apply Slide + fade to a label, drag its resting position and reopen. Verify the new endpoint persists, removing motion keeps position and exported effects ignore UI reduced-motion settings.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn animate_overlay_phases(
    ctx: &TaskContext,
    pose: &CanvasPose,
    start: i64,
    length: i64,
    x: &mut String,
    y: &mut String,
    scale: &mut String,
    filters: &mut String,
) -> Result<(), Failure> {
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-97"));
    }
    let Some([enter, during, exit, a, b, dx, dy, strength, speed, curve]) = pose.motion else {
        return Ok(());
    };
    if length <= 0
        || !(0..=8).contains(&enter)
        || !(0..=3).contains(&during)
        || !(0..=4).contains(&exit)
        || a < 0
        || b < 0
        || !(1..=300).contains(&strength)
        || !(1..=500).contains(&speed)
        || dx.unsigned_abs() > 300
        || dy.unsigned_abs() > 300
        || !(0..=2).contains(&curve)
    {
        return Err(Failure::Invalid("Invalid overlay keyframes."));
    }
    let len = length as f64 / 48000.;
    let t = format!("(t-({:.9}))", start as f64 / 48000.);
    let [a, b] = crate::cc_098::fit_animation_handles(ctx, pose, length)?;
    let (a, b) = (a as f64 / 48000., b as f64 / 48000.);
    let ease = |value: String| {
        let u = format!("clip({value},0,1)");
        match curve {
            1 => format!("({u}*{u}*(3-2*{u}))"),
            2 => format!("(1-pow(1-{u},3))"),
            _ => u,
        }
    };
    let first = if a > 0. {
        ease(format!("{t}/{a}"))
    } else {
        "1".into()
    };
    let last = if b > 0. {
        ease(format!("({len}-{t})/{b}"))
    } else {
        "1".into()
    };
    let mid = ease(format!("({t}-{a})/{}", (len - a - b).max(0.00001)));
    let k = strength as f64 / 100.;
    let wave = format!("sin(2*PI*{t}*{speed}/100)");
    for (axis, d, vertical) in [(x, dx, false), (y, dy, true)] {
        let shift = d as f64 * k / 100.;
        let mut terms = Vec::new();
        if matches!(enter, 2 | 3) || enter == 6 && vertical {
            terms.push(format!(
                "{}*(1-{first})",
                if enter == 6 {
                    shift.abs().max(k * 0.12)
                } else {
                    shift
                }
            ));
        }
        if matches!(exit, 2 | 3) {
            terms.push(format!("-({shift})*(1-{last})"));
        }
        if during == 3 {
            terms.push(format!("{shift}*{mid}"));
        }
        if during == 1 {
            terms.push(format!("{shift}*0.2*{wave}*{first}*{last}"));
        }
        for term in terms {
            axis.push_str(&format!("+({term})"));
        }
    }
    let mut factors = Vec::new();
    if enter == 4 {
        factors.push(format!("(0.1+0.9*{first}+{}*sin(PI*{first}))", 0.38 * k));
    }
    if enter == 5 {
        factors.push(format!("(1-{}*(1-{first}))", 0.12 * k));
    }
    if during == 2 {
        factors.push(format!("(1+{}*{wave}*{first}*{last})", 0.07 * k));
    }
    if exit == 4 {
        factors.push(format!("(0.03+0.97*{last})"));
    }
    for f in factors {
        if !scale.is_empty() {
            scale.push('*');
        }
        scale.push_str(&f);
    }
    let mut alpha = String::new();
    if matches!(enter, 1 | 3 | 6) {
        alpha.push_str(&format!("*{first}"));
    }
    if matches!(exit, 1 | 3 | 4) {
        alpha.push_str(&format!("*{last}"));
    }
    if matches!(enter, 7 | 8) {
        let axis = if dx.abs() >= dy.abs() {
            if dx < 0 { "X/W" } else { "(W-X-1)/W" }
        } else if dy < 0 {
            "Y/H"
        } else {
            "(H-Y-1)/H"
        };
        let reveal = if enter == 8 {
            format!("(floor(32*{first})/32)")
        } else {
            first
        };
        alpha.push_str(&format!("*lt({axis},{reveal})"));
    }
    if !alpha.is_empty() {
        filters.push_str(&format!(
            ",geq=lum='lum(X,Y)':cb='cb(X,Y)':cr='cr(X,Y)':a='alpha(X,Y){}':interpolation=nearest",
            alpha.replace("t-(", "T-(")
        ));
    }
    Ok(())
}
